//! Reading an experiment back: case by case, per scorer, and its verdict.

use super::answers::{answers, Answer};
use super::scoring::named_scorers;
use super::{cases, defined_scorers, experiment, scores_of};
use crate::auth::{authorize, Grant, Scope};
use crate::error::{ApiError, ApiResult};
use crate::query::{audited, Peer, ProjectOnly};
use crate::runs::select_project;
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::Json;
use mcpd_core::judged::Judged;
use mcpd_core::{
    DatasetItem, Experiment, ExperimentItemResult, ExperimentResults, ExperimentVerdict,
    ExperimentVerdictRequest, PassMarks, ScorerDefinition, ScorerScope, ScorerSummary, SpanStatus,
};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;
use time::OffsetDateTime;

/// Which runs a scorer should have marked.
///
/// The experiment's own scorers mark every run, and so does one nobody lists,
/// because its scores were written by hand. A scorer that only cases name is
/// expected on those cases and turns.
///
/// A scorer that reads a conversation marks its last run: the one that
/// answered the last turn, or the one that failed and ended it early.
struct Expected<'a> {
    defined: &'a BTreeMap<String, ScorerDefinition>,
    common: HashSet<&'a str>,
    by_case: HashSet<&'a str>,
}

/// The id a scorer's scores are stored under: `cites_policy@2` writes
/// `cites_policy`.
fn stored_id(named: &str) -> &str {
    named.split_once('@').map_or(named, |(id, _)| id)
}

impl<'a> Expected<'a> {
    fn of(
        e: &'a Experiment,
        items: &'a HashMap<String, DatasetItem>,
        defined: &'a BTreeMap<String, ScorerDefinition>,
    ) -> Self {
        let mut common: HashSet<&str> = e.scorers.iter().flatten().map(|s| stored_id(s)).collect();
        if common.is_empty() {
            common.extend(crate::eval::default_set().iter().map(|b| b.id()));
        }
        Self {
            defined,
            common,
            by_case: items.values().flat_map(named_scorers).map(|s| stored_id(s)).collect(),
        }
    }

    fn marks(&self, scorer: &str, answer: &Answer, item: Option<&DatasetItem>) -> bool {
        let scope = Judged::from_id(scorer)
            .map(|j| j.scope())
            .or_else(|| self.defined.get(scorer).map(|d| d.scope));
        let turns = item.filter(|i| i.turns.is_some());
        if let (Some(ScorerScope::Thread), Some(i)) = (scope, turns) {
            if !answer.ends_conversation(i) && answer.run.status != SpanStatus::Error {
                return false;
            }
        }
        if self.common.contains(scorer) || !self.by_case.contains(scorer) {
            return true;
        }
        let lists =
            |ids: &Option<Vec<String>>| ids.iter().flatten().any(|id| stored_id(id) == scorer);
        item.is_some_and(|i| {
            lists(&i.scorers) || answer.turn_of(i).is_some_and(|t| lists(&t.scorers))
        })
    }
}

/// An experiment's results from what is stored now.
///
/// # Errors
/// A storage failure.
pub async fn results(
    state: &AppState,
    grant: &Grant,
    project: &str,
    e: &Experiment,
) -> ApiResult<ExperimentResults> {
    let items = cases(state, grant, e).await?;
    let answers = answers(state, project, e).await?;

    // Every score recorded under the experiment, keyed by run then scorer.
    let mut by_run: HashMap<String, BTreeMap<String, (f64, u32)>> = HashMap::new();
    let mut by_scorer: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for s in scores_of(state, project, &e.experiment_id).await? {
        if let Some(t) = s.trace_id {
            let mark = by_run.entry(t).or_default().entry(s.scorer_id.clone()).or_default();
            mark.0 += s.value;
            mark.1 += 1;
        }
        by_scorer.entry(s.scorer_id).or_default().push(s.value);
    }
    let defined = defined_scorers(state, project).await?;
    let expected = Expected::of(e, &items, &defined);
    let scorers = by_scorer
        .into_iter()
        .map(|(scorer_id, v)| {
            let missing = answers
                .iter()
                .filter(|a| expected.marks(&scorer_id, a, a.item(&items)))
                .filter(|a| by_run.get(&a.run.trace_id).is_none_or(|m| !m.contains_key(&scorer_id)))
                .count();
            ScorerSummary {
                direction: defined
                    .get(&scorer_id)
                    .map(|d| d.direction)
                    .unwrap_or_else(|| crate::eval::direction_of(&scorer_id)),
                n: v.len() as u64,
                missing: u32::try_from(missing).unwrap_or(u32::MAX),
                mean: v.iter().sum::<f64>() / v.len().max(1) as f64,
                min: v.iter().copied().fold(f64::INFINITY, f64::min),
                max: v.iter().copied().fold(f64::NEG_INFINITY, f64::max),
                scorer_id,
            }
        })
        .collect();

    let failed = answers.iter().filter(|a| a.run.status == SpanStatus::Error).count();
    Ok(ExperimentResults {
        experiment_id: e.experiment_id.clone(),
        dataset_version: e.dataset_version,
        pass_marks: e.pass_marks.clone(),
        verdict: e.verdict.clone(),
        runs: u32::try_from(answers.len()).unwrap_or(u32::MAX),
        failed: u32::try_from(failed).unwrap_or(u32::MAX),
        items: answers
            .into_iter()
            .map(|a| {
                let scores: serde_json::Map<String, Value> = by_run
                    .get(&a.run.trace_id)
                    .into_iter()
                    .flatten()
                    .map(|(k, (sum, n))| (k.clone(), Value::from(sum / f64::from((*n).max(1)))))
                    .collect();
                let of_conversation = a.item(&items).is_none_or(|i| i.turns.is_some());
                ExperimentItemResult {
                    expected: a.item(&items).and_then(|i| a.expected(i)).cloned(),
                    trace_id: a.run.trace_id,
                    item_id: a.item_id,
                    turn: a.turn.filter(|_| of_conversation),
                    thread_id: a.run.correlation.thread_id,
                    status: a.run.status,
                    duration_ns: a.run.duration_ns,
                    cost: a.run.cost.as_ref().and_then(|c| c.total_cost),
                    input_preview: a.run.input_preview,
                    output_preview: a.run.output_preview,
                    scores: Value::Object(scores),
                }
            })
            .collect(),
        scorers,
    })
}

/// Hold an experiment to its pass marks and put the verdict on it. The caller
/// stores the experiment.
///
/// # Errors
/// A storage failure.
pub async fn decide(
    state: &AppState,
    grant: &Grant,
    project: &str,
    e: &mut Experiment,
) -> ApiResult<ExperimentVerdict> {
    let r = results(state, grant, project, e).await?;
    let verdict =
        mcpd_core::verdict::decide(e.pass_marks.as_ref(), &r.scorers, OffsetDateTime::now_utc());
    e.verdict = Some(verdict.clone());
    Ok(verdict)
}

/// Refuse pass marks that can never be decided.
///
/// # Errors
/// [`ApiError::BadParam`] naming `pass_marks`.
pub fn check_marks(marks: &PassMarks) -> ApiResult<()> {
    mcpd_core::verdict::check(marks)
        .map_err(|message| ApiError::BadParam { field: "pass_marks".to_owned(), message })
}

/// `GET /v1/api/experiments/{experiment_id}/results`
pub async fn get_experiment_results(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Path(id): Path<String>,
    Query(q): Query<ProjectOnly>,
) -> ApiResult<Json<ExperimentResults>> {
    // Audited: each row carries the start of a run's input and output, and
    // the case's expected answer whole.
    let (decision, project) = q.decide(&state, authorize(&state, &headers, Scope::Read), &headers);
    let grant =
        audited(&state, &headers, peer.0, decision, "get_experiment_results", &project, Some(&id))
            .await?;
    let e = experiment(&state, &project, &id).await?;
    Ok(Json(results(&state, &grant, &project, &e).await?))
}

/// `POST /v1/api/experiments/{experiment_id}/verdict`
pub async fn decide_experiment_verdict(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<ProjectOnly>,
    Json(req): Json<ExperimentVerdictRequest>,
) -> ApiResult<Json<ExperimentVerdict>> {
    let grant = authorize(&state, &headers, Scope::Write)?;
    let project = select_project(&state, &grant, q.project.as_deref())?;
    let mut e = experiment(&state, &project, &id).await?;
    if let Some(marks) = req.pass_marks {
        check_marks(&marks)?;
        e.pass_marks = Some(marks);
    }
    let verdict = decide(&state, &grant, &project, &mut e).await?;
    state.store.put_experiment(&e).await?;
    Ok(Json(verdict))
}
