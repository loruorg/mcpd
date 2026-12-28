//! Monitors and objectives over HTTP.

use super::definition::Watched;
use super::latch::{self, AlertState};
use super::{backtest, check_config, measure, Monitor, MonitorState, Slo, SloState};
use crate::auth::{authorize, principal, Grant, Scope};
use crate::error::{ApiError, ApiResult};
use crate::outbound::Destination;
use crate::runs::select_project;
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::Json;
use mcpd_core::{
    AlertSource, Backtest, BacktestRequest, DeleteResult, MonitorGroup, PutMonitorRequest,
    PutSloRequest,
};
use mcpd_store::project_documents::{self, DocumentBody, Expected, Saved};
use serde::Deserialize;
use std::sync::Arc;
use time::{Duration, OffsetDateTime};

/// Most monitors one project may store. Each is a query a minute for as long
/// as it exists.
pub const MAX_MONITORS: usize = 100;
/// Most objectives one project may store.
pub const MAX_SLOS: usize = 50;
/// Most destinations one monitor or objective may name.
const MAX_DESTINATIONS: usize = 10;
/// Longest name, in characters.
const MAX_NAME_CHARS: usize = 200;
/// The window one evaluation may look back over, in seconds: a minute to 30
/// days.
const WINDOW: std::ops::RangeInclusive<u32> = 60..=30 * 86_400;
/// The longest range one backtest may cover.
const BACKTEST_RANGE: Duration = Duration::days(90);

/// The query every route here takes.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AlertQuery {
    project: Option<String>,
    group: Option<String>,
}

fn bad(field: &str, message: impl Into<String>) -> ApiError {
    ApiError::BadParam { field: field.to_owned(), message: message.into() }
}

/// One definition and where it came from. The version is a stored one's.
struct Found<D> {
    what: D,
    version: Option<u32>,
}

/// Every definition of one project.
async fn definitions<D: Watched>(state: &AppState, project: &str) -> ApiResult<Vec<Found<D>>> {
    let mut out: Vec<Found<D>> = D::configured(state)
        .iter()
        .filter(|d| d.project() == project)
        .map(|d| Found { what: d.clone(), version: None })
        .collect();
    for s in project_documents::list::<D, _>(state.store.as_ref(), project).await? {
        out.push(Found { what: s.body.named(&s.project, &s.id), version: Some(s.version) });
    }
    Ok(out)
}

/// The projects a list covers: the one asked for, or all the grant reaches.
async fn projects(state: &AppState, grant: &Grant, asked: Option<&str>) -> ApiResult<Vec<String>> {
    if asked.is_some_and(|p| !p.trim().is_empty()) {
        return Ok(vec![select_project(state, grant, asked)?]);
    }
    if let Some(set) = grant.projects() {
        return Ok(set.iter().cloned().collect());
    }
    // An operator's key reaches everything, so everything that has a
    // definition is read, whether or not the project has sent data.
    let mut all: std::collections::BTreeSet<String> =
        state.config.monitors.iter().map(|m| m.project.clone()).collect();
    all.extend(state.config.slos.iter().map(|s| s.project.clone()));
    let store = state.store.as_ref();
    all.extend(project_documents::scan::<Monitor, _>(store).await?.into_iter().map(|s| s.project));
    all.extend(project_documents::scan::<Slo, _>(store).await?.into_iter().map(|s| s.project));
    Ok(all.into_iter().collect())
}

/// Find one definition by id among the projects the key reaches.
///
/// The answer for one in another project is the same as for one that does not
/// exist, so an id cannot be used to learn that it is taken elsewhere.
async fn find<D: Watched>(
    state: &AppState,
    grant: &Grant,
    asked: Option<&str>,
    id: &str,
) -> ApiResult<Found<D>> {
    let mut found = Vec::new();
    for p in projects(state, grant, asked).await? {
        let of = definitions::<D>(state, &p).await?;
        found.extend(of.into_iter().filter(|f| f.what.id() == id));
    }
    match found.len() {
        0 => Err(ApiError::NotFound(format!("no {} with id {id}", D::NOUN))),
        1 => Ok(found.remove(0)),
        _ => Err(bad(
            "project",
            format!("more than one project has a {} {id}; name the one you mean", D::NOUN),
        )),
    }
}

/// The stored state of one definition, or a new one.
async fn state_of<D: Watched>(state: &AppState, d: &D) -> ApiResult<AlertState<D::Reading>>
where
    AlertState<D::Reading>: DocumentBody,
{
    let (project, id) = (d.project(), d.id());
    let held: Option<Saved<AlertState<D::Reading>>> =
        project_documents::get(state.store.as_ref(), project, id).await?;
    Ok(held
        .map(|h| h.body)
        .filter(|b| b.measures == d.measures())
        .unwrap_or_else(|| AlertState::new(d.measures())))
}

/// Refuse a change to something the configuration file defines.
fn stored_only<D: Watched>(f: &Found<D>) -> ApiResult<u32> {
    f.version.ok_or_else(|| {
        ApiError::Conflict(format!(
            "{} {} is defined in the daemon's configuration file; change it there",
            D::NOUN,
            f.what.id()
        ))
    })
}

fn name_of(raw: &str) -> ApiResult<String> {
    let n = raw.trim();
    if n.is_empty() || n.chars().count() > MAX_NAME_CHARS || n.chars().any(char::is_control) {
        return Err(bad(
            "name",
            format!("a name is 1 to {MAX_NAME_CHARS} characters with no control characters"),
        ));
    }
    Ok(n.to_owned())
}

async fn destinations_of(
    state: &AppState,
    project: &str,
    asked: Option<Vec<String>>,
) -> ApiResult<Vec<String>> {
    let mut ids = asked.unwrap_or_default();
    ids.sort();
    ids.dedup();
    if ids.is_empty() {
        return Ok(ids);
    }
    if ids.len() > MAX_DESTINATIONS {
        return Err(bad("destinations", format!("name at most {MAX_DESTINATIONS}")));
    }
    let held = project_documents::list::<Destination, _>(state.store.as_ref(), project).await?;
    if let Some(missing) = ids.iter().find(|id| !held.iter().any(|h| &h.id == *id)) {
        return Err(bad("destinations", format!("the project has no destination {missing:?}")));
    }
    Ok(ids)
}

/// The version a change replaces, which the request must name.
fn replaces(asked: Option<u32>) -> ApiResult<Expected> {
    asked.map(Expected::Version).ok_or_else(|| {
        bad("version", "a change names the version it replaces, from the answer that was read")
    })
}

/// Store a new definition under an id of its own.
async fn create<D: Watched>(
    state: &AppState,
    headers: &HeaderMap,
    project: &str,
    body: &D,
    most: usize,
) -> ApiResult<Saved<D>> {
    let store = state.store.as_ref();
    let held = project_documents::list::<D, _>(store, project).await?;
    if held.len() >= most {
        return Err(ApiError::Conflict(format!(
            "project {project:?} has {most} {}s, which is the most it may store",
            D::NOUN
        )));
    }
    let prefix = &D::KIND.as_str()[..3];
    let id = format!("{prefix}_{}", &mcpd_core::ids::new_trace_id()[..16]);
    let by = principal(headers);
    Ok(project_documents::put(store, project, &id, body, Expected::Absent, Some(&by)).await?)
}

// ------------------------------------------------------------- monitors ---

/// Read a request into a monitor, checked as it will be evaluated.
async fn monitor_of(state: &AppState, project: &str, r: PutMonitorRequest) -> ApiResult<Monitor> {
    let window_seconds = r.window_seconds.unwrap_or(300);
    if !WINDOW.contains(&window_seconds) {
        return Err(bad(
            "window_seconds",
            format!("must be from {} to {}, got {window_seconds}", WINDOW.start(), WINDOW.end()),
        ));
    }
    let text = |v: Option<String>| v.map(|v| v.trim().to_owned()).filter(|v| !v.is_empty());
    let m = Monitor {
        id: String::new(),
        name: name_of(&r.name)?,
        project: project.to_owned(),
        watch: r.watch,
        scorer_id: text(r.scorer_id),
        metric: text(r.metric),
        aggregation: text(r.aggregation),
        query_source: r.query_source,
        measure: r.measure,
        compare: r.compare,
        threshold: r.threshold,
        recovery_threshold: r.recovery_threshold,
        window_seconds,
        min_samples: r.min_samples.unwrap_or(20),
        z_bound: r.z_bound.unwrap_or(super::shape::DEFAULT_Z_BOUND),
        filter: r.filter.filter(|f| !f.is_null()),
        group_by: r.group_by,
        destinations: destinations_of(state, project, r.destinations).await?,
        webhook: None,
        enabled: r.enabled.unwrap_or(true),
    };
    measure::check(state, &m, OffsetDateTime::now_utc()).map_err(|e| bad(&e.path, e.message))?;
    Ok(m)
}

fn shown_monitor(s: MonitorState, version: Option<u32>) -> mcpd_core::MonitorState {
    let m = s.monitor;
    mcpd_core::MonitorState {
        monitor: mcpd_core::Monitor {
            source: if version.is_some() { AlertSource::Stored } else { AlertSource::Config },
            version,
            id: m.id,
            name: m.name,
            project: m.project,
            watch: m.watch,
            scorer_id: m.scorer_id,
            metric: m.metric,
            aggregation: m.aggregation,
            query_source: m.query_source,
            measure: m.measure,
            compare: m.compare,
            threshold: m.threshold,
            recovery_threshold: m.recovery_threshold,
            window_seconds: m.window_seconds,
            min_samples: m.min_samples,
            z_bound: m.z_bound,
            filter: m.filter,
            group_by: m.group_by,
            destinations: m.destinations,
            // The host only: the rest of a webhook URL is often what posts.
            webhook: crate::query::webhook_host(m.webhook.as_deref()),
            enabled: m.enabled,
        },
        condition: s.latch.condition,
        last: s.latch.last,
        tripped_at: s.latch.tripped_at,
        groups: s
            .groups
            .into_iter()
            .map(|g| MonitorGroup {
                key: g.key,
                condition: g.latch.condition,
                last: g.latch.last,
                tripped_at: g.latch.tripped_at,
            })
            .collect(),
    }
}

async fn show_monitor(
    state: &AppState,
    f: Found<Monitor>,
) -> ApiResult<Json<mcpd_core::MonitorState>> {
    let held = state_of(state, &f.what).await?;
    Ok(Json(shown_monitor(MonitorState::of(f.what, held), f.version)))
}

/// `GET /v1/api/monitors`
pub async fn list_monitors(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<AlertQuery>,
) -> ApiResult<Json<Vec<mcpd_core::MonitorState>>> {
    let grant = authorize(&state, &headers, Scope::Read)?;
    let mut out = Vec::new();
    for p in projects(&state, &grant, q.project.as_deref()).await? {
        let mut held: std::collections::HashMap<String, AlertState<super::Reading>> =
            project_documents::list(state.store.as_ref(), &p)
                .await?
                .into_iter()
                .map(|s: Saved<AlertState<super::Reading>>| (s.id, s.body))
                .collect();
        for f in definitions::<Monitor>(&state, &p).await? {
            let measures = f.what.measures();
            let latched = held
                .remove(&f.what.id)
                .filter(|h| h.measures == measures)
                .unwrap_or_else(|| AlertState::new(measures));
            out.push(shown_monitor(MonitorState::of(f.what, latched), f.version));
        }
    }
    // Ids are random, so their order says nothing to a reader.
    out.sort_by(|a, b| a.monitor.name.cmp(&b.monitor.name));
    Ok(Json(out))
}

/// `POST /v1/api/monitors`
pub async fn create_monitor(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<AlertQuery>,
    Json(req): Json<PutMonitorRequest>,
) -> ApiResult<Json<mcpd_core::MonitorState>> {
    let grant = authorize(&state, &headers, Scope::Write)?;
    let project = select_project(&state, &grant, q.project.as_deref())?;
    let m = monitor_of(&state, &project, req).await?;
    let s = create(&state, &headers, &project, &m, MAX_MONITORS).await?;
    show_monitor(&state, Found { what: s.body.named(&project, &s.id), version: Some(s.version) })
        .await
}

/// `PUT /v1/api/monitors/{id}`
pub async fn update_monitor(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<AlertQuery>,
    Json(req): Json<PutMonitorRequest>,
) -> ApiResult<Json<mcpd_core::MonitorState>> {
    let grant = authorize(&state, &headers, Scope::Write)?;
    let f = find::<Monitor>(&state, &grant, q.project.as_deref(), &id).await?;
    stored_only(&f)?;
    let project = f.what.project;
    let expected = replaces(req.version)?;
    let m = monitor_of(&state, &project, req).await?;
    let by = principal(&headers);
    let store = state.store.as_ref();
    let s = project_documents::put(store, &project, &id, &m, expected, Some(&by)).await?;
    show_monitor(&state, Found { what: s.body.named(&project, &id), version: Some(s.version) })
        .await
}

/// `DELETE /v1/api/monitors/{id}`
pub async fn delete_monitor(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<AlertQuery>,
) -> ApiResult<Json<DeleteResult>> {
    let grant = authorize(&state, &headers, Scope::Write)?;
    remove::<Monitor>(&state, &grant, q.project.as_deref(), &id).await
}

/// Delete a definition and then its state. In that order, so a pass between
/// the two finds a state with no definition and removes it itself.
async fn remove<D: Watched>(
    state: &AppState,
    grant: &Grant,
    asked: Option<&str>,
    id: &str,
) -> ApiResult<Json<DeleteResult>>
where
    AlertState<D::Reading>: DocumentBody,
{
    let f = find::<D>(state, grant, asked, id).await?;
    stored_only(&f)?;
    let store = state.store.as_ref();
    let project = f.what.project();
    let deleted = project_documents::delete::<D, _>(store, project, id).await?;
    project_documents::delete::<AlertState<D::Reading>, _>(store, project, id).await?;
    Ok(Json(DeleteResult { deleted: u32::from(deleted) }))
}

/// `POST /v1/api/monitors/{id}/ack`
///
/// Acknowledging silences the transition without pretending the condition
/// cleared: the monitor stays acknowledged while it still breaches, and returns
/// to nominal on its own when the underlying number recovers.
pub async fn ack_monitor(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<AlertQuery>,
) -> ApiResult<Json<mcpd_core::MonitorState>> {
    let grant = authorize(&state, &headers, Scope::Write)?;
    let f = find::<Monitor>(&state, &grant, q.project.as_deref(), &id).await?;
    let known = state_of(&state, &f.what).await?;
    if let Some(g) = &q.group {
        if !known.latches.contains_key(g) {
            return Err(ApiError::NotFound(format!("monitor {id} has no group {g:?}")));
        }
    }
    let after = acknowledge(&state, &f.what, q.group.as_deref()).await?;
    Ok(Json(shown_monitor(MonitorState::of(f.what, after), f.version)))
}

/// Acknowledge the latches of one definition, or one of them.
async fn acknowledge<D: Watched>(
    state: &AppState,
    d: &D,
    group: Option<&str>,
) -> ApiResult<AlertState<D::Reading>>
where
    AlertState<D::Reading>: DocumentBody,
{
    let (project, id) = (d.project(), d.id());
    let store = state.store.as_ref();
    let held: Option<Saved<AlertState<D::Reading>>> =
        project_documents::get(store, project, id).await?;
    let (after, ()) = latch::update(store, (project, id, &d.measures()), held, |s| {
        for (key, l) in &mut s.latches {
            if group.is_none_or(|g| g == key) {
                l.acknowledge();
            }
        }
    })
    .await?;
    Ok(after)
}

/// `POST /v1/api/monitors/backtest`
pub async fn backtest_monitor(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<AlertQuery>,
    Json(req): Json<BacktestRequest>,
) -> ApiResult<Json<Backtest>> {
    let grant = authorize(&state, &headers, Scope::Read)?;
    let project = select_project(&state, &grant, q.project.as_deref())?;
    let to = req.to.unwrap_or_else(OffsetDateTime::now_utc);
    let from = req.from.unwrap_or(to - Duration::days(1));
    if from >= to {
        return Err(bad("from", "the start of the range must be before its end"));
    }
    if to - from > BACKTEST_RANGE {
        return Err(bad(
            "from",
            format!("a backtest covers at most {} days", BACKTEST_RANGE.whole_days()),
        ));
    }
    let m = monitor_of(&state, &project, req.monitor).await?;
    Ok(Json(backtest::run(&state, &m, from, to).await?))
}

// ----------------------------------------------------------- objectives ---

async fn slo_of(state: &AppState, project: &str, r: PutSloRequest) -> ApiResult<Slo> {
    let s = Slo {
        id: String::new(),
        name: name_of(&r.name)?,
        project: project.to_owned(),
        objective: r.objective,
        window_days: r.window_days.unwrap_or(30),
        min_samples: r.min_samples.unwrap_or(20),
        destinations: destinations_of(state, project, r.destinations).await?,
        webhook: None,
        enabled: r.enabled.unwrap_or(true),
    };
    // The rules a configuration file is held to at start-up.
    check_config(std::slice::from_ref(&s), None).map_err(ApiError::BadRequest)?;
    Ok(s)
}

fn shown_slo(s: SloState, version: Option<u32>) -> mcpd_core::SloState {
    let o = s.slo;
    mcpd_core::SloState {
        slo: mcpd_core::Slo {
            source: if version.is_some() { AlertSource::Stored } else { AlertSource::Config },
            version,
            id: o.id,
            name: o.name,
            project: o.project,
            objective: o.objective,
            window_days: o.window_days,
            min_samples: o.min_samples,
            destinations: o.destinations,
            webhook: crate::query::webhook_host(o.webhook.as_deref()),
            enabled: o.enabled,
        },
        condition: s.latch.condition,
        last: s.latch.last,
        tripped_at: s.latch.tripped_at,
    }
}

async fn show_slo(state: &AppState, f: Found<Slo>) -> ApiResult<Json<mcpd_core::SloState>> {
    let held = state_of(state, &f.what).await?;
    Ok(Json(shown_slo(SloState::of(f.what, held), f.version)))
}

/// `GET /v1/api/slos`
pub async fn list_slos(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<AlertQuery>,
) -> ApiResult<Json<Vec<mcpd_core::SloState>>> {
    let grant = authorize(&state, &headers, Scope::Read)?;
    let mut out = Vec::new();
    for p in projects(&state, &grant, q.project.as_deref()).await? {
        for f in definitions::<Slo>(&state, &p).await? {
            out.push(show_slo(&state, f).await?.0);
        }
    }
    out.sort_by(|a, b| a.slo.name.cmp(&b.slo.name));
    Ok(Json(out))
}

/// `POST /v1/api/slos`
pub async fn create_slo(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<AlertQuery>,
    Json(req): Json<PutSloRequest>,
) -> ApiResult<Json<mcpd_core::SloState>> {
    let grant = authorize(&state, &headers, Scope::Write)?;
    let project = select_project(&state, &grant, q.project.as_deref())?;
    let o = slo_of(&state, &project, req).await?;
    let s = create(&state, &headers, &project, &o, MAX_SLOS).await?;
    show_slo(&state, Found { what: s.body.named(&project, &s.id), version: Some(s.version) }).await
}

/// `PUT /v1/api/slos/{id}`
pub async fn update_slo(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<AlertQuery>,
    Json(req): Json<PutSloRequest>,
) -> ApiResult<Json<mcpd_core::SloState>> {
    let grant = authorize(&state, &headers, Scope::Write)?;
    let f = find::<Slo>(&state, &grant, q.project.as_deref(), &id).await?;
    stored_only(&f)?;
    let project = f.what.project;
    let expected = replaces(req.version)?;
    let o = slo_of(&state, &project, req).await?;
    let by = principal(&headers);
    let store = state.store.as_ref();
    let s = project_documents::put(store, &project, &id, &o, expected, Some(&by)).await?;
    show_slo(&state, Found { what: s.body.named(&project, &id), version: Some(s.version) }).await
}

/// `DELETE /v1/api/slos/{id}`
pub async fn delete_slo(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<AlertQuery>,
) -> ApiResult<Json<DeleteResult>> {
    let grant = authorize(&state, &headers, Scope::Write)?;
    remove::<Slo>(&state, &grant, q.project.as_deref(), &id).await
}

/// `POST /v1/api/slos/{id}/ack`
pub async fn ack_slo(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<AlertQuery>,
) -> ApiResult<Json<mcpd_core::SloState>> {
    let grant = authorize(&state, &headers, Scope::Write)?;
    let f = find::<Slo>(&state, &grant, q.project.as_deref(), &id).await?;
    let after = acknowledge(&state, &f.what, None).await?;
    Ok(Json(shown_slo(SloState::of(f.what, after), f.version)))
}
