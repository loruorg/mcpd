//! Open sign-up, driven through the real router.
//!
//! The property that matters most is the last group: two accounts on one
//! daemon, and every endpoint family tried with one account's credentials
//! against the other's project. A daemon that lets strangers sign up is only
//! safe if none of them can read, write, delete or run anything outside their
//! own project, so each family is named here rather than sampled.

use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use mcpd_runs::{RunStore, SqliteRunStore};
use mcpd_server::accounts::AccountStore;
use mcpd_server::{router, AppState, ServerConfig};
use mcpd_store::sqlite::SqliteStore;
use mcpd_store::Store;
use serde_json::{json, Value};
use std::net::SocketAddr;
use std::sync::Arc;
use tower::ServiceExt;

const PASSWORD: &str = "a long enough password";
const OPERATOR_KEY: &str = "operator-admin-key-for-tests";

fn temp_dir() -> std::path::PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    // The pid and a per-process stamp: a recycled pid alone would reopen a
    // previous run's files. See AGENTS.md.
    static STAMP: std::sync::OnceLock<u128> = std::sync::OnceLock::new();
    let stamp = STAMP.get_or_init(|| {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos())
    });
    let dir = std::env::temp_dir().join(format!(
        "mcpd-accounts-http-{}-{stamp}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).expect("create the test directory");
    dir
}

thread_local! {
    /// The mail the daemon of the current test sent. Each tokio test runs on a
    /// thread of its own, so two tests never read each other's mail.
    static OUTBOX: std::cell::RefCell<mcpd_server::mail::Outbox> =
        std::cell::RefCell::new(mcpd_server::mail::Outbox::default());
}

fn outbox() -> mcpd_server::mail::Outbox {
    OUTBOX.with(|o| o.borrow().clone())
}

fn signup_config() -> ServerConfig {
    let outbox = mcpd_server::mail::Outbox::default();
    OUTBOX.with(|o| *o.borrow_mut() = outbox.clone());
    let mut c = ServerConfig { signup: true, ..ServerConfig::default() };
    c.account_settings.mail = mcpd_server::mail::MailConfig::Memory(outbox);
    c
}

/// The token in the newest link of a kind mailed to `email`.
fn mailed_token(email: &str, kind: &str) -> String {
    let mail = outbox().last_to(email.trim()).unwrap_or_else(|| panic!("no mail to {email}"));
    let at = mail
        .body
        .find(&format!("#{kind}="))
        .unwrap_or_else(|| panic!("no {kind} link in {}", mail.body));
    mail.body[at + kind.len() + 2..].split_whitespace().next().expect("a token").to_owned()
}

/// The router over private files: signals, runs and accounts.
async fn app(config: ServerConfig) -> Router {
    router(state(config).await)
}

async fn state(config: ServerConfig) -> Arc<AppState> {
    let dir = temp_dir();
    let store = SqliteStore::open(dir.join("signals.db"), 2).expect("open the store");
    store.migrate().await.expect("migrate the store");
    let runs = SqliteRunStore::open(dir.join("runs.db"), config.run_config).expect("open runs");
    runs.migrate().await.expect("migrate runs");
    let accounts =
        AccountStore::open(dir.join("accounts.db").to_str().expect("a utf-8 path")).expect("open");
    let state = AppState::new(Arc::new(store) as Arc<dyn Store>, config)
        .with_run_store(Arc::new(runs) as Arc<dyn RunStore>)
        .with_account_store(Arc::new(accounts));
    Arc::new(state)
}

struct Reply {
    status: StatusCode,
    body: Value,
    headers: axum::http::HeaderMap,
}

#[derive(Default)]
struct Call<'a> {
    key: Option<&'a str>,
    body: Option<Value>,
    peer: Option<&'a str>,
    headers: Vec<(&'a str, &'a str)>,
}

async fn send(app: &Router, method: &str, path: &str, c: Call<'_>) -> Reply {
    let mut req = Request::builder().method(method).uri(path);
    if let Some(k) = c.key {
        req = req.header("authorization", format!("Bearer {k}"));
    }
    for (name, value) in &c.headers {
        req = req.header(*name, *value);
    }
    let mut req = match c.body {
        Some(b) => req.header("content-type", "application/json").body(Body::from(b.to_string())),
        None => req.body(Body::empty()),
    }
    .expect("build the request");
    if let Some(peer) = c.peer {
        let addr: SocketAddr = peer.parse().expect("a socket address");
        req.extensions_mut().insert(ConnectInfo(addr));
    }
    let res = app.clone().oneshot(req).await.expect("route the request");
    let status = res.status();
    let headers = res.headers().clone();
    let bytes = res.into_body().collect().await.expect("read the body").to_bytes();
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| json!({ "raw": String::from_utf8_lossy(&bytes) }))
    };
    Reply { status, body, headers }
}

async fn get(app: &Router, path: &str, key: Option<&str>) -> Reply {
    send(app, "GET", path, Call { key, ..Call::default() }).await
}

async fn post(app: &Router, path: &str, key: Option<&str>, body: Value) -> Reply {
    send(app, "POST", path, Call { key, body: Some(body), ..Call::default() }).await
}

async fn delete(app: &Router, path: &str, key: Option<&str>) -> Reply {
    send(app, "DELETE", path, Call { key, ..Call::default() }).await
}

/// A signed-up account: its session token and its project.
struct Who {
    token: String,
    project: String,
}

async fn signup_from(app: &Router, email: &str, peer: &str) -> Reply {
    send(
        app,
        "POST",
        "/v1/api/account/signup",
        Call {
            body: Some(json!({ "email": email, "password": PASSWORD })),
            peer: Some(peer),
            ..Call::default()
        },
    )
    .await
}

async fn signup(app: &Router, email: &str) -> Who {
    // A peer per account, so a test that makes several does not meet the
    // per-address limit, which has a test of its own.
    let peer = format!("192.0.2.{}:5000", email.len() + email.as_bytes()[0] as usize % 100);
    let r = signup_from(app, email, &peer).await;
    assert_eq!(r.status, StatusCode::OK, "sign-up failed: {}", r.body);
    let token = mailed_token(&email.trim().to_lowercase(), "verify");
    let r = post(app, "/v1/api/account/verify", None, json!({ "token": token })).await;
    assert_eq!(r.status, StatusCode::OK, "confirming failed: {}", r.body);
    Who {
        token: r.body["token"].as_str().expect("a token").to_owned(),
        project: r.body["project"].as_str().expect("a project").to_owned(),
    }
}

async fn mint(app: &Router, who: &Who, scope: &str) -> String {
    let r = post(app, "/v1/api/account/keys", Some(&who.token), json!({ "scope": scope })).await;
    assert_eq!(r.status, StatusCode::OK, "minting a {scope} key failed: {}", r.body);
    r.body["secret"].as_str().expect("a secret").to_owned()
}

fn span(trace_id: &str, project: &str) -> Value {
    json!({
        "trace_id": trace_id,
        "span_id": "0123456789abcdef",
        "name": "checkout",
        "kind": "agent_run",
        "status": "ok",
        "start_time": "2026-01-01T00:00:00Z",
        "end_time": "2026-01-01T00:00:01Z",
        "is_root": true,
        "is_event": false,
        "correlation": { "project": project, "user_id": "user-1" },
        "received_at": "2026-01-01T00:00:01Z"
    })
}

fn definition() -> Value {
    json!({
        "id": "one_step",
        "kind": "workflow",
        "body": {
            "limits": { "max_steps": 5, "run_timeout_ms": 600000 },
            "steps": [ { "kind": "task", "id": "only", "input": {} } ],
            "output": {}
        }
    })
}

const TRACE_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

// ------------------------------------------------------ sign-up off ---

#[tokio::test]
async fn without_signup_the_account_doors_are_404_and_nothing_else_changes() {
    let app = app(ServerConfig::default()).await;
    // The laptop path: no keys configured, so reading and writing are open.
    assert_eq!(get(&app, "/v1/api/traces", None).await.status, StatusCode::OK);
    let r = post(&app, "/v1/ingest", None, json!({ "spans": [span(TRACE_A, "default")] })).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert_eq!(r.body["accepted"], json!(1));
    for (method, path) in [
        ("POST", "/v1/api/account/signup"),
        ("POST", "/v1/api/account/signup/agent"),
        ("POST", "/v1/api/account/login"),
        ("POST", "/v1/api/account/logout"),
        ("GET", "/v1/api/account"),
        ("GET", "/v1/api/account/keys"),
        ("POST", "/v1/api/account/keys"),
        ("DELETE", "/v1/api/account/keys/key_x"),
    ] {
        let body = Some(json!({ "email": "a@example.com", "password": PASSWORD, "scope": "read" }));
        let r = send(&app, method, path, Call { body, ..Call::default() }).await;
        assert_eq!(r.status, StatusCode::NOT_FOUND, "{method} {path}: {}", r.body);
    }
    // The health probe says nothing about sign-up, not even `false`.
    let health = get(&app, "/healthz", None).await;
    assert!(health.body.get("signup").is_none(), "{}", health.body);
}

// ---------------------------------------------------- sign-up, log-in ---

#[tokio::test]
async fn signup_creates_an_account_with_its_own_project_and_logs_it_in() {
    let app = app(signup_config()).await;
    let health = get(&app, "/healthz", None).await;
    assert_eq!(health.body["signup"], json!(true));

    let a = signup(&app, " Ana@Example.com ").await;
    assert!(a.project.starts_with("prj_"), "{}", a.project);
    assert!(a.token.starts_with("mcpds_"));
    let me = get(&app, "/v1/api/account", Some(&a.token)).await;
    assert_eq!(me.status, StatusCode::OK, "{}", me.body);
    assert_eq!(me.body["email"], json!("ana@example.com"));
    assert_eq!(me.body["project"], json!(a.project));

    let b = signup(&app, "bo@example.com").await;
    assert_ne!(a.project, b.project, "two accounts were given one project");
}

#[tokio::test]
async fn without_verification_a_new_account_logs_in_at_once_with_no_mail() {
    let mut config = ServerConfig { signup: true, ..ServerConfig::default() };
    config.account_settings.mail = mcpd_server::mail::MailConfig::Refuse;
    config.account_settings.skip_email_verification = true;
    let app = app(config).await;
    let r = signup_from(&app, "cy@example.com", "192.0.2.50:5000").await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let login = post(
        &app,
        "/v1/api/account/login",
        None,
        json!({ "email": "cy@example.com", "password": "a long enough password" }),
    )
    .await;
    assert_eq!(login.status, StatusCode::OK, "{}", login.body);
    assert!(login.body["token"].as_str().is_some_and(|t| t.starts_with("mcpds_")));
    // A taken address gets the same answer and no second account.
    let again = signup_from(&app, "cy@example.com", "192.0.2.51:5000").await;
    assert_eq!(again.status, StatusCode::OK);
    assert_eq!(again.body["message"], r.body["message"]);
}

#[tokio::test]
async fn signup_refuses_a_bad_email_a_short_password_and_a_taken_email() {
    let app = app(signup_config()).await;
    let r = post(
        &app,
        "/v1/api/account/signup",
        None,
        json!({ "email": "not-an-email", "password": PASSWORD }),
    )
    .await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
    assert_eq!(r.body["field"], json!("email"));
    let r = post(
        &app,
        "/v1/api/account/signup",
        None,
        json!({ "email": "a@example.com", "password": "123456789" }),
    )
    .await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
    assert_eq!(r.body["field"], json!("password"));

    signup(&app, "a@example.com").await;
    let fresh = signup_from(&app, "fresh@example.com", "198.51.100.9:1").await;
    let taken = signup_from(&app, "A@EXAMPLE.COM", "198.51.100.9:1").await;
    // The same answer either way, so sign-up does not say which addresses
    // have accounts. The difference is in a mail only the owner reads.
    assert_eq!(taken.status, StatusCode::OK, "{}", taken.body);
    assert_eq!(
        taken.body["message"].as_str().unwrap().replace("a@example.com", "X"),
        fresh.body["message"].as_str().unwrap().replace("fresh@example.com", "X"),
    );
    let mail = outbox().last_to("a@example.com").unwrap();
    assert!(mail.body.contains("already has an account"), "{}", mail.body);
    assert!(!mail.body.contains("#verify="), "a taken address was sent a working link");
}

#[tokio::test]
async fn login_gives_one_answer_for_a_wrong_password_and_an_unknown_email() {
    let app = app(signup_config()).await;
    signup(&app, "ana@example.com").await;

    let wrong = post(
        &app,
        "/v1/api/account/login",
        None,
        json!({ "email": "ana@example.com", "password": "not the password" }),
    )
    .await;
    let unknown = post(
        &app,
        "/v1/api/account/login",
        None,
        json!({ "email": "nobody@example.com", "password": PASSWORD }),
    )
    .await;
    assert_eq!(wrong.status, StatusCode::UNAUTHORIZED);
    assert_eq!(wrong.body, unknown.body, "the two failures are distinguishable");
    assert_eq!(unknown.status, StatusCode::UNAUTHORIZED);

    let ok = post(
        &app,
        "/v1/api/account/login",
        None,
        json!({ "email": "ANA@example.com", "password": PASSWORD }),
    )
    .await;
    assert_eq!(ok.status, StatusCode::OK, "{}", ok.body);
    let token = ok.body["token"].as_str().expect("a token").to_owned();
    assert_eq!(get(&app, "/v1/api/account", Some(&token)).await.status, StatusCode::OK);
}

#[tokio::test]
async fn logout_ends_that_session_and_leaves_the_others_and_the_keys() {
    let app = app(signup_config()).await;
    let a = signup(&app, "ana@example.com").await;
    let key = mint(&app, &a, "read").await;
    let second = post(
        &app,
        "/v1/api/account/login",
        None,
        json!({ "email": "ana@example.com", "password": PASSWORD }),
    )
    .await
    .body["token"]
        .as_str()
        .expect("a token")
        .to_owned();

    let r = post(&app, "/v1/api/account/logout", Some(&a.token), json!({})).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert_eq!(r.body["deleted"], json!(1));
    assert_eq!(get(&app, "/v1/api/account", Some(&a.token)).await.status, StatusCode::UNAUTHORIZED);
    assert_eq!(get(&app, "/v1/api/account", Some(&second)).await.status, StatusCode::OK);
    let read = get(&app, &format!("/v1/api/traces?project={}", a.project), Some(&key)).await;
    assert_eq!(read.status, StatusCode::OK, "{}", read.body);
}

// ------------------------------------------------------- rate limits ---

#[tokio::test]
async fn signup_is_limited_per_client_address() {
    let app = app(signup_config()).await;
    for i in 0..mcpd_server::accounts::SIGNUPS_PER_HOUR {
        let r = signup_from(&app, &format!("user{i}@example.com"), "203.0.113.7:4000").await;
        assert_eq!(r.status, StatusCode::OK, "sign-up {i} failed: {}", r.body);
    }
    let r = signup_from(&app, "one-more@example.com", "203.0.113.7:4001").await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS, "{}", r.body);
    assert_eq!(r.body["error"], json!("rate_limited"));
    let wait: u64 = r.headers["retry-after"].to_str().unwrap().parse().unwrap();
    assert!(wait >= 1);
    // Another address is not affected.
    let r = signup_from(&app, "one-more@example.com", "203.0.113.8:4000").await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
}

#[tokio::test]
async fn failed_logins_are_limited_per_email_from_any_address() {
    let app = app(signup_config()).await;
    signup(&app, "ana@example.com").await;
    let attempt = |peer: String, password: &'static str| {
        let app = app.clone();
        async move {
            send(
                &app,
                "POST",
                "/v1/api/account/login",
                Call {
                    body: Some(json!({ "email": "ana@example.com", "password": password })),
                    peer: Some(&peer),
                    ..Call::default()
                },
            )
            .await
        }
    };
    for i in 0..mcpd_server::accounts::FAILED_LOGINS_PER_EMAIL {
        let r = attempt(format!("198.51.100.{i}:1"), "wrong password").await;
        assert_eq!(r.status, StatusCode::UNAUTHORIZED, "attempt {i}: {}", r.body);
    }
    // The right password, from a fresh address, is still refused for now.
    let r = attempt("198.51.100.200:1".to_owned(), PASSWORD).await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS, "{}", r.body);
}

#[tokio::test]
async fn logins_are_limited_per_client_address() {
    let app = app(signup_config()).await;
    for i in 0..mcpd_server::accounts::LOGINS_PER_QUARTER_HOUR {
        // Unknown emails, so the per-email limit is not what stops it.
        let r = send(
            &app,
            "POST",
            "/v1/api/account/login",
            Call {
                body: Some(json!({ "email": format!("u{i}@example.com"), "password": PASSWORD })),
                peer: Some("203.0.113.50:1"),
                ..Call::default()
            },
        )
        .await;
        assert_eq!(r.status, StatusCode::UNAUTHORIZED, "{}", r.body);
    }
    let r = send(
        &app,
        "POST",
        "/v1/api/account/login",
        Call {
            body: Some(json!({ "email": "last@example.com", "password": PASSWORD })),
            peer: Some("203.0.113.50:2"),
            ..Call::default()
        },
    )
    .await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS, "{}", r.body);
}

#[tokio::test]
async fn the_client_address_header_is_believed_only_from_a_trusted_proxy() {
    let config = ServerConfig {
        client_ip: mcpd_server::identity::ClientIp::new(
            Some("cf-connecting-ip"),
            &["10.0.0.0/8".to_owned()],
        )
        .expect("a valid configuration"),
        ..signup_config()
    };
    let app = app(config).await;
    let from = |peer: &'static str, client: &'static str, n: u32| {
        let app = app.clone();
        async move {
            send(
                &app,
                "POST",
                "/v1/api/account/signup",
                Call {
                    body: Some(
                        json!({ "email": format!("x{n}@example.com"), "password": PASSWORD }),
                    ),
                    peer: Some(peer),
                    headers: vec![("cf-connecting-ip", client)],
                    ..Call::default()
                },
            )
            .await
            .status
        }
    };
    // Through the proxy: the limit counts the client the header names.
    let mut n = 0;
    for _ in 0..mcpd_server::accounts::SIGNUPS_PER_HOUR {
        n += 1;
        assert_eq!(from("10.1.2.3:1", "192.0.2.1", n).await, StatusCode::OK);
    }
    n += 1;
    assert_eq!(from("10.1.2.3:1", "192.0.2.1", n).await, StatusCode::TOO_MANY_REQUESTS);
    n += 1;
    assert_eq!(from("10.1.2.3:1", "192.0.2.2", n).await, StatusCode::OK, "another client");

    // Not through the proxy: the header is ignored and the peer is counted, so
    // changing it on every request does not escape the limit.
    for i in 0..mcpd_server::accounts::SIGNUPS_PER_HOUR {
        n += 1;
        let client = if i % 2 == 0 { "192.0.2.10" } else { "192.0.2.11" };
        assert_eq!(from("198.51.100.1:1", client, n).await, StatusCode::OK);
    }
    n += 1;
    assert_eq!(from("198.51.100.1:1", "192.0.2.12", n).await, StatusCode::TOO_MANY_REQUESTS);
}

// --------------------------------------------------------- credentials ---

#[tokio::test]
async fn with_signup_a_request_with_no_key_is_refused_even_with_no_keys_configured() {
    let app = app(signup_config()).await;
    for path in ["/v1/api/traces", "/v1/api/projects", "/v1/api/runs", "/v1/api/audit"] {
        assert_eq!(get(&app, path, None).await.status, StatusCode::UNAUTHORIZED, "{path}");
    }
    let r = post(&app, "/v1/ingest", None, json!({ "spans": [span(TRACE_A, "default")] })).await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    let r = send(
        &app,
        "POST",
        "/v1/traces",
        Call { body: Some(json!({ "resourceSpans": [] })), ..Call::default() },
    )
    .await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        post(&app, "/v1/api/runs", None, json!({ "definition_id": "x" })).await.status,
        StatusCode::UNAUTHORIZED
    );
    // The three doors that must stay open.
    assert_eq!(get(&app, "/healthz", None).await.status, StatusCode::OK);
    assert_eq!(get(&app, "/readyz", None).await.status, StatusCode::OK);
    assert_eq!(get(&app, "/metrics", None).await.status, StatusCode::OK);
    // A made-up key is not a credential either.
    assert_eq!(
        get(&app, "/v1/api/traces", Some("mcpdk_made_up")).await.status,
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn an_account_key_grants_its_one_scope_and_cannot_manage_the_account() {
    let app = app(signup_config()).await;
    let a = signup(&app, "ana@example.com").await;
    let traces = format!("/v1/api/traces?project={}", a.project);
    let ingest = mint(&app, &a, "ingest").await;
    let read = mint(&app, &a, "read").await;
    let admin = mint(&app, &a, "admin").await;

    let batch = json!({ "spans": [span(TRACE_A, &a.project)] });
    assert_eq!(post(&app, "/v1/ingest", Some(&ingest), batch.clone()).await.status, StatusCode::OK);
    assert_eq!(get(&app, &traces, Some(&ingest)).await.status, StatusCode::FORBIDDEN);
    assert_eq!(get(&app, &traces, Some(&read)).await.status, StatusCode::OK);
    assert_eq!(post(&app, "/v1/ingest", Some(&read), batch).await.status, StatusCode::FORBIDDEN);
    let del = format!("/v1/api/traces/{TRACE_A}?project={}", a.project);
    assert_eq!(delete(&app, &del, Some(&read)).await.status, StatusCode::FORBIDDEN);
    assert_eq!(delete(&app, &del, Some(&admin)).await.status, StatusCode::OK);

    // No API key, of any scope, reaches the account endpoints.
    for key in [&ingest, &read, &admin] {
        assert_eq!(
            get(&app, "/v1/api/account/keys", Some(key)).await.status,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            post(&app, "/v1/api/account/keys", Some(key), json!({ "scope": "admin" })).await.status,
            StatusCode::FORBIDDEN
        );
    }
}

#[tokio::test]
async fn keys_are_listed_without_secrets_and_a_revoked_key_stops_working() {
    let app = app(signup_config()).await;
    let a = signup(&app, "ana@example.com").await;
    let r = post(
        &app,
        "/v1/api/account/keys",
        Some(&a.token),
        json!({ "scope": "read", "name": "dashboards" }),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let secret = r.body["secret"].as_str().unwrap().to_owned();
    let id = r.body["key"]["id"].as_str().unwrap().to_owned();
    assert!(secret.starts_with(r.body["key"]["prefix"].as_str().unwrap()));

    let list = get(&app, "/v1/api/account/keys", Some(&a.token)).await;
    assert_eq!(list.status, StatusCode::OK);
    assert_eq!(list.body.as_array().unwrap().len(), 1);
    assert_eq!(list.body[0]["name"], json!("dashboards"));
    assert_eq!(list.body[0]["scope"], json!("read"));
    assert!(!list.body.to_string().contains(&secret), "a listing carried the secret");

    let traces = format!("/v1/api/traces?project={}", a.project);
    assert_eq!(get(&app, &traces, Some(&secret)).await.status, StatusCode::OK);
    let r = delete(&app, &format!("/v1/api/account/keys/{id}"), Some(&a.token)).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert_eq!(get(&app, &traces, Some(&secret)).await.status, StatusCode::UNAUTHORIZED);
    let r = delete(&app, &format!("/v1/api/account/keys/{id}"), Some(&a.token)).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = post(&app, "/v1/api/account/keys", Some(&a.token), json!({ "scope": "root" })).await;
    assert!(r.status.is_client_error(), "an unknown scope was accepted: {}", r.body);
}

#[tokio::test]
async fn an_account_key_writes_into_its_own_project_whatever_the_payload_names() {
    let app = app(signup_config()).await;
    let a = signup(&app, "ana@example.com").await;
    let b = signup(&app, "bo@example.com").await;
    let ingest = mint(&app, &a, "ingest").await;

    // One span naming the default project and one naming B's.
    let batch = json!({ "spans": [
        span("11111111111111111111111111111111", "default"),
        span("22222222222222222222222222222222", &b.project),
    ] });
    let r = post(&app, "/v1/ingest", Some(&ingest), batch).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert_eq!(r.body["accepted"], json!(2), "{}", r.body);

    let mine = get(&app, &format!("/v1/api/traces?project={}", a.project), Some(&a.token)).await;
    assert_eq!(mine.body["traces"].as_array().unwrap().len(), 2, "{}", mine.body);
    let theirs = get(&app, &format!("/v1/api/traces?project={}", b.project), Some(&b.token)).await;
    assert_eq!(theirs.body["traces"].as_array().unwrap().len(), 0, "{}", theirs.body);

    // An idempotency key A used does not make B's batch with the same key a
    // replay.
    let key = "shared-idempotency-key";
    let a_batch =
        json!({ "ingest_key": key, "spans": [span("33333333333333333333333333333333", "x")] });
    assert_eq!(post(&app, "/v1/ingest", Some(&ingest), a_batch).await.body["accepted"], json!(1));
    let b_ingest = mint(&app, &b, "ingest").await;
    let b_batch =
        json!({ "ingest_key": key, "spans": [span("44444444444444444444444444444444", "x")] });
    let r = post(&app, "/v1/ingest", Some(&b_ingest), b_batch).await;
    assert_eq!(r.body["accepted"], json!(1), "B's batch was taken for A's replay: {}", r.body);
}

#[tokio::test]
async fn a_configured_key_keeps_its_reach_beside_accounts() {
    let config = ServerConfig { admin_keys: vec![OPERATOR_KEY.to_owned()], ..signup_config() };
    let app = app(config).await;
    let a = signup(&app, "ana@example.com").await;
    let ingest = mint(&app, &a, "ingest").await;
    post(&app, "/v1/ingest", Some(&ingest), json!({ "spans": [span(TRACE_A, &a.project)] })).await;
    let r = delete(
        &app,
        &format!("/v1/api/traces/{TRACE_A}?project={}", a.project),
        Some(OPERATOR_KEY),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    // And it is not an account, so it cannot manage one.
    assert_eq!(
        get(&app, "/v1/api/account", Some(OPERATOR_KEY)).await.status,
        StatusCode::FORBIDDEN
    );
}

#[tokio::test]
async fn a_browser_on_an_allowed_origin_can_preflight_the_account_doors() {
    let config =
        ServerConfig { cors_origins: vec!["https://mcpd.sh".to_owned()], ..signup_config() };
    let app = app(config).await;
    for path in ["/v1/api/account/login", "/v1/api/account/keys/key_1", "/v1/api/traces"] {
        let r = send(
            &app,
            "OPTIONS",
            path,
            Call {
                headers: vec![
                    ("origin", "https://mcpd.sh"),
                    ("access-control-request-method", "DELETE"),
                    ("access-control-request-headers", "authorization,content-type"),
                ],
                ..Call::default()
            },
        )
        .await;
        assert!(r.status.is_success(), "{path}: {}", r.status);
        assert_eq!(r.headers["access-control-allow-origin"], "https://mcpd.sh", "{path}");
        let allowed = r.headers["access-control-allow-headers"].to_str().unwrap().to_lowercase();
        assert!(allowed.contains("authorization"), "{path}: {allowed}");
    }
}

// ---------------------------------------------------------- isolation ---

/// Two accounts, with A holding a run, a trace, a dataset and a definition.
async fn two_tenants() -> (Router, Who, Who, String) {
    let app = app(signup_config()).await;
    let a = signup(&app, "ana@example.com").await;
    let b = signup(&app, "bo@example.com").await;
    let r =
        post(&app, "/v1/ingest", Some(&a.token), json!({ "spans": [span(TRACE_A, "x")] })).await;
    assert_eq!(r.body["accepted"], json!(1), "{}", r.body);
    let r = post(
        &app,
        "/v1/api/datasets",
        Some(&a.token),
        json!({ "dataset_id": "a-cases", "name": "cases", "item_count": 0,
                "created_at": "2026-01-01T00:00:00Z",
                "correlation": { "project": a.project } }),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let r = post(&app, "/v1/api/definitions", Some(&a.token), definition()).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let r =
        post(&app, "/v1/api/runs", Some(&a.token), json!({ "definition_id": "one_step" })).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let run_id = r.body["run_id"].as_str().unwrap().to_owned();
    (app, a, b, run_id)
}

#[tokio::test]
async fn a_read_that_names_no_project_means_the_accounts_own() {
    let (app, a, b, _) = two_tenants().await;
    let mine = get(&app, "/v1/api/traces", Some(&a.token)).await;
    assert_eq!(mine.status, StatusCode::OK, "{}", mine.body);
    assert_eq!(mine.body["traces"].as_array().unwrap().len(), 1, "{}", mine.body);
    let one = get(&app, &format!("/v1/api/traces/{TRACE_A}"), Some(&a.token)).await;
    assert_eq!(one.status, StatusCode::OK, "{}", one.body);

    // B's unnamed read is B's project, so A's trace is not in it.
    let theirs = get(&app, "/v1/api/traces", Some(&b.token)).await;
    assert_eq!(theirs.body["traces"].as_array().unwrap().len(), 0, "{}", theirs.body);
    let r = get(&app, &format!("/v1/api/traces/{TRACE_A}"), Some(&b.token)).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND, "{}", r.body);
}

#[tokio::test]
async fn an_account_cannot_read_another_accounts_project() {
    let (app, a, b, _) = two_tenants().await;
    let p = &a.project;
    let reads = [
        format!("/v1/api/traces?project={p}"),
        format!("/v1/api/traces/{TRACE_A}?project={p}"),
        format!("/v1/api/traces/{TRACE_A}/aspects?project={p}"),
        format!("/v1/api/spans?project={p}"),
        format!("/v1/api/logs?project={p}"),
        format!("/v1/api/metrics?project={p}&name=x"),
        format!("/v1/api/scores?project={p}"),
        format!("/v1/api/feedback?project={p}&trace_id={TRACE_A}"),
        format!("/v1/api/analytics/summary?project={p}"),
        format!("/v1/api/analytics/cost?project={p}"),
        format!("/v1/api/discovery?project={p}&facet=environment"),
        format!("/v1/api/deltas?project={p}&signal=traces"),
        format!("/v1/api/experiments/compare?project={p}&baseline=x&candidate=y"),
        format!("/v1/api/datasets?project={p}"),
        "/v1/api/datasets/a-cases/items".to_owned(),
        format!("/v1/api/experiments?project={p}"),
        format!("/v1/api/aspects?project={p}"),
        format!("/v1/api/aspects/entities?project={p}&aspect=outcome"),
        format!("/v1/api/aspects/progress?project={p}"),
        format!("/v1/api/themes/snapshots?project={p}&aspect=outcome"),
        format!("/v1/api/themes/flow?project={p}&aspect=outcome"),
        format!("/v1/api/themes/t1?project={p}"),
        format!("/v1/api/themes/t1/examples?project={p}"),
        format!("/v1/api/themes/t1/history?project={p}"),
        format!("/v1/api/audit?project={p}"),
        format!("/v1/api/definitions?project={p}"),
        format!("/v1/api/definitions/one_step?project={p}"),
        format!("/v1/api/runs?project={p}"),
    ];
    // B's session holds every scope on B's project, and none of these is in it.
    let b_read = mint(&app, &b, "read").await;
    for path in &reads {
        for key in [&b.token, &b_read] {
            let r = get(&app, path, Some(key)).await;
            assert!(
                r.status == StatusCode::FORBIDDEN || r.status == StatusCode::NOT_FOUND,
                "B reached A's project at {path}: {} {}",
                r.status,
                r.body
            );
            assert!(!r.body.to_string().contains(TRACE_A), "B read A's trace id at {path}");
        }
    }
    // The project list names B's project and never A's.
    let r = get(&app, "/v1/api/projects", Some(&b.token)).await;
    assert!(!r.body.to_string().contains(p.as_str()), "{}", r.body);
    // And A can read its own, so the refusals above are about B, not the paths.
    let r = get(&app, &format!("/v1/api/traces/{TRACE_A}?project={p}"), Some(&a.token)).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
}

#[tokio::test]
async fn an_account_cannot_write_or_delete_in_another_accounts_project() {
    let (app, a, b, _) = two_tenants().await;
    let p = &a.project;
    let corr = json!({ "project": p, "trace_id": TRACE_A });
    let writes = [
        (
            "POST",
            "/v1/api/scores".to_owned(),
            json!({ "score_id": "s1", "scorer_id": "q",
            "trace_id": TRACE_A, "value": 1.0, "source": "manual",
            "timestamp": "2026-01-01T00:00:00Z", "correlation": corr }),
        ),
        (
            "POST",
            "/v1/api/feedback".to_owned(),
            json!({ "feedback_id": "f1", "kind": "thumbs",
            "trace_id": TRACE_A, "value": 1, "timestamp": "2026-01-01T00:00:00Z",
            "correlation": corr }),
        ),
        (
            "POST",
            "/v1/api/datasets".to_owned(),
            json!({ "dataset_id": "b-into-a", "name": "x",
            "item_count": 0, "created_at": "2026-01-01T00:00:00Z",
            "correlation": { "project": p } }),
        ),
        (
            "POST",
            "/v1/api/datasets/a-cases/items".to_owned(),
            json!([{ "item_id": "i1", "dataset_id": "a-cases", "input": {} }]),
        ),
        (
            "POST",
            format!("/v1/api/datasets/a-cases/capture?project={p}"),
            json!({ "trace_ids": [TRACE_A], "use_output_as_expected": false }),
        ),
        (
            "POST",
            "/v1/api/score".to_owned(),
            json!({ "project": p, "trace_ids": [TRACE_A],
            "scorers": ["latency"], "dry_run": false }),
        ),
        ("POST", format!("/v1/api/definitions?project={p}"), definition()),
        ("DELETE", format!("/v1/api/traces/{TRACE_A}?project={p}"), Value::Null),
        ("DELETE", format!("/v1/api/subjects/user-1?project={p}"), Value::Null),
    ];
    for (method, path, body) in writes {
        let body = (!body.is_null()).then_some(body);
        let r =
            send(&app, method, &path, Call { key: Some(&b.token), body, ..Call::default() }).await;
        assert!(
            r.status == StatusCode::FORBIDDEN
                || r.status == StatusCode::NOT_FOUND
                || r.status == StatusCode::BAD_REQUEST,
            "B wrote into A's project at {method} {path}: {} {}",
            r.status,
            r.body
        );
    }
    // A's trace is still there, whole.
    let r = get(&app, &format!("/v1/api/traces/{TRACE_A}?project={p}"), Some(&a.token)).await;
    assert_eq!(r.status, StatusCode::OK, "B's attempts removed A's trace: {}", r.body);
    // A dataset B tried to create in A's project does not exist there.
    let r = get(&app, &format!("/v1/api/datasets?project={p}"), Some(&a.token)).await;
    assert!(!r.body.to_string().contains("b-into-a"), "{}", r.body);
}

#[tokio::test]
async fn an_account_cannot_see_steer_or_work_another_accounts_runs() {
    let (app, a, b, run_id) = two_tenants().await;
    let p = &a.project;
    for path in [
        format!("/v1/api/runs/{run_id}"),
        format!("/v1/api/runs/{run_id}/events"),
        format!("/v1/api/runs/{run_id}/cause?step=only"),
    ] {
        let r = get(&app, &path, Some(&b.token)).await;
        assert_eq!(r.status, StatusCode::FORBIDDEN, "{path}: {}", r.body);
    }
    for (path, body) in [
        (format!("/v1/api/runs/{run_id}/cancel"), json!({})),
        (format!("/v1/api/runs/{run_id}/signal"), json!({ "event": "go", "payload": {} })),
        ("/v1/api/runs".to_owned(), json!({ "definition_id": "one_step", "project": p })),
        ("/v1/api/events".to_owned(), json!({ "event": "approved", "key": "k", "project": p })),
        (
            "/v1/api/workers/register".to_owned(),
            json!({ "worker_id": "w", "project": p,
            "definitions": [] }),
        ),
        (
            "/v1/api/steps/claim".to_owned(),
            json!({ "worker_id": "w", "max": 1, "wait_ms": 0,
            "project": p }),
        ),
    ] {
        let r = post(&app, &path, Some(&b.token), body).await;
        assert!(
            r.status == StatusCode::FORBIDDEN || r.status == StatusCode::BAD_REQUEST,
            "B steered A's runs at {path}: {} {}",
            r.status,
            r.body
        );
    }
    // A claim with no project is B's own project, so A's step is not offered,
    // even when B names A's run.
    let b_worker = mint(&app, &b, "worker").await;
    let r = post(
        &app,
        "/v1/api/steps/claim",
        Some(&b_worker),
        json!({ "worker_id": "w", "max": 1, "wait_ms": 0, "run_id": run_id }),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert_eq!(r.body["leases"], json!([]), "B was leased A's step: {}", r.body);
    // B's list of runs is B's.
    let r = get(&app, "/v1/api/runs", Some(&b.token)).await;
    assert!(!r.body.to_string().contains(&run_id), "{}", r.body);

    // A's worker gets the step, and B cannot touch the lease by its id.
    let a_worker = mint(&app, &a, "worker").await;
    let r = post(
        &app,
        "/v1/api/steps/claim",
        Some(&a_worker),
        json!({ "worker_id": "w", "max": 1, "wait_ms": 0 }),
    )
    .await;
    let lease = r.body["leases"][0]["lease_id"].as_str().expect("A's lease").to_owned();
    for step in ["started", "heartbeat", "complete", "fail"] {
        let body = match step {
            "complete" => json!({ "output": {} }),
            "fail" => json!({ "error": { "class": "fatal", "message": "x" } }),
            _ => json!({}),
        };
        let r = post(&app, &format!("/v1/api/steps/{lease}/{step}"), Some(&b_worker), body).await;
        assert_eq!(r.status, StatusCode::FORBIDDEN, "{step}: {}", r.body);
    }
    // And the run is still A's to read.
    let r = get(&app, &format!("/v1/api/runs/{run_id}"), Some(&a.token)).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
}

// -------------------------------------------------- accounts of agents ---

/// An account that a program made: the answer it got.
async fn agent_signup(app: &Router, body: Value, peer: &str) -> Reply {
    let call = Call { body: Some(body), peer: Some(peer), ..Call::default() };
    send(app, "POST", "/v1/api/account/signup/agent", call).await
}

fn key_of(made: &Reply, scope: &str) -> String {
    let keys = made.body["keys"].as_array().expect("keys");
    let key = keys.iter().find(|k| k["key"]["scope"] == json!(scope));
    key.unwrap_or_else(|| panic!("no {scope} key in {}", made.body))["secret"]
        .as_str()
        .expect("a secret")
        .to_owned()
}

fn claim_token(made: &Reply) -> String {
    let url = made.body["claim_url"].as_str().expect("a claim link");
    url.split_once("#claim=").expect("the token in the fragment").1.to_owned()
}

#[tokio::test]
async fn a_program_gets_keys_that_work_and_a_person_takes_the_account_over() {
    let app = app(signup_config()).await;
    let made = agent_signup(&app, json!({}), "198.51.100.20:1").await;
    assert_eq!(made.status, StatusCode::OK, "{}", made.body);
    let project = made.body["project"].as_str().unwrap().to_owned();
    let (ingest, read) = (key_of(&made, "ingest"), key_of(&made, "read"));

    let sent =
        post(&app, "/v1/ingest", Some(&ingest), json!({ "spans": [span(TRACE_A, &project)] }))
            .await;
    assert_eq!(sent.body["accepted"], json!(1), "{}", sent.body);
    let list = format!("/v1/api/traces?project={project}");
    let seen = get(&app, &list, Some(&read)).await;
    assert_eq!(seen.body["traces"][0]["trace_id"], json!(TRACE_A), "{}", seen.body);
    assert_eq!(get(&app, &list, Some(&ingest)).await.status, StatusCode::FORBIDDEN);

    // Nothing was mailed, because nobody gave an address, and the stand-in for
    // one opens nothing.
    assert!(outbox().all().is_empty(), "a mail went out for an unclaimed account");

    // A mistyped address can be given again: the link works until one is
    // confirmed.
    let claim =
        |email: &str| json!({ "token": claim_token(&made), "email": email, "password": PASSWORD });
    for email in ["anna@exmaple.com", "Anna@Example.com"] {
        let r = post(&app, "/v1/api/account/claim", None, claim(email)).await;
        assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    }
    let token = mailed_token("anna@example.com", "verify");
    let session = post(&app, "/v1/api/account/verify", None, json!({ "token": token })).await;
    assert_eq!(session.status, StatusCode::OK, "{}", session.body);
    assert_eq!(session.body["project"], json!(project));

    let again = post(&app, "/v1/api/account/claim", None, claim("eve@example.com")).await;
    assert_eq!(again.status, StatusCode::BAD_REQUEST, "a claimed account was claimed again");
    assert_eq!(again.body["field"], json!("token"));
    // The agent's keys still work, and the person sees them.
    assert_eq!(get(&app, &list, Some(&read)).await.status, StatusCode::OK);
    let keys = get(&app, "/v1/api/account/keys", session.body["token"].as_str()).await;
    assert_eq!(keys.body.as_array().map(Vec::len), Some(2), "{}", keys.body);
}

#[tokio::test]
async fn a_claim_with_an_address_in_use_changes_nothing_and_does_not_say_so() {
    let app = app(signup_config()).await;
    let owner = signup(&app, "ana@example.com").await;
    let made = agent_signup(&app, json!({}), "198.51.100.21:1").await;
    let claim =
        |email: &str| json!({ "token": claim_token(&made), "email": email, "password": PASSWORD });
    let taken = post(&app, "/v1/api/account/claim", None, claim("ana@example.com")).await;
    let mail = outbox().last_to("ana@example.com").unwrap();
    assert!(mail.body.contains("already has an account"), "{}", mail.body);
    assert!(!mail.body.contains('#'), "a stranger's mail carried a link: {}", mail.body);
    let fresh = post(&app, "/v1/api/account/claim", None, claim("new@example.com")).await;
    assert_eq!(taken.status, fresh.status);
    assert_eq!(
        taken.body["message"].as_str().unwrap().replace("ana@", "X@"),
        fresh.body["message"].as_str().unwrap().replace("new@", "X@"),
    );
    let me = get(&app, "/v1/api/account", Some(&owner.token)).await;
    assert_eq!(me.body["project"], json!(owner.project));
}

#[tokio::test]
async fn an_agent_names_its_scopes_and_is_limited_like_a_person() {
    let app = app(signup_config()).await;
    let peer = "198.51.100.22:1";
    let made = agent_signup(&app, json!({ "scopes": ["worker", "execute", "worker"] }), peer).await;
    assert_eq!(made.body["keys"].as_array().map(Vec::len), Some(2), "{}", made.body);
    key_of(&made, "worker");
    let none = agent_signup(&app, json!({ "scopes": [] }), peer).await;
    assert_eq!(none.status, StatusCode::BAD_REQUEST);
    assert_eq!(none.body["field"], json!("scopes"));
    let mut last = made.status;
    for _ in 0..mcpd_server::accounts::SIGNUPS_PER_HOUR {
        last = agent_signup(&app, json!({}), peer).await.status;
    }
    assert_eq!(last, StatusCode::TOO_MANY_REQUESTS);
    // The person behind the same address shares the limit.
    assert_eq!(
        signup_from(&app, "late@example.com", peer).await.status,
        StatusCode::TOO_MANY_REQUESTS
    );
}

#[tokio::test]
async fn an_account_nobody_claims_is_deleted_with_its_data_and_a_claimed_one_stays() {
    use mcpd_server::accounts::agent::{delete_unclaimed, CLAIM_DAYS};
    let mut config = signup_config();
    config.account_settings.skip_email_verification = true;
    let state = state(config).await;
    let app = router(Arc::clone(&state));
    let left = agent_signup(&app, json!({}), "198.51.100.23:1").await;
    let kept = agent_signup(&app, json!({}), "198.51.100.24:1").await;
    let trace_b = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    for (made, trace) in [(&left, TRACE_A), (&kept, trace_b)] {
        let body = json!({ "spans": [span(trace, made.body["project"].as_str().unwrap())] });
        let r = post(&app, "/v1/ingest", Some(&key_of(made, "ingest")), body).await;
        assert_eq!(r.body["accepted"], json!(1), "{}", r.body);
    }
    let claim =
        json!({ "token": claim_token(&kept), "email": "kim@example.com", "password": PASSWORD });
    let r = post(&app, "/v1/api/account/claim", None, claim).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);

    let accounts = state.accounts.clone().expect("accounts");
    let now = time::OffsetDateTime::now_utc().unix_timestamp();
    let day = 24 * 3600;
    let early = delete_unclaimed(&state, &accounts, now + (CLAIM_DAYS - 1) * day).await;
    assert_eq!(early.unwrap(), 0);
    let late = delete_unclaimed(&state, &accounts, now + (CLAIM_DAYS + 1) * day).await;
    assert_eq!(late.unwrap(), 1);

    let read = |made: &Reply| {
        let path = format!("/v1/api/traces?project={}", made.body["project"].as_str().unwrap());
        (path, key_of(made, "read"))
    };
    let (path, key) = read(&left);
    assert_eq!(get(&app, &path, Some(&key)).await.status, StatusCode::UNAUTHORIZED);
    let project = left.body["project"].as_str().unwrap().to_owned();
    let query = mcpd_store::TraceQuery { projects: project.into(), ..Default::default() };
    let rows = state.store.list_traces(&query).await.expect("read the store");
    assert!(rows.items.is_empty(), "the data of a deleted account is still stored");
    let (path, key) = read(&kept);
    let seen = get(&app, &path, Some(&key)).await;
    assert_eq!(seen.body["traces"][0]["trace_id"], json!(trace_b), "{}", seen.body);
}
