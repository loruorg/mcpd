//! Telling a receiver that a run ended, from the start request to the POST.

mod runs_harness;

use axum::extract::State as Shared;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
use axum::Router;
use mcpd_server::outbound::{self, SIGNATURE_HEADER};
use mcpd_server::{AppState, ServerConfig};
use mcpd_store::{Delivery, DeliveryQuery};
use runs_harness::{
    app, audited, call, keyed, EXECUTE_KEY, OTHER_EXECUTE_KEY, READ_KEY, WORKER_KEY, WRITE_KEY,
};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use time::OffsetDateTime;

const SECRET: &str = "sixteen characters";

type Got = Arc<Mutex<Vec<(HeaderMap, String)>>>;

/// A receiver on a real port, and what it was sent.
async fn receiver() -> (Got, String) {
    let got = Got::default();
    let app = Router::new()
        .route(
            "/hook",
            post(|Shared(got): Shared<Got>, headers: HeaderMap, body: String| async move {
                got.lock().unwrap().push((headers, body));
            }),
        )
        .with_state(Arc::clone(&got));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/hook?token=hush", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (got, url)
}

fn config() -> ServerConfig {
    ServerConfig { secret_keys: vec!["0123456789abcdef0123456789abcdef".into()], ..keyed() }
}

async fn daemon(config: ServerConfig) -> (Router, Arc<AppState>) {
    let (app, state) = app(config).await;
    let doc = json!({ "id": "order", "body": { "steps": [{ "kind": "task", "id": "pay" }] } });
    let (status, body) =
        call(&app, "POST", "/v1/api/definitions", Some(WRITE_KEY), Some(doc)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    mcpd_server::runs::spawn(Arc::clone(&state));
    (app, state)
}

async fn start(app: &Router, on_end: Value) -> (StatusCode, Value) {
    let body = json!({ "definition_id": "order", "input": { "card": "4242" }, "on_end": on_end });
    call(app, "POST", "/v1/api/runs", Some(EXECUTE_KEY), Some(body)).await
}

/// Fail the one step a worker is offered.
async fn fail(app: &Router) {
    let ask = json!({ "worker_id": "w", "max": 1, "wait_ms": 0 });
    let (_, body) = call(app, "POST", "/v1/api/steps/claim", Some(WORKER_KEY), Some(ask)).await;
    let lease = body["leases"][0]["lease_id"].as_str().expect("a lease").to_owned();
    let failure = json!({ "error": { "class": "fatal", "message": "declined" } });
    let path = format!("/v1/api/steps/{lease}/fail");
    call(app, "POST", &path, Some(WORKER_KEY), Some(failure)).await;
}

async fn queued(state: &AppState, wanted: usize) -> Vec<Delivery> {
    let query = DeliveryQuery { project: "default".into(), limit: 50, ..Default::default() };
    for _ in 0..100 {
        let held = state.store.list_deliveries(&query).await.expect("list");
        if held.len() >= wanted {
            return held;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("no {wanted} deliveries were queued");
}

#[tokio::test]
async fn a_failed_run_posts_a_signed_notice_that_holds_no_payload() {
    let (app, state) = daemon(config()).await;
    let (got, url) = receiver().await;
    let (status, run) = start(&app, json!({ "url": url, "secret": SECRET })).await;
    assert_eq!(status, StatusCode::OK, "{run}");
    assert_eq!(run["on_end"]["signed"], json!(true));
    assert_eq!(audited(&state, "default", "start_run", "allowed").await, 1);
    for held in ["hush", SECRET] {
        assert!(!run.to_string().contains(held), "{run}");
    }
    let path = format!("/v1/api/runs/{}", run["run_id"].as_str().expect("id"));
    let (_, detail) = call(&app, "GET", &path, Some(READ_KEY), None).await;
    assert!(!detail.to_string().contains("hush"), "{detail}");

    fail(&app).await;
    queued(&state, 1).await;
    outbound::send_due(&state, OffsetDateTime::now_utc() + time::Duration::seconds(1)).await;
    let (headers, body) = got.lock().unwrap().first().cloned().expect("a post");
    let header = headers[SIGNATURE_HEADER].to_str().unwrap().to_owned();
    let (t, v1) = header.strip_prefix("t=").unwrap().split_once(",v1=").unwrap();
    let key = aws_lc_rs::hmac::Key::new(aws_lc_rs::hmac::HMAC_SHA256, SECRET.as_bytes());
    aws_lc_rs::hmac::verify(&key, format!("{t}.{body}").as_bytes(), &hex::decode(v1).unwrap())
        .expect("the signature is of this body");
    let told: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(told["type"], json!("run.failed"));
    assert_eq!((&told["run_id"], &told["project"]), (&run["run_id"], &json!("default")));
    assert!(told["error"].as_str().expect("why").contains("declined"));
    assert!(!body.contains("4242"), "the input stays here: {body}");
}

#[tokio::test]
async fn only_the_endings_that_were_asked_for_are_told() {
    let (app, state) = daemon(config()).await;
    let (_, url) = receiver().await;
    let on = |statuses: Value| json!({ "url": url, "statuses": statuses });
    assert_eq!(start(&app, on(json!(["succeeded"]))).await.0, StatusCode::OK);
    fail(&app).await;
    assert_eq!(start(&app, on(json!(["failed", "timed_out"]))).await.0, StatusCode::OK);
    fail(&app).await;
    let held = queued(&state, 1).await;
    tokio::time::sleep(Duration::from_millis(1500)).await;
    assert_eq!(queued(&state, 1).await.len(), held.len(), "the first one tells nobody");
    assert_eq!(held.len(), 1);
}

#[tokio::test]
async fn whom_to_tell_is_checked_at_the_door() {
    let (app, state) = daemon(config()).await;
    for (on_end, field) in [
        (json!({}), "on_end.destination_id"),
        (json!({ "destination_id": "dst_none" }), "on_end.destination_id"),
        (json!({ "destination_id": "a", "url": "https://x.test" }), "on_end.url"),
        (json!({ "url": "ftp://x.test" }), "on_end.url"),
        (json!({ "url": "http://127.0.0.1:1/", "secret": "short" }), "on_end.secret"),
        (json!({ "url": "http://127.0.0.1:1/", "statuses": ["running"] }), "on_end.statuses"),
    ] {
        let (status, body) = start(&app, on_end).await;
        assert_eq!((status, &body["field"]), (StatusCode::BAD_REQUEST, &json!(field)), "{body}");
    }
    let body = json!({ "definition_id": "order", "cron": "@daily",
                       "on_end": { "url": "http://127.0.0.1:1/" } });
    let path = "/v1/api/schedules/nightly";
    let (status, body) = call(&app, "PUT", path, Some(EXECUTE_KEY), Some(body)).await;
    assert_eq!((status, &body["field"]), (StatusCode::BAD_REQUEST, &json!("on_end.url")));

    let body = json!({ "project": "default", "definition_id": "order",
                       "on_end": { "url": "http://127.0.0.1:1/" } });
    let (status, _) = call(&app, "POST", "/v1/api/runs", Some(OTHER_EXECUTE_KEY), Some(body)).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(audited(&state, "default", "start_run", "refused").await, 1);
    let (_, list) = call(&app, "GET", "/v1/api/runs", Some(READ_KEY), None).await;
    assert_eq!(list["runs"], json!([]));
}

#[tokio::test]
async fn a_schedule_and_a_run_tell_a_saved_destination() {
    let (app, state) = daemon(config()).await;
    let (got, url) = receiver().await;
    let body = json!({ "name": "ops", "channel": "webhook", "url": url });
    let (status, saved) =
        call(&app, "POST", "/v1/api/destinations", Some("admin-key"), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let id = saved["id"].as_str().expect("an id");
    let body = json!({ "definition_id": "order", "cron": "@daily",
                       "on_end": { "destination_id": id } });
    let path = "/v1/api/schedules/nightly";
    let (status, schedule) = call(&app, "PUT", path, Some(EXECUTE_KEY), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{schedule}");
    assert_eq!(schedule["on_end"]["destination_id"], json!(id));
    let path = "/v1/api/schedules/nightly/run";
    let (_, run) = call(&app, "POST", path, Some(EXECUTE_KEY), Some(json!({}))).await;
    assert_eq!(run["on_end"]["destination_id"], json!(id));
    fail(&app).await;
    assert_eq!(queued(&state, 1).await[0].destination_id.as_deref(), Some(id));
    outbound::send_due(&state, OffsetDateTime::now_utc() + time::Duration::seconds(1)).await;
    let told: Value = serde_json::from_str(&got.lock().unwrap()[0].1).unwrap();
    assert_eq!(told["schedule_id"], json!("nightly"));
}
