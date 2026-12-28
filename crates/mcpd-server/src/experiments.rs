//! Experiments, case by case: scoring each run against its own case, and
//! reading the results back.
//!
//! The daemon never runs the agent under test. An SDK's experiment runner
//! does: it reads the dataset, calls the target once per case inside a span
//! that carries the experiment id and the case id, and then asks this module
//! to score what was recorded. Keeping the call in the caller's process is
//! what lets the target be any function at all.

use crate::auth::{authorize, authorize_project, principal, Grant, Scope};
use crate::datasets::{self, MAX_VERSION_ITEMS};
use crate::error::{ApiError, ApiResult};
use crate::eval::{plan, score_trace, Pass, Planned};
use crate::runs::select_project;
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::Json;
use mcpd_core::{
    DatasetItem, Experiment, ExperimentComparison, ExperimentItemResult, ExperimentResults,
    ExperimentScoreRequest, Score, ScoreDirection, ScoreRunResult, ScoreSource, ScorerSummary,
    Span, Trace,
};
use mcpd_store::{DocKind, Include, ScoreQuery, TraceQuery};
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use time::OffsetDateTime;

/// The attribute an SDK writes the dataset case a run answered under.
pub const ITEM_ATTRIBUTE: &str = "mcpd.dataset_item_id";

/// The most runs one experiment is read or scored over in one request.
const MAX_RUNS: usize = 2000;

/// The most scores one experiment is read over: every run, marked by twenty
/// scorers.
const MAX_SCORES: usize = MAX_RUNS * 20;

/// The query the experiment routes take.
#[derive(Debug, Default, Deserialize)]
pub struct ProjectOnly {
    project: Option<String>,
}

impl ProjectOnly {
    /// The project a read means: the one named, else the one an account's key
    /// is pinned to, else the daemon's default.
    fn named(&self, state: &AppState, headers: &HeaderMap) -> String {
        match self.project.as_deref().filter(|p| !p.is_empty()) {
            Some(p) => p.to_owned(),
            None => crate::auth::pinned_project(state, headers)
                .unwrap_or_else(|| state.config.default_project.clone()),
        }
    }
}

async fn experiment(state: &AppState, project: &str, id: &str) -> ApiResult<Experiment> {
    state
        .store
        .list_experiments(project)
        .await?
        .into_iter()
        .find(|e| e.experiment_id == id)
        .ok_or_else(|| ApiError::NotFound(format!("no experiment {id:?} in project {project:?}")))
}

/// Every run recorded under an experiment, oldest first.
async fn runs_of(state: &AppState, project: &str, id: &str) -> ApiResult<Vec<Trace>> {
    let mut out = Vec::new();
    let mut cursor = None;
    loop {
        let page = state
            .store
            .list_traces(&TraceQuery {
                project: project.to_owned(),
                experiment_id: Some(id.to_owned()),
                order: mcpd_store::Order::Asc,
                limit: 500,
                cursor: cursor.clone(),
                ..Default::default()
            })
            .await?;
        out.extend(page.items);
        match page.next_cursor {
            Some(c) if out.len() < MAX_RUNS => cursor = Some(c),
            _ => break,
        }
    }
    out.truncate(MAX_RUNS);
    Ok(out)
}

/// The cases an experiment ran against, by id: the version it pinned, or the
/// dataset as it is now for an experiment that pinned none.
///
/// Empty when the dataset is gone, and when it is in a project the key does
/// not reach: an experiment may name one, and its results must not become a
/// way to read another team's expected answers.
async fn cases(
    state: &AppState,
    grant: &Grant,
    e: &Experiment,
) -> ApiResult<HashMap<String, DatasetItem>> {
    let owner = match e.dataset_id.as_str() {
        "" => None,
        id => state.store.dataset_project(id).await?,
    };
    let Some(owner) = owner.filter(|o| grant.covers(o)) else { return Ok(HashMap::new()) };
    let items = match e.dataset_version {
        Some(v) => {
            datasets::version_items(state, &owner, &e.dataset_id, v, MAX_VERSION_ITEMS).await?
        }
        None => state.store.list_dataset_items(&e.dataset_id, MAX_VERSION_ITEMS).await?,
    };
    Ok(items.into_iter().map(|i| (i.item_id.clone(), i)).collect())
}

/// The version an experiment runs against, pinned when it is created.
///
/// A version the request names has to exist. When it names none, the cases as
/// they are now are frozen, so a case edited next week does not change what an
/// answer from today was marked against. `None` when there is nothing to pin:
/// a dataset with no case, or with more than one version holds.
async fn pin(
    state: &AppState,
    grant: &Grant,
    e: &Experiment,
    by: String,
) -> ApiResult<Option<u32>> {
    let owner = match e.dataset_id.as_str() {
        "" => None,
        id => state.store.dataset_project(id).await?,
    };
    if owner.as_ref().is_some_and(|o| !grant.covers(o)) {
        return Err(ApiError::Forbidden(format!(
            "dataset {} belongs to another project",
            e.dataset_id
        )));
    }
    match (owner, e.dataset_version) {
        (None, None) => Ok(None),
        (None, Some(_)) => {
            Err(ApiError::NotFound(format!("no dataset with id {:?}", e.dataset_id)))
        }
        (Some(owner), Some(v)) => {
            datasets::version_items(state, &owner, &e.dataset_id, v, 1).await?;
            Ok(Some(v))
        }
        (Some(owner), None) => {
            if state.store.list_dataset_items(&e.dataset_id, 1).await?.is_empty() {
                return Ok(None);
            }
            let note = Some(format!("Pinned by the experiment {:?}", e.name));
            let v = datasets::freeze(state, &owner, &e.dataset_id, note, by).await?;
            Ok(v.map(|v| v.version))
        }
    }
}

/// `GET /v1/api/experiments`
pub async fn list_experiments(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<ProjectOnly>,
) -> ApiResult<Json<Vec<Experiment>>> {
    let project = q.named(&state, &headers);
    authorize_project(&state, &headers, Scope::Read, &project)?;
    Ok(Json(state.store.list_experiments(&project).await?))
}

/// `POST /v1/api/experiments`
///
/// An upsert on `experiment_id`, which is how a runner moves the status. What
/// the daemon decided about the experiment stays as it was: the pinned
/// version, the verdict and the workflow are not a runner's to change by
/// posting a record that leaves them out.
pub async fn create_experiment(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(mut e): Json<Experiment>,
) -> ApiResult<Json<Experiment>> {
    let grant = authorize_project(&state, &headers, Scope::Write, &e.correlation.project)?;
    let held = match e.experiment_id.as_str() {
        "" => None,
        id => state
            .store
            .list_experiments(&e.correlation.project)
            .await?
            .into_iter()
            .find(|h| h.experiment_id == id),
    };
    e.verdict = None;
    e.workflow = None;
    if let Some(held) = held {
        if e.dataset_version.is_none() && e.dataset_id == held.dataset_id {
            e.dataset_version = held.dataset_version;
        }
        e.scorers = e.scorers.or(held.scorers);
        e.config = e.config.or(held.config);
        e.pass_marks = e.pass_marks.or(held.pass_marks);
        e.verdict = held.verdict;
        e.workflow = held.workflow;
    }
    e.dataset_version = pin(&state, &grant, &e, principal(&headers)).await?;
    if e.experiment_id.is_empty() {
        e.experiment_id = mcpd_core::ids::new_trace_id();
    }
    if e.started_at.is_none() {
        e.started_at = Some(OffsetDateTime::now_utc());
    }
    state.store.put_experiment(&e).await?;
    Ok(Json(e))
}

/// The query `compare` takes.
#[derive(Debug, Default, Deserialize)]
pub struct CompareQuery {
    project: Option<String>,
    baseline: Option<String>,
    candidate: Option<String>,
}

/// `GET /v1/api/experiments/compare`: compare two experiments.
pub async fn compare_experiments(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<CompareQuery>,
) -> ApiResult<Json<ExperimentComparison>> {
    let project = ProjectOnly { project: q.project }.named(&state, &headers);
    authorize_project(&state, &headers, Scope::Read, &project)?;
    let need = |v: Option<String>, field: &str, message: &str| {
        v.filter(|v| !v.is_empty()).ok_or_else(|| ApiError::BadParam {
            field: field.to_owned(),
            message: message.to_owned(),
        })
    };
    let baseline = need(q.baseline, "baseline", "name the experiment to compare against")?;
    let candidate = need(q.candidate, "candidate", "name the experiment being judged")?;
    let base = scores_of(&state, &project, &baseline).await?;
    let cand = scores_of(&state, &project, &candidate).await?;
    let defined = directions(&state, &project).await?;
    Ok(Json(crate::eval::compare_with(&baseline, &candidate, &base, &cand, &defined)))
}

/// Which way each scorer the project defined is better.
async fn directions(
    state: &AppState,
    project: &str,
) -> ApiResult<BTreeMap<String, ScoreDirection>> {
    Ok(state
        .store
        .list_documents(project, DocKind::Scorer, None)
        .await?
        .iter()
        .map(|d| {
            let d = crate::definitions::to_definition(d);
            (d.id, d.direction)
        })
        .collect())
}

/// Every score recorded under an experiment, read to the end: a figure over a
/// truncated sample would report a move the data does not support.
async fn scores_of(state: &AppState, project: &str, id: &str) -> ApiResult<Vec<Score>> {
    let mut out: Vec<Score> = Vec::new();
    let mut cursor = None;
    loop {
        let page = state
            .store
            .list_scores(&ScoreQuery {
                project: project.to_owned(),
                experiment_id: Some(id.to_owned()),
                limit: 500,
                cursor: cursor.clone(),
                ..Default::default()
            })
            .await?;
        out.extend(page.items);
        match page.next_cursor {
            Some(c) if out.len() < MAX_SCORES => cursor = Some(c),
            _ => return Ok(out),
        }
    }
}

/// The case a run says it answered.
fn item_of(spans: &[Span]) -> Option<String> {
    let root = spans.iter().find(|s| s.is_root).or_else(|| spans.first())?;
    root.attributes.as_ref()?.get(ITEM_ATTRIBUTE)?.as_str().map(str::to_owned)
}

/// A case's expected answer as the text the code scorers compare with.
fn expected_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// `POST /v1/api/experiments/{experiment_id}/score`
pub async fn score_experiment(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<ProjectOnly>,
    Json(req): Json<ExperimentScoreRequest>,
) -> ApiResult<Json<ScoreRunResult>> {
    let grant = authorize(&state, &headers, Scope::Write)?;
    let project = select_project(&state, &grant, q.project.as_deref())?;
    let e = experiment(&state, &project, &id).await?;
    let chosen = plan(&state, &project, &req.scorers).await?;
    let base = req.config.clone().unwrap_or_default();
    for p in &chosen {
        if let Planned::Code { builtin, config: None, .. } = p {
            // `expected` comes from each case, so a scorer that needs only it
            // is not refused for lacking it here.
            if builtin.config_keys() != ["expected"] {
                builtin.check_config(&base).map_err(|message| ApiError::BadParam {
                    field: "config".to_owned(),
                    message: format!("{}: {message}", builtin.id()),
                })?;
            }
        }
    }
    let items = cases(&state, &grant, &e).await?;
    let runs = runs_of(&state, &project, &id).await?;
    let mut result = ScoreRunResult {
        traces_scored: 0,
        scores_written: 0,
        skipped: Vec::new(),
        scores: Vec::new(),
    };
    for run in runs {
        let detail = state.store.get_trace(&project, &run.trace_id, &Include::default()).await?;
        let mut config = base.clone();
        if let Some(expected) =
            item_of(&detail.spans).and_then(|i| items.get(&i)).and_then(|i| i.expected.as_ref())
        {
            config.expected = Some(expected_text(expected));
        }
        // Each run gets the whole judge deadline the request has left, which
        // is how `POST /v1/api/score` paces itself too.
        let pass = Pass {
            project: &project,
            config: &config,
            source: ScoreSource::Experiment,
            dry_run: req.dry_run,
            judge_by: std::time::Instant::now()
                + std::time::Duration::from_secs(state.config.request_timeout_seconds.max(1)),
        };
        score_trace(&state, &pass, &chosen, &run.trace_id, &mut result).await?;
    }
    Ok(Json(result))
}

/// `GET /v1/api/experiments/{experiment_id}/results`
pub async fn get_experiment_results(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<ProjectOnly>,
) -> ApiResult<Json<ExperimentResults>> {
    let grant = authorize(&state, &headers, Scope::Read)?;
    let project = select_project(&state, &grant, q.project.as_deref())?;
    let e = experiment(&state, &project, &id).await?;
    let items = cases(&state, &grant, &e).await?;
    let runs = runs_of(&state, &project, &id).await?;

    // Every score recorded under the experiment, keyed by run then scorer.
    let mut by_run: HashMap<String, BTreeMap<String, (f64, u32)>> = HashMap::new();
    let mut by_scorer: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for s in scores_of(&state, &project, &id).await? {
        if let Some(t) = s.trace_id {
            let e = by_run.entry(t).or_default().entry(s.scorer_id.clone()).or_default();
            e.0 += s.value;
            e.1 += 1;
        }
        by_scorer.entry(s.scorer_id).or_default().push(s.value);
    }
    let defined = directions(&state, &project).await?;

    let mut out = Vec::with_capacity(runs.len());
    for run in &runs {
        let detail = state.store.get_trace(&project, &run.trace_id, &Include::default()).await?;
        let item_id = item_of(&detail.spans);
        let scores: serde_json::Map<String, Value> = by_run
            .get(&run.trace_id)
            .map(|m| {
                m.iter()
                    .map(|(k, (sum, n))| (k.clone(), Value::from(sum / f64::from((*n).max(1)))))
                    .collect()
            })
            .unwrap_or_default();
        out.push(ExperimentItemResult {
            trace_id: run.trace_id.clone(),
            expected: item_id.as_ref().and_then(|i| items.get(i)).and_then(|i| i.expected.clone()),
            item_id,
            status: run.status,
            duration_ns: run.duration_ns,
            cost: run.cost.as_ref().and_then(|c| c.total_cost),
            input_preview: run.input_preview.clone(),
            output_preview: run.output_preview.clone(),
            scores: Value::Object(scores),
        });
    }
    let scorers = by_scorer
        .into_iter()
        .map(|(scorer_id, v)| {
            let n = v.len();
            let mean = v.iter().sum::<f64>() / n.max(1) as f64;
            ScorerSummary {
                direction: defined
                    .get(&scorer_id)
                    .copied()
                    .unwrap_or_else(|| crate::eval::direction_of(&scorer_id)),
                n: n as u64,
                mean,
                min: v.iter().copied().fold(f64::INFINITY, f64::min),
                max: v.iter().copied().fold(f64::NEG_INFINITY, f64::max),
                scorer_id,
            }
        })
        .collect();
    Ok(Json(ExperimentResults {
        experiment_id: id,
        runs: u32::try_from(runs.len()).unwrap_or(u32::MAX),
        failed: u32::try_from(
            runs.iter().filter(|r| r.status == mcpd_core::SpanStatus::Error).count(),
        )
        .unwrap_or(u32::MAX),
        items: out,
        scorers,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn an_expected_answer_reads_as_text() {
        assert_eq!(expected_text(&json!("Paris")), "Paris");
        assert_eq!(expected_text(&json!({"city": "Paris"})), r#"{"city":"Paris"}"#);
    }
}
