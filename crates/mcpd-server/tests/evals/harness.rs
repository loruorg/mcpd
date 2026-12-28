//! One daemon in process, and requests to it.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use mcpd_server::state::ProjectConfig;
use mcpd_server::{router, AppState, ServerConfig};
use mcpd_store::sqlite::SqliteStore;
use mcpd_store::Store;
use serde_json::{json, Value};
use std::sync::Arc;
use tower::ServiceExt;

/// A private database file per test, in a directory named from the pid and
/// the instant, because pids are recycled.
fn temp_db() -> std::path::PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    static STAMP: std::sync::OnceLock<u128> = std::sync::OnceLock::new();
    let stamp = STAMP.get_or_init(|| {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos())
    });
    let dir = std::env::temp_dir().join(format!("mcpd-evals-{}-{stamp}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create the test directory");
    dir.join(format!("{}.db", N.fetch_add(1, Ordering::Relaxed)))
}

pub struct Daemon {
    pub app: Router,
    pub state: Arc<AppState>,
}

/// A daemon that two teams share. Team `a` owns project `a` and has the keys
/// `a-read` and `a-write`; team `b` the same.
pub async fn daemon() -> Daemon {
    daemon_with(ServerConfig::default()).await
}

pub async fn daemon_with(config: ServerConfig) -> Daemon {
    let store = SqliteStore::open(temp_db(), 2).expect("open the store");
    store.migrate().await.expect("migrate the store");
    let keys = |team: &str| ProjectConfig {
        ingest_keys: vec![format!("{team}-ingest")],
        read_keys: vec![format!("{team}-read")],
        write_keys: vec![format!("{team}-write")],
        ..Default::default()
    };
    let projects = ["a", "b"].into_iter().map(|t| (t.to_owned(), keys(t))).collect();
    let config = ServerConfig { projects, ..config };
    let state = Arc::new(AppState::new(Arc::new(store) as Arc<dyn Store>, config));
    Daemon { app: router(Arc::clone(&state)), state }
}

impl Daemon {
    pub async fn call(
        &self,
        method: &str,
        uri: &str,
        key: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let mut b = Request::builder().method(method).uri(uri);
        if !key.is_empty() {
            b = b.header("authorization", format!("Bearer {key}"));
        }
        let req = match body {
            Some(v) => {
                let v = v.to_string();
                b.header("content-type", "application/json")
                    .header("content-length", v.len().to_string())
                    .body(Body::from(v))
            }
            None => b.body(Body::empty()),
        }
        .expect("build the request");
        let res = self.app.clone().oneshot(req).await.expect("the router answered");
        let status = res.status();
        let bytes = res.into_body().collect().await.expect("read the body").to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
    }

    /// A request that has to work, by team `a`.
    pub async fn ok(&self, method: &str, uri: &str, body: Option<Value>) -> Value {
        let key = if method == "GET" { "a-read" } else { "a-write" };
        let (status, v) = self.call(method, uri, key, body).await;
        assert_eq!(status, StatusCode::OK, "{method} {uri}: {v}");
        v
    }

    /// A request that has to be refused, by team `a`. Returns the message.
    pub async fn refused(
        &self,
        method: &str,
        uri: &str,
        body: Option<Value>,
        want: StatusCode,
    ) -> String {
        let key = if method == "GET" { "a-read" } else { "a-write" };
        let (status, v) = self.call(method, uri, key, body).await;
        assert_eq!(status, want, "{method} {uri}: {v}");
        v["message"].as_str().unwrap_or_default().to_owned()
    }

    /// Every route in `routes` answers the other team 403 and nobody 401.
    pub async fn closed_to_others(&self, routes: &[(&str, String, Option<Value>)]) {
        for (method, uri, body) in routes {
            let key = if *method == "GET" { "b-read" } else { "b-write" };
            let (status, v) = self.call(method, uri, key, body.clone()).await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{method} {uri} for team b: {v}");
            let (status, v) = self.call(method, uri, "", body.clone()).await;
            assert_eq!(status, StatusCode::UNAUTHORIZED, "{method} {uri} with no key: {v}");
            if *method != "GET" {
                let (status, v) = self.call(method, uri, "a-read", body.clone()).await;
                assert_eq!(status, StatusCode::FORBIDDEN, "{method} {uri} for a read key: {v}");
            }
        }
    }

    /// The audit rows of one action, newest first, as `result` values.
    pub async fn audited(&self, action: &str) -> Vec<String> {
        self.state
            .store
            .list_audit(&mcpd_store::AuditQuery {
                project: "a".into(),
                limit: 500,
                ..Default::default()
            })
            .await
            .expect("read the audit log")
            .into_iter()
            .filter(|e| e.action == action)
            .map(|e| e.result.as_str().to_owned())
            .collect()
    }

    /// A dataset in team `a`'s project, holding `items`.
    pub async fn dataset(&self, extra: Value, items: Value) -> String {
        let mut d = json!({
            "dataset_id": "", "name": "questions", "item_count": 0,
            "created_at": "2026-10-01T00:00:00Z", "correlation": { "project": "a" }
        });
        for (k, v) in extra.as_object().into_iter().flatten() {
            d[k] = v.clone();
        }
        let d = self.ok("POST", "/v1/api/datasets", Some(d)).await;
        let id = d["dataset_id"].as_str().expect("an id").to_owned();
        if items.as_array().is_some_and(|a| !a.is_empty()) {
            self.ok("POST", &format!("/v1/api/datasets/{id}/items"), Some(items)).await;
        }
        id
    }
}

/// A case as a client posts one.
pub fn case(id: &str, input: Value) -> Value {
    json!({ "item_id": id, "dataset_id": "", "input": input })
}
