//! Schedules: runs the daemon starts by itself.
//!
//! The binding text is section 5.2 of `internal/run-contract-v1.md`. What is
//! decided here is what a request may ask for; when a schedule fires and what
//! an outage comes to is `mcpd_runs::schedule`, and the pass that fires them
//! is in [`crate::runs::spawn`].

use crate::auth::{authorize, Grant, Scope};
use crate::error::{ApiError, ApiResult};
use crate::query::Peer;
use crate::runs::{
    audited_project, correlation_of, map_err, parse_wire, runs, start_correlation, to_run,
};
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::Json;
use mcpd_core as wire;
use mcpd_runs::schedule::{Fire, FireCursor, Missed, Overlap, Schedule, ScheduleDocument, When};
use serde::Deserialize;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use time::OffsetDateTime;

/// How many fire times a schedule is answered with.
const UPCOMING: usize = 5;
/// The longest a schedule's name may be.
const MAX_ID: usize = 128;

/// The query parameters every schedule route takes.
#[derive(Debug, Default, Deserialize)]
pub struct ScheduleQuery {
    /// Which project.
    pub project: Option<String>,
    /// Only schedules of this definition.
    pub definition_id: Option<String>,
    /// Page size, 1 to 500.
    pub limit: Option<u32>,
    /// The cursor a previous page handed back.
    pub cursor: Option<String>,
}

impl ScheduleQuery {
    fn limit(&self) -> usize {
        usize::try_from(self.limit.unwrap_or(50).clamp(1, 500)).unwrap_or(50)
    }

    fn cursor(&self) -> Option<&str> {
        self.cursor.as_deref().filter(|c| !c.is_empty())
    }
}

fn to_fire(f: Fire) -> ApiResult<wire::ScheduleFire> {
    Ok(wire::ScheduleFire {
        fire_id: f.fire_id,
        schedule_id: f.schedule_id,
        fire_time: f.fire_time,
        until: f.until,
        trigger: parse_wire(f.trigger.as_str())?,
        outcome: parse_wire(f.outcome.as_str())?,
        run_id: f.run_id,
        message: f.message,
        at: f.at,
    })
}

fn to_schedule(s: Schedule) -> ApiResult<wire::Schedule> {
    let upcoming = s.upcoming(UPCOMING);
    let state = parse_wire(s.state().as_str())?;
    let d = s.document;
    Ok(wire::Schedule {
        correlation: d.correlation.as_ref().map(|c| correlation_of(c, &d.project, None)),
        cron: d.when.expression().map(str::to_owned),
        timezone: d.when.timezone().map(str::to_owned),
        run_at: d.when.run_at(),
        project: d.project,
        schedule_id: d.schedule_id,
        definition_id: d.definition_id,
        version: d.definition_version,
        input: d.input,
        end_at: d.end_at,
        overlap: parse_wire(d.overlap.as_str())?,
        missed: parse_wire(d.missed.as_str())?,
        on_end: crate::on_end::shown(d.on_end.as_ref()),
        state,
        next_fire_at: s.next_fire_at,
        upcoming,
        last_fire: s.last_fire.map(to_fire).transpose()?,
        created_at: s.created_at,
        updated_at: s.updated_at,
    })
}

fn bad(field: &str, message: &str) -> ApiError {
    ApiError::BadParam { field: field.to_owned(), message: message.to_owned() }
}

fn check_id(id: &str) -> ApiResult<()> {
    let ok = id.len() <= MAX_ID
        && id.starts_with(|c: char| c.is_ascii_alphanumeric())
        && id.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'));
    if ok {
        Ok(())
    } else {
        Err(bad(
            "schedule_id",
            "a schedule's name is 1 to 128 letters, digits, _, - and ., and starts with a letter \
             or a digit",
        ))
    }
}

/// When a stored schedule fires: `cron` with its `timezone`, or `run_at`.
fn read_when(doc: &wire::ScheduleDocument) -> ApiResult<When> {
    let given =
        |s: &Option<String>| s.as_deref().map(str::trim).filter(|s| !s.is_empty()).is_some();
    match (&doc.cron, doc.run_at) {
        (Some(cron), None) => When::cron(cron, doc.timezone.as_deref()).map_err(map_err),
        (None, Some(_)) if given(&doc.timezone) => Err(bad(
            "timezone",
            "a timezone goes with cron; run_at is an instant and carries its own offset",
        )),
        (None, Some(at)) => Ok(When::once(at)),
        (Some(_), Some(_)) => Err(bad("run_at", "give cron or run_at, not both")),
        (None, None) => Err(bad("cron", "a schedule needs a time: give cron or run_at")),
    }
}

/// Authorise one schedule call and record it, whichever way it went.
#[allow(clippy::too_many_arguments)]
async fn scheduled<T>(
    state: &AppState,
    headers: &HeaderMap,
    peer: Peer,
    decision: ApiResult<Grant>,
    q: &ScheduleQuery,
    validate: impl FnOnce() -> ApiResult<T>,
    action: &str,
    schedule_id: Option<&str>,
) -> ApiResult<(String, T)> {
    let requested = q.project.as_deref();
    audited_project(state, headers, peer.0, decision, requested, validate, action, schedule_id)
        .await
}

/// `PUT /v1/api/schedules/{schedule_id}`: create a schedule or replace it.
pub async fn put_schedule(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Path(id): Path<String>,
    Query(q): Query<ScheduleQuery>,
    Json(doc): Json<wire::ScheduleDocument>,
) -> ApiResult<Json<wire::Schedule>> {
    let (project, when) = scheduled(
        &state,
        &headers,
        peer,
        authorize(&state, &headers, Scope::Execute),
        &q,
        || check_id(&id).and_then(|()| read_when(&doc)),
        "put_schedule",
        Some(&id),
    )
    .await?;
    let store = runs(&state)?;
    let on_end = match doc.on_end {
        Some(on_end) => Some(crate::on_end::read_for_schedule(&state, &project, on_end).await?),
        None => None,
    };
    let document = ScheduleDocument {
        project,
        schedule_id: id,
        definition_id: doc.definition_id,
        definition_version: doc.version,
        input: doc.input,
        correlation: start_correlation(doc.correlation),
        when,
        end_at: doc.end_at,
        overlap: doc.overlap.and_then(|o| Overlap::parse(o.as_str())).unwrap_or(Overlap::Skip),
        missed: doc.missed.and_then(|m| Missed::parse(m.as_str())).unwrap_or(Missed::RunOnce),
        on_end,
    };
    let stored = store.schedules().put(document, OffsetDateTime::now_utc()).await;
    to_schedule(stored.map_err(map_err)?).map(Json)
}

/// `GET /v1/api/schedules`: the project's schedules.
pub async fn list_schedules(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Query(q): Query<ScheduleQuery>,
) -> ApiResult<Json<wire::ScheduleListResponse>> {
    let decision = authorize(&state, &headers, Scope::Read);
    let (project, ()) =
        scheduled(&state, &headers, peer, decision, &q, || Ok(()), "list_schedules", None).await?;
    let store = runs(&state)?;
    let definition = q.definition_id.as_deref().filter(|d| !d.is_empty());
    let page = store
        .schedules()
        .list(&project, definition, q.limit(), q.cursor())
        .await
        .map_err(map_err)?;
    Ok(Json(wire::ScheduleListResponse {
        schedules: page.schedules.into_iter().map(to_schedule).collect::<ApiResult<_>>()?,
        page: page_of(page.next_cursor),
    }))
}

fn page_of(next_cursor: Option<String>) -> wire::Page {
    wire::Page { has_more: next_cursor.is_some(), next_cursor, total: None }
}

/// `GET /v1/api/schedules/{schedule_id}`: one schedule.
pub async fn get_schedule(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Path(id): Path<String>,
    Query(q): Query<ScheduleQuery>,
) -> ApiResult<Json<wire::Schedule>> {
    let decision = authorize(&state, &headers, Scope::Read);
    let (project, ()) =
        scheduled(&state, &headers, peer, decision, &q, || Ok(()), "get_schedule", Some(&id))
            .await?;
    let store = runs(&state)?;
    to_schedule(store.schedules().get(&project, &id).await.map_err(map_err)?).map(Json)
}

/// `DELETE /v1/api/schedules/{schedule_id}`: a schedule and its history.
pub async fn delete_schedule(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Path(id): Path<String>,
    Query(q): Query<ScheduleQuery>,
) -> ApiResult<Json<wire::DeleteResult>> {
    let decision = authorize(&state, &headers, Scope::Execute);
    let (project, ()) =
        scheduled(&state, &headers, peer, decision, &q, || Ok(()), "delete_schedule", Some(&id))
            .await?;
    let store = runs(&state)?;
    store.schedules().delete(&project, &id).await.map_err(map_err)?;
    Ok(Json(wire::DeleteResult { deleted: 1 }))
}

/// `POST /v1/api/schedules/{schedule_id}/pause`: stop its fires.
pub async fn pause_schedule(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Path(id): Path<String>,
    Query(q): Query<ScheduleQuery>,
) -> ApiResult<Json<wire::Schedule>> {
    let decision = authorize(&state, &headers, Scope::Execute);
    let (project, ()) =
        scheduled(&state, &headers, peer, decision, &q, || Ok(()), "pause_schedule", Some(&id))
            .await?;
    let store = runs(&state)?;
    let paused = store.schedules().pause(&project, &id, OffsetDateTime::now_utc()).await;
    to_schedule(paused.map_err(map_err)?).map(Json)
}

/// `POST /v1/api/schedules/{schedule_id}/resume`: start them again.
pub async fn resume_schedule(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Path(id): Path<String>,
    Query(q): Query<ScheduleQuery>,
) -> ApiResult<Json<wire::Schedule>> {
    let decision = authorize(&state, &headers, Scope::Execute);
    let (project, ()) =
        scheduled(&state, &headers, peer, decision, &q, || Ok(()), "resume_schedule", Some(&id))
            .await?;
    let store = runs(&state)?;
    let resumed = store.schedules().resume(&project, &id, OffsetDateTime::now_utc()).await;
    to_schedule(resumed.map_err(map_err)?).map(Json)
}

/// `POST /v1/api/schedules/{schedule_id}/run`: one run, now.
pub async fn run_schedule(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Path(id): Path<String>,
    Query(q): Query<ScheduleQuery>,
    Json(req): Json<wire::RunScheduleRequest>,
) -> ApiResult<Json<wire::Run>> {
    let decision = authorize(&state, &headers, Scope::Execute);
    let (project, ()) =
        scheduled(&state, &headers, peer, decision, &q, || Ok(()), "run_schedule", Some(&id))
            .await?;
    let store = runs(&state)?;
    let key = req.idempotency_key.filter(|k| !k.trim().is_empty());
    let run = store
        .schedules()
        .run_now(&project, &id, key, OffsetDateTime::now_utc())
        .await
        .map_err(map_err)?;
    state.metrics.runs_started.fetch_add(1, Ordering::Relaxed);
    to_run(run).map(Json)
}

/// `GET /v1/api/schedules/{schedule_id}/fires`: its history, newest first.
pub async fn list_schedule_fires(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Path(id): Path<String>,
    Query(q): Query<ScheduleQuery>,
) -> ApiResult<Json<wire::ScheduleFireListResponse>> {
    let (project, cursor) = scheduled(
        &state,
        &headers,
        peer,
        authorize(&state, &headers, Scope::Read),
        &q,
        || q.cursor().map(FireCursor::parse).transpose().map_err(map_err),
        "list_schedule_fires",
        Some(&id),
    )
    .await?;
    let store = runs(&state)?;
    let page = store.schedules().fires(&project, &id, q.limit(), cursor).await.map_err(map_err)?;
    Ok(Json(wire::ScheduleFireListResponse {
        fires: page.fires.into_iter().map(to_fire).collect::<ApiResult<_>>()?,
        page: page_of(page.next_cursor),
    }))
}
