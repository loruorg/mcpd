//! `POST /v1/api/traces/query` and `POST /v1/api/spans/query`: the run and step
//! lists with a filter that combines conditions freely.
//!
//! The lists themselves are the ones behind the plain `GET`s, with the same
//! sorts, pages and audit rows. What differs is where the filter comes from.

use crate::analytics::project_of;
use crate::auth::{authorize_project, Scope};
use crate::error::{ApiError, ApiResult};
use crate::query::{
    audited, audited_valid, hash_people, page_of, span_sort, trace_sort, usable_cursor, Peer,
};
use crate::state::AppState;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::Json;
use mcpd_core::filter::{instant, Filter};
use mcpd_core::{QuerySource, SpanListResponse, SpanSearch, TraceListResponse, TraceSearch};
use mcpd_store::{Order, SpanQuery, TraceQuery, TraceSort};
use serde_json::{json, Value};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use time::OffsetDateTime;

/// `POST /v1/api/traces/query`
pub async fn query_traces(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Json(body): Json<TraceSearch>,
) -> ApiResult<Json<TraceListResponse>> {
    let project = project_of(body.project.as_deref(), &state, &headers);
    let grant = authorize_project(&state, &headers, Scope::Read, &project)?;
    let now = OffsetDateTime::now_utc();
    let sort = trace_sort(named(&body.sort))?;
    let q = TraceQuery {
        project: project.clone(),
        filter: filter(QuerySource::Traces, body.filter.as_ref(), &state, now)?,
        from: moment(&body.from, "from", now)?,
        to: moment(&body.to, "to", now)?,
        previews: body.preview.unwrap_or(false),
        sort,
        order: direction(named(&body.order))?,
        limit: body.limit.unwrap_or(50).clamp(1, 500),
        cursor: usable_cursor(
            body.cursor.as_deref(),
            matches!(sort, TraceSort::Cost | TraceSort::Score),
        )?,
        ..TraceQuery::default()
    };
    if q.previews {
        // Audited under the list's own name: the row says what was read, and
        // the previews are the same text whichever door they left by.
        audited(&state, &headers, peer.0, Ok(grant), "list_traces", &project, None).await?;
    }
    state.metrics.query_requests.fetch_add(1, Ordering::Relaxed);
    let paged = state.store.list_traces(&q).await?;
    Ok(Json(TraceListResponse { page: page_of(&paged), traces: paged.items }))
}

/// `POST /v1/api/spans/query`
pub async fn query_spans(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Json(body): Json<SpanSearch>,
) -> ApiResult<Json<SpanListResponse>> {
    let project = project_of(body.project.as_deref(), &state, &headers);
    let q = audited_valid(
        &state,
        &headers,
        peer.0,
        authorize_project(&state, &headers, Scope::Read, &project),
        || {
            let now = OffsetDateTime::now_utc();
            let sort = span_sort(named(&body.sort))?;
            Ok(SpanQuery {
                project: project.clone(),
                filter: filter(QuerySource::Spans, body.filter.as_ref(), &state, now)?,
                from: moment(&body.from, "from", now)?,
                to: moment(&body.to, "to", now)?,
                sort,
                order: direction(named(&body.order))?,
                limit: body.limit.unwrap_or(50).clamp(1, 500),
                cursor: usable_cursor(body.cursor.as_deref(), sort.is_decimal())?,
                ..SpanQuery::default()
            })
        },
        "list_spans",
        &project,
        None,
    )
    .await?;
    state.metrics.query_requests.fetch_add(1, Ordering::Relaxed);
    let paged = state.store.list_spans(&q).await?;
    Ok(Json(SpanListResponse { page: page_of(&paged), spans: paged.items }))
}

/// A string that was sent and is not empty, as every list treats its own.
fn named(raw: &Option<String>) -> Option<&str> {
    raw.as_deref().filter(|s| !s.is_empty())
}

fn filter(
    source: QuerySource,
    json: Option<&Value>,
    state: &AppState,
    now: OffsetDateTime,
) -> ApiResult<Option<Filter>> {
    let Some(json) = json.filter(|v| !v.is_null()) else { return Ok(None) };
    let mut f = Filter::parse(source, json, now).map_err(ApiError::from)?;
    hash_people(&mut f, state);
    Ok(Some(f))
}

pub(crate) fn moment(
    raw: &Option<String>,
    field: &str,
    now: OffsetDateTime,
) -> ApiResult<Option<OffsetDateTime>> {
    named(raw).map(|s| instant(&json!(s), now, field).map_err(ApiError::from)).transpose()
}

pub(crate) fn direction(raw: Option<&str>) -> ApiResult<Order> {
    match raw {
        None | Some("desc") => Ok(Order::Desc),
        Some("asc") => Ok(Order::Asc),
        Some(other) => Err(ApiError::BadParam {
            field: "order".to_owned(),
            message: format!("{other:?} is not asc or desc"),
        }),
    }
}
