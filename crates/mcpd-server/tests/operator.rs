//! The operator doors, driven through the real router: the admin MCP server
//! at `/mcp/admin` and the one-time key pickup under `/v1/admin`.
//!
//! The properties that matter: nothing answers without the token, no tool
//! answer carries a secret, a secret is handed out once, and the token reaches
//! the operator account's projects and no one else's.

mod support;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use mcpd_runs::{RunStore, SqliteRunStore};
use mcpd_server::accounts::AccountStore;
use mcpd_server::operator::OperatorSettings;
use mcpd_server::{router, AppState, ServerConfig};
use mcpd_store::sqlite::SqliteStore;
use mcpd_store::Store;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::sync::Arc;
use tower::ServiceExt;

const TOKEN: &str = "operator-token-for-tests-0123456789abcdef";
const OPERATOR: &str = "owner@example.com";
const STRANGER: &str = "stranger@example.com";

struct Daemon {
    app: Router,
    /// The stranger's own project, which the operator must not reach.
    stranger_project: String,
}

async fn daemon(with_operator: bool) -> Daemon {
    let dir = support::temp_dir("operator");
    let store = SqliteStore::open(dir.join("signals.db"), 2).expect("open the store");
    store.migrate().await.expect("migrate the store");
    let mut config = ServerConfig { signup: true, ..ServerConfig::default() };
    config.account_settings.mail = mcpd_server::mail::MailConfig::Log;
    let runs = SqliteRunStore::open(dir.join("runs.db"), config.run_config).expect("open runs");
    runs.migrate().await.expect("migrate runs");
    let accounts =
        AccountStore::open(dir.join("accounts.db").to_str().expect("a utf-8 path")).expect("open");
    let operator =
        accounts.create_account(OPERATOR, "unused").expect("create").expect("a new account");
    if with_operator {
        let sha = hex::encode(Sha256::digest(TOKEN.as_bytes()));
        config.account_settings.operator =
            OperatorSettings::from_flags(Some(&operator), Some(&sha)).expect("valid flags");
    }
    let stranger = accounts.create_account(STRANGER, "unused").expect("create").expect("new");
    let stranger_project =
        accounts.account(&stranger).expect("the account").project.expect("its own project");
    let state = AppState::new(Arc::new(store) as Arc<dyn Store>, config)
        .with_run_store(Arc::new(runs) as Arc<dyn RunStore>)
        .with_account_store(Arc::new(accounts));
    Daemon { app: router(Arc::new(state)), stranger_project }
}

struct Reply {
    status: StatusCode,
    headers: axum::http::HeaderMap,
    text: String,
}

impl Reply {
    fn json(&self) -> Value {
        serde_json::from_str(&self.text).unwrap_or(Value::Null)
    }
}

async fn send(
    app: &Router,
    method: &str,
    path: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> Reply {
    let mut req = Request::builder().method(method).uri(path).header("host", "localhost:4317");
    if let Some(t) = token {
        req = req.header("authorization", format!("Bearer {t}"));
    }
    let req = match body {
        Some(b) => req.header("content-type", "application/json").body(Body::from(b.to_string())),
        None => req.body(Body::empty()),
    }
    .expect("build the request");
    let res = app.clone().oneshot(req).await.expect("route the request");
    let status = res.status();
    let headers = res.headers().clone();
    let bytes = res.into_body().collect().await.expect("read the body").to_bytes();
    Reply { status, headers, text: String::from_utf8_lossy(&bytes).into_owned() }
}

async fn rpc(app: &Router, method: &str, params: Value) -> Value {
    let r = send(
        app,
        "POST",
        "/mcp/admin",
        Some(TOKEN),
        Some(json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params })),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{method} failed: {}", r.text);
    r.json()
}

/// A tool call: its structured answer, or the error text when it failed.
async fn tool(app: &Router, name: &str, args: Value) -> Result<Value, String> {
    let v = rpc(app, "tools/call", json!({ "name": name, "arguments": args })).await;
    let result = &v["result"];
    if result["isError"] == json!(true) {
        Err(result["content"][0]["text"].as_str().unwrap_or_default().to_owned())
    } else {
        // The text a client shows must be the same object, not something else.
        let text = result["content"][0]["text"].as_str().expect("text content");
        let parsed: Value = serde_json::from_str(text).expect("the text is the JSON answer");
        assert_eq!(parsed, result["structuredContent"]);
        Ok(result["structuredContent"].clone())
    }
}

#[tokio::test]
async fn without_the_flags_both_doors_are_404() {
    let d = daemon(false).await;
    let r = send(&d.app, "POST", "/mcp/admin", Some(TOKEN), Some(json!({}))).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND, "{}", r.text);
    let r = send(&d.app, "GET", "/v1/admin/keys/key_x/secret", Some(TOKEN), None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND, "{}", r.text);
}

#[tokio::test]
async fn a_missing_or_wrong_token_is_401() {
    let d = daemon(true).await;
    let init = json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} });
    for token in [None, Some("not-the-token")] {
        let r = send(&d.app, "POST", "/mcp/admin", token, Some(init.clone())).await;
        assert_eq!(r.status, StatusCode::UNAUTHORIZED, "{}", r.text);
        assert!(r.headers.get("www-authenticate").is_some(), "a 401 names the scheme");
        let r = send(&d.app, "GET", "/v1/admin/keys/key_x/secret", token, None).await;
        assert_eq!(r.status, StatusCode::UNAUTHORIZED, "{}", r.text);
    }
}

#[tokio::test]
async fn the_protocol_handshake() {
    let d = daemon(true).await;
    let v = rpc(&d.app, "initialize", json!({ "protocolVersion": "2025-03-26" })).await;
    assert_eq!(v["result"]["protocolVersion"], "2025-03-26");
    assert!(v["result"]["instructions"].as_str().is_some_and(|s| s.contains("pickup")));
    let v = rpc(&d.app, "initialize", json!({ "protocolVersion": "1999-01-01" })).await;
    assert_eq!(v["result"]["protocolVersion"], "2025-06-18", "an unknown version gets the newest");

    let note = json!({ "jsonrpc": "2.0", "method": "notifications/initialized" });
    let r = send(&d.app, "POST", "/mcp/admin", Some(TOKEN), Some(note)).await;
    assert_eq!(r.status, StatusCode::ACCEPTED);
    assert!(r.text.is_empty());

    let r = send(&d.app, "GET", "/mcp/admin", Some(TOKEN), None).await;
    assert_eq!(r.status, StatusCode::METHOD_NOT_ALLOWED);

    let v = rpc(&d.app, "tools/list", json!({})).await;
    let names: Vec<&str> = v["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .filter_map(|t| t["name"].as_str())
        .collect();
    for want in [
        "overview",
        "list_orgs",
        "list_projects",
        "get_project",
        "create_project",
        "update_project",
        "delete_project",
        "create_project_key",
        "rotate_project_key",
        "revoke_project_key",
        "list_audit",
    ] {
        assert!(names.contains(&want), "{want} is missing from {names:?}");
    }
    let v = rpc(&d.app, "tools/call", json!({ "name": "no_such_tool", "arguments": {} })).await;
    assert_eq!(v["error"]["code"], -32602);
}

#[tokio::test]
async fn a_product_is_set_up_and_torn_down() {
    let d = daemon(true).await;
    let o = tool(&d.app, "overview", json!({})).await.expect("overview");
    assert_eq!(o["account"]["email"], OPERATOR);
    assert_eq!(o["api_endpoint"], "http://localhost:4317");

    let made = tool(&d.app, "create_project", json!({ "name": "Acme" })).await.expect("create");
    let project = made["project"].as_str().expect("an id").to_owned();
    assert_eq!(made["sdk_env"]["MCPD_PROJECT"], project);
    let again = tool(&d.app, "create_project", json!({ "name": "acme" })).await;
    assert!(
        again.is_err_and(|e| e.contains(&project)),
        "a second project with the name is refused"
    );

    let list = tool(&d.app, "list_projects", json!({ "name": "acm" })).await.expect("list");
    assert_eq!(list["projects"].as_array().map(Vec::len), Some(1));

    tool(&d.app, "update_project", json!({ "project": project, "name": "Acme Two" }))
        .await
        .expect("rename");
    let got = tool(&d.app, "get_project", json!({ "project": project })).await.expect("get");
    assert_eq!(got["name"], "Acme Two");

    // Mint: the answer has the id and the prefix, never the secret.
    let r = send(
        &d.app,
        "POST",
        "/mcp/admin",
        Some(TOKEN),
        Some(json!({ "jsonrpc": "2.0", "id": 7, "method": "tools/call",
                     "params": { "name": "create_project_key", "arguments": { "project": project } } })),
    )
    .await;
    let minted = r.json()["result"]["structuredContent"].clone();
    let key_id = minted["key"]["key_id"].as_str().expect("a key id").to_owned();
    let prefix = minted["key"]["prefix"].as_str().expect("a prefix").to_owned();
    assert_eq!(minted["key"]["scope"], "ingest");

    let path = format!("/v1/admin/keys/{key_id}/secret");
    let pickup = send(&d.app, "GET", &path, Some(TOKEN), None).await;
    assert_eq!(pickup.status, StatusCode::OK, "{}", pickup.text);
    let secret = pickup.text.clone();
    assert!(secret.starts_with(&prefix) && secret.len() > prefix.len() + 8);
    assert!(!r.text.contains(&secret), "the tool answer carried the secret");
    let second = send(&d.app, "GET", &path, Some(TOKEN), None).await;
    assert_eq!(second.status, StatusCode::NOT_FOUND, "a secret is handed out once");

    // The key works, on its project.
    let span = json!({
        "trace_id": "0af7651916cd43dd8448eb211c80319c",
        "span_id": "0123456789abcdef",
        "name": "first", "kind": "agent_run", "status": "ok",
        "start_time": "2026-01-01T00:00:00Z", "end_time": "2026-01-01T00:00:01Z",
        "is_root": true, "is_event": false,
        "correlation": { "project": project },
        "received_at": "2026-01-01T00:00:01Z"
    });
    let r =
        send(&d.app, "POST", "/v1/ingest", Some(&secret), Some(json!({ "spans": [span] }))).await;
    assert!(r.status.is_success(), "the minted key does not ingest: {} {}", r.status, r.text);

    // Rotation replaces it: the old key stops working.
    let rotated =
        tool(&d.app, "rotate_project_key", json!({ "project": project })).await.expect("rotate");
    assert_eq!(rotated["revoked"], json!([key_id]));
    let r = send(&d.app, "POST", "/v1/ingest", Some(&secret), Some(json!({ "spans": [] }))).await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED, "the rotated key still works: {}", r.text);
    let got = tool(&d.app, "get_project", json!({ "project": project })).await.expect("get");
    assert_eq!(got["keys"].as_array().map(Vec::len), Some(1));
    assert_eq!(got["keys"][0]["pickup_waiting"], true);

    // Delete needs the id twice.
    let refused =
        tool(&d.app, "delete_project", json!({ "project": project, "confirm": "yes" })).await;
    assert!(refused.is_err());
    let gone = tool(&d.app, "delete_project", json!({ "project": project, "confirm": project }))
        .await
        .expect("delete");
    assert_eq!(gone["keys_revoked"], 1);
    let after = tool(&d.app, "get_project", json!({ "project": project })).await;
    assert!(after.is_err());
    let new_key = rotated["key"]["key_id"].as_str().expect("an id");
    let r =
        send(&d.app, "GET", &format!("/v1/admin/keys/{new_key}/secret"), Some(TOKEN), None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND, "a deleted project's pickup is dropped");

    // Every call is in the log, the refused one too.
    let log = tool(&d.app, "list_audit", json!({ "limit": 500 })).await.expect("audit");
    let actions: Vec<(&str, &str)> = log["events"]
        .as_array()
        .expect("events")
        .iter()
        .map(|e| (e["action"].as_str().unwrap_or(""), e["result"].as_str().unwrap_or("")))
        .collect();
    for want in [
        ("operator_create_project", "allowed"),
        ("operator_create_project", "refused"),
        ("operator_key_secret", "allowed"),
        ("operator_key_secret", "refused"),
        ("operator_rotate_project_key", "allowed"),
        ("operator_delete_project", "refused"),
        ("operator_delete_project", "allowed"),
    ] {
        assert!(actions.contains(&want), "{want:?} is not in the log: {actions:?}");
    }
}

#[tokio::test]
async fn another_accounts_project_is_out_of_reach() {
    let d = daemon(true).await;
    let p = d.stranger_project.as_str();
    for (name, args) in [
        ("get_project", json!({ "project": p })),
        ("update_project", json!({ "project": p, "name": "mine now" })),
        ("create_project_key", json!({ "project": p, "scope": "read" })),
        ("delete_project", json!({ "project": p, "confirm": p })),
    ] {
        let r = tool(&d.app, name, args).await;
        assert!(
            r.is_err_and(|e| e.contains("reaches no project")),
            "{name} reached a stranger's project"
        );
    }
    let list = tool(&d.app, "list_projects", json!({})).await.expect("list");
    assert!(!list.to_string().contains(p));
}

#[test]
fn the_flags_are_both_or_neither_and_well_formed() {
    let sha = hex::encode(Sha256::digest(TOKEN.as_bytes()));
    assert!(OperatorSettings::from_flags(None, None).expect("neither is fine").is_none());
    assert!(OperatorSettings::from_flags(Some("acct_1"), None).is_err());
    assert!(OperatorSettings::from_flags(None, Some(&sha)).is_err());
    assert!(OperatorSettings::from_flags(Some("owner@example.com"), Some(&sha)).is_err());
    assert!(OperatorSettings::from_flags(Some("acct_1"), Some("abc")).is_err());
    let ok = OperatorSettings::from_flags(Some("acct_1"), Some(&sha.to_uppercase()));
    assert!(ok.expect("valid").is_some_and(|s| s.account_id == "acct_1"));
}
