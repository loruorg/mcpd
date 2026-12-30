//! `POST /mcp`: who may use it, and that a tool reaches what its key reaches.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use mcpd_server::state::ProjectConfig;
use mcpd_server::{router, AppState, ServerConfig};
use mcpd_store::{AuditQuery, SqliteStore, Store};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use tower::ServiceExt;

const READ: &str = "read-shop-0123456789";
const INGEST: &str = "ingest-shop-0123456789";
const TRACE: &str = "0af7651916cd43dd8448eb211c80319c";

fn temp_db() -> std::path::PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let stamp = time::OffsetDateTime::now_utc().unix_timestamp_nanos();
    let dir = std::env::temp_dir().join(format!("mcpd-mcp-{}-{stamp}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create the test directory");
    dir.join(format!("{}.db", N.fetch_add(1, Ordering::Relaxed)))
}

/// Two projects with keys of their own, and a run in each.
async fn app() -> (Router, Arc<dyn Store>) {
    let store: Arc<dyn Store> = Arc::new(SqliteStore::open(temp_db(), 2).expect("open"));
    store.migrate().await.expect("migrate");
    let keyed = |ingest: &str, read: &str| ProjectConfig {
        ingest_keys: vec![ingest.to_owned()],
        read_keys: vec![read.to_owned()],
        ..ProjectConfig::default()
    };
    let mut config = ServerConfig::default();
    config.projects.insert("shop".into(), keyed(INGEST, READ));
    config.projects.insert("bank".into(), keyed("ingest-bank-0123456789", "read-bank-0123456789"));
    let app = router(Arc::new(AppState::new(Arc::clone(&store), config)));
    let now = time::OffsetDateTime::now_utc();
    let at = now.format(&time::format_description::well_known::Rfc3339).unwrap();
    for (project, key, trace, name) in [
        ("shop", INGEST, TRACE, "refund_agent"),
        ("bank", "ingest-bank-0123456789", "1af7651916cd43dd8448eb211c80319c", "vault_agent"),
    ] {
        let span = json!({
            "trace_id": trace, "span_id": "b7ad6b7169203331", "name": name, "kind": "agent_run",
            "status": "ok", "start_time": at, "end_time": at, "is_root": true, "is_event": false,
            "received_at": at, "input": "a question", "correlation": { "project": project },
        });
        let res = send(&app, "/v1/ingest", Some(key), &json!({ "spans": [span] }), &[]).await;
        assert_eq!(res.0, StatusCode::OK, "{}", res.1);
    }
    (app, store)
}

async fn send(
    app: &Router,
    uri: &str,
    key: Option<&str>,
    body: &Value,
    headers: &[(&str, &str)],
) -> (StatusCode, Value, axum::http::HeaderMap) {
    let mut req = Request::builder()
        .method("POST")
        .uri(uri)
        .header("content-type", "application/json")
        .header("host", "mcpd.example");
    if let Some(k) = key {
        req = req.header("authorization", format!("Bearer {k}"));
    }
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    let res = app.clone().oneshot(req.body(Body::from(body.to_string())).unwrap()).await.unwrap();
    let (status, headers) = (res.status(), res.headers().clone());
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null), headers)
}

fn call(name: &str, args: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": { "name": name, "arguments": args } })
}

fn text(reply: &Value) -> &str {
    reply["result"]["content"][0]["text"].as_str().unwrap_or_else(|| panic!("no text: {reply}"))
}

#[tokio::test]
async fn a_read_key_finds_its_own_runs_without_naming_the_project() {
    let (app, store) = app().await;
    let (status, reply, _) =
        send(&app, "/mcp", Some(READ), &call("find_runs", json!({})), &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert!(text(&reply).contains("refund_agent"), "{reply}");
    assert!(!text(&reply).contains("vault_agent"), "{reply}");

    let (_, reply, _) =
        send(&app, "/mcp", Some(READ), &call("get_run", json!({ "trace_id": TRACE })), &[]).await;
    assert!(text(&reply).contains("a question"), "{reply}");
    let q = AuditQuery { project: "shop".into(), limit: 50, ..Default::default() };
    let rows = store.list_audit(&q).await.unwrap();
    assert!(
        rows.iter().any(|r| r.action == "get_trace" && r.resource.as_deref() == Some(TRACE)),
        "a payload read through a tool must be in the audit log: {rows:?}"
    );
}

#[tokio::test]
async fn a_tool_cannot_reach_another_project_by_any_argument() {
    let (app, _) = app().await;
    for args in [
        call("find_runs", json!({ "project": "bank" })),
        call("run_stats", json!({ "project": "bank" })),
        call("find_spans", json!({ "project": "bank" })),
        call("prompts", json!({ "project": "bank" })),
        call("get_run", json!({ "trace_id": format!("{TRACE}/../x?project=bank") })),
        call("get_run", json!({ "trace_id": "1af7651916cd43dd8448eb211c80319c" })),
    ] {
        let (_, reply, _) = send(&app, "/mcp", Some(READ), &args, &[]).await;
        assert_eq!(reply["result"]["isError"], true, "{args} answered {reply}");
        assert!(!reply.to_string().contains("vault_agent"), "{args} answered {reply}");
    }
}

#[tokio::test]
async fn no_key_and_a_key_that_may_not_read_are_refused_before_the_protocol() {
    let (app, _) = app().await;
    let ping = json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" });
    let (status, ..) = send(&app, "/mcp", Some(INGEST), &ping, &[]).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    for key in [None, Some("nonsense")] {
        let (status, _, headers) = send(&app, "/mcp", key, &ping, &[]).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{key:?}");
        assert!(headers.contains_key("www-authenticate"), "a client learns what to send");
    }
}

#[tokio::test]
async fn a_web_page_on_another_origin_is_refused() {
    let (app, _) = app().await;
    let ping = json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" });
    let ask = |origin: &'static str| {
        let (app, ping) = (app.clone(), ping.clone());
        async move { send(&app, "/mcp", Some(READ), &ping, &[("origin", origin)]).await.0 }
    };
    assert_eq!(ask("https://evil.example").await, StatusCode::FORBIDDEN);
    assert_eq!(ask("null").await, StatusCode::FORBIDDEN);
    assert_eq!(ask("https://mcpd.example").await, StatusCode::OK);
}

#[tokio::test]
async fn the_transport_answers_as_the_specification_says() {
    let (app, _) = app().await;
    let note = json!({ "jsonrpc": "2.0", "method": "notifications/initialized" });
    assert_eq!(send(&app, "/mcp", Some(READ), &note, &[]).await.0, StatusCode::ACCEPTED);
    let get = Request::builder().uri("/mcp").body(Body::empty()).unwrap();
    assert_eq!(app.clone().oneshot(get).await.unwrap().status(), StatusCode::METHOD_NOT_ALLOWED);
    let many: Vec<Value> =
        (0..21).map(|i| json!({ "jsonrpc": "2.0", "id": i, "method": "ping" })).collect();
    let (status, ..) = send(&app, "/mcp", Some(READ), &json!(many), &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn an_empty_search_names_the_other_projects_the_key_reads() {
    let store: Arc<dyn Store> = Arc::new(SqliteStore::open(temp_db(), 2).expect("open"));
    store.migrate().await.expect("migrate");
    // No keys, as on a laptop: the caller reads every project.
    let app = router(Arc::new(AppState::new(store, ServerConfig::default())));
    let now = time::OffsetDateTime::now_utc();
    let at = now.format(&time::format_description::well_known::Rfc3339).unwrap();
    let span = json!({
        "trace_id": TRACE, "span_id": "b7ad6b7169203331", "name": "refund_agent",
        "kind": "agent_run", "status": "ok", "start_time": at, "is_root": true,
        "is_event": false, "received_at": at, "correlation": { "project": "support" },
    });
    let sent = send(&app, "/v1/ingest", None, &json!({ "spans": [span] }), &[]).await;
    assert_eq!(sent.0, StatusCode::OK, "{}", sent.1);
    for (tool, args) in [("find_runs", json!({})), ("get_run", json!({ "trace_id": TRACE }))] {
        let call = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                           "params": { "name": tool, "arguments": args } });
        let (_, said, _) = send(&app, "/mcp", None, &call, &[]).await;
        let text = said["result"]["content"][0]["text"].as_str().expect("text");
        assert!(text.contains("Other projects with data: \"support\"."), "{tool}: {text}");
    }
}
