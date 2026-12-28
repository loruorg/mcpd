//! Conversations as something to score: the runs of one thread, read together.
//!
//! A run is one turn. Whether a conversation went well is not in any one of
//! them, so a scorer that reads a conversation is given the last run and every
//! run before it on the same thread. The score is stored on the last run,
//! which is the turn a reader opens to see how it ended.

use crate::auth::{authorize, Scope};
use crate::error::{ApiError, ApiResult};
use crate::eval::{
    agent_runs, check_settings, judged_deadline, nothing_scored, plan, score_trace, Pass, Thread,
};
use crate::runs::select_project;
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::Json;
use mcpd_core::{ScoreRunResult, ScoreSource, Span, ThreadScoreRequest, Trace};
use mcpd_store::{Include, Order, TraceQuery};
use serde::Deserialize;
use std::sync::Arc;

/// The most runs of one thread that are read together. The newest are kept: an
/// old conversation is judged on how it went lately, and on how it ended.
pub const MAX_TURNS: usize = 50;

/// The newest runs of a thread, oldest first.
///
/// # Errors
/// A storage failure.
pub async fn runs_on(state: &AppState, project: &str, thread_id: &str) -> ApiResult<Vec<Trace>> {
    let query = TraceQuery {
        project: project.to_owned(),
        thread_id: Some(thread_id.to_owned()),
        order: Order::Desc,
        limit: 200,
        ..Default::default()
    };
    let mut runs = agent_runs(state, query, MAX_TURNS).await?;
    runs.reverse();
    Ok(runs)
}

/// The spans of each run, in the order given.
///
/// # Errors
/// A storage failure.
pub async fn spans_of<'a>(
    state: &AppState,
    project: &str,
    runs: impl Iterator<Item = &'a Trace>,
) -> ApiResult<Vec<Vec<Span>>> {
    let mut out = Vec::new();
    for run in runs {
        out.push(state.store.get_trace(project, &run.trace_id, &Include::default()).await?.spans);
    }
    Ok(out)
}

/// The query the thread score route takes.
#[derive(Debug, Default, Deserialize)]
pub struct ThreadQuery {
    project: Option<String>,
}

/// `POST /v1/api/threads/{thread_id}/score`
pub async fn score_thread(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<ThreadQuery>,
    Json(req): Json<ThreadScoreRequest>,
) -> ApiResult<Json<ScoreRunResult>> {
    let judge_by = judged_deadline(&state, std::time::Instant::now());
    let grant = authorize(&state, &headers, Scope::Write)?;
    let project = select_project(&state, &grant, q.project.as_deref())?;
    if req.scorers.is_empty() {
        return Err(ApiError::BadParam {
            field: "scorers".to_owned(),
            message: "name the scorers to run over the conversation, such as \
                      conversation_completeness"
                .to_owned(),
        });
    }
    let chosen = plan(&state, &project, &req.scorers).await?;
    let config = req.config.unwrap_or_default();
    check_settings(&chosen, &config, false)?;

    let runs = runs_on(&state, &project, &id).await?;
    let Some((last, before)) = runs.split_last() else {
        return Err(ApiError::NotFound(format!("no run on thread {id:?} in project {project:?}")));
    };
    let earlier = spans_of(&state, &project, before.iter()).await?;
    let pass = Pass {
        project: &project,
        config: &config,
        source: ScoreSource::Offline,
        dry_run: req.dry_run,
        judge_by,
        span: None,
        thread: Some(Thread { id: &id, earlier: &earlier }),
    };
    let mut result = nothing_scored();
    score_trace(&state, &pass, &chosen, &last.trace_id, &mut result).await?;
    result.traces_scored = u32::try_from(runs.len()).unwrap_or(u32::MAX);
    Ok(Json(result))
}
