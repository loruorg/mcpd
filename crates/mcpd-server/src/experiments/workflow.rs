//! Experiments the daemon runs: every case of a dataset through one version
//! of a workflow definition.
//!
//! The daemon still calls no code of yours. It starts a durable run per case,
//! your workers serve the steps as they serve any run, and the run's output is
//! the answer. This module only decides which run to start next and when there
//! is nothing left to wait for.
//!
//! Everything it knows is in the store: the experiment, the cases of the
//! pinned version, and one row per case and turn saying which run answers it.
//! So a daemon that restarts, or a replica that takes the lease over, goes on
//! from there. A start is made under an idempotency key named from the
//! experiment, the case and the turn, so a crash between starting a run and
//! recording it does not start it twice.

use super::answers::{answers, Answer};
use super::results::{check_marks, results};
use super::scoring::{Grader, AT_ONCE};
use super::{experiment, pin, scores_of};
use crate::auth::{authorize, principal, Grant, Scope};
use crate::datasets::{self, MAX_VERSION_ITEMS};
use crate::error::{ApiError, ApiResult};
use crate::runs::{map_err, runs, select_project};
use crate::state::AppState;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::Json;
use mcpd_core::{
    Correlation, Cost, DatasetItem, Experiment, ExperimentStatus, ExperimentWorkflow,
    RunExperimentRequest,
};
use mcpd_runs::{RunStatus, RunStore, StartRun};
use mcpd_store::{CaseState, ExperimentCase};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, Instant};
use time::OffsetDateTime;

/// How often a pass looks at the running experiments.
const INTERVAL: Duration = Duration::from_secs(3);

/// How many passes go by between looks when nothing was running. An experiment
/// started on this replica is picked up at the next pass whatever this says.
const IDLE_PASSES: u32 = 5;

/// How long one pass spends scoring one experiment before it lets the others
/// have their turn. The next pass goes on from what was scored.
const SCORING_SLICE: Duration = Duration::from_secs(20);

/// How long a finished run's trace may take to arrive before its answer is
/// scored without it.
const TRACE_GRACE: time::Duration = time::Duration::seconds(60);

/// The most cases that may run at once.
const MAX_CONCURRENCY: u32 = 100;

/// The name of this job's lease.
pub const JOB: &str = "workflow-experiments";

/// `POST /v1/api/experiments/run`
pub async fn run_experiment(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<RunExperimentRequest>,
) -> ApiResult<Json<Experiment>> {
    let grant = authorize(&state, &headers, Scope::Write)?;
    let project = select_project(&state, &grant, req.project.as_deref())?;
    // Every case is a run, so this door asks for what starting one asks for.
    crate::runs::may_start(&state, &headers, &project)?;
    let store = runs(&state)?;

    let concurrency = req.concurrency.unwrap_or(4);
    if concurrency == 0 || concurrency > MAX_CONCURRENCY {
        return Err(ApiError::BadParam {
            field: "concurrency".to_owned(),
            message: format!("concurrency is from 1 to {MAX_CONCURRENCY}, got {concurrency}"),
        });
    }
    if let Some(marks) = &req.pass_marks {
        check_marks(marks)?;
    }
    let definition = match req.definition_version {
        Some(v) => store.get_definition(&project, &req.definition_id, v).await,
        None => store.latest_definition(&project, &req.definition_id).await,
    }
    .map_err(map_err)?;

    let mut e = Experiment {
        experiment_id: mcpd_core::ids::new_trace_id(),
        name: req
            .name
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| format!("{} on {}", definition.id, req.dataset_id)),
        dataset_id: req.dataset_id,
        dataset_version: req.dataset_version,
        status: ExperimentStatus::Running,
        started_at: Some(OffsetDateTime::now_utc()),
        finished_at: None,
        item_count: 0,
        scorers: Some(req.scorers),
        config: req.config,
        pass_marks: req.pass_marks,
        verdict: None,
        workflow: Some(ExperimentWorkflow {
            definition_id: definition.id,
            version: definition.version,
            concurrency,
        }),
        summary: None,
        baseline_id: req.baseline_id.filter(|b| !b.is_empty()),
        cost: None,
        error: None,
        metadata: req.metadata,
        correlation: Correlation { project: project.clone(), ..blank() },
    };
    if state.store.dataset_project(&e.dataset_id).await?.is_none() {
        return Err(ApiError::NotFound(format!("no dataset with id {}", e.dataset_id)));
    }
    e.dataset_version = pin(&state, &grant, &e, principal(&headers)).await?;
    let Some(version) = e.dataset_version else {
        return Err(ApiError::BadRequest(format!(
            "dataset {} has no case, or more than the {MAX_VERSION_ITEMS} one version holds, so \
             there is no fixed set of cases to run",
            e.dataset_id
        )));
    };
    let items = version_of(&state, &e, version).await?;
    // Resolved now, so a scorer that does not exist is a refusal here and not
    // a failed experiment an hour from now.
    let scorers = e.scorers.clone().unwrap_or_default();
    let by_id = items.iter().map(|i| (i.item_id.clone(), i.clone())).collect();
    Grader::new(&state, &project, &scorers, e.config.as_ref(), &by_id).await?;
    e.item_count = u32::try_from(items.len()).unwrap_or(u32::MAX);
    state.store.put_experiment(&e).await?;
    state.experiment_started.store(true, Ordering::Release);
    Ok(Json(e))
}

fn blank() -> Correlation {
    Correlation {
        project: String::new(),
        environment: None,
        service_name: None,
        service_version: None,
        session_id: None,
        thread_id: None,
        user_id: None,
        resource_id: None,
        run_id: None,
        request_id: None,
        experiment_id: None,
        release: None,
    }
}

async fn version_of(state: &AppState, e: &Experiment, version: u32) -> ApiResult<Vec<DatasetItem>> {
    let owner =
        state.store.dataset_project(&e.dataset_id).await?.ok_or_else(|| {
            ApiError::NotFound(format!("the dataset {} was deleted", e.dataset_id))
        })?;
    datasets::version_items(state, &owner, &e.dataset_id, version, MAX_VERSION_ITEMS).await
}

/// Cancel the runs of an experiment the daemon is running, and mark its cases
/// as ended.
///
/// # Errors
/// A storage failure.
pub async fn cancel_runs(state: &AppState, project: &str, e: &Experiment) -> ApiResult<()> {
    let Some(store) = state.runs.clone().filter(|_| e.workflow.is_some()) else { return Ok(()) };
    for mut case in state.store.list_experiment_cases(project, &e.experiment_id).await? {
        if case.state != CaseState::Started {
            continue;
        }
        // A run that ended by itself a moment ago has nothing to cancel.
        if let Err(err) = store.cancel(&case.run_id, OffsetDateTime::now_utc()).await {
            tracing::debug!(run_id = %case.run_id, error = %err, "a case's run was not cancelled");
        }
        case.state = CaseState::Ended;
        state.store.put_experiment_case(project, &case).await?;
    }
    Ok(())
}

/// Run experiments on a timer for the life of the process, on one replica at
/// a time. Does nothing on a daemon that serves no runs.
pub fn spawn(state: Arc<AppState>) {
    if state.runs.is_none() {
        return;
    }
    let looped = Arc::clone(&state);
    let mut idle = 0u32;
    let (told, mut heard) = tokio::sync::watch::channel(0usize);
    crate::lease::spawn_leased(
        &state,
        Arc::new(crate::lease::Duty::new(JOB, crate::lease::ttl_for(INTERVAL))),
        INTERVAL,
        crate::FirstPass::AtStart,
        move |granted| {
            let state = Arc::clone(&looped);
            let told = told.clone();
            let woken = state.experiment_started.swap(false, Ordering::AcqRel);
            let busy = *heard.borrow_and_update() > 0;
            idle = if busy || woken { 0 } else { idle + 1 };
            let due = granted.is_some() && (idle == 0 || idle % IDLE_PASSES == 1);
            async move {
                if !due {
                    return;
                }
                match pass(&state).await {
                    Ok(running) => {
                        let _ = told.send(running);
                    }
                    Err(e) => {
                        tracing::warn!(error = %e, "a pass over the running experiments failed; the next one retries");
                    }
                }
            }
        },
    );
}

/// One pass over every running experiment in every project. Returns how many
/// are still running. Public so a test can drive it without a timer.
///
/// # Errors
/// A storage failure listing them. A failure inside one experiment is logged,
/// or ends that experiment, and the others go on.
pub async fn pass(state: &Arc<AppState>) -> ApiResult<usize> {
    let Some(store) = state.runs.clone() else { return Ok(0) };
    let mut running = 0;
    for e in state.store.running_workflow_experiments().await? {
        let (id, project) = (e.experiment_id.clone(), e.correlation.project.clone());
        match step(state, &store, &project, e).await {
            Ok(true) => {}
            Ok(false) => running += 1,
            Err(Stop::Later(why)) => {
                running += 1;
                tracing::warn!(experiment = %id, error = %why, "an experiment waits for the next pass");
            }
            Err(Stop::Failed(why)) => fail(state, &project, &id, why).await?,
        }
    }
    Ok(running)
}

/// Why a pass stopped working on one experiment.
enum Stop {
    /// Something that may work next time, such as a store that did not answer.
    Later(ApiError),
    /// Something that never will, in words for whoever started it.
    Failed(String),
}

impl From<ApiError> for Stop {
    fn from(e: ApiError) -> Self {
        match e {
            // What the request side would answer with a 4xx cannot be fixed by
            // waiting: a dataset deleted under the experiment, a scorer that
            // is gone, an input the definition refuses.
            ApiError::NotFound(m) | ApiError::BadRequest(m) => Self::Failed(m),
            ApiError::BadParam { message, .. } => Self::Failed(message),
            other => Self::Later(other),
        }
    }
}

impl From<mcpd_store::Error> for Stop {
    fn from(e: mcpd_store::Error) -> Self {
        Self::Later(e.into())
    }
}

async fn fail(state: &AppState, project: &str, id: &str, why: String) -> ApiResult<()> {
    let mut e = experiment(state, project, id).await?;
    cancel_runs(state, project, &e).await?;
    e.status = ExperimentStatus::Failed;
    e.finished_at = Some(OffsetDateTime::now_utc());
    e.error = Some(why);
    state.store.put_experiment(&e).await?;
    Ok(())
}

/// Move one experiment on. `true` when it is finished.
async fn step(
    state: &Arc<AppState>,
    store: &Arc<dyn RunStore>,
    project: &str,
    e: Experiment,
) -> Result<bool, Stop> {
    let (Some(workflow), Some(version)) = (e.workflow.clone(), e.dataset_version) else {
        return Err(Stop::Failed("the experiment names no dataset version".to_owned()));
    };
    let items = version_of(state, &e, version).await?;
    let mut cases: BTreeMap<(String, u32), ExperimentCase> = state
        .store
        .list_experiment_cases(project, &e.experiment_id)
        .await?
        .into_iter()
        .map(|c| ((c.item_id.clone(), c.turn), c))
        .collect();

    let mut in_flight = 0;
    let mut broken: HashSet<String> = HashSet::new();
    for case in cases.values_mut() {
        if case.state != CaseState::Started {
            continue;
        }
        let run = store.get_run(&case.run_id).await.map_err(map_err)?;
        if !run.status.is_terminal() {
            in_flight += 1;
            continue;
        }
        case.state = CaseState::Ended;
        state.store.put_experiment_case(project, case).await?;
    }
    // A conversation stops at a turn that failed: the turns after it would
    // answer a user who had been told nothing.
    for case in cases.values().filter(|c| c.turn > 0 && c.state != CaseState::Started) {
        let more = turns_of(&items, &case.item_id) > case.turn;
        if more && !cases.contains_key(&(case.item_id.clone(), case.turn + 1)) {
            let run = store.get_run(&case.run_id).await.map_err(map_err)?;
            if run.status != RunStatus::Succeeded {
                broken.insert(case.item_id.clone());
            }
        }
    }

    let mut waiting = false;
    for item in &items {
        let turns = turns_of(std::slice::from_ref(item), &item.item_id);
        let last =
            (1..=turns).take_while(|t| cases.contains_key(&(item.item_id.clone(), *t))).last();
        let next = last.unwrap_or(0) + 1;
        if next > turns || broken.contains(&item.item_id) {
            continue;
        }
        let going = last
            .and_then(|t| cases.get(&(item.item_id.clone(), t)))
            .is_some_and(|c| c.state == CaseState::Started);
        if going || in_flight >= workflow.concurrency {
            waiting = true;
            continue;
        }
        let case = start(state, store, project, &e, &workflow, item, next).await?;
        in_flight += 1;
        cases.insert((item.item_id.clone(), next), case);
    }
    if waiting || in_flight > 0 {
        return Ok(false);
    }
    if !score(state, project, &e, &items, &mut cases).await? {
        return Ok(false);
    }
    finish(state, project, &e.experiment_id).await?;
    Ok(true)
}

fn turns_of(items: &[DatasetItem], id: &str) -> u32 {
    items
        .iter()
        .find(|i| i.item_id == id)
        .and_then(|i| i.turns.as_ref())
        .map_or(1, |t| u32::try_from(t.len()).unwrap_or(u32::MAX))
}

/// The thread id every turn of one case runs on.
fn thread_of(experiment: &str, item: &str) -> String {
    format!("{experiment}:{item}")
}

/// Start the run for one case and turn, and record which run it is.
async fn start(
    state: &AppState,
    store: &Arc<dyn RunStore>,
    project: &str,
    e: &Experiment,
    workflow: &ExperimentWorkflow,
    item: &DatasetItem,
    turn: u32,
) -> Result<ExperimentCase, Stop> {
    let turns = item.turns.as_deref().unwrap_or_default();
    let mut correlation = json!({ "experiment_id": e.experiment_id });
    let input = match turns.get(turn as usize - 1) {
        Some(t) => {
            correlation["thread_id"] = Value::String(thread_of(&e.experiment_id, &item.item_id));
            t.input.clone()
        }
        None => item.input.clone(),
    };
    let run = store
        .start_run(
            StartRun {
                project: project.to_owned(),
                definition_id: workflow.definition_id.clone(),
                definition_version: Some(workflow.version),
                input: Some(input),
                correlation: Some(correlation),
                idempotency_key: Some(format!(
                    "experiment:{}:{}:{turn}",
                    e.experiment_id, item.item_id
                )),
                schedule_id: None,
            },
            OffsetDateTime::now_utc(),
        )
        .await
        .map_err(|err| match map_err(err) {
            ApiError::BadRequest(m) => Stop::Failed(format!("case {}: {m}", item.item_id)),
            other => other.into(),
        })?;
    state.metrics.runs_started.fetch_add(1, Ordering::Relaxed);
    let case = ExperimentCase {
        experiment_id: e.experiment_id.clone(),
        item_id: item.item_id.clone(),
        turn,
        run_id: run.run_id,
        trace_id: run.trace_id,
        state: CaseState::Started,
    };
    state.store.put_experiment_case(project, &case).await?;
    Ok(case)
}

/// Score the answers that have none yet. `true` when every one is scored.
async fn score(
    state: &Arc<AppState>,
    project: &str,
    e: &Experiment,
    items: &[DatasetItem],
    cases: &mut BTreeMap<(String, u32), ExperimentCase>,
) -> Result<bool, Stop> {
    if cases.values().all(|c| c.state == CaseState::Scored) {
        return Ok(true);
    }
    let by_id: HashMap<String, DatasetItem> =
        items.iter().map(|i| (i.item_id.clone(), i.clone())).collect();
    let scorers = e.scorers.clone().unwrap_or_default();
    let grader = Grader::new(state, project, &scorers, e.config.as_ref(), &by_id).await?;
    // A daemon that stopped between storing a score and marking the case has
    // the score, and a judged one was paid for.
    let mut have: HashMap<String, HashSet<String>> = HashMap::new();
    for s in scores_of(state, project, &e.experiment_id).await? {
        have.entry(s.trace_id.unwrap_or_default()).or_default().insert(s.scorer_id);
    }
    let found: Vec<Answer> = answers(state, project, e).await?;
    let by_trace: HashMap<&str, &Answer> =
        found.iter().map(|a| (a.run.trace_id.as_str(), a)).collect();
    let started = Instant::now();
    let now = OffsetDateTime::now_utc();
    let mut ready = Vec::new();
    let mut late = false;
    for case in cases.values_mut().filter(|c| c.state == CaseState::Ended) {
        // The run's spans travel through an outbox, so the trace can be a
        // moment behind the run.
        let answer = by_trace.get(case.trace_id.as_str()).copied();
        let complete = answer.is_some_and(|a| a.run.is_complete);
        if complete || overdue(state, &case.run_id, now).await {
            ready.push((case, answer));
        } else {
            late = true;
        }
    }
    let judge_window = state
        .config
        .judge
        .as_ref()
        .map_or(crate::judge::DEFAULT_TIMEOUT_SECONDS, |j| j.timeout_seconds);
    let none = HashSet::new();
    for batch in ready.chunks_mut(AT_ONCE) {
        if started.elapsed() > SCORING_SLICE {
            return Ok(false);
        }
        let judge_by = Instant::now()
            + Duration::from_secs(judge_window.saturating_mul(grader.judged_calls().max(1)) + 1);
        let graded = futures::future::join_all(batch.iter().map(|(case, answer)| {
            let done = have.get(&case.trace_id).unwrap_or(&none);
            let grader = &grader;
            async move {
                match answer {
                    Some(a) => grader.grade(a, done, false, judge_by).await.map(|_| ()),
                    None => Ok(()),
                }
            }
        }))
        .await;
        for ((case, _), graded) in batch.iter_mut().zip(graded) {
            graded?;
            case.state = CaseState::Scored;
            state.store.put_experiment_case(project, case).await?;
        }
    }
    Ok(!late)
}

/// Whether a run ended long enough ago that its trace is not coming.
async fn overdue(state: &AppState, run_id: &str, now: OffsetDateTime) -> bool {
    let Some(store) = &state.runs else { return true };
    match store.get_run(run_id).await {
        Ok(run) => run.updated_at + TRACE_GRACE < now,
        // A run retention has already removed is as finished as it gets.
        Err(mcpd_runs::Error::NotFound { .. }) => true,
        Err(_) => false,
    }
}

async fn finish(state: &AppState, project: &str, id: &str) -> Result<(), Stop> {
    // Read again: somebody may have cancelled it, or changed its pass marks,
    // while the last answers were being scored.
    let mut e = experiment(state, project, id).await?;
    if e.status != ExperimentStatus::Running {
        return Ok(());
    }
    let r = results(state, &Grant::All, project, &e).await?;
    let now = OffsetDateTime::now_utc();
    if e.pass_marks.is_some() {
        e.verdict = Some(mcpd_core::verdict::decide(e.pass_marks.as_ref(), &r.scorers, now));
    }
    let summary: serde_json::Map<String, Value> =
        r.scorers.iter().map(|s| (s.scorer_id.clone(), Value::from(s.mean))).collect();
    e.summary = Some(Value::Object(summary));
    e.cost = total_cost(&answers(state, project, &e).await?);
    e.status = ExperimentStatus::Succeeded;
    e.finished_at = Some(now);
    state.store.put_experiment(&e).await?;
    Ok(())
}

/// What the runs cost together, in the currency of the first that says. A run
/// in another currency is left out rather than added to it.
fn total_cost(runs: &[Answer]) -> Option<Cost> {
    let add = |a: Option<f64>, b: Option<f64>| match (a, b) {
        (None, None) => None,
        (a, b) => Some(a.unwrap_or(0.0) + b.unwrap_or(0.0)),
    };
    let mut costs = runs.iter().filter_map(|a| a.run.cost.clone());
    let first = costs.next()?;
    Some(costs.filter(|c| c.currency == first.currency).fold(first.clone(), |t, c| Cost {
        input_cost: add(t.input_cost, c.input_cost),
        output_cost: add(t.output_cost, c.output_cost),
        total_cost: add(t.total_cost, c.total_cost),
        is_estimated: t.is_estimated || c.is_estimated,
        ..t
    }))
}
