//! `POST /v1/api/analytics/query` through the router: what it answers, what it
//! refuses and how it says so, and that it keeps to the caller's project.
//!
//! The numbers themselves are checked on every backend in the store's
//! `tests/filters.rs`. This file checks the door.

mod two_projects;

use axum::http::StatusCode;
use axum::Router;
use mcpd_store::{AuditQuery, Store};
use serde_json::{json, Value};
use two_projects::{app, post};

const PATH: &str = "/v1/api/analytics/query";

/// A question about project `one` over the day the fixture falls on.
fn ask(more: Value) -> Value {
    let mut q = json!({
        "project": "one", "source": "traces", "measures": [{ "agg": "count" }],
        "from": "2026-03-01T00:00:00Z", "to": "2026-03-02T00:00:00Z"
    });
    for (k, v) in more.as_object().expect("an object") {
        q[k] = v.clone();
    }
    q
}

async fn answer(app: &Router, more: Value) -> Value {
    let (status, body) = post(app, PATH, "one-read", &ask(more.clone())).await;
    assert_eq!(status, StatusCode::OK, "{more}: {body}");
    body
}

#[tokio::test]
async fn one_query_answers_with_totals_a_breakdown_and_a_series() {
    let (app, _) = app().await;
    let r = answer(
        &app,
        json!({
            "measures": [
                { "agg": "count" },
                { "agg": "count_distinct", "field": "user_id", "label": "users" },
                { "agg": "p50", "field": "duration_ms" },
                { "agg": "share", "label": "failed", "filter": { "field": "outcome", "value": "failed" } }
            ],
            "group_by": ["metadata.tier"], "bucket": "1h"
        }),
    )
    .await;
    assert_eq!(r["bucket_seconds"], 3600);
    assert_eq!(r["truncated"], false);
    assert_eq!(
        r["groups"],
        json!([
            { "group": { "metadata.tier": "free" },
              "values": { "count": 2.0, "users": 2.0, "p50_duration_ms": 2500.0, "failed": 0.5 } },
            { "group": { "metadata.tier": "gold" },
              "values": { "count": 1.0, "users": 1.0, "p50_duration_ms": 1000.0, "failed": 0.0 } }
        ])
    );
    let at: Vec<&str> = r["series"]
        .as_array()
        .expect("a series")
        .iter()
        .filter_map(|p| p["timestamp"].as_str())
        .collect();
    assert_eq!(at, ["2026-03-01T00:00:00Z", "2026-03-01T01:00:00Z", "2026-03-01T02:00:00Z"]);
}

#[tokio::test]
async fn a_window_is_compared_with_the_one_before_it() {
    let (app, _) = app().await;
    let r = answer(
        &app,
        json!({
            "source": "scores", "measures": [{ "agg": "mean", "field": "value" }],
            "group_by": ["scorer_id"], "compare_previous": true,
            "from": "2026-03-01T02:00:00Z", "to": "2026-03-01T04:00:00Z"
        }),
    )
    .await;
    assert_eq!(r["groups"], json!([]), "nothing was scored in this window");
    let r = answer(
        &app,
        json!({
            "from": "2026-03-01T01:00:00Z", "to": "2026-03-01T02:00:00Z", "compare_previous": true
        }),
    )
    .await;
    assert_eq!(r["groups"], json!([{ "values": { "count": 1.0 }, "previous": { "count": 1.0 } }]));
    assert!(r.get("series").is_none(), "no bucket was asked for: {r}");
}

/// A person's id is stored hashed, so the filter's is hashed before it is
/// compared, and the breakdown gives back the digest and never the id.
#[tokio::test]
async fn a_person_is_matched_by_the_id_you_sent() {
    let (app, _) = app().await;
    let r = answer(
        &app,
        json!({ "filter": { "field": "user_id", "value": "ann" }, "group_by": ["user_id"] }),
    )
    .await;
    assert_eq!(r["groups"][0]["values"]["count"], 2.0);
    let shown = r["groups"][0]["group"]["user_id"].as_str().expect("a value");
    assert!(shown.starts_with("sha256:"), "{shown}");
}

#[tokio::test]
async fn a_key_reads_its_own_project_and_no_other() {
    let (app, _) = app().await;
    let (status, _) = post(&app, PATH, "two-read", &ask(json!({}))).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = post(&app, PATH, "nobody", &ask(json!({}))).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    // An ingest key writes. It does not read.
    let (status, _) = post(&app, PATH, "one-ingest", &ask(json!({}))).await;
    assert_ne!(status, StatusCode::OK);
    let (status, r) = post(&app, PATH, "two-read", &ask(json!({ "project": "two" }))).await;
    assert_eq!((status, &r["groups"][0]["values"]["count"]), (StatusCode::OK, &json!(5.0)));
}

#[tokio::test]
async fn a_refusal_names_the_place_in_the_request() {
    let (app, _) = app().await;
    let count = json!({ "agg": "count" });
    for (more, field, says) in [
        (json!({ "measures": [] }), "measures", "1 to 10"),
        (json!({ "measures": [count, count] }), "measures[1].label", "another label"),
        (json!({ "measures": [{ "agg": "mean" }] }), "measures[0].field", "needs a field"),
        (
            json!({ "measures": [{ "agg": "count", "field": "cost" }] }),
            "measures[0].field",
            "no field",
        ),
        (
            json!({ "measures": [{ "agg": "mean", "field": "name" }] }),
            "measures[0].field",
            "not a number",
        ),
        (json!({ "measures": [{ "agg": "share" }] }), "measures[0].filter", "needs a filter"),
        (
            json!({ "measures": [{ "agg": "count", "filter": { "and": [{ "field": "colour" }] } }] }),
            "measures[0].filter.and[0]",
            "not a field of traces",
        ),
        (json!({ "group_by": ["cost"] }), "group_by[0]", "too many values"),
        (json!({ "group_by": ["name", "name"] }), "group_by[1]", "already"),
        (json!({ "group_by": ["a", "b", "c", "d", "e"] }), "group_by", "at most 4"),
        (
            json!({ "source": "scores", "group_by": ["model"] }),
            "group_by[0]",
            "not a field of scores",
        ),
        (json!({ "bucket": "1s" }), "bucket", "wider bucket"),
        (json!({ "bucket": "0s" }), "bucket", "at least 1s"),
        (json!({ "bucket": "soon" }), "bucket", "not a duration"),
        (json!({ "order": "up" }), "order", "asc or desc"),
        (json!({ "from": "-1h", "to": "-2h" }), "to", "after its start"),
        (json!({ "from": "yesterday" }), "from", "RFC 3339"),
    ] {
        let (status, body) = post(&app, PATH, "one-read", &ask(more.clone())).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{more}: {body}");
        assert_eq!(body["field"], field, "{more}: {body}");
        assert!(body["message"].as_str().unwrap_or_default().contains(says), "{more}: {body}");
    }
}

/// A breakdown by what a producer recorded hands that back, so it is audited.
/// One by a name a program gave is not.
#[tokio::test]
async fn only_a_breakdown_of_recorded_content_is_audited() {
    let (app, store) = app().await;
    let audited = || async {
        let q = AuditQuery { project: "one".into(), limit: 100, ..AuditQuery::default() };
        let rows = store.list_audit(&q).await.expect("the audit log");
        rows.iter().filter(|r| r.action == "query_analytics").count()
    };
    answer(&app, json!({ "group_by": ["tag"] })).await;
    assert_eq!(audited().await, 0);
    answer(&app, json!({ "group_by": ["metadata.tier"] })).await;
    answer(&app, json!({ "source": "feedback", "group_by": ["value"] })).await;
    assert_eq!(audited().await, 2);
}
