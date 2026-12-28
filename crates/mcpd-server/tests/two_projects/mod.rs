//! A daemon with two projects, `one` and `two`, each with its own read and
//! ingest key, and a few runs and scores in both.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use mcpd_server::state::ProjectConfig;
use mcpd_server::{router, AppState, ServerConfig};
use mcpd_store::{SqliteStore, Store};
use serde_json::{json, Value};
use std::sync::Arc;
use tower::ServiceExt;

pub async fn app() -> (Router, Arc<SqliteStore>) {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    static STAMP: std::sync::OnceLock<u128> = std::sync::OnceLock::new();
    let stamp = STAMP.get_or_init(|| {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos())
    });
    let dir = std::env::temp_dir().join(format!("mcpd-analytics-{}-{stamp}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a scratch directory");
    let path = dir.join(format!("{}.db", N.fetch_add(1, Ordering::Relaxed)));
    let store = Arc::new(SqliteStore::open(path, 2).expect("open the store"));
    store.migrate().await.expect("migrate the store");
    let project = |key: &str| ProjectConfig {
        read_keys: vec![format!("{key}-read"), "both-read".to_owned()],
        write_keys: vec![format!("{key}-write")],
        ingest_keys: vec![format!("{key}-ingest")],
        ..ProjectConfig::default()
    };
    let config = ServerConfig {
        projects: [("one".to_owned(), project("one")), ("two".to_owned(), project("two"))].into(),
        ..ServerConfig::default()
    };
    let state = AppState::new(Arc::clone(&store) as Arc<dyn Store>, config);
    let app = router(Arc::new(state));
    for (name, runs) in [("one", 3), ("two", 5)] {
        let spans: Vec<Value> = (0..runs).map(|i| run(name, i)).collect();
        let scores: Vec<Value> = (0..runs)
            .map(|i| {
                json!({
                    "score_id": format!("{name}-{i}"), "scorer_id": "faithfulness",
                    "source": "live", "value": f64::from(i) / 10.0, "min": 0, "max": 1,
                    "timestamp": "2026-03-01T01:00:00Z", "correlation": { "project": name }
                })
            })
            .collect();
        let body = json!({ "spans": spans, "scores": scores });
        let (status, body) = post(&app, "/v1/ingest", &format!("{name}-ingest"), &body).await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }
    (app, store)
}

/// Run `i` starts on the hour `i`, takes `i + 1` seconds, for user `ann` or
/// `bob`, and fails when `i` is 1.
fn run(project: &str, i: u32) -> Value {
    let id = format!("{}{i}", if project == "one" { "a" } else { "b" });
    json!({
        "trace_id": format!("{id:0>32}"), "span_id": format!("{id:0>16}"),
        "name": "answer", "kind": "agent_run", "status": if i == 1 { "error" } else { "ok" },
        "start_time": format!("2026-03-01T0{i}:00:00Z"),
        "end_time": format!("2026-03-01T0{i}:00:0{}Z", i + 1),
        "is_root": true, "is_event": false, "received_at": "2026-03-01T09:00:00Z",
        "tags": ["beta"], "metadata": { "tier": if i == 0 { "gold" } else { "free" } },
        "input": { "question": format!("Where is order {i}?") },
        "correlation": { "project": project, "thread_id": format!("thread-{}", i % 2),
                         "user_id": if i % 2 == 0 { "ann" } else { "bob" } }
    })
}

pub async fn post(app: &Router, path: &str, key: &str, body: &Value) -> (StatusCode, Value) {
    send(app, "POST", path, key, Body::from(body.to_string())).await
}

#[allow(dead_code)]
pub async fn put(app: &Router, path: &str, key: &str, body: &Value) -> (StatusCode, Value) {
    send(app, "PUT", path, key, Body::from(body.to_string())).await
}

#[allow(dead_code)]
pub async fn delete(app: &Router, path: &str, key: &str) -> (StatusCode, Value) {
    send(app, "DELETE", path, key, Body::empty()).await
}

#[allow(dead_code)]
pub async fn get(app: &Router, path: &str, key: &str) -> (StatusCode, Value) {
    send(app, "GET", path, key, Body::empty()).await
}

async fn send(
    app: &Router,
    method: &str,
    path: &str,
    key: &str,
    body: Body,
) -> (StatusCode, Value) {
    let req = Request::builder()
        .method(method)
        .uri(path)
        .header("authorization", format!("Bearer {key}"))
        .header("content-type", "application/json")
        .body(body)
        .expect("build the request");
    let res = app.clone().oneshot(req).await.expect("the router answered");
    let status = res.status();
    let bytes = res.into_body().collect().await.expect("read the body").to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}
