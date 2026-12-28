//! Schedules through the real router: the wire shape, the scopes, the audit
//! log and the refusals. When a schedule fires is tested in `mcpd-runs`.

mod runs_harness;

use axum::http::StatusCode;
use axum::Router;
use runs_harness::{
    app, audited, call, keyed, EXECUTE_KEY, OTHER_EXECUTE_KEY, OTHER_READ_KEY, READ_KEY, WRITE_KEY,
};
use serde_json::{json, Value};
use time::{Duration, OffsetDateTime};

const NIGHTLY: &str = "/v1/api/schedules/nightly";

async fn define(app: &Router) {
    let doc = json!({ "id": "report", "body": {
        "input_schema": { "type": "object", "required": ["day"] },
        "steps": [{ "kind": "task", "id": "work" }]
    }});
    let (status, body) = call(app, "POST", "/v1/api/definitions", Some(WRITE_KEY), Some(doc)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

fn nightly() -> Value {
    json!({ "definition_id": "report", "cron": "30 2 * * *", "timezone": "Europe/Rome",
            "input": { "day": "${fire_time}" }, "correlation": { "project": "x", "user_id": "u_7" } })
}

async fn put(app: &Router, path: &str, doc: Value) -> (StatusCode, Value) {
    call(app, "PUT", path, Some(EXECUTE_KEY), Some(doc)).await
}

#[tokio::test]
async fn a_schedule_is_stored_read_paused_run_and_deleted() {
    let (app, state) = app(keyed()).await;
    define(&app).await;
    let (status, s) = put(&app, NIGHTLY, nightly()).await;
    assert_eq!(status, StatusCode::OK, "{s}");
    assert_eq!(s["state"], json!("active"));
    assert_eq!(s["overlap"], json!("skip"));
    assert_eq!(s["missed"], json!("run_once"));
    assert_eq!(s["timezone"], json!("Europe/Rome"));
    assert_eq!(s["correlation"]["user_id"], json!("u_7"));
    assert_eq!(s["correlation"]["project"], json!("default"), "the owner, whatever was sent");
    let upcoming = s["upcoming"].as_array().expect("upcoming");
    assert_eq!((upcoming.len(), &upcoming[0]), (5, &s["next_fire_at"]));

    let (_, page) =
        call(&app, "GET", "/v1/api/schedules?definition_id=report", Some(READ_KEY), None).await;
    assert_eq!(page["schedules"].as_array().map(Vec::len), Some(1), "{page}");

    let post = |path: String, body: Value| {
        let app = app.clone();
        async move { call(&app, "POST", &path, Some(EXECUTE_KEY), Some(body)).await }
    };
    let (_, s) = post(format!("{NIGHTLY}/pause"), json!({})).await;
    assert_eq!((&s["state"], &s["next_fire_at"]), (&json!("paused"), &Value::Null));
    let (status, run) = post(format!("{NIGHTLY}/run"), json!({ "idempotency_key": "k" })).await;
    assert_eq!(status, StatusCode::OK, "{run}");
    assert_eq!(run["schedule_id"], json!("nightly"));
    assert_eq!(run["correlation"]["user_id"], json!("u_7"));
    let (_, s) = post(format!("{NIGHTLY}/resume"), json!({})).await;
    assert_eq!(s["state"], json!("active"));
    assert_eq!(s["last_fire"]["trigger"], json!("manual"));

    let (_, fires) = call(&app, "GET", &format!("{NIGHTLY}/fires"), Some(READ_KEY), None).await;
    assert_eq!(fires["fires"][0]["run_id"], run["run_id"], "{fires}");
    assert_eq!(fires["fires"][0]["outcome"], json!("started"));

    // The tick the daemon runs, a day later.
    let store = state.runs.clone().expect("runs");
    let later = OffsetDateTime::now_utc() + Duration::days(1);
    assert_eq!(store.schedules().run_due(later).await.expect("tick").missed, 0);

    let (status, gone) = call(&app, "DELETE", NIGHTLY, Some(EXECUTE_KEY), None).await;
    assert_eq!((status, &gone["deleted"]), (StatusCode::OK, &json!(1)));
    let (status, _) = call(&app, "GET", NIGHTLY, Some(READ_KEY), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    for action in [
        "put_schedule",
        "list_schedules",
        "pause_schedule",
        "run_schedule",
        "resume_schedule",
        "list_schedule_fires",
        "delete_schedule",
        "get_schedule",
    ] {
        assert_eq!(audited(&state, "default", action, "allowed").await, 1, "{action}");
    }
}

#[tokio::test]
async fn a_schedule_that_cannot_be_read_names_the_field_and_is_not_audited() {
    let (app, state) = app(keyed()).await;
    define(&app).await;
    let with = |changes: Value| {
        let mut doc = nightly();
        for (k, v) in changes.as_object().expect("an object") {
            doc[k] = v.clone();
        }
        doc
    };
    for (path, doc, says) in [
        (NIGHTLY, with(json!({ "cron": "61 * * * *" })), "minute"),
        (NIGHTLY, with(json!({ "timezone": "Rome" })), "timezone"),
        (NIGHTLY, with(json!({ "cron": null, "run_at": "2099-01-01T00:00:00Z" })), "timezone"),
        (NIGHTLY, with(json!({ "cron": null, "timezone": null })), "cron or run_at"),
        (NIGHTLY, with(json!({ "run_at": "2099-01-01T00:00:00Z" })), "not both"),
        ("/v1/api/schedules/a:b", nightly(), "name"),
    ] {
        let (status, body) = put(&app, path, doc).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        assert!(body["message"].as_str().expect("message").contains(says), "{says}: {body}");
    }
    assert_eq!(audited(&state, "default", "put_schedule", "allowed").await, 0);
    let (status, body) = put(&app, NIGHTLY, with(json!({ "input": {} }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    let (status, _) = put(&app, NIGHTLY, with(json!({ "definition_id": "gone" }))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_schedule_needs_the_scope_and_the_project() {
    let (app, state) = app(keyed()).await;
    define(&app).await;
    put(&app, NIGHTLY, nightly()).await;
    let named = format!("{NIGHTLY}?project=default");
    for (method, path, key) in [
        ("GET", named.clone(), OTHER_READ_KEY),
        ("DELETE", named.clone(), OTHER_EXECUTE_KEY),
        ("PUT", named.clone(), OTHER_EXECUTE_KEY),
        ("DELETE", NIGHTLY.to_owned(), READ_KEY),
    ] {
        let (status, body) = call(&app, method, &path, Some(key), Some(nightly())).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{method} {path}: {body}");
    }
    // Its own project has none of that name.
    let (status, _) = call(&app, "GET", NIGHTLY, Some(OTHER_READ_KEY), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(audited(&state, "default", "delete_schedule", "refused").await, 2);
}

#[tokio::test]
async fn erasing_a_person_deletes_their_schedules_and_says_how_many() {
    let (app, _state) = app(keyed()).await;
    define(&app).await;
    put(&app, NIGHTLY, nightly()).await;
    let (status, body) =
        call(&app, "DELETE", "/v1/api/subjects/u_7", Some("admin-key"), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["schedules_erased"], json!(1), "{body}");
    assert!(body["note"].as_str().expect("note").contains("1 schedules"), "{body}");
}
