//! `POST /v1/api/analytics/query`: numbers over a window of any signal.
//!
//! The request is read into an [`AggregateQuery`] here and nowhere else. A
//! field name, an operator or a bucket that makes no sense is refused with its
//! place in the request, before anything is read, and the query a store gets is
//! one it can run.

use crate::auth::pinned_project;
use crate::error::{ApiError, ApiResult};
use crate::query::{audited_over, hash_people, Peer};
use crate::reach::reach;
use crate::state::AppState;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::Json;
use mcpd_core::filter::{instant, Field, FieldKind, Filter};
use mcpd_core::{AggregateFn, AnalyticsQuery, AnalyticsResult, AnalyticsRow, QuerySource};
use mcpd_store::{AggregateQuery, AggregateRow, Counted, Fold, Measure, Order, Projects};
use serde_json::{json, Map, Value};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use time::{Duration, OffsetDateTime};

/// The most measures one query reports.
const MAX_MEASURES: usize = 10;
/// The most fields one query groups by.
const MAX_GROUPS_BY: usize = 4;
/// The most groups one query returns.
const MAX_LIMIT: u32 = 200;
/// The most points one series holds, counting every group.
const MAX_POINTS: i64 = 20_000;
/// About how many points `auto` aims for.
const AUTO_POINTS: i64 = 60;
/// The widths `auto` picks from: the ones a reader can name.
const WIDTHS: [u32; 14] =
    [1, 5, 15, 60, 300, 900, 1_800, 3_600, 10_800, 21_600, 43_200, 86_400, 604_800, 2_592_000];

/// `POST /v1/api/analytics/query`
pub async fn query_analytics(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Json(body): Json<AnalyticsQuery>,
) -> ApiResult<Json<AnalyticsResult>> {
    let (grant, projects) = reach(&state, &headers, body.project.as_deref()).await;
    let grant = grant?;
    let q = read(&body, projects, &state, OffsetDateTime::now_utc())?;
    if q.group_by.iter().any(is_content) {
        audited_over(&state, &headers, peer.0, Ok(grant), "query_analytics", &q.projects, None)
            .await?;
    }
    state.metrics.query_requests.fetch_add(1, Ordering::Relaxed);
    let found = state.store.aggregate(&q).await?;
    let row = |r: AggregateRow| shown(&q, r);
    Ok(Json(AnalyticsResult {
        from: q.from,
        to: q.to,
        bucket_seconds: q.bucket_seconds,
        groups: found.groups.into_iter().map(row).collect(),
        series: q.bucket_seconds.map(|_| found.series.into_iter().map(row).collect()),
        truncated: found.truncated,
    }))
}

/// The project a request body means: the one it names, else the key's own,
/// else the daemon's default. The grant is still checked afterwards.
pub(crate) fn project_of(named: Option<&str>, state: &AppState, headers: &HeaderMap) -> String {
    named
        .filter(|p| !p.is_empty())
        .map(str::to_owned)
        .or_else(|| pinned_project(state, headers))
        .unwrap_or_else(|| state.config.default_project.clone())
}

/// Whether the values of this field are something a person or a model wrote,
/// rather than a name a program gave.
///
/// A breakdown answers with the values themselves, and the audit boundary is
/// recorded content.
fn is_content(field: &Field) -> bool {
    matches!((field.source(), field.name()), (_, "metadata" | "attributes"))
        || (field.source() == QuerySource::Feedback && matches!(field.name(), "value" | "comment"))
}

fn bad<T>(field: impl Into<String>, message: impl Into<String>) -> ApiResult<T> {
    Err(ApiError::BadParam { field: field.into(), message: message.into() })
}

/// Read a request into the query a store runs.
pub(crate) fn read(
    body: &AnalyticsQuery,
    projects: Projects,
    state: &AppState,
    now: OffsetDateTime,
) -> ApiResult<AggregateQuery> {
    let source = body.source;
    let time = |raw: &Option<String>, name: &str| -> ApiResult<Option<OffsetDateTime>> {
        raw.as_deref()
            .filter(|s| !s.is_empty())
            .map(|s| instant(&json!(s), now, name).map_err(ApiError::from))
            .transpose()
    };
    let to = time(&body.to, "to")?.unwrap_or(now);
    let from = time(&body.from, "from")?.unwrap_or(to - Duration::days(1));
    if to <= from {
        return bad("to", "the end of the window must be after its start");
    }
    let filter = |json: &Option<Value>, path: &str| -> ApiResult<Option<Filter>> {
        let Some(json) = json else { return Ok(None) };
        let mut f = Filter::parse(source, json, now).map_err(|mut e| {
            e.path = e.path.replacen("filter", path, 1);
            ApiError::from(e)
        })?;
        hash_people(&mut f, state);
        Ok(Some(f))
    };

    if !(1..=MAX_MEASURES).contains(&body.measures.len()) {
        return bad("measures", format!("a query reports 1 to {MAX_MEASURES} measures"));
    }
    let mut measures: Vec<Measure> = Vec::with_capacity(body.measures.len());
    for (i, m) in body.measures.iter().enumerate() {
        let path = format!("measures[{i}]");
        let only = filter(&m.filter, &format!("{path}.filter"))?;
        let (of, only) = counted(source, m.agg, m.field.as_deref(), only, &path)?;
        let name = m.label.clone().filter(|l| !l.is_empty()).unwrap_or_else(|| match &m.field {
            Some(f) => format!("{}_{f}", m.agg),
            None => m.agg.to_string(),
        });
        if measures.iter().any(|held| held.name == name) {
            return bad(
                format!("{path}.label"),
                format!("two measures are called {name:?}; give one of them another label"),
            );
        }
        measures.push(Measure { name, of, only });
    }

    let names = body.group_by.as_deref().unwrap_or_default();
    if names.len() > MAX_GROUPS_BY {
        return bad("group_by", format!("a query groups by at most {MAX_GROUPS_BY} fields"));
    }
    let mut group_by: Vec<Field> = Vec::with_capacity(names.len());
    for (i, name) in names.iter().enumerate() {
        let path = format!("group_by[{i}]");
        let field = Field::parse(source, name, &path).map_err(ApiError::from)?;
        if matches!(field.kind(), FieldKind::Number | FieldKind::Time | FieldKind::Words) {
            return bad(path, format!("{name:?} has too many values to be a group; filter on it"));
        }
        if group_by.contains(&field) {
            return bad(path, format!("{name:?} is already a group"));
        }
        group_by.push(field);
    }

    let limit = body.limit.unwrap_or(20).clamp(1, MAX_LIMIT);
    let bucket_seconds = match body.bucket.as_deref().filter(|b| !b.is_empty()) {
        None => None,
        Some("auto") => Some(auto_width(to - from)),
        Some(raw) => Some(crate::query::parse_duration_seconds(raw)?),
    };
    if let Some(width) = bucket_seconds {
        if width == 0 {
            return bad("bucket", "a bucket is at least 1s");
        }
        let groups = if group_by.is_empty() { 1 } else { i64::from(limit) };
        let points = (to - from).whole_seconds() / i64::from(width) + 1;
        if points.saturating_mul(groups) > MAX_POINTS {
            return bad(
                "bucket",
                format!(
                    "this window is {points} buckets for up to {groups} groups, and a series \
                     holds {MAX_POINTS} points; use a wider bucket, a smaller limit or `auto`"
                ),
            );
        }
    }
    Ok(AggregateQuery {
        projects,
        source,
        filter: filter(&body.filter, "filter")?,
        from,
        to,
        measures,
        group_by,
        bucket_seconds,
        rank: (
            0,
            match body.order.as_deref() {
                None | Some("" | "desc") => Order::Desc,
                Some("asc") => Order::Asc,
                Some(other) => return bad("order", format!("{other:?} is not asc or desc")),
            },
        ),
        limit,
        compare: body.compare_previous.unwrap_or(false),
    })
}

/// What one measure counts, with the field and the filter it needs.
pub(crate) fn counted(
    source: QuerySource,
    agg: AggregateFn,
    field: Option<&str>,
    only: Option<Filter>,
    path: &str,
) -> ApiResult<(Counted, Option<Filter>)> {
    let at = format!("{path}.field");
    let field = match (agg, field.filter(|f| !f.is_empty())) {
        (AggregateFn::Count | AggregateFn::Share, None) => None,
        (AggregateFn::Count | AggregateFn::Share, Some(_)) => {
            return bad(at, format!("`{agg}` counts rows and takes no field"));
        }
        (_, None) => return bad(at, format!("`{agg}` needs a field to read")),
        (_, Some(name)) => Some(Field::parse(source, name, &at).map_err(ApiError::from)?),
    };
    let fold = match agg {
        AggregateFn::Count => return Ok((Counted::Rows, only)),
        AggregateFn::Share => {
            return match only {
                Some(f) => Ok((Counted::Share(f), None)),
                None => bad(
                    format!("{path}.filter"),
                    "`share` needs a filter: it is the fraction of the rows that match one",
                ),
            }
        }
        AggregateFn::CountDistinct => None,
        AggregateFn::Sum => Some(Fold::Sum),
        AggregateFn::Mean => Some(Fold::Mean),
        AggregateFn::Min => Some(Fold::Min),
        AggregateFn::Max => Some(Fold::Max),
        AggregateFn::P50 => Some(Fold::Quantile(0.5)),
        AggregateFn::P90 => Some(Fold::Quantile(0.9)),
        AggregateFn::P95 => Some(Fold::Quantile(0.95)),
        AggregateFn::P99 => Some(Fold::Quantile(0.99)),
    };
    // `field` is set for every function that is still here.
    let Some(field) = field else { return bad(at, format!("`{agg}` needs a field to read")) };
    match (fold, field.kind()) {
        (None, FieldKind::Tags | FieldKind::Time | FieldKind::Words) => {
            bad(at, format!("{} cannot be counted by value; group by it instead", field.wire()))
        }
        (None, _) => Ok((Counted::Distinct(field), only)),
        (Some(fold), FieldKind::Number | FieldKind::Json) => {
            Ok((Counted::Number(fold, field), only))
        }
        (Some(_), _) => bad(at, format!("{} is not a number, which `{agg}` needs", field.wire())),
    }
}

/// The narrowest named width that keeps a window to about [`AUTO_POINTS`].
fn auto_width(window: Duration) -> u32 {
    let target = window.whole_seconds() / AUTO_POINTS;
    WIDTHS.into_iter().find(|w| i64::from(*w) >= target).unwrap_or(WIDTHS[WIDTHS.len() - 1])
}

/// A figure as it is written: a count with no decimal point.
fn number(m: &Measure, v: Option<f64>) -> Value {
    match (&m.of, v) {
        (Counted::Rows | Counted::Distinct(_), Some(v)) => json!(v as u64),
        _ => json!(v),
    }
}

fn shown(q: &AggregateQuery, r: AggregateRow) -> AnalyticsRow {
    let named = |values: Vec<Option<f64>>| -> Value {
        Value::Object(
            q.measures.iter().zip(values).map(|(m, v)| (m.name.clone(), number(m, v))).collect(),
        )
    };
    AnalyticsRow {
        timestamp: r.timestamp,
        group: (!q.group_by.is_empty()).then(|| {
            let parts: Map<String, Value> =
                q.group_by.iter().zip(r.group).map(|(f, v)| (f.wire(), json!(v))).collect();
            Value::Object(parts)
        }),
        values: named(r.values),
        previous: r.previous.map(named),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_picks_a_width_a_reader_can_name() {
        for (window, width) in [
            (Duration::minutes(1), 1),
            (Duration::hours(1), 60),
            (Duration::hours(24), 1_800),
            (Duration::days(7), 10_800),
            (Duration::days(30), 43_200),
            (Duration::days(90), 604_800),
            (Duration::days(36_500), 2_592_000),
        ] {
            assert_eq!(auto_width(window), width, "{window}");
        }
    }
}
