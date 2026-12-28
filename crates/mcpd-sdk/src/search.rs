//! Combined filters, the thread list and analytics (SDK contract 5.0).
//!
//! ```
//! use mcpd_sdk::model::{FilterOp, TraceSearch};
//! use mcpd_sdk::search::{all_of, condition, some_span};
//!
//! let slow_and_failed = TraceSearch {
//!     filter: Some(all_of([
//!         condition("outcome", FilterOp::Eq, "failed"),
//!         condition("metadata.tier", FilterOp::In, ["gold", "platinum"]),
//!         some_span(condition("duration_ms", FilterOp::Gt, 5000)),
//!     ])),
//!     from: Some("-7d".to_owned()),
//!     ..TraceSearch::default()
//! };
//! # assert!(slow_and_failed.filter.is_some());
//! ```
//!
//! Field names are the daemon's. A name it does not have is refused by the
//! daemon, with the names it does have.

use crate::client::{metadata_params, put, rfc3339, Params, NO_PARAMS};
use crate::{Error, Mcpd};
use mcpd_core::{
    AggregateFn, AnalyticsQuery, AnalyticsResult, FilterOp, Measure, QuerySource, SpanListResponse,
    SpanOutcome, SpanSearch, ThreadListResponse, TraceListResponse, TraceSearch,
};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use time::OffsetDateTime;

/// A filter as the daemon reads it. Build one with the functions here.
pub type Filter = Value;

/// One condition: `condition("duration_ms", FilterOp::Gt, 1500)`.
///
/// A condition on a field with no value is false, so `Ne` and `NotIn` match a
/// row that has none. A time is an RFC 3339 string, or one relative to now such
/// as `-24h`.
#[must_use]
pub fn condition(field: &str, op: FilterOp, value: impl Into<Operand>) -> Filter {
    json!({ "field": field, "op": op, "value": value.into().0 })
}

/// What a condition compares with: one value, a list of them, or a time.
pub struct Operand(Value);

macro_rules! operand_from {
    ($($t:ty),*) => {$(
        impl From<$t> for Operand {
            fn from(value: $t) -> Self {
                Self(json!(value))
            }
        }
    )*};
}
operand_from!(&str, String, bool, i32, u32, i64, u64, f64, Value);

impl From<OffsetDateTime> for Operand {
    fn from(at: OffsetDateTime) -> Self {
        Self(Value::String(rfc3339(at)))
    }
}

impl<T: Into<Operand>> From<Vec<T>> for Operand {
    fn from(values: Vec<T>) -> Self {
        Self(values.into_iter().map(|v| v.into().0).collect())
    }
}

impl<T: Into<Operand>, const N: usize> From<[T; N]> for Operand {
    fn from(values: [T; N]) -> Self {
        Self(values.into_iter().map(|v| v.into().0).collect())
    }
}

/// The field has a value. For the opposite, `none_of([exists(field)])`.
#[must_use]
pub fn exists(field: &str) -> Filter {
    condition(field, FilterOp::Exists, true)
}

/// Every one of these matches.
#[must_use]
pub fn all_of(filters: impl IntoIterator<Item = Filter>) -> Filter {
    json!({ "and": filters.into_iter().collect::<Vec<_>>() })
}

/// At least one of these matches.
#[must_use]
pub fn any_of(filters: impl IntoIterator<Item = Filter>) -> Filter {
    json!({ "or": filters.into_iter().collect::<Vec<_>>() })
}

/// None of these matches.
#[must_use]
pub fn none_of(filters: impl IntoIterator<Item = Filter>) -> Filter {
    let mut filters: Vec<_> = filters.into_iter().collect();
    match filters.len() {
        1 => json!({ "not": filters.remove(0) }),
        _ => json!({ "not": { "or": filters } }),
    }
}

/// On runs: one step of the run matches. The fields inside are a step's.
#[must_use]
pub fn some_span(filter: Filter) -> Filter {
    json!({ "some_span": filter })
}

/// On steps: the run the step belongs to matches. The fields inside are a run's.
#[must_use]
pub fn in_trace(filter: Filter) -> Filter {
    json!({ "in_trace": filter })
}

/// How many rows there are, for [`analytics`].
#[must_use]
pub fn count() -> Measure {
    Measure { agg: AggregateFn::Count, field: None, label: None, filter: None }
}

/// One number over a field, for [`analytics`]: `measure(AggregateFn::P95, "duration_ms")`.
#[must_use]
pub fn measure(agg: AggregateFn, field: &str) -> Measure {
    Measure { agg, field: Some(field.to_owned()), label: None, filter: None }
}

/// A question with nothing but its signal and its measures. Name the rest with
/// `AnalyticsQuery { group_by: .., ..analytics(source, measures) }`.
#[must_use]
pub fn analytics(source: QuerySource, measures: Vec<Measure>) -> AnalyticsQuery {
    AnalyticsQuery {
        source,
        measures,
        project: None,
        filter: None,
        from: None,
        to: None,
        group_by: None,
        bucket: None,
        compare_previous: None,
        order: None,
        limit: None,
    }
}

/// Which threads to list. Mirrors `GET /v1/api/threads`.
///
/// The filters choose which runs count, and a thread is listed when it has at
/// least one.
#[derive(Debug, Clone, Default)]
pub struct ThreadFilter {
    /// Full-text search across the runs.
    pub q: Option<String>,
    /// One thread.
    pub thread_id: Option<String>,
    /// The threads about one resource.
    pub resource_id: Option<String>,
    /// The runs of one end user.
    pub user_id: Option<String>,
    /// The runs of one session.
    pub session_id: Option<String>,
    /// Exact root span name.
    pub name: Option<String>,
    /// Only runs that ended this way.
    pub outcome: Option<SpanOutcome>,
    /// Runs carrying all of these tags.
    pub tags: Vec<String>,
    /// Restrict to one environment.
    pub environment: Option<String>,
    /// The runs of one service.
    pub service_name: Option<String>,
    /// The runs of one release.
    pub release: Option<String>,
    /// Runs whose root step has these top-level metadata values.
    pub metadata: BTreeMap<String, String>,
    /// Start of the window, inclusive.
    pub from: Option<OffsetDateTime>,
    /// End of the window, exclusive.
    pub to: Option<OffsetDateTime>,
    /// Only threads with at least this many runs.
    pub min_runs: Option<u32>,
    /// `true` to fill each thread's `last_input_preview`.
    pub preview: Option<bool>,
    /// `last_active`, `started`, `runs`, `errors`, `cost` or `tokens`.
    pub sort: Option<String>,
    /// `asc` or `desc`.
    pub order: Option<String>,
    /// Page size.
    pub limit: Option<u32>,
    /// Opaque cursor from a previous page.
    pub cursor: Option<String>,
}

impl ThreadFilter {
    fn params(&self, project: &str) -> Params {
        let mut p = vec![("project".into(), project.to_owned())];
        put(&mut p, "q", &self.q);
        put(&mut p, "thread_id", &self.thread_id);
        put(&mut p, "resource_id", &self.resource_id);
        put(&mut p, "user_id", &self.user_id);
        put(&mut p, "session_id", &self.session_id);
        put(&mut p, "name", &self.name);
        put(&mut p, "outcome", &self.outcome);
        if !self.tags.is_empty() {
            p.push(("tags".into(), self.tags.join(",")));
        }
        put(&mut p, "environment", &self.environment);
        put(&mut p, "service_name", &self.service_name);
        put(&mut p, "release", &self.release);
        metadata_params(&mut p, &self.metadata);
        put(&mut p, "from", &self.from.map(rfc3339));
        put(&mut p, "to", &self.to.map(rfc3339));
        put(&mut p, "min_runs", &self.min_runs);
        put(&mut p, "preview", &self.preview);
        put(&mut p, "sort", &self.sort);
        put(&mut p, "order", &self.order);
        put(&mut p, "limit", &self.limit);
        put(&mut p, "cursor", &self.cursor);
        p
    }
}

impl Mcpd {
    /// The runs that match a filter which combines conditions freely. A search
    /// with no `project` reads the client's.
    ///
    /// # Errors
    /// As [`Mcpd::list_traces`].
    pub async fn query_traces(&self, search: &TraceSearch) -> Result<TraceListResponse, Error> {
        let project = self.or_own(&search.project);
        self.post("/v1/api/traces/query", NO_PARAMS, &TraceSearch { project, ..search.clone() })
            .await
    }

    /// The steps, across every run, that match a filter which combines
    /// conditions freely. A search with no `project` reads the client's.
    ///
    /// # Errors
    /// As [`Mcpd::list_traces`].
    pub async fn query_spans(&self, search: &SpanSearch) -> Result<SpanListResponse, Error> {
        let project = self.or_own(&search.project);
        self.post("/v1/api/spans/query", NO_PARAMS, &SpanSearch { project, ..search.clone() }).await
    }

    /// Count, sum and average one signal over a window, in groups and over time
    /// when asked. Build the query with [`analytics`].
    ///
    /// The `group`, `values` and `previous` of a row are JSON objects whose keys
    /// are the fields and labels of the query.
    ///
    /// # Errors
    /// As [`Mcpd::list_traces`].
    pub async fn query_analytics(&self, query: &AnalyticsQuery) -> Result<AnalyticsResult, Error> {
        let project = self.or_own(&query.project);
        self.post(
            "/v1/api/analytics/query",
            NO_PARAMS,
            &AnalyticsQuery { project, ..query.clone() },
        )
        .await
    }

    /// Conversation threads, each with the totals of its runs.
    ///
    /// # Errors
    /// As [`Mcpd::list_traces`].
    pub async fn list_threads(&self, filter: &ThreadFilter) -> Result<ThreadListResponse, Error> {
        self.get("/v1/api/threads", filter.params(self.project())).await
    }

    fn or_own(&self, project: &Option<String>) -> Option<String> {
        project.clone().or_else(|| Some(self.project().to_owned()))
    }
}
