//! The combined searches and the thread list through the router.
//!
//! What each filter matches is checked on every backend in the store's
//! `tests/filters.rs`. This file checks the doors: what they refuse, whose rows
//! they read, how they page, and what they write to the audit log.

mod two_projects;

use axum::http::StatusCode;
use axum::Router;
use mcpd_server::threads::THREAD_PARAMS;
use mcpd_store::{AuditQuery, SqliteStore, Store};
use serde_json::{json, Value};
use two_projects::{app, get, post};

const TRACES: &str = "/v1/api/traces/query";
const SPANS: &str = "/v1/api/spans/query";

async fn found(app: &Router, path: &str, body: Value) -> Vec<Value> {
    let (status, r) = post(app, path, "one-read", &body).await;
    assert_eq!(status, StatusCode::OK, "{body}: {r}");
    let list = if path == TRACES { "traces" } else { "spans" };
    r[list].as_array().expect("a list").clone()
}

async fn audited(store: &SqliteStore, action: &str) -> usize {
    let q = AuditQuery { project: "one".into(), limit: 100, ..AuditQuery::default() };
    let rows = store.list_audit(&q).await.expect("the audit log");
    rows.iter().filter(|r| r.action == action).count()
}

#[tokio::test]
async fn a_combined_filter_reads_runs_and_steps() {
    let (app, _) = app().await;
    let filter = json!({ "or": [
        { "field": "metadata.tier", "value": "gold" },
        { "and": [{ "field": "user_id", "value": "bob" },
                  { "not": { "field": "outcome", "value": "succeeded" } }] }
    ] });
    let runs = found(&app, TRACES, json!({ "project": "one", "filter": filter })).await;
    assert_eq!(runs.len(), 2, "the gold run, and the one that failed for bob");
    let steps = json!({ "project": "one", "filter": { "in_trace": filter } });
    assert_eq!(found(&app, SPANS, steps).await.len(), 2);
    assert_eq!(found(&app, TRACES, json!({ "project": "one" })).await.len(), 3, "no filter");
    let late = json!({ "project": "one", "from": "2026-03-01T01:30:00Z" });
    assert_eq!(found(&app, TRACES, late).await.len(), 1);
}

#[tokio::test]
async fn a_list_takes_the_same_filter_beside_its_own_parameters() {
    let (app, _) = app().await;
    let list = async |path: &str, filter: &str| {
        let filter: String = url::form_urlencoded::byte_serialize(filter.as_bytes()).collect();
        get(&app, &format!("/v1/api/{path}&filter={filter}"), "one-read").await
    };
    let ended = r#"{"field":"outcome","op":"ne","value":"succeeded"}"#;
    let (_, all) = list("traces?project=one", ended).await;
    let (_, his) = list("traces?project=one&user_id=ann", ended).await;
    let count = |r: &Value| r["traces"].as_array().expect("a list").len();
    assert!(count(&his) < count(&all), "both narrow the list: {his} {all}");
    let (_, steps) =
        list("spans?project=one", r#"{"in_trace":{"field":"metadata.tier","value":"gold"}}"#).await;
    assert_eq!(steps["spans"].as_array().map(Vec::len), Some(1), "{steps}");
    let (_, threads) = list("threads?project=one", r#"{"field":"name","value":"nobody"}"#).await;
    assert_eq!(threads["threads"], json!([]));
    for (filter, says) in [("{", "JSON"), (r#"{"field":"colour"}"#, "not a field of traces")] {
        let (status, r) = list("traces?project=one", filter).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(r["field"], "filter");
        assert!(r["message"].as_str().is_some_and(|m| m.contains(says)), "{r}");
    }
}

#[tokio::test]
async fn a_search_pages_with_its_cursor_and_refuses_a_foreign_one() {
    let (app, _) = app().await;
    let mut body = json!({ "project": "one", "sort": "duration", "order": "asc", "limit": 2 });
    let (_, first) = post(&app, TRACES, "one-read", &body).await;
    body["cursor"] = first["page"]["next_cursor"].clone();
    let (_, second) = post(&app, TRACES, "one-read", &body).await;
    let ns = |r: &Value| -> Vec<u64> {
        r["traces"].as_array().unwrap().iter().filter_map(|t| t["duration_ns"].as_u64()).collect()
    };
    assert_eq!([ns(&first), ns(&second)].concat(), [1_000_000_000, 2_000_000_000, 3_000_000_000]);
    assert_eq!(second["page"]["has_more"], false);
    body["cursor"] = json!("not a cursor");
    let (status, _) = post(&app, TRACES, "one-read", &body).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn a_search_is_refused_with_the_place_and_the_reason() {
    let (app, _) = app().await;
    let keys: Vec<Value> =
        (0..60).map(|i| json!({ "field": format!("metadata.k{i}"), "value": "x" })).collect();
    for (path, more, field, says) in [
        (TRACES, json!({ "filter": { "field": "colour" } }), "filter", "not a field of traces"),
        (TRACES, json!({ "filter": { "or": keys } }), "filter", "the limit is"),
        (TRACES, json!({ "filter": { "in_trace": {} } }), "filter", "over spans"),
        (SPANS, json!({ "filter": { "some_span": {} } }), "filter", "no spans"),
        (SPANS, json!({ "sort": "score" }), "sort", "not sortable"),
        (TRACES, json!({ "order": "up" }), "order", "asc or desc"),
        (TRACES, json!({ "from": "soon" }), "from", "RFC 3339"),
    ] {
        let mut body = more.clone();
        body["project"] = json!("one");
        let (status, r) = post(&app, path, "one-read", &body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{more}: {r}");
        assert_eq!(r["field"], field, "{r}");
        assert!(r["message"].as_str().unwrap_or_default().contains(says), "{more}: {r}");
    }
}

#[tokio::test]
async fn a_key_searches_its_own_project_and_no_other() {
    let (app, _) = app().await;
    for path in [TRACES, SPANS] {
        let (status, _) = post(&app, path, "two-read", &json!({ "project": "one" })).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{path}");
        let (status, _) = post(&app, path, "one-ingest", &json!({ "project": "one" })).await;
        assert_ne!(status, StatusCode::OK, "{path}: an ingest key does not read");
    }
    let (status, _) = get(&app, "/v1/api/threads?project=one", "two-read").await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_read_of_recorded_text_is_audited_and_a_refused_one_is_not() {
    let (app, store) = app().await;
    found(&app, TRACES, json!({ "project": "one" })).await;
    assert_eq!(audited(&store, "list_traces").await, 0, "a list without previews");
    let runs = found(&app, TRACES, json!({ "project": "one", "preview": true })).await;
    assert_eq!(runs[0]["input_preview"], "Where is order 2?");
    assert_eq!(audited(&store, "list_traces").await, 1);
    found(&app, SPANS, json!({ "project": "one" })).await;
    post(&app, SPANS, "one-read", &json!({ "project": "one", "sort": "colour" })).await;
    assert_eq!(audited(&store, "list_spans").await, 1, "a 400 read nothing");
    get(&app, "/v1/api/threads?project=one", "one-read").await;
    assert_eq!(audited(&store, "list_threads").await, 0);
    get(&app, "/v1/api/threads?project=one&preview=true", "one-read").await;
    assert_eq!(audited(&store, "list_threads").await, 1);
}

#[tokio::test]
async fn threads_come_with_their_totals_and_their_newest_input() {
    let (app, _) = app().await;
    let path = "/v1/api/threads?project=one&preview=true&sort=runs";
    let (status, r) = get(&app, path, "one-read").await;
    assert_eq!(status, StatusCode::OK, "{r}");
    let first = &r["threads"][0];
    assert_eq!((&first["thread_id"], &first["run_count"]), (&json!("thread-0"), &json!(2)));
    assert_eq!(first["last_input_preview"], "Where is order 2?");
    assert_eq!(first["last_active_at"], "2026-03-01T02:00:03Z");
    assert!(first["user_id"].as_str().unwrap_or_default().starts_with("sha256:"));
    let failed = "/v1/api/threads?project=one&outcome=failed&user_id=bob&tags=beta&q=order";
    let (_, r) = get(&app, failed, "one-read").await;
    assert_eq!(r["threads"].as_array().map(Vec::len), Some(1), "{r}");
    let (status, r) = get(&app, "/v1/api/threads?project=one&colour=red", "one-read").await;
    assert_eq!((status, &r["field"]), (StatusCode::BAD_REQUEST, &json!("colour")));
}

/// The parameters the reference lists are the ones the door takes.
#[test]
fn the_thread_list_accepts_exactly_what_the_spec_documents() {
    let spec: Value =
        serde_json::from_str(include_str!("../../../spec/mcpd.spec.json")).expect("the spec");
    let endpoint = spec["endpoints"]
        .as_array()
        .and_then(|all| all.iter().find(|e| e["id"] == "list_threads"))
        .expect("the endpoint");
    let documented: Vec<&str> =
        endpoint["query"].as_array().unwrap().iter().filter_map(|q| q["name"].as_str()).collect();
    assert_eq!(documented, THREAD_PARAMS);
}
