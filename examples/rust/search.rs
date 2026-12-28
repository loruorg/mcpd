//! Finding runs and counting them in Rust: one filter over runs and their steps,
//! then the same filter under an aggregate.
//!
//! The regions are read into the documentation at build time.

use mcpd_sdk::model::{AggregateFn, AnalyticsQuery, FilterOp, QuerySource, TraceSearch};
use mcpd_sdk::search::{all_of, analytics, condition, count, measure, none_of, some_span};
use mcpd_sdk::{Config, Error, Mcpd};

#[tokio::main]
async fn main() -> Result<(), Error> {
    let mcpd = Mcpd::with_config(Config { project: "support".to_owned(), ..Config::from_env() });

    // #region filter
    // Runs of paying customers that did not succeed, and called the refund tool.
    let wanted = all_of([
        condition("metadata.tier", FilterOp::In, ["gold", "platinum"]),
        none_of([condition("outcome", FilterOp::Eq, "succeeded")]),
        some_span(condition("entity_name", FilterOp::Eq, "refund_order")),
    ]);

    let found = mcpd
        .query_traces(&TraceSearch {
            filter: Some(wanted.clone()),
            from: Some("-7d".to_owned()),
            sort: Some("cost".to_owned()),
            limit: Some(20),
            ..TraceSearch::default()
        })
        .await?;
    for run in &found.traces {
        println!("{} {} {:?}", run.trace_id, run.name, run.outcome);
    }
    // #endregion filter

    // #region analytics
    // The same runs per release: how many, and how slow, beside the week before.
    let answer = mcpd
        .query_analytics(&AnalyticsQuery {
            filter: Some(wanted),
            from: Some("-7d".to_owned()),
            group_by: Some(vec!["release".to_owned()]),
            compare_previous: Some(true),
            ..analytics(
                QuerySource::Traces,
                vec![count(), measure(AggregateFn::P95, "duration_ms")],
            )
        })
        .await?;

    for row in &answer.groups {
        println!("{:?} {} {:?}", row.group, row.values, row.previous);
    }
    // #endregion analytics

    let _ = mcpd.shutdown().await;
    Ok(())
}
