//! The breakdowns behind `/v1/api/analytics/*`, over the shared aggregate.

use crate::{
    AggregateQuery, Aggregates, Counted, Error, Fold, Measure, Order, Projects, Result, Store,
};
use mcpd_core::filter::{Field, Filter, FilterError};
use mcpd_core::{CostBreakdown, CostBucket, FilterOp, GroupedStat, LatencyStats, QuerySource};
use serde_json::json;
use time::OffsetDateTime;

/// How many groups a breakdown returns.
const GROUPS: u32 = 100;

/// The dimensions that describe a step. A run that called two models falls in
/// both groups, so they are counted in steps, and a step that names none is
/// left out: a breakdown by model with every tool call under `(none)` reports
/// spend no model was responsible for.
const OF_STEPS: [&str; 6] =
    ["model", "provider", "entity_name", "tool_version", "mcp_server", "finish_reason"];

/// The dimensions that describe a run, counted in runs. A run with no value is
/// in a group called `(none)`, so the groups add up to the runs there were.
const OF_RUNS: [&str; 14] = [
    "name",
    "status",
    "outcome",
    "tag",
    "environment",
    "service_name",
    "service_version",
    "release",
    "session_id",
    "thread_id",
    "user_id",
    "resource_id",
    "run_id",
    "experiment_id",
];

fn invalid(e: FilterError) -> Error {
    Error::InvalidQuery(e.to_string())
}

/// Read a dimension. Only the names above and `metadata.<key>` are one.
fn dimension(dim: &str) -> Result<Field> {
    let source = if OF_STEPS.contains(&dim) {
        QuerySource::Spans
    } else if OF_RUNS.contains(&dim) || dim.starts_with("metadata.") {
        QuerySource::Traces
    } else {
        return Err(Error::InvalidQuery(format!(
            "cannot group by {dim:?}; supported: {}, {}, metadata.<key>",
            OF_STEPS.join(", "),
            OF_RUNS.join(", ")
        )));
    };
    Field::parse(source, dim, "group_by").map_err(invalid)
}

/// The measures of one [`GroupedStat`], in the order [`stats`] reads them.
fn measures(source: QuerySource) -> Result<Vec<Measure>> {
    let folded = |name: &str, field: &str, fold| -> Result<Measure> {
        let field = Field::parse(source, field, name).map_err(invalid)?;
        Ok(Measure { name: name.to_owned(), of: Counted::Number(fold, field), only: None })
    };
    let failed = Filter::new(source)
        .and("status", FilterOp::Eq, &json!("error"), OffsetDateTime::UNIX_EPOCH)
        .map_err(invalid)?;
    Ok(vec![
        Measure { name: "count".to_owned(), of: Counted::Rows, only: None },
        Measure { name: "errors".to_owned(), of: Counted::Rows, only: Some(failed) },
        folded("cost", "cost", Fold::Sum)?,
        folded("input_tokens", "input_tokens", Fold::Sum)?,
        folded("output_tokens", "output_tokens", Fold::Sum)?,
        folded("mean_ms", "duration_ms", Fold::Mean)?,
        folded("max_ms", "duration_ms", Fold::Max)?,
    ])
}

/// Which of those measures ranks the groups.
#[derive(Clone, Copy)]
enum Rank {
    Count = 0,
    Cost = 2,
}

async fn read<S: Store + ?Sized>(
    store: &S,
    project: &str,
    (from, to): (OffsetDateTime, OffsetDateTime),
    dim: &str,
    bucket_seconds: Option<u32>,
    rank: Rank,
) -> Result<Aggregates> {
    let field = dimension(dim)?;
    let source = field.source();
    let mut filter = Filter::new(source);
    if source == QuerySource::Spans {
        filter = filter.and(dim, FilterOp::Exists, &json!(true), to).map_err(invalid)?;
    }
    store
        .aggregate(&AggregateQuery {
            projects: Projects::one(project),
            source,
            filter: Some(filter),
            from,
            to,
            measures: measures(source)?,
            group_by: vec![field],
            bucket_seconds,
            rank: (rank as usize, Order::Desc),
            limit: GROUPS,
            compare: false,
        })
        .await
}

fn name_of(group: &[Option<String>]) -> String {
    group.first().cloned().flatten().unwrap_or_else(|| "(none)".to_owned())
}

fn whole(v: Option<f64>) -> u64 {
    v.unwrap_or(0.0).max(0.0) as u64
}

fn stats(found: &Aggregates) -> Vec<GroupedStat> {
    found
        .groups
        .iter()
        .map(|r| {
            let v = |i: usize| r.values.get(i).copied().flatten();
            GroupedStat {
                key: name_of(&r.group),
                count: whole(v(0)),
                error_count: whole(v(1)),
                total_cost: Some(v(2).unwrap_or(0.0)),
                input_tokens: Some(whole(v(3))),
                output_tokens: Some(whole(v(4))),
                latency: Some(LatencyStats {
                    p50: None,
                    p90: None,
                    p95: None,
                    p99: None,
                    mean: v(5),
                    max: v(6),
                }),
            }
        })
        .collect()
}

/// Per-group totals over a window, the largest group first.
pub(crate) async fn groups<S: Store + ?Sized>(
    store: &S,
    project: &str,
    from: OffsetDateTime,
    to: OffsetDateTime,
    dim: &str,
) -> Result<Vec<GroupedStat>> {
    Ok(stats(&read(store, project, (from, to), dim, None, Rank::Count).await?))
}

/// What a window cost, per group and, with a bucket, over time.
pub(crate) async fn cost<S: Store + ?Sized>(
    store: &S,
    project: &str,
    from: OffsetDateTime,
    to: OffsetDateTime,
    dim: &str,
    bucket_seconds: Option<u32>,
) -> Result<CostBreakdown> {
    let bucket_seconds = bucket_seconds.filter(|b| *b > 0);
    let found = read(store, project, (from, to), dim, bucket_seconds, Rank::Cost).await?;
    let groups = stats(&found);
    let point = |r: &crate::AggregateRow| {
        let v = |i: usize| r.values.get(i).copied().flatten();
        Some(CostBucket {
            timestamp: r.timestamp?,
            key: name_of(&r.group),
            total_cost: v(2).unwrap_or(0.0),
            input_tokens: Some(whole(v(3))),
            output_tokens: Some(whole(v(4))),
        })
    };
    Ok(CostBreakdown {
        from,
        to,
        currency: "USD".to_owned(),
        total_cost: groups.iter().filter_map(|g| g.total_cost).sum(),
        series: bucket_seconds.map(|_| found.series.iter().filter_map(point).collect()),
        groups,
    })
}
