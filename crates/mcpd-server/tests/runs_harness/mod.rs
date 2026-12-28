//! The router over a real run store and a real signal store, and the calls the
//! run suites make to it. Every request goes through `mcpd_server::router`, so
//! the path, the extractors, the key scope, the project selector and the error
//! mapping are all under test.

#![allow(dead_code)]

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use mcpd_runs::{RunStore, SqliteRunStore};
use mcpd_server::{router, AppState, ServerConfig};
use mcpd_store::sqlite::SqliteStore;
use mcpd_store::Store;
use serde_json::{json, Value};
use std::sync::Arc;
use tower::ServiceExt;

pub const WRITE_KEY: &str = "write-key";
pub const READ_KEY: &str = "read-key";
pub const EXECUTE_KEY: &str = "execute-key";
pub const WORKER_KEY: &str = "worker-key";
pub const OTHER_WORKER_KEY: &str = "other-project-worker-key";
/// Reads and steers the project `other`, and nothing else.
pub const OTHER_READ_KEY: &str = "other-project-read-key";
pub const OTHER_EXECUTE_KEY: &str = "other-project-execute-key";

pub fn temp_dir() -> std::path::PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    static STAMP: std::sync::OnceLock<u128> = std::sync::OnceLock::new();
    let stamp = STAMP.get_or_init(|| {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos())
    });
    let dir = std::env::temp_dir().join(format!(
        "mcpd-runs-http-{}-{stamp}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).expect("create the test directory");
    dir
}

/// The router, its state, and the run store, over private files.
pub async fn app(config: ServerConfig) -> (Router, Arc<AppState>) {
    let dir = temp_dir();
    let store = SqliteStore::open(dir.join("signals.db"), 2).expect("open the store");
    store.migrate().await.expect("migrate the store");
    let runs = SqliteRunStore::open(dir.join("runs.db"), config.run_config).expect("open runs");
    runs.migrate().await.expect("migrate runs");
    let state = Arc::new(
        AppState::new(Arc::new(store) as Arc<dyn Store>, config)
            .with_run_store(Arc::new(runs) as Arc<dyn RunStore>),
    );
    (router(Arc::clone(&state)), state)
}

/// Every scope keyed separately, plus a second project whose worker key must
/// not reach the first project's leases.
pub fn keyed() -> ServerConfig {
    let mut projects = std::collections::BTreeMap::new();
    projects.insert(
        "other".to_owned(),
        mcpd_server::state::ProjectConfig {
            worker_keys: vec![OTHER_WORKER_KEY.to_owned()],
            read_keys: vec![OTHER_READ_KEY.to_owned()],
            execute_keys: vec![OTHER_EXECUTE_KEY.to_owned()],
            ..Default::default()
        },
    );
    ServerConfig {
        ingest_keys: vec!["ingest-key".to_owned()],
        read_keys: vec![READ_KEY.to_owned()],
        write_keys: vec![WRITE_KEY.to_owned()],
        admin_keys: vec!["admin-key".to_owned()],
        execute_keys: vec![EXECUTE_KEY.to_owned()],
        worker_keys: vec![WORKER_KEY.to_owned()],
        projects,
        ..ServerConfig::default()
    }
}

pub async fn call(
    app: &Router,
    method: &str,
    path: &str,
    key: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    call_with(app, method, path, key, body, &[]).await
}

pub async fn call_with(
    app: &Router,
    method: &str,
    path: &str,
    key: Option<&str>,
    body: Option<Value>,
    headers: &[(&str, &str)],
) -> (StatusCode, Value) {
    let mut req = Request::builder().method(method).uri(path);
    if let Some(k) = key {
        req = req.header("authorization", format!("Bearer {k}"));
    }
    for (name, value) in headers {
        req = req.header(*name, *value);
    }
    let req = match body {
        Some(b) => req.header("content-type", "application/json").body(Body::from(b.to_string())),
        None => req.body(Body::empty()),
    }
    .expect("build the request");
    let res = app.clone().oneshot(req).await.expect("route the request");
    let status = res.status();
    let bytes = res.into_body().collect().await.expect("read the body").to_bytes();
    let value = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| json!({ "raw": String::from_utf8_lossy(&bytes) }))
    };
    (status, value)
}

/// How many audit rows `action` left with `result`, in one project.
pub async fn audited(state: &AppState, project: &str, action: &str, result: &str) -> usize {
    let query = mcpd_store::AuditQuery {
        project: project.to_owned(),
        action: Some(action.to_owned()),
        from: None,
        to: None,
        limit: 100,
    };
    let rows = state.store.list_audit(&query).await.expect("audit");
    rows.iter().filter(|r| r.result.as_str() == result).count()
}
