//! Scoring an experiment: each run against its own case, with the experiment's
//! scorers and the ones the case names.

use super::answers::{answers, Answer};
use super::results::decide;
use super::{cases, experiment};
use crate::auth::{authorize, Scope};
use crate::conversations::spans_of;
use crate::error::{ApiError, ApiResult};
use crate::eval::{check_settings, judged_deadline, plan, score_trace, Pass, Planned, Thread};
use crate::query::ProjectOnly;
use crate::runs::select_project;
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::Json;
use mcpd_core::scoring::ScorerConfig;
use mcpd_core::{DatasetItem, ExperimentScoreRequest, ScoreRunResult, ScoreSource, ScorerScope};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// How many runs are scored at once. A judged scorer is one model call per
/// run, so this is also how many calls the judge endpoint sees together.
pub const AT_ONCE: usize = 4;

/// A case's expected answer as the text the code scorers compare with.
pub fn expected_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// The scorers of one experiment and the cases it answers, resolved once for
/// all its runs.
pub struct Grader<'a> {
    state: &'a Arc<AppState>,
    project: &'a str,
    items: &'a HashMap<String, DatasetItem>,
    base: ScorerConfig,
    common: Vec<Planned>,
    /// The scorers only some cases name, by the id the case used.
    extra: BTreeMap<String, Planned>,
}

/// Every scorer id a case names, its turns included.
pub fn named_scorers(item: &DatasetItem) -> impl Iterator<Item = &String> {
    item.scorers
        .iter()
        .flatten()
        .chain(item.turns.iter().flatten().flat_map(|t| t.scorers.iter().flatten()))
}

impl<'a> Grader<'a> {
    /// Resolve the scorers and check their settings.
    ///
    /// # Errors
    /// A scorer that does not exist, or a setting that can never work.
    pub async fn new(
        state: &'a Arc<AppState>,
        project: &'a str,
        scorers: &[String],
        config: Option<&ScorerConfig>,
        items: &'a HashMap<String, DatasetItem>,
    ) -> ApiResult<Self> {
        let common = plan(state, project, scorers).await?;
        let base = config.cloned().unwrap_or_default();
        let mut extra = BTreeMap::new();
        for id in items.values().flat_map(named_scorers) {
            if !extra.contains_key(id) {
                let mut one = plan(state, project, std::slice::from_ref(id)).await?;
                extra.extend(one.pop().map(|p| (id.clone(), p)));
            }
        }
        let all: Vec<Planned> = common.iter().chain(extra.values()).cloned().collect();
        check_settings(&all, &base, true)?;
        Ok(Self { state, project, items, base, common, extra })
    }

    /// The longest the model calls of one run can take together, in seconds.
    pub async fn judge_seconds(&self) -> u64 {
        let all = self.common.iter().chain(self.extra.values());
        let calls = all.filter(|p| p.is_judged()).count() as u64;
        crate::judge::seconds_per_call(self.state, self.project).await.saturating_mul(calls)
    }

    /// The scorers for one run: the experiment's, then the case's and the
    /// turn's own, each once.
    fn chosen(&self, answer: &Answer, item: Option<&DatasetItem>) -> Vec<Planned> {
        let mut out = self.common.clone();
        let mut have: HashSet<String> = out.iter().map(Planned::id).collect();
        let own = item.into_iter().flat_map(|i| {
            i.scorers
                .iter()
                .flatten()
                .chain(answer.turn_of(i).into_iter().flat_map(|t| t.scorers.iter().flatten()))
        });
        for p in own.filter_map(|id| self.extra.get(id)) {
            if have.insert(p.id()) {
                out.push(p.clone());
            }
        }
        out
    }

    /// Score one run, leaving out the scorers in `done`.
    ///
    /// `all` is every run of the experiment. A turn is marked against its own
    /// reference, and the last turn of a conversation is also what the scorers
    /// that read a whole one are given, with the turns before it and the
    /// case's own expected answer.
    ///
    /// # Errors
    /// A storage failure. A scorer declining is a row in `skipped`.
    pub async fn grade(
        &self,
        answer: &Answer,
        all: &[Answer],
        done: &HashSet<String>,
        dry_run: bool,
        judge_by: Instant,
    ) -> ApiResult<ScoreRunResult> {
        let item = answer.item(self.items);
        let expecting = |expected: Option<&Value>| {
            let mut config = self.base.clone();
            if let Some(expected) = expected {
                config.expected = Some(expected_text(expected));
            }
            config
        };
        let mut chosen = self.chosen(answer, item);
        chosen.retain(|p| !done.contains(&p.id()));
        let (whole, single): (Vec<Planned>, Vec<Planned>) =
            chosen.into_iter().partition(|p| p.scope() == ScorerScope::Thread);

        let config = expecting(item.and_then(|i| answer.expected(i)));
        let pass = Pass {
            project: self.project,
            config: &config,
            source: ScoreSource::Experiment,
            dry_run,
            judge_by,
            span: None,
            thread: None,
        };
        let mut out = crate::eval::nothing_scored();
        score_trace(self.state, &pass, &single, &answer.run.trace_id, &mut out).await?;
        let ends = item.is_none_or(|i| i.turns.is_none() || answer.ends_conversation(i));
        if whole.is_empty() || !ends {
            return Ok(out);
        }
        let mut before: Vec<&Answer> =
            all.iter().filter(|a| a.item_id == answer.item_id && a.turn < answer.turn).collect();
        before.sort_by_key(|a| a.turn);
        let earlier = spans_of(self.state, self.project, before.iter().map(|a| &a.run)).await?;
        let config = expecting(item.and_then(|i| i.expected.as_ref()));
        let id = answer.run.correlation.thread_id.as_deref().unwrap_or_default();
        let pass = Pass { config: &config, thread: Some(Thread { id, earlier: &earlier }), ..pass };
        let mut read = crate::eval::nothing_scored();
        score_trace(self.state, &pass, &whole, &answer.run.trace_id, &mut read).await?;
        read.traces_scored = 0;
        add(&mut out, read);
        Ok(out)
    }
}

/// Add one run's result to the whole.
pub fn add(total: &mut ScoreRunResult, one: ScoreRunResult) {
    total.traces_scored = total.traces_scored.saturating_add(one.traces_scored);
    total.scores_written = total.scores_written.saturating_add(one.scores_written);
    total.skipped.extend(one.skipped);
    total.scores.extend(one.scores);
}

/// `POST /v1/api/experiments/{experiment_id}/score`
pub async fn score_experiment(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<ProjectOnly>,
    Json(req): Json<ExperimentScoreRequest>,
) -> ApiResult<Json<ScoreRunResult>> {
    let started = Instant::now();
    let grant = authorize(&state, &headers, Scope::Write)?;
    let project = select_project(&state, &grant, q.project.as_deref())?;
    let mut e = experiment(&state, &project, &id).await?;
    // What the request names is what the experiment runs from now on, and a
    // request that names nothing runs what the experiment was created with.
    let named = !req.scorers.is_empty() || req.config.is_some();
    if !req.scorers.is_empty() {
        e.scorers = Some(req.scorers);
    }
    e.config = req.config.or(e.config);
    let items = cases(&state, &grant, &e).await?;
    let scorers = e.scorers.clone().unwrap_or_default();
    let grader = Grader::new(&state, &project, &scorers, e.config.as_ref(), &items).await?;

    let all = answers(&state, &project, &e).await?;
    let mut left = all.as_slice();
    if let Some(cursor) = req.cursor.as_deref().filter(|c| !c.is_empty()) {
        let at = left.iter().position(|a| a.run.trace_id == cursor).ok_or_else(|| {
            ApiError::BadParam {
                field: "cursor".to_owned(),
                message: format!("{cursor:?} is not a run of this experiment"),
            }
        })?;
        left = &left[at + 1..];
    }

    // The request deadline cancels a handler where it stands, so this stops
    // starting runs half way to it and says where to go on.
    let enough = Duration::from_secs(state.config.request_timeout_seconds.max(1)) / 2;
    let judge_by = judged_deadline(&state, started);
    let done = HashSet::new();
    let mut result = crate::eval::nothing_scored();
    let mut last: Option<String> = None;
    for batch in left.chunks(AT_ONCE) {
        if last.is_some() && started.elapsed() > enough {
            result.next_cursor = last;
            break;
        }
        let graded = futures::future::join_all(
            batch.iter().map(|a| grader.grade(a, &all, &done, req.dry_run, judge_by)),
        )
        .await;
        for one in graded {
            add(&mut result, one?);
        }
        last = batch.last().map(|a| a.run.trace_id.clone());
    }
    if !req.dry_run && result.next_cursor.is_none() {
        if e.pass_marks.is_some() {
            decide(&state, &grant, &project, &mut e).await?;
        }
        if named || e.pass_marks.is_some() {
            state.store.put_experiment(&e).await?;
        }
    }
    Ok(Json(result))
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
