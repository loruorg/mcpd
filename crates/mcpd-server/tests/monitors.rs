//! Monitors made in the product: who may change one, what each option
//! measures, and that an alert is sent once whatever happens to the daemon.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::routing::post;
use axum::Router;
use http_body_util::BodyExt;
use mcpd_server::monitor::{tick, tick_slos, AlertState, Monitor, Reading};
use mcpd_server::outbound::{self, Event, Phase};
use mcpd_server::state::ProjectConfig;
use mcpd_server::{router, AppState, ServerConfig};
use mcpd_store::project_documents::{self, Expected};
use mcpd_store::{SqliteStore, Store};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use time::format_description::well_known::Rfc3339;
use time::{Duration, OffsetDateTime};
use tower::ServiceExt;

const ADMIN: &str = "admin-shop-0123456789";
const WRITE: &str = "write-shop-0123456789";
const READ: &str = "read-shop-0123456789";

type Got = Arc<Mutex<Vec<Value>>>;

/// A receiver on a real port. Returns its URL and what it was sent.
async fn receiver() -> (String, Got) {
    let got = Got::default();
    let kept = Arc::clone(&got);
    let app = Router::new().route(
        "/hook",
        post(move |body: String| {
            kept.lock().unwrap().push(serde_json::from_str(&body).unwrap());
            async { "ok" }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/hook", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (url, got)
}

async fn store() -> Arc<dyn Store> {
    static N: AtomicU32 = AtomicU32::new(0);
    let stamp = OffsetDateTime::now_utc().unix_timestamp_nanos();
    let dir = std::env::temp_dir().join(format!("mcpd-monitors-{}-{stamp}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{}.db", N.fetch_add(1, Ordering::Relaxed)));
    let s = SqliteStore::open(path, 2).unwrap();
    s.migrate().await.unwrap();
    Arc::new(s)
}

/// A daemon over `store`. Called twice over one store, it is a restart.
fn daemon(
    store: &Arc<dyn Store>,
    change: impl FnOnce(&mut ServerConfig),
) -> (Router, Arc<AppState>) {
    let mut c = ServerConfig {
        secret_keys: vec!["0123456789abcdef0123456789abcdef".to_owned()],
        ..ServerConfig::default()
    };
    for project in ["shop", "bank"] {
        let key = |scope: &str| vec![format!("{scope}-{project}-0123456789")];
        let block = ProjectConfig {
            admin_keys: key("admin"),
            write_keys: key("write"),
            read_keys: key("read"),
            ingest_keys: key("ingest"),
            ..ProjectConfig::default()
        };
        c.projects.insert(project.to_owned(), block);
    }
    change(&mut c);
    let state = Arc::new(AppState::new(Arc::clone(store), c));
    (router(Arc::clone(&state)), state)
}

async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    key: &str,
    body: Value,
) -> (StatusCode, Value) {
    let req = Request::builder()
        .method(method)
        .uri(uri)
        .header("authorization", format!("Bearer {key}"))
        .header("content-type", "application/json")
        .body(Body::from(if body.is_null() { String::new() } else { body.to_string() }))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

async fn ok(app: &Router, method: &str, uri: &str, key: &str, body: Value) -> Value {
    let (status, r) = call(app, method, uri, key, body).await;
    assert_eq!(status, StatusCode::OK, "{method} {uri}: {r}");
    r
}

/// A run of `agent` at `at`, that failed or did not, with one call to `model`.
struct Run<'a> {
    agent: &'a str,
    model: &'a str,
    environment: &'a str,
    failed: bool,
    at: OffsetDateTime,
}

async fn seed(app: &Router, runs: &[Run<'_>]) {
    static N: AtomicU32 = AtomicU32::new(1);
    let mut spans = Vec::new();
    for r in runs {
        let id = N.fetch_add(1, Ordering::Relaxed);
        let trace = format!("{id:032x}");
        let at = r.at.format(&Rfc3339).unwrap();
        let end = (r.at + Duration::milliseconds(100)).format(&Rfc3339).unwrap();
        let status = if r.failed { "error" } else { "ok" };
        let root = format!("{id:015x}a");
        let common = json!({
            "trace_id": trace, "start_time": at, "end_time": end, "status": status,
            "is_event": false, "received_at": at,
            "correlation": { "project": "shop", "environment": r.environment },
        });
        for part in [
            json!({ "span_id": root, "name": "run", "kind": "agent_run", "is_root": true,
                    "entity_kind": "agent", "entity_name": r.agent }),
            json!({ "span_id": format!("{id:015x}b"), "parent_span_id": root, "name": "ask",
                    "kind": "model_generation", "is_root": false, "model": r.model }),
        ] {
            let mut span = common.clone();
            span.as_object_mut().unwrap().extend(part.as_object().unwrap().clone());
            spans.push(span);
        }
    }
    let r =
        ok(app, "POST", "/v1/ingest", "ingest-shop-0123456789", json!({ "spans": spans })).await;
    assert_eq!(r["rejected"], 0, "{r}");
}

/// `n` runs of one agent around a minute before `now`, `failed` of them failed.
async fn runs(app: &Router, agent: &str, n: usize, failed: usize, now: OffsetDateTime) {
    let at = now - Duration::seconds(60);
    let all: Vec<Run> = (0..n)
        .map(|i| Run { agent, model: "m1", environment: "prod", failed: i < failed, at })
        .collect();
    seed(app, &all).await;
}

fn errors(more: Value) -> Value {
    let mut m = json!({
        "name": "Errors", "watch": "error_rate", "compare": "above", "threshold": 0.5,
        "min_samples": 2, "window_seconds": 300,
    });
    m.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    m
}

async fn webhook(app: &Router, url: &str) -> String {
    let body = json!({ "name": "Ops", "channel": "webhook", "url": url });
    let d = ok(app, "POST", "/v1/api/destinations", ADMIN, body).await;
    d["id"].as_str().unwrap().to_owned()
}

async fn send(state: &AppState) {
    outbound::send_due(state, OffsetDateTime::now_utc() + Duration::seconds(1)).await;
}

fn types(got: &Got) -> Vec<String> {
    got.lock().unwrap().iter().map(|b| b["type"].as_str().unwrap().to_owned()).collect()
}

// ------------------------------------------------------------- access ---

#[tokio::test]
async fn a_member_creates_changes_and_deletes_a_monitor_and_no_one_else_does() {
    let (app, _) = daemon(&store().await, |_| {});
    let made = ok(&app, "POST", "/v1/api/monitors", WRITE, errors(json!({}))).await;
    let m = &made["monitor"];
    assert_eq!(
        (&m["source"], &m["version"], &made["condition"]),
        (&json!("stored"), &json!(1), &json!("insufficient"))
    );
    let at = format!("/v1/api/monitors/{}", m["id"].as_str().unwrap());

    assert_eq!(
        call(&app, "POST", "/v1/api/monitors", READ, errors(json!({}))).await.0,
        StatusCode::FORBIDDEN
    );
    for key in ["write-bank-0123456789"] {
        let change = errors(json!({ "version": 1 }));
        assert_eq!(call(&app, "PUT", &at, key, change).await.0, StatusCode::NOT_FOUND);
        assert_eq!(call(&app, "DELETE", &at, key, Value::Null).await.0, StatusCode::NOT_FOUND);
        assert_eq!(
            call(&app, "POST", &format!("{at}/ack"), key, json!({})).await.0,
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            ok(&app, "GET", "/v1/api/monitors", &key.replace("write", "read"), Value::Null).await,
            json!([])
        );
    }

    let (status, _) = call(&app, "PUT", &at, WRITE, errors(json!({}))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "a change names its version");
    let changed =
        ok(&app, "PUT", &at, WRITE, errors(json!({ "version": 1, "threshold": 0.2 }))).await;
    assert_eq!(
        (&changed["monitor"]["version"], &changed["monitor"]["threshold"]),
        (&json!(2), &json!(0.2))
    );
    let (status, _) = call(&app, "PUT", &at, WRITE, errors(json!({ "version": 1 }))).await;
    assert_eq!(status, StatusCode::CONFLICT);

    assert_eq!(ok(&app, "DELETE", &at, WRITE, Value::Null).await["deleted"], 1);
    assert_eq!(ok(&app, "GET", "/v1/api/monitors", READ, Value::Null).await, json!([]));
}

#[tokio::test]
async fn a_monitor_in_the_configuration_file_is_listed_and_cannot_be_changed() {
    let (app, _) = daemon(&store().await, |c| {
        let m = json!({
            "id": "from-file", "name": "File", "project": "shop", "watch": "cost",
            "compare": "above", "threshold": 5.0, "webhook": "https://hooks.example/secret-token",
        });
        c.monitors = vec![serde_json::from_value(m).unwrap()];
    });
    ok(&app, "POST", "/v1/api/monitors", WRITE, errors(json!({}))).await;
    let all = ok(&app, "GET", "/v1/api/monitors", READ, Value::Null).await;
    let names: Vec<&Value> =
        all.as_array().unwrap().iter().map(|m| &m["monitor"]["name"]).collect();
    assert_eq!(names, ["Errors", "File"], "by name, wherever each is defined");
    let file = &all[1]["monitor"];
    assert_eq!((&file["source"], &file["webhook"]), (&json!("config"), &json!("hooks.example")));
    for (method, body) in [("PUT", errors(json!({ "version": 1 }))), ("DELETE", Value::Null)] {
        let (status, r) = call(&app, method, "/v1/api/monitors/from-file", WRITE, body).await;
        assert_eq!(status, StatusCode::CONFLICT, "{r}");
        assert!(r["message"].as_str().unwrap().contains("configuration file"), "{r}");
    }
}

#[tokio::test]
async fn a_monitor_that_could_never_work_is_refused_by_the_setting_at_fault() {
    let (app, _) = daemon(&store().await, |_| {});
    for (more, field) in [
        (json!({ "name": " " }), "name"),
        (json!({ "watch": "score_mean" }), "scorer_id"),
        (json!({ "scorer_id": "x" }), "scorer_id"),
        (json!({ "watch": "metric" }), "metric"),
        (json!({ "watch": "metric", "metric": "m", "aggregation": "p42" }), "aggregation"),
        (json!({ "window_seconds": 59 }), "window_seconds"),
        (json!({ "recovery_threshold": 0.6 }), "recovery_threshold"),
        (json!({ "filter": { "field": "nonsense", "value": 1 } }), "filter"),
        (json!({ "watch": "run_repetition", "group_by": "model" }), "group_by"),
        (json!({ "destinations": ["dst_nope"] }), "destinations"),
    ] {
        let (status, r) = call(&app, "POST", "/v1/api/monitors", WRITE, errors(more.clone())).await;
        assert_eq!((status, &r["field"]), (StatusCode::BAD_REQUEST, &json!(field)), "{more}: {r}");
    }
}

// ------------------------------------------------------ one alert, once ---

#[tokio::test]
async fn an_alert_is_sent_once_over_restarts_and_its_recovery_once() {
    let store = store().await;
    let (url, got) = receiver().await;
    let (app, state) = daemon(&store, |_| {});
    let ops = webhook(&app, &url).await;
    ok(&app, "POST", "/v1/api/monitors", WRITE, errors(json!({ "destinations": [ops] }))).await;
    let now = OffsetDateTime::now_utc();
    runs(&app, "support", 4, 3, now).await;

    assert_eq!(tick(&state, now).await.len(), 1);
    send(&state).await;
    // The daemon stops here, and another starts over the same store.
    let (app, state) = daemon(&store, |_| {});
    for i in 1..4 {
        assert!(tick(&state, now + Duration::seconds(i)).await.is_empty());
    }
    send(&state).await;
    assert_eq!(types(&got), ["monitor.tripped"], "a restart must not announce it again");
    let listed = ok(&app, "GET", "/v1/api/monitors", READ, Value::Null).await;
    assert_eq!(listed[0]["condition"], "tripped", "every replica reads it: {listed}");
    assert!(listed[0]["tripped_at"].as_str().unwrap().contains('T'), "RFC 3339: {listed}");

    runs(&app, "support", 20, 0, now).await;
    tick(&state, now + Duration::seconds(5)).await;
    tick(&state, now + Duration::seconds(6)).await;
    send(&state).await;
    assert_eq!(types(&got), ["monitor.tripped", "monitor.recovered"]);
    let first = got.lock().unwrap()[0].clone();
    assert_eq!(
        (&first["name"], &first["value"], &first["project"]),
        (&json!("Errors"), &json!(0.75), &json!("shop"))
    );
}

/// The state is written with the notification inside it, and queued after.
/// A daemon that stopped between the two has told nobody yet.
#[tokio::test]
async fn an_alert_the_daemon_was_stopped_before_sending_goes_out_after_the_restart() {
    let store = store().await;
    let (url, got) = receiver().await;
    let (app, state) = daemon(&store, |_| {});
    let ops = webhook(&app, &url).await;
    let made =
        ok(&app, "POST", "/v1/api/monitors", WRITE, errors(json!({ "destinations": [ops] }))).await;
    let id = made["monitor"]["id"].as_str().unwrap();
    let now = OffsetDateTime::now_utc();
    let left = Event {
        id: "monitor:left".into(),
        kind: "monitor.tripped".into(),
        at: now,
        summary: "Errors is alerting".into(),
        detail: None,
        link: None,
        subject: "monitor".into(),
        phase: Phase::Open,
        data: json!({}),
    };
    let stopped = AlertState::<Reading> { outgoing: vec![left], ..AlertState::new(String::new()) };
    project_documents::put(store.as_ref(), "shop", id, &stopped, Expected::Absent, None)
        .await
        .unwrap();
    for i in 0..3 {
        tick(&state, now + Duration::seconds(i)).await;
        send(&state).await;
    }
    assert_eq!(types(&got), ["monitor.tripped"], "sent, and sent once");
}

#[tokio::test]
async fn an_acknowledged_alert_stays_quiet_until_it_recovers_and_trips_again() {
    let store = store().await;
    let (app, state) = daemon(&store, |_| {});
    let made = ok(&app, "POST", "/v1/api/monitors", WRITE, errors(json!({}))).await;
    let ack = format!("/v1/api/monitors/{}/ack", made["monitor"]["id"].as_str().unwrap());
    let now = OffsetDateTime::now_utc();
    runs(&app, "support", 4, 3, now).await;
    tick(&state, now).await;
    assert_eq!(call(&app, "POST", &ack, READ, json!({})).await.0, StatusCode::FORBIDDEN);
    assert_eq!(ok(&app, "POST", &ack, WRITE, json!({})).await["condition"], "acknowledged");
    assert!(tick(&state, now + Duration::seconds(1)).await.is_empty());
    let listed = ok(&app, "GET", "/v1/api/monitors", READ, Value::Null).await;
    assert_eq!(listed[0]["condition"], "acknowledged");
}

#[tokio::test]
async fn a_change_to_what_is_measured_drops_the_old_alert_and_a_new_threshold_does_not() {
    let store = store().await;
    let (app, state) = daemon(&store, |_| {});
    let made = ok(&app, "POST", "/v1/api/monitors", WRITE, errors(json!({}))).await;
    let at = format!("/v1/api/monitors/{}", made["monitor"]["id"].as_str().unwrap());
    let now = OffsetDateTime::now_utc();
    runs(&app, "support", 4, 3, now).await;
    tick(&state, now).await;
    let r = ok(&app, "PUT", &at, WRITE, errors(json!({ "version": 1, "threshold": 0.6 }))).await;
    assert_eq!(r["condition"], "tripped");
    let other = errors(json!({ "version": 2, "watch": "cost" }));
    assert_eq!(ok(&app, "PUT", &at, WRITE, other).await["condition"], "insufficient");
}

// ------------------------------------------------- what the options do ---

#[tokio::test]
async fn a_recovery_level_holds_the_alert_until_the_value_is_well_clear() {
    let store = store().await;
    let (app, state) = daemon(&store, |_| {});
    let m = errors(json!({ "recovery_threshold": 0.2, "window_seconds": 60 }));
    ok(&app, "POST", "/v1/api/monitors", WRITE, m).await;
    let start = OffsetDateTime::now_utc();
    // Each window of a minute has its own ten runs, with fewer failures.
    for (minute, failed, expected) in [
        (0, 6, "tripped"),
        (1, 4, "tripped"),
        (2, 3, "tripped"),
        (3, 1, "nominal"),
        (4, 4, "nominal"),
    ] {
        let now = start + Duration::minutes(minute * 5);
        let at = now - Duration::seconds(30);
        let ten: Vec<Run> = (0..10)
            .map(|i| Run { agent: "a", model: "m", environment: "prod", failed: i < failed, at })
            .collect();
        seed(&app, &ten).await;
        tick(&state, now).await;
        let listed = ok(&app, "GET", "/v1/api/monitors", READ, Value::Null).await;
        assert_eq!(listed[0]["condition"], expected, "minute {minute}: {listed}");
    }
}

#[tokio::test]
async fn each_agent_has_an_alert_of_its_own() {
    let store = store().await;
    let (url, got) = receiver().await;
    let (app, state) = daemon(&store, |_| {});
    let ops = webhook(&app, &url).await;
    let m = errors(json!({ "group_by": "agent", "destinations": [ops] }));
    let made = ok(&app, "POST", "/v1/api/monitors", WRITE, m).await;
    let now = OffsetDateTime::now_utc();
    runs(&app, "refunds", 4, 4, now).await;
    runs(&app, "search", 4, 0, now).await;
    runs(&app, "orders", 4, 3, now).await;
    tick(&state, now).await;
    send(&state).await;
    let mut said: Vec<String> =
        got.lock().unwrap().iter().map(|b| b["group"].as_str().unwrap().to_owned()).collect();
    said.sort();
    assert_eq!(said, ["orders", "refunds"], "one alert each, and none for the healthy one");

    let ack =
        format!("/v1/api/monitors/{}/ack?group=refunds", made["monitor"]["id"].as_str().unwrap());
    let after = ok(&app, "POST", &ack, WRITE, json!({})).await;
    let groups: Vec<(&str, &str)> = after["groups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| (g["key"].as_str().unwrap(), g["condition"].as_str().unwrap()))
        .collect();
    assert_eq!(groups, [("orders", "tripped"), ("refunds", "acknowledged"), ("search", "nominal")]);
    assert_eq!(after["condition"], "tripped", "the worst of them");

    // Ten minutes on, nothing answers. The alert nobody saw stays, and the
    // acknowledged one and the healthy one are not kept for ever.
    tick(&state, now + Duration::minutes(10)).await;
    let listed = ok(&app, "GET", "/v1/api/monitors", READ, Value::Null).await;
    let keys: Vec<&Value> =
        listed[0]["groups"].as_array().unwrap().iter().map(|g| &g["key"]).collect();
    assert_eq!(keys, ["orders"], "{listed}");
}

/// A name is whatever a sender wrote. One that is new for every run must not
/// send an alert for every run.
#[tokio::test]
async fn a_name_that_never_repeats_cannot_send_an_alert_for_each_run() {
    let store = store().await;
    let (app, state) = daemon(&store, |_| {});
    let m = errors(json!({ "group_by": "agent", "min_samples": 1 }));
    ok(&app, "POST", "/v1/api/monitors", WRITE, m).await;
    let start = OffsetDateTime::now_utc();
    for pass in 0..4 {
        let now = start + Duration::minutes(pass * 10);
        let names: Vec<String> = (0..60).map(|i| format!("agent-{pass}-{i}")).collect();
        let at = now - Duration::seconds(30);
        let all: Vec<Run> = names
            .iter()
            .map(|agent| Run { agent, model: "m", environment: "prod", failed: true, at })
            .collect();
        seed(&app, &all).await;
        tick(&state, now).await;
    }
    let listed = ok(&app, "GET", "/v1/api/monitors", READ, Value::Null).await;
    let groups = listed[0]["groups"].as_array().unwrap().len();
    assert_eq!(groups, mcpd_server::monitor::MAX_STANDING);
}

#[tokio::test]
async fn a_filter_and_a_model_group_choose_what_is_counted() {
    let store = store().await;
    let (app, state) = daemon(&store, |_| {});
    let now = OffsetDateTime::now_utc();
    let at = now - Duration::seconds(60);
    let run = |model: &'static str, environment: &'static str, failed: bool| Run {
        agent: "a",
        model,
        environment,
        failed,
        at,
    };
    seed(
        &app,
        &[
            run("big", "prod", true),
            run("big", "prod", true),
            run("small", "prod", false),
            run("small", "prod", false),
            run("small", "test", true),
            run("small", "test", true),
        ],
    )
    .await;
    let filter = json!({ "field": "environment", "value": "prod" });
    let m = errors(json!({ "group_by": "model", "filter": filter }));
    ok(&app, "POST", "/v1/api/monitors", WRITE, m).await;
    let whole = errors(json!({ "filter": filter, "threshold": 0.6 }));
    ok(&app, "POST", "/v1/api/monitors", WRITE, whole).await;
    tick(&state, now).await;
    let listed = ok(&app, "GET", "/v1/api/monitors", READ, Value::Null).await;
    let grouped =
        listed.as_array().unwrap().iter().find(|m| !m["groups"].as_array().unwrap().is_empty());
    let read: Vec<(&str, f64, u64)> = grouped.unwrap()["groups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| {
            (
                g["key"].as_str().unwrap(),
                g["last"]["value"].as_f64().unwrap(),
                g["last"]["samples"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(read, [("big", 1.0, 2), ("small", 0.0, 2)], "{listed}");
    let one = listed.as_array().unwrap().iter().find(|m| m["monitor"]["threshold"] == 0.6).unwrap();
    assert_eq!((&one["last"]["value"], &one["last"]["samples"]), (&json!(0.5), &json!(4)), "{one}");
}

#[tokio::test]
async fn any_stored_metric_can_be_watched_at_a_percentile() {
    let store = store().await;
    let (app, state) = daemon(&store, |_| {});
    let now = OffsetDateTime::now_utc();
    let at = (now - Duration::seconds(30)).format(&Rfc3339).unwrap();
    let points: Vec<Value> = (1..=20)
        .map(|i| {
            json!({
                "metric_id": format!("{i:032x}"), "name": "app.queue_wait", "kind": "histogram",
                "unit": "ms", "value": f64::from(i * 10), "timestamp": at, "received_at": at,
                "correlation": { "project": "shop" },
            })
        })
        .collect();
    ok(&app, "POST", "/v1/ingest", "ingest-shop-0123456789", json!({ "metrics": points })).await;
    let m = json!({
        "name": "Slow queue", "watch": "metric", "metric": "app.queue_wait", "aggregation": "max",
        "compare": "above", "threshold": 150, "min_samples": 5,
    });
    ok(&app, "POST", "/v1/api/monitors", WRITE, m).await;
    tick(&state, now).await;
    let listed = ok(&app, "GET", "/v1/api/monitors", READ, Value::Null).await;
    let last = &listed[0]["last"];
    assert_eq!(
        (&last["value"], &last["samples"], &last["condition"]),
        (&json!(200.0), &json!(20), &json!("tripped")),
        "{listed}"
    );
}

#[tokio::test]
async fn any_number_a_query_answers_can_be_watched() {
    let store = store().await;
    let (app, state) = daemon(&store, |_| {});
    let now = OffsetDateTime::now_utc();
    runs(&app, "support", 4, 1, now).await;
    runs(&app, "billing", 2, 2, now).await;
    let watch = |name: &str, source: &str, measure: Value, more: Value| {
        let mut m = errors(json!({ "name": name, "watch": "measure", "query_source": source,
                                   "measure": measure }));
        m.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        m
    };
    let failed = json!({ "field": "status", "value": "error" });
    for m in [
        watch("a", "traces", json!({ "agg": "share", "filter": failed }), json!({})),
        watch("b", "traces", json!({ "agg": "count", "filter": failed }), json!({})),
        watch(
            "c",
            "spans",
            json!({ "agg": "count", "filter": failed }),
            json!({ "group_by": "agent" }),
        ),
        // Three rows match, so four are not there to judge.
        watch(
            "d",
            "traces",
            json!({ "agg": "count", "filter": failed }),
            json!({ "min_samples": 4 }),
        ),
        watch("e", "traces", json!({ "agg": "count_distinct", "field": "name" }), json!({})),
    ] {
        ok(&app, "POST", "/v1/api/monitors", WRITE, m).await;
    }
    tick(&state, now).await;
    let listed = ok(&app, "GET", "/v1/api/monitors", READ, Value::Null).await;
    let last = |i: usize| (&listed[i]["last"]["value"], &listed[i]["last"]["samples"]);
    assert_eq!(last(0), (&json!(0.5), &json!(6)), "a share counts all it is a share of: {listed}");
    assert_eq!(last(1), (&json!(3.0), &json!(3)), "{listed}");
    let groups: Vec<_> = listed[2]["groups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| (g["key"].as_str().unwrap(), g["last"]["samples"].as_u64().unwrap()))
        .collect();
    assert_eq!(groups, [("billing", 2), ("support", 1)], "{listed}");
    assert_eq!(listed[3]["condition"], "insufficient", "{listed}");
    assert_eq!(listed[4]["last"]["samples"], 6, "{listed}");
    assert_eq!(listed[0]["monitor"]["measure"]["agg"], "share", "it reads back as it was sent");

    let count = json!({ "agg": "count" });
    for (body, at) in [
        (watch("x", "traces", json!({ "agg": "sum" }), json!({})), "measure.field"),
        (watch("x", "traces", json!({ "agg": "share" }), json!({})), "measure.filter"),
        (
            watch("x", "traces", json!({ "agg": "sum", "field": "nope" }), json!({})),
            "measure.field",
        ),
        (watch("x", "traces", count.clone(), json!({ "group_by": "agent" })), "group_by"),
        (watch("x", "traces", count.clone(), json!({ "query_source": null })), "query_source"),
        (watch("x", "traces", Value::Null, json!({})), "measure"),
        (errors(json!({ "measure": count })), "measure"),
        (errors(json!({ "query_source": "spans" })), "query_source"),
    ] {
        let (status, r) = call(&app, "POST", "/v1/api/monitors", WRITE, body).await;
        assert_eq!((status, &r["field"]), (StatusCode::BAD_REQUEST, &json!(at)), "{r}");
    }
}

#[tokio::test]
async fn an_objective_is_made_in_the_product_too_and_burns() {
    let store = store().await;
    let (url, got) = receiver().await;
    let (app, state) = daemon(&store, |_| {});
    let ops = webhook(&app, &url).await;
    let body =
        json!({ "name": "Answers", "objective": 0.99, "min_samples": 2, "destinations": [ops] });
    let made = ok(&app, "POST", "/v1/api/slos", WRITE, body.clone()).await;
    let now = OffsetDateTime::now_utc();
    runs(&app, "support", 4, 3, now).await;
    tick_slos(&state, now).await;
    tick_slos(&state, now + Duration::seconds(1)).await;
    send(&state).await;
    assert_eq!(types(&got), ["slo.tripped"]);
    let at = format!("/v1/api/slos/{}", made["slo"]["id"].as_str().unwrap());
    assert_eq!(
        ok(&app, "POST", &format!("{at}/ack"), WRITE, json!({})).await["condition"],
        "acknowledged"
    );
    assert_eq!(
        call(&app, "DELETE", &at, "write-bank-0123456789", Value::Null).await.0,
        StatusCode::NOT_FOUND
    );
    let (status, _) =
        call(&app, "POST", "/v1/api/slos", WRITE, json!({ "name": "x", "objective": 99.5 })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(ok(&app, "DELETE", &at, WRITE, Value::Null).await["deleted"], 1);
}

#[tokio::test]
async fn a_backtest_finds_the_alerts_there_would_have_been_and_changes_nothing() {
    let store = store().await;
    let (app, state) = daemon(&store, |_| {});
    let to = OffsetDateTime::now_utc();
    // Two bad spells, an hour apart, among good runs every ten minutes.
    let all: Vec<Run> = (0..24)
        .flat_map(|i| {
            let failed = i == 6 || i == 12;
            let at = to - Duration::minutes(10 * i64::from(i) + 5);
            (0..4).map(move |_| Run { agent: "a", model: "m", environment: "prod", failed, at })
        })
        .collect();
    seed(&app, &all).await;
    let ask = json!({
        "monitor": errors(json!({ "window_seconds": 600 })),
        "from": (to - Duration::hours(4)).format(&Rfc3339).unwrap(),
        "to": to.format(&Rfc3339).unwrap(),
    });
    let r = ok(&app, "POST", "/v1/api/monitors/backtest", READ, ask.clone()).await;
    assert_eq!(r["alerts"], 2, "{r}");
    let readings = r["series"][0]["readings"].as_array().unwrap();
    assert!(readings.len() > 200, "{} readings", readings.len());
    assert!(readings.iter().any(|x| x["condition"] == "tripped"));

    assert_eq!(ok(&app, "GET", "/v1/api/monitors", READ, Value::Null).await, json!([]));
    assert_eq!(ok(&app, "GET", "/v1/api/deliveries", READ, Value::Null).await, json!([]));
    assert!(tick(&state, to).await.is_empty());
    let other = "/v1/api/monitors/backtest?project=bank";
    assert_eq!(call(&app, "POST", other, READ, ask).await.0, StatusCode::FORBIDDEN);
}

// ------------------------------------------------------- destinations ---

#[tokio::test]
async fn a_destination_never_gives_its_secrets_back() {
    let store = store().await;
    let (app, _) = daemon(&store, |_| {});
    let hidden = ["T0KEN", "whsec-0123456789abcdef", "R0UTING"];
    for body in [
        json!({ "name": "Slack", "channel": "slack", "url": "https://hooks.slack.com/services/T0KEN" }),
        json!({ "name": "Hook", "channel": "webhook", "url": "https://x.example/T0KEN", "secret": "whsec-0123456789abcdef" }),
        json!({ "name": "Pager", "channel": "pagerduty", "routing_key": "R0UTING" }),
    ] {
        let made = ok(&app, "POST", "/v1/api/destinations", ADMIN, body).await.to_string();
        assert!(!hidden.iter().any(|h| made.contains(h)), "{made}");
    }
    let listed = ok(&app, "GET", "/v1/api/destinations", READ, Value::Null).await;
    assert_eq!(listed.as_array().unwrap().len(), 3);
    assert!(!hidden.iter().any(|h| listed.to_string().contains(h)), "{listed}");

    // A change that leaves the secret out keeps it.
    let hook = listed.as_array().unwrap().iter().find(|d| d["channel"] == "webhook").unwrap();
    let at = format!("/v1/api/destinations/{}", hook["id"].as_str().unwrap());
    let renamed = json!({ "name": "Renamed", "channel": "webhook", "version": 1 });
    let after = ok(&app, "PUT", &at, ADMIN, renamed).await;
    assert_eq!(
        (&after["name"], &after["signed"], &after["host"]),
        (&json!("Renamed"), &json!(true), &json!("x.example"))
    );
}

#[tokio::test]
async fn only_an_admin_changes_where_alerts_go_and_every_change_is_audited() {
    let store = store().await;
    let (url, got) = receiver().await;
    let (app, _) = daemon(&store, |_| {});
    let body = json!({ "name": "Ops", "channel": "webhook", "url": url });
    for key in [READ, WRITE] {
        let (status, _) = call(&app, "POST", "/v1/api/destinations", key, body.clone()).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
    }
    let id = webhook(&app, &url).await;
    let at = format!("/v1/api/destinations/{id}");
    for key in [WRITE, "admin-bank-0123456789"] {
        assert_ne!(
            call(&app, "POST", &format!("{at}/test"), key, json!({})).await.0,
            StatusCode::OK
        );
        assert_ne!(call(&app, "DELETE", &at, key, Value::Null).await.0, StatusCode::OK);
    }
    assert!(got.lock().unwrap().is_empty());

    let sent = ok(&app, "POST", &format!("{at}/test"), ADMIN, json!({})).await;
    assert_eq!(sent[0]["state"], "delivered", "{sent}");
    assert_eq!(types(&got), ["test"]);

    let m = errors(json!({ "destinations": [id] }));
    let made = ok(&app, "POST", "/v1/api/monitors", WRITE, m).await;
    let (status, r) = call(&app, "DELETE", &at, ADMIN, Value::Null).await;
    assert_eq!(status, StatusCode::CONFLICT, "a monitor still sends there: {r}");
    let monitor = format!("/v1/api/monitors/{}", made["monitor"]["id"].as_str().unwrap());
    ok(&app, "DELETE", &monitor, WRITE, Value::Null).await;
    ok(&app, "DELETE", &at, ADMIN, Value::Null).await;

    let log = ok(&app, "GET", "/v1/api/audit?project=shop", ADMIN, Value::Null).await.to_string();
    for action in ["create_destination", "test_destination", "delete_destination"] {
        assert!(log.contains(action), "{action} is not in {log}");
    }
}

#[tokio::test]
async fn a_failed_test_says_why_and_a_dead_notification_can_be_sent_again() {
    let store = store().await;
    let (app, state) = daemon(&store, |_| {});
    let nobody = webhook(&app, "http://127.0.0.1:9/hook").await;
    let test = format!("/v1/api/destinations/{nobody}/test");
    let sent = ok(&app, "POST", &test, ADMIN, json!({})).await;
    assert_eq!((&sent[0]["state"], &sent[0]["attempts"]), (&json!("dead"), &json!(1)), "{sent}");
    assert!(sent[0]["last_error"].as_str().unwrap().contains("could not be reached"), "{sent}");

    let retry = format!("/v1/api/deliveries/{}/retry", sent[0]["id"].as_str().unwrap());
    assert_eq!(
        call(&app, "POST", &retry, "write-bank-0123456789", json!({})).await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(ok(&app, "POST", &retry, WRITE, json!({})).await["state"], "pending");
    assert_eq!(call(&app, "POST", &retry, WRITE, json!({})).await.0, StatusCode::CONFLICT);
    send(&state).await;
    let waiting = ok(&app, "GET", "/v1/api/deliveries?state=pending", READ, Value::Null).await;
    assert_eq!(waiting[0]["attempts"], 1, "{waiting}");
}

#[tokio::test]
async fn a_monitor_body_reads_the_same_from_the_file_and_the_store() {
    let m: Monitor = serde_json::from_value(errors(json!({}))).unwrap();
    assert_eq!((m.z_bound, m.enabled, m.destinations.len()), (3.5, true, 0));
}
