//! Storing one piece of feedback, and deleting one score or one piece of
//! feedback.
//!
//! A record made by mistake is taken out on its own. Deleting the run it hangs
//! on would take the evidence with it.

use crate::auth::{authorize, Scope};
use crate::error::{ApiError, ApiResult};
use crate::pipeline::Intake;
use crate::query::{audited, Peer, ProjectOnly};
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::Json;
use mcpd_core::{DeleteResult, Feedback};
use mcpd_store::{Batch, Judgement};
use std::sync::Arc;

/// Store one piece of feedback the way every other door stores a signal: under
/// the project's ceiling, and through the intake, which hashes who gave it and
/// redacts what they wrote.
///
/// # Errors
/// The project is over its ceiling, sampling discarded the run, or storage
/// failed.
pub(crate) async fn record_feedback(state: &AppState, feedback: Feedback) -> ApiResult<Feedback> {
    let project = feedback.correlation.project.clone();
    if let Some(refusal) = crate::ingest::charge_one(state, &project) {
        return Err(ApiError::TooManyRequests(refusal));
    }
    let named_trace = feedback.trace_id.clone().unwrap_or_default();
    let mut batch = Batch { feedback: vec![feedback], ..Batch::default() };
    Intake::new(&state.redactor, &state.price_book, &state.config.sampling)
        .with_projects(&state.project_policies)
        .prepare(&mut batch);
    // Sampling decides every signal, so feedback on a run it discarded comes
    // back from the intake as nothing. The sender is told.
    let Some(feedback) = batch.feedback.first().cloned() else {
        return Err(ApiError::SampledOut(format!(
            "the trace {named_trace} is not recorded here, because sampling discarded it, so feedback naming it has nothing to attach to"
        )));
    };
    state.store.ingest(batch).await?;
    crate::billing::count(state, &project, 1);
    Ok(feedback)
}

/// `DELETE /v1/api/scores/{score_id}`
pub async fn delete_score(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Path(id): Path<String>,
    Query(q): Query<ProjectOnly>,
) -> ApiResult<Json<DeleteResult>> {
    let (decision, project) = q.decide(&state, authorize(&state, &headers, Scope::Write), &headers);
    audited(&state, &headers, peer.0, decision, "delete_score", &project, Some(&id)).await?;
    delete(&state, &project, Judgement::Score, &id).await
}

/// `DELETE /v1/api/feedback/{feedback_id}`
pub async fn delete_feedback(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Path(id): Path<String>,
    Query(q): Query<ProjectOnly>,
) -> ApiResult<Json<DeleteResult>> {
    let (decision, project) = q.decide(&state, authorize(&state, &headers, Scope::Write), &headers);
    audited(&state, &headers, peer.0, decision, "delete_feedback", &project, Some(&id)).await?;
    delete(&state, &project, Judgement::Feedback, &id).await
}

async fn delete(
    state: &AppState,
    project: &str,
    kind: Judgement,
    id: &str,
) -> ApiResult<Json<DeleteResult>> {
    if state.store.delete_judgement(project, kind, id).await? {
        return Ok(Json(DeleteResult { deleted: 1 }));
    }
    let what = match kind {
        Judgement::Score => "score",
        Judgement::Feedback => "feedback",
    };
    Err(ApiError::NotFound(format!("no {what} {id:?} in project {project:?}")))
}
