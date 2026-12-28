//! Dashboards: saved sets of analytics questions that a project shares.
//!
//! A dashboard holds questions and no answers. The page that shows one asks
//! `POST /v1/api/analytics/query` for each widget with the reader's own key, so
//! opening a dashboard reads nothing its reader may not read. Every widget is
//! checked here as the query it will become, so one that is stored can be
//! answered.

use crate::auth::{authorize, principal, Scope};
use crate::error::{ApiError, ApiResult};
use crate::runs::select_project;
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::Json;
use mcpd_core::filter::instant;
use mcpd_core::{AnalyticsQuery, Dashboard, DeleteResult, PutDashboardRequest, Widget, WidgetKind};
use mcpd_store::project_documents::{self, DocumentBody, Expected, Saved};
use mcpd_store::{ProjectDocumentKind, Projects};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::Arc;
use time::OffsetDateTime;

/// The most dashboards one project may store.
const MOST: usize = 100;
/// The most widgets on one. Each is a query every time it is opened.
const MOST_WIDGETS: usize = 24;
/// Longest name or title, in characters.
const MAX_NAME_CHARS: usize = 200;
/// The most groups one widget shows.
const MOST_GROUPS: u32 = 50;
/// How far back a dashboard looks when it does not say.
const WINDOW: &str = "-7d";

/// What is stored. The project, the id and the version are the document's own.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Stored {
    name: String,
    window: String,
    widgets: Vec<Widget>,
}

impl DocumentBody for Stored {
    const KIND: ProjectDocumentKind = ProjectDocumentKind::Dashboard;
}

/// The query every route here takes.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Of {
    project: Option<String>,
}

fn shown(s: Saved<Stored>) -> Dashboard {
    Dashboard {
        id: s.id,
        project: s.project,
        name: s.body.name,
        window: s.body.window,
        widgets: s.body.widgets,
        version: s.version,
        created_at: s.created_at,
        updated_at: s.updated_at,
    }
}

fn bad<T>(field: impl Into<String>, message: impl Into<String>) -> ApiResult<T> {
    Err(ApiError::BadParam { field: field.into(), message: message.into() })
}

fn text(raw: &str, field: &str) -> ApiResult<String> {
    let t = raw.trim();
    if t.is_empty() || t.chars().count() > MAX_NAME_CHARS || t.chars().any(char::is_control) {
        return bad(
            field,
            format!("this is 1 to {MAX_NAME_CHARS} characters with no control characters"),
        );
    }
    Ok(t.to_owned())
}

/// Read a request into what is stored, or say which widget cannot be drawn.
fn read(r: PutDashboardRequest, project: &str, state: &AppState) -> ApiResult<Stored> {
    let name = text(&r.name, "name")?;
    let window = r.window.filter(|w| !w.is_empty()).unwrap_or_else(|| WINDOW.to_owned());
    if r.widgets.len() > MOST_WIDGETS {
        return bad("widgets", format!("a dashboard holds at most {MOST_WIDGETS} widgets"));
    }
    let now = OffsetDateTime::now_utc();
    if !window.starts_with('-') || instant(&json!(window), now, "window")? >= now {
        return bad("window", "a dashboard looks back from now, such as -24h or -7d");
    }
    let mut widgets = Vec::with_capacity(r.widgets.len());
    for (i, w) in r.widgets.into_iter().enumerate() {
        let at = format!("widgets[{i}]");
        check(&w, project, &window, state, now).map_err(|e| match e {
            ApiError::BadParam { field, message } => {
                ApiError::BadParam { field: format!("{at}.{field}"), message }
            }
            e => e,
        })?;
        widgets.push(Widget { title: text(&w.title, &format!("{at}.title"))?, ..w });
    }
    Ok(Stored { name, window, widgets })
}

fn check(
    w: &Widget,
    project: &str,
    window: &str,
    state: &AppState,
    now: OffsetDateTime,
) -> ApiResult<()> {
    let groups = w.group_by.as_deref().unwrap_or_default().len();
    if w.kind != WidgetKind::Table && w.measures.len() != 1 {
        return bad("measures", format!("a {} shows one measure", w.kind));
    }
    match w.kind {
        WidgetKind::Number if groups > 0 => {
            return bad(
                "group_by",
                "a number is one figure; use a breakdown or a table for groups",
            );
        }
        WidgetKind::Breakdown | WidgetKind::Table if groups == 0 => {
            return bad("group_by", format!("a {} needs a field to group by", w.kind));
        }
        _ => {}
    }
    if w.kind != WidgetKind::Series && w.bucket.is_some() {
        return bad("bucket", "only a series is cut into buckets");
    }
    if w.limit.is_some_and(|n| !(1..=MOST_GROUPS).contains(&n)) {
        return bad("limit", format!("a widget shows 1 to {MOST_GROUPS} groups"));
    }
    let query = AnalyticsQuery {
        project: None,
        source: w.source,
        filter: w.filter.clone(),
        from: Some(window.to_owned()),
        to: None,
        measures: w.measures.clone(),
        group_by: w.group_by.clone(),
        bucket: match w.kind {
            WidgetKind::Series => Some(w.bucket.clone().unwrap_or_else(|| "auto".to_owned())),
            _ => None,
        },
        compare_previous: w.compare_previous,
        order: w.order.clone(),
        limit: w.limit,
    };
    crate::analytics::read(&query, Projects::one(project), state, now).map(|_| ())
}

fn missing(id: &str) -> ApiError {
    ApiError::NotFound(format!("no dashboard with id {id}"))
}

/// `GET /v1/api/dashboards`
pub async fn list_dashboards(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(of): Query<Of>,
) -> ApiResult<Json<Vec<Dashboard>>> {
    let grant = authorize(&state, &headers, Scope::Read)?;
    let project = select_project(&state, &grant, of.project.as_deref())?;
    let held = project_documents::list::<Stored, _>(state.store.as_ref(), &project).await?;
    let mut all: Vec<Dashboard> = held.into_iter().map(shown).collect();
    // Ids are random, so their order says nothing to a reader.
    all.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(Json(all))
}

/// `GET /v1/api/dashboards/{id}`
pub async fn get_dashboard(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(of): Query<Of>,
) -> ApiResult<Json<Dashboard>> {
    let grant = authorize(&state, &headers, Scope::Read)?;
    let project = select_project(&state, &grant, of.project.as_deref())?;
    let held = project_documents::get::<Stored, _>(state.store.as_ref(), &project, &id).await?;
    held.map(|s| Json(shown(s))).ok_or_else(|| missing(&id))
}

/// `POST /v1/api/dashboards`
pub async fn create_dashboard(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(of): Query<Of>,
    Json(req): Json<PutDashboardRequest>,
) -> ApiResult<Json<Dashboard>> {
    let grant = authorize(&state, &headers, Scope::Write)?;
    let project = select_project(&state, &grant, of.project.as_deref())?;
    let body = read(req, &project, &state)?;
    let store = state.store.as_ref();
    if project_documents::list::<Stored, _>(store, &project).await?.len() >= MOST {
        return Err(ApiError::Conflict(format!(
            "project {project:?} has {MOST} dashboards, which is the most it may store"
        )));
    }
    let id = format!("dash_{}", &mcpd_core::ids::new_trace_id()[..16]);
    let by = principal(&headers);
    let s =
        project_documents::put(store, &project, &id, &body, Expected::Absent, Some(&by)).await?;
    Ok(Json(shown(s)))
}

/// `PUT /v1/api/dashboards/{id}`
pub async fn update_dashboard(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(of): Query<Of>,
    Json(req): Json<PutDashboardRequest>,
) -> ApiResult<Json<Dashboard>> {
    let grant = authorize(&state, &headers, Scope::Write)?;
    let project = select_project(&state, &grant, of.project.as_deref())?;
    let Some(version) = req.version else {
        return bad(
            "version",
            "a change names the version it replaces, from the answer that was read",
        );
    };
    let body = read(req, &project, &state)?;
    let store = state.store.as_ref();
    if project_documents::get::<Stored, _>(store, &project, &id).await?.is_none() {
        return Err(missing(&id));
    }
    let by = principal(&headers);
    let expected = Expected::Version(version);
    let s = project_documents::put(store, &project, &id, &body, expected, Some(&by)).await?;
    Ok(Json(shown(s)))
}

/// `DELETE /v1/api/dashboards/{id}`
pub async fn delete_dashboard(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(of): Query<Of>,
) -> ApiResult<Json<DeleteResult>> {
    let grant = authorize(&state, &headers, Scope::Write)?;
    let project = select_project(&state, &grant, of.project.as_deref())?;
    if !project_documents::delete::<Stored, _>(state.store.as_ref(), &project, &id).await? {
        return Err(missing(&id));
    }
    Ok(Json(DeleteResult { deleted: 1 }))
}
