//! `GET /v1/api/threads`: the conversation threads of a project.

use crate::auth::{authorize_project, Scope};
use crate::error::{ApiError, ApiResult};
use crate::query::{
    audited, get, only, order, page_of, parse, parse_time, project, simple_filter, unsortable,
    usable_cursor, Params, Peer,
};
use crate::state::AppState;
use axum::extract::{Query, State};
use axum::http::HeaderMap;
use axum::Json;
use mcpd_core::filter::Filter;
use mcpd_core::{FilterOp, QuerySource, ThreadListResponse, ThreadSummary};
use mcpd_store::{Projects, ThreadQuery, ThreadSort, TraceQuery};
use serde_json::json;
use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use time::OffsetDateTime;

/// Every parameter `GET /v1/api/threads` accepts.
pub const THREAD_PARAMS: &[&str] = &[
    "project",
    "q",
    "thread_id",
    "resource_id",
    "user_id",
    "session_id",
    "name",
    "outcome",
    "tags",
    "environment",
    "service_name",
    "release",
    "metadata",
    "filter",
    "from",
    "to",
    "min_runs",
    "preview",
    "sort",
    "order",
    "limit",
    "cursor",
];

/// The parameters that are one equality on the field of the same name.
const EQUALS: &[&str] = &[
    "thread_id",
    "resource_id",
    "user_id",
    "session_id",
    "name",
    "outcome",
    "environment",
    "service_name",
    "release",
];

/// `GET /v1/api/threads`
pub async fn list_threads(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Query(p): Query<Params>,
) -> ApiResult<Json<ThreadListResponse>> {
    let project = project(&p, &state, &headers);
    let grant = authorize_project(&state, &headers, Scope::Read, &project)?;
    only(&p, "GET /v1/api/threads", THREAD_PARAMS)?;

    let mut filter = simple_filter(&p, &state, QuerySource::Traces, EQUALS)?;
    let tags = get(&p, "tags").into_iter().flat_map(|s| s.split(',')).map(str::trim);
    let words = get(&p, "q").map(|q| ("q", "text", q));
    for (param, field, value) in tags.map(|t| ("tags", "tag", t)).chain(words) {
        if value.is_empty() {
            continue;
        }
        filter = filter
            .and(field, FilterOp::Eq, &value.into(), OffsetDateTime::now_utc())
            .map_err(|e| ApiError::BadParam { field: param.to_owned(), message: e.message })?;
    }
    let sort = match get(&p, "sort") {
        Some("last_active") | None => ThreadSort::LastActive,
        Some("started") => ThreadSort::Started,
        Some("runs") => ThreadSort::Runs,
        Some("errors") => ThreadSort::Errors,
        Some("cost") => ThreadSort::Cost,
        Some("tokens") => ThreadSort::Tokens,
        Some(other) => {
            return unsortable(other, "last_active, started, runs, errors, cost or tokens")
        }
    };
    let q = ThreadQuery {
        projects: Projects::one(&project),
        filter,
        from: parse_time(&p, "from")?,
        to: parse_time(&p, "to")?,
        min_runs: parse(&p, "min_runs")?,
        sort,
        order: order(&p),
        limit: parse::<u32>(&p, "limit")?.unwrap_or(50).clamp(1, 200),
        cursor: usable_cursor(get(&p, "cursor"), sort == ThreadSort::Cost)?,
    };
    let previews = parse(&p, "preview")?.unwrap_or(false);
    if previews {
        audited(&state, &headers, peer.0, Ok(grant), "list_threads", &project, None).await?;
    }
    state.metrics.query_requests.fetch_add(1, Ordering::Relaxed);

    let mut paged = state.store.list_threads(&q).await?;
    if previews {
        fill_previews(&state, &mut paged.items).await?;
    }
    Ok(Json(ThreadListResponse { page: page_of(&paged), threads: paged.items }))
}

/// Put the start of each thread's newest input on it.
///
/// Read from the run list, which knows how to take a preview without reading a
/// whole prompt, by the ids of the runs the threads already name.
async fn fill_previews(state: &AppState, threads: &mut [ThreadSummary]) -> ApiResult<()> {
    let mut by_project: HashMap<&str, Vec<&str>> = HashMap::new();
    for t in threads.iter() {
        if let Some(id) = &t.last_trace_id {
            by_project.entry(&t.project).or_default().push(id);
        }
    }
    let now = OffsetDateTime::now_utc();
    let mut previews: HashMap<(String, String), String> = HashMap::new();
    for (project, ids) in by_project {
        // A filter lists at most this many values.
        for ids in ids.chunks(mcpd_core::filter::MAX_VALUES) {
            let filter = Filter::new(QuerySource::Traces)
                .and("trace_id", FilterOp::In, &json!(ids), now)
                .map_err(ApiError::from)?;
            let q = TraceQuery {
                project: project.to_owned(),
                filter: Some(filter),
                previews: true,
                limit: ids.len() as u32,
                ..TraceQuery::default()
            };
            for t in state.store.list_traces(&q).await?.items {
                if let Some(text) = t.input_preview {
                    previews.insert((project.to_owned(), t.trace_id), text);
                }
            }
        }
    }
    for t in threads {
        let key = (t.project.clone(), t.last_trace_id.clone().unwrap_or_default());
        t.last_input_preview = previews.remove(&key);
    }
    Ok(())
}
