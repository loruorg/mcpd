//! Combined filters, the thread list and analytics (contract section 5.0).

mod common;

use common::{FakeMcpd, Reply};
use mcpd_sdk::model::{
    AggregateFn, AnalyticsQuery, FilterOp, QuerySource, SpanOutcome, SpanSearch, TraceSearch,
};
use mcpd_sdk::search::{
    all_of, analytics, any_of, condition, count, exists, in_trace, measure, none_of, some_span,
};
use mcpd_sdk::{Config, Mcpd, SpanFilter, ThreadFilter, TraceFilter};
use serde_json::json;
use std::collections::BTreeMap;
use time::macros::datetime;

fn client(endpoint: String) -> Mcpd {
    Mcpd::with_config(Config { endpoint, project: "shop".to_owned(), ..Config::default() })
}

/// A daemon that gives each of a test's requests, three at most, the same answer.
async fn answering(body: &str) -> FakeMcpd {
    FakeMcpd::scripted((0..3).map(|_| Reply::Body(200, body.to_owned())).collect()).await
}

#[test]
fn each_builder_is_the_document_the_daemon_reads() {
    let a = condition("outcome", FilterOp::Eq, "failed");
    assert_eq!(a, json!({"field": "outcome", "op": "eq", "value": "failed"}));
    assert_eq!(
        condition("metadata.teamName", FilterOp::In, ["x", "y"]),
        json!({"field": "metadata.teamName", "op": "in", "value": ["x", "y"]})
    );
    assert_eq!(
        condition("start_time", FilterOp::Gte, datetime!(2026-03-01 00:00 UTC))["value"],
        json!("2026-03-01T00:00:00Z")
    );
    assert_eq!(
        exists("resource_id"),
        json!({"field": "resource_id", "op": "exists", "value": true})
    );
    assert_eq!(all_of([a.clone(), a.clone()]), json!({"and": [a, a]}));
    assert_eq!(any_of([a.clone()]), json!({"or": [a]}));
    assert_eq!(none_of([a.clone()]), json!({"not": a}));
    assert_eq!(none_of([a.clone(), a.clone()]), json!({"not": {"or": [a, a]}}));
    assert_eq!(some_span(a.clone()), json!({"some_span": a}));
    assert_eq!(in_trace(a.clone()), json!({"in_trace": a}));
}

#[tokio::test]
async fn a_search_sends_its_filter_as_built_and_the_client_project() {
    let server = answering(r#"{"traces":[],"spans":[],"page":{"has_more":false}}"#).await;
    let mcpd = client(server.endpoint());
    let filter = condition("metadata.teamName", FilterOp::Eq, "myTeam");
    mcpd.query_traces(&TraceSearch {
        filter: Some(filter.clone()),
        from: Some("-7d".to_owned()),
        limit: Some(5),
        ..TraceSearch::default()
    })
    .await
    .unwrap();
    mcpd.query_spans(&SpanSearch {
        project: Some("other".to_owned()),
        filter: Some(in_trace(filter.clone())),
        ..SpanSearch::default()
    })
    .await
    .unwrap();

    let sent = server.requests();
    assert_eq!((sent[0].path(), sent[0].query()), ("/v1/api/traces/query", ""));
    assert_eq!(
        sent[0].json(),
        json!({"project": "shop", "from": "-7d", "limit": 5, "filter": filter})
    );
    assert_eq!(sent[1].path(), "/v1/api/spans/query");
    assert_eq!(sent[1].json(), json!({"project": "other", "filter": {"in_trace": filter}}));
}

#[tokio::test]
async fn an_analytics_answer_keeps_its_own_keys() {
    let server = answering(
        r#"{"from":"2026-03-01T00:00:00Z","to":"2026-03-02T00:00:00Z","truncated":false,"groups":[
            {"group":{"metadata.teamName":"myTeam"},"values":{"p95_duration_ms":12.5},
             "previous":{"p95_duration_ms":null}}]}"#,
    )
    .await;
    let mcpd = client(server.endpoint());
    let answer = mcpd
        .query_analytics(&AnalyticsQuery {
            group_by: Some(vec!["metadata.teamName".to_owned()]),
            compare_previous: Some(true),
            ..analytics(
                QuerySource::Traces,
                vec![measure(AggregateFn::P95, "duration_ms"), count()],
            )
        })
        .await
        .unwrap();

    let sent = server.requests();
    assert_eq!(sent[0].path(), "/v1/api/analytics/query");
    assert_eq!(
        sent[0].json(),
        json!({"project": "shop", "source": "traces", "group_by": ["metadata.teamName"],
               "compare_previous": true,
               "measures": [{"agg": "p95", "field": "duration_ms"}, {"agg": "count"}]})
    );
    let row = &answer.groups[0];
    assert_eq!(row.group, Some(json!({"metadata.teamName": "myTeam"})));
    assert_eq!(row.values["p95_duration_ms"], json!(12.5));
    assert_eq!(row.previous, Some(json!({"p95_duration_ms": null})));
}

#[tokio::test]
async fn the_lists_send_metadata_keys_as_written() {
    let server =
        answering(r#"{"traces":[],"spans":[],"threads":[],"page":{"has_more":false}}"#).await;
    let mcpd = client(server.endpoint());
    mcpd.list_traces(&TraceFilter {
        outcome: Some(SpanOutcome::Blocked),
        finish_reason: Some("length".to_owned()),
        metadata: BTreeMap::from([("teamName".to_owned(), "a".to_owned())]),
        ..TraceFilter::default()
    })
    .await
    .unwrap();
    mcpd.list_spans(&SpanFilter {
        tool_version: Some("2.1".to_owned()),
        mcp_server: Some("files".to_owned()),
        min_time_to_first_token_ms: Some(500.0),
        ..SpanFilter::default()
    })
    .await
    .unwrap();
    mcpd.list_threads(&ThreadFilter {
        min_runs: Some(2),
        sort: Some("cost".to_owned()),
        tags: vec!["a".to_owned(), "b".to_owned()],
        ..ThreadFilter::default()
    })
    .await
    .unwrap();

    let sent: Vec<_> =
        server.requests().iter().map(|r| format!("{}?{}", r.path(), r.query())).collect();
    assert_eq!(
        sent,
        [
            "/v1/api/traces?project=shop&outcome=blocked&finish_reason=length&metadata.teamName=a",
            "/v1/api/spans?project=shop&min_time_to_first_token_ms=500&tool_version=2.1&mcp_server=files",
            "/v1/api/threads?project=shop&tags=a%2Cb&min_runs=2&sort=cost",
        ]
    );
}
