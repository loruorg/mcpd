//! A project's own model: who sets it, where its key goes, and that the
//! project's judged scores come from it.

use axum::body::Body;
use axum::extract::State as Shared;
use axum::http::{HeaderMap, Request, StatusCode};
use axum::routing::post;
use axum::{Json, Router};
use http_body_util::BodyExt;
use mcpd_server::judge::JudgeConfig;
use mcpd_server::state::ProjectConfig;
use mcpd_server::{router, AppState, ServerConfig};
use mcpd_store::{ProjectDocumentKind, SqliteStore, Store};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

const ADMIN: &str = "admin-shop-0123456789";
const WRITE: &str = "write-shop-0123456789";
const TRACE: &str = "0af7651916cd43dd8448eb211c80319c";
const KEY: &str = "sk-the-projects-own-key";
const PATH: &str = "/v1/api/model-settings";

type Asked = Arc<Mutex<Vec<(String, Value)>>>;

/// An OpenAI-shaped endpoint that grades everything 0.8.
async fn model() -> (String, Asked) {
    let asked = Asked::default();
    let app = Router::new()
        .route(
            "/v1/chat/completions",
            post(|Shared(a): Shared<Asked>, h: HeaderMap, Json(b): Json<Value>| async move {
                let key = h.get("authorization").and_then(|v| v.to_str().ok()).unwrap_or("");
                a.lock().unwrap().push((key.to_owned(), b));
                Json(json!({
                    "choices": [{ "message": { "content": "{\"value\": 0.8, \"reason\": \"ok\"}" } }],
                    "usage": { "prompt_tokens": 10, "completion_tokens": 5, "total_tokens": 15 },
                }))
            }),
        )
        .with_state(Arc::clone(&asked));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/v1", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (url, asked)
}

async fn daemon(
    judge: Option<&str>,
    change: impl FnOnce(&mut ServerConfig),
) -> (Router, Arc<AppState>) {
    static N: AtomicU32 = AtomicU32::new(0);
    let stamp = time::OffsetDateTime::now_utc().unix_timestamp_nanos();
    let dir = std::env::temp_dir().join(format!("mcpd-model-{}-{stamp}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{}.db", N.fetch_add(1, Ordering::Relaxed)));
    let store: Arc<dyn Store> = Arc::new(SqliteStore::open(path, 2).unwrap());
    store.migrate().await.unwrap();
    let mut config = ServerConfig {
        secret_keys: vec!["0123456789abcdef0123456789abcdef".to_owned()],
        judge: judge.map(|endpoint| JudgeConfig {
            endpoint: endpoint.to_owned(),
            model: "the-daemons-model".to_owned(),
            api_key: "sk-the-daemons-key".to_owned(),
            criteria: Default::default(),
            timeout_seconds: 5,
        }),
        ..ServerConfig::default()
    };
    for (project, admin) in [("shop", ADMIN), ("bank", "admin-bank-0123456789")] {
        config.projects.insert(
            project.to_owned(),
            ProjectConfig {
                admin_keys: vec![admin.to_owned()],
                write_keys: vec![WRITE.replace("shop", project)],
                read_keys: vec![format!("read-{project}-0123456789")],
                ingest_keys: vec![format!("ingest-{project}-0123456789")],
                ..ProjectConfig::default()
            },
        );
    }
    change(&mut config);
    let state = Arc::new(AppState::new(store, config));
    let app = router(Arc::clone(&state));
    let at = "2026-12-01T00:00:00Z";
    for project in ["shop", "bank"] {
        let span = json!({
            "trace_id": TRACE, "span_id": "b7ad6b7169203331", "name": "a", "kind": "agent_run",
            "status": "ok", "start_time": at, "end_time": at, "is_root": true, "is_event": false,
            "received_at": at, "input": "What is due?", "output": "Nothing.",
            "correlation": { "project": project },
        });
        let key = format!("ingest-{project}-0123456789");
        let r = call(&app, "POST", "/v1/ingest", &key, Some(json!({ "spans": [span] }))).await;
        assert_eq!(r.0, StatusCode::OK, "{}", r.1);
    }
    (app, state)
}

async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    key: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let req = Request::builder()
        .method(method)
        .uri(uri)
        .header("authorization", format!("Bearer {key}"))
        .header("content-type", "application/json")
        .body(Body::from(body.map(|b| b.to_string()).unwrap_or_default()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

fn settings(url: &str) -> Value {
    json!({ "base_url": url, "model": "their-model", "api_key": KEY })
}

async fn score(app: &Router, project: &str) -> (StatusCode, Value) {
    let body = json!({ "project": project, "trace_ids": [TRACE], "scorers": ["answer_relevancy"] });
    call(app, "POST", "/v1/api/score", &WRITE.replace("shop", project), Some(body)).await
}

#[tokio::test]
async fn a_project_grades_with_its_own_model_and_the_others_with_the_daemons() {
    let (theirs, asked) = model().await;
    let (daemons, daemon_asked) = model().await;
    let (app, _) = daemon(Some(&daemons), |_| {}).await;
    let (_, before) = call(&app, "GET", PATH, ADMIN, None).await;
    assert_eq!((&before["source"], &before["base_url"]), (&json!("daemon"), &json!("127.0.0.1")));

    let (status, saved) = call(&app, "PUT", PATH, ADMIN, Some(settings(&theirs))).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!((&saved["source"], &saved["has_api_key"]), (&json!("project"), &json!(true)));

    let (status, r) = score(&app, "shop").await;
    assert_eq!(status, StatusCode::OK, "{r}");
    let (key, body) = asked.lock().unwrap().first().cloned().expect("their model was asked");
    assert_eq!(
        (key.as_str(), &body["model"]),
        ("Bearer sk-the-projects-own-key", &json!("their-model"))
    );
    assert!(daemon_asked.lock().unwrap().is_empty());
    let version = r["scores"][0]["scorer_version"].as_str().unwrap_or_default();
    assert!(version.ends_with(":their-model"), "the score names its judge: {r}");

    score(&app, "bank").await;
    assert_eq!(daemon_asked.lock().unwrap().len(), 1, "the other project keeps the daemon's");
    assert_eq!(asked.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn the_key_is_sealed_at_rest_never_returned_and_never_sent_to_a_new_host() {
    let (url, _) = model().await;
    let (app, state) = daemon(None, |_| {}).await;
    let (_, saved) = call(&app, "PUT", PATH, ADMIN, Some(settings(&url))).await;
    let (_, read) = call(&app, "GET", PATH, ADMIN, None).await;
    let kind = ProjectDocumentKind::ModelSettings;
    let stored = format!("{:?}", state.store.list_project_documents("shop", kind).await.unwrap());
    for text in [saved.to_string(), read.to_string(), stored] {
        assert!(!text.contains(KEY), "{text}");
    }

    let change = |base_url: &str, version: u32| json!({ "base_url": base_url, "model": "their-model", "version": version });
    let moved = change("http://elsewhere.example/v1", 1);
    let (status, body) = call(&app, "PUT", PATH, ADMIN, Some(moved)).await;
    assert_eq!((status, &body["field"]), (StatusCode::BAD_REQUEST, &json!("api_key")), "{body}");

    let (status, kept) = call(&app, "PUT", PATH, ADMIN, Some(change(&url, 1))).await;
    assert_eq!((status, &kept["has_api_key"]), (StatusCode::OK, &json!(true)));
    let (status, _) = call(&app, "PUT", PATH, ADMIN, Some(change(&url, 1))).await;
    assert_eq!(status, StatusCode::CONFLICT, "somebody changed it since version 1");
}

#[tokio::test]
async fn only_an_admin_of_the_project_changes_or_tests_it() {
    let (url, asked) = model().await;
    let (app, _) = daemon(None, |_| {}).await;
    for (method, path) in
        [("PUT", PATH.to_owned()), ("DELETE", PATH.to_owned()), ("POST", format!("{PATH}/test"))]
    {
        for key in [WRITE, "read-shop-0123456789"] {
            let (status, _) = call(&app, method, &path, key, Some(settings(&url))).await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{method} {path} with {key}");
        }
        let other = format!("{path}?project=bank");
        let (status, _) = call(&app, method, &other, ADMIN, Some(settings(&url))).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{method} {other}");
    }
    assert!(asked.lock().unwrap().is_empty());

    call(&app, "PUT", PATH, ADMIN, Some(settings(&url))).await;
    let (_, tested) = call(&app, "POST", &format!("{PATH}/test"), ADMIN, None).await;
    assert_eq!(tested["ok"], true, "{tested}");
    let (_, removed) = call(&app, "DELETE", PATH, ADMIN, None).await;
    assert_eq!(removed["deleted"], 1);
    assert_eq!(call(&app, "GET", PATH, ADMIN, None).await.1["source"], "none");
}

#[tokio::test]
async fn a_bad_setting_is_refused_by_name() {
    let (app, _) = daemon(None, |_| {}).await;
    for (body, field) in [
        (json!({ "base_url": "ftp://x", "model": "m" }), "base_url"),
        (json!({ "base_url": "https://a:b@x.example/v1", "model": "m" }), "base_url"),
        (json!({ "base_url": "https://x.example/v1/chat/completions", "model": "m" }), "base_url"),
        (json!({ "base_url": "https://x.example/v1", "model": " " }), "model"),
        (
            json!({ "base_url": "https://x.example/v1", "model": "m", "timeout_seconds": 301 }),
            "timeout_seconds",
        ),
    ] {
        let (status, r) = call(&app, "PUT", PATH, ADMIN, Some(body.clone())).await;
        assert_eq!((status, &r["field"]), (StatusCode::BAD_REQUEST, &json!(field)), "{body}: {r}");
    }
    let (app, _) = daemon(None, |c| c.secret_keys.clear()).await;
    let with_key = settings("https://x.example/v1");
    let (status, r) = call(&app, "PUT", PATH, ADMIN, Some(with_key)).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(r["message"].as_str().unwrap().contains("MCPD_SECRET_KEY"), "{r}");
}

/// The model is up on this machine and would answer. A daemon with accounts
/// must not reach it for a customer, when it is saved or when it is called.
#[tokio::test]
async fn a_hosted_daemon_never_calls_a_model_on_its_own_network() {
    let (url, asked) = model().await;
    let (app, _) = daemon(None, |c| c.signup = true).await;
    for u in [url.clone(), url.replace("http://", "https://"), "https://localhost/v1".to_owned()] {
        let (status, r) = call(&app, "PUT", PATH, ADMIN, Some(settings(&u))).await;
        assert_eq!(
            (status, &r["field"]),
            (StatusCode::BAD_REQUEST, &json!("base_url")),
            "{u}: {r}"
        );
    }
    assert!(asked.lock().unwrap().is_empty());
}
