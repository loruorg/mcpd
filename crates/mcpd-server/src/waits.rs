//! Events, and the waits they answer.
//!
//! A run that reaches a wait holds no process. What resumes it is an event: a
//! webhook that knows a key, or a person who picked the run out of the list of
//! open waits. The binding text is section 6 of `internal/run-contract-v1.md`.

use crate::auth::{authorize, Scope};
use crate::error::{ApiError, ApiResult};
use crate::query::Peer;
use crate::runs::{audited_project, audited_run, map_err, parse_wire, runs, select_project};
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::Json;
use mcpd_core as wire;
use mcpd_runs::{Delivery, InboundEvent, Signal, Wait, WaitCursor, WaitFilter};
use serde::Deserialize;
use std::sync::Arc;
use time::OffsetDateTime;

pub(crate) fn to_wait(w: Wait) -> wire::RunWait {
    wire::RunWait {
        run_id: w.run_id,
        definition_id: w.definition_id,
        step_key: w.step_key,
        event: w.event,
        key: w.correlation_key,
        message: w.message,
        payload_schema: w.payload_schema,
        created_at: w.created_at,
        expires_at: w.expires_at,
    }
}

fn to_receipt(d: Delivery) -> ApiResult<wire::EventReceipt> {
    Ok(wire::EventReceipt { outcome: parse_wire(d.outcome.as_str())?, event_id: d.event_id })
}

/// Query parameters for the open waits.
#[derive(Debug, Default, Deserialize)]
pub struct WaitQuery {
    /// Which project.
    pub project: Option<String>,
    /// Only waits on this event.
    pub event: Option<String>,
    /// Page size, 1 to 500.
    pub limit: Option<u32>,
    /// The cursor a previous page handed back.
    pub cursor: Option<String>,
}

/// `GET /v1/api/waits`: what the project's running runs are waiting for.
pub async fn list_waits(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Query(q): Query<WaitQuery>,
) -> ApiResult<Json<wire::WaitListResponse>> {
    // Audited: a message is rendered from the run's own data.
    let (project, cursor) = audited_project(
        &state,
        &headers,
        peer.0,
        authorize(&state, &headers, Scope::Read),
        q.project.as_deref(),
        || {
            let cursor = q.cursor.filter(|c| !c.is_empty());
            if let Some(c) = &cursor {
                WaitCursor::parse(c).map_err(map_err)?;
            }
            Ok(cursor)
        },
        "list_waits",
        None,
    )
    .await?;
    let store = runs(&state)?;
    let limit = usize::try_from(q.limit.unwrap_or(50).clamp(1, 500)).unwrap_or(50);
    let filter = WaitFilter { project, event: q.event.filter(|e| !e.is_empty()) };
    let page = store
        .open_waits(filter, limit, cursor, OffsetDateTime::now_utc())
        .await
        .map_err(map_err)?;
    Ok(Json(wire::WaitListResponse {
        waits: page.waits.into_iter().map(to_wait).collect(),
        page: wire::Page {
            has_more: page.next_cursor.is_some(),
            next_cursor: page.next_cursor,
            total: None,
        },
    }))
}

/// `POST /v1/api/runs/{run_id}/signal`: deliver an event to one run.
pub async fn signal_run(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Path(run_id): Path<String>,
    Json(req): Json<wire::SignalRequest>,
) -> ApiResult<Json<wire::EventReceipt>> {
    let store = runs(&state)?;
    // Audited: it is how an approval is given.
    audited_run(
        &state,
        &headers,
        peer.0,
        authorize(&state, &headers, Scope::Execute),
        || Ok(()),
        "signal_run",
        store.as_ref(),
        &run_id,
    )
    .await?;
    let signal = Signal {
        run_id,
        event: req.event,
        step_key: req.step_key.filter(|s| !s.trim().is_empty()),
        payload: req.payload,
        event_id: req.event_id.filter(|id| !id.trim().is_empty()),
    };
    to_receipt(store.signal(signal, OffsetDateTime::now_utc()).await.map_err(map_err)?).map(Json)
}

/// `POST /v1/api/events`: route an event by name and key.
pub async fn publish_event(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<wire::PublishEventRequest>,
) -> ApiResult<Json<wire::EventReceipt>> {
    let grant = authorize(&state, &headers, Scope::Execute)?;
    let project = select_project(&state, &grant, req.project.as_deref())?;
    let store = runs(&state)?;
    if req.event.trim().is_empty() {
        return Err(ApiError::BadParam {
            field: "event".to_owned(),
            message: "an event needs a name".to_owned(),
        });
    }
    let (event_id, id_is_derived) = match req.event_id.filter(|id| !id.trim().is_empty()) {
        Some(id) => (id, false),
        None => {
            (InboundEvent::derived_id(&project, &req.event, &req.key, req.payload.as_ref()), true)
        }
    };
    let delivery = store
        .deliver_event(
            InboundEvent {
                project,
                event: req.event,
                correlation_key: req.key,
                event_id,
                id_is_derived,
                payload: req.payload,
            },
            OffsetDateTime::now_utc(),
        )
        .await
        .map_err(map_err)?;
    to_receipt(delivery).map(Json)
}
