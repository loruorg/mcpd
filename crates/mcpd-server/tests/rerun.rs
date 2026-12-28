//! Running a run again, through the real router.

mod runs_harness;

use axum::http::StatusCode;
use axum::Router;
use runs_harness::{
    app, audited, call, keyed, EXECUTE_KEY, OTHER_EXECUTE_KEY, READ_KEY, WORKER_KEY, WRITE_KEY,
};
use serde_json::{json, Value};

async fn post(app: &Router, key: &str, path: &str, body: Value) -> (StatusCode, Value) {
    call(app, "POST", path, Some(key), Some(body)).await
}

/// A run of `order` that fetched and then failed to charge.
async fn failed_run(app: &Router) -> String {
    let doc = json!({ "id": "order", "body": { "steps": [
        { "kind": "task", "id": "fetch" },
        { "kind": "task", "id": "charge", "effect": "at_most_once",
          "input": { "amount": "${steps.fetch.output.amount}" } }
    ] } });
    let (status, body) = post(app, WRITE_KEY, "/v1/api/definitions", doc).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let start = json!({ "definition_id": "order", "input": { "order": 7 } });
    let (_, run) = post(app, EXECUTE_KEY, "/v1/api/runs", start).await;
    let run_id = run["run_id"].as_str().expect("a run id").to_owned();
    let fetch = claim(app, &run_id).await;
    let done = json!({ "output": { "amount": 12 }, "state": { "seen": true } });
    let path = format!("/v1/api/steps/{}/complete", fetch["lease_id"].as_str().expect("lease"));
    assert_eq!(post(app, WORKER_KEY, &path, done).await.0, StatusCode::OK);
    let charge = claim(app, &run_id).await;
    let lease = charge["lease_id"].as_str().expect("lease");
    post(app, WORKER_KEY, &format!("/v1/api/steps/{lease}/started"), json!({})).await;
    let failure = json!({ "error": { "class": "fatal", "message": "declined" } });
    let (status, body) =
        post(app, WORKER_KEY, &format!("/v1/api/steps/{lease}/fail"), failure).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    run_id
}

#[tokio::test]
async fn a_run_says_what_it_is_held_to_and_whether_it_has_its_slot() {
    let (app, _) = app(keyed()).await;
    let doc = json!({ "id": "sync", "body": {
        "concurrency": { "limit": 1, "key": "${input.shop}" }, "priority": 2,
        "steps": [{ "kind": "task", "id": "pull" }]
    } });
    assert_eq!(post(&app, WRITE_KEY, "/v1/api/definitions", doc).await.0, StatusCode::OK);
    let start = |priority: Value| json!({ "definition_id": "sync", "input": { "shop": "a" }, "priority": priority });
    let (_, first) = post(&app, EXECUTE_KEY, "/v1/api/runs", start(json!(null))).await;
    assert_eq!((&first["priority"], &first["concurrency_key"]), (&json!(2), &json!("a")));
    let (_, urgent) = post(&app, EXECUTE_KEY, "/v1/api/runs", start(json!(9))).await;
    let ask = json!({ "worker_id": "w", "max": 5, "wait_ms": 0 });
    let (_, body) = post(&app, WORKER_KEY, "/v1/api/steps/claim", ask).await;
    assert_eq!(body["leases"].as_array().map(Vec::len), Some(1), "{body}");
    assert_eq!(body["leases"][0]["run_id"], urgent["run_id"]);
    let (_, list) = call(&app, "GET", "/v1/api/runs", Some(READ_KEY), None).await;
    for run in list["runs"].as_array().expect("runs") {
        assert_eq!(run["slot_at"].is_string(), run["run_id"] == urgent["run_id"], "{run}");
    }
    let (status, body) = post(&app, EXECUTE_KEY, "/v1/api/runs", start(json!(500))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
}

async fn claim(app: &Router, run_id: &str) -> Value {
    let ask = json!({ "worker_id": "w", "run_id": run_id, "max": 1, "wait_ms": 0 });
    let (status, body) = post(app, WORKER_KEY, "/v1/api/steps/claim", ask).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body["leases"][0].clone()
}

#[tokio::test]
async fn a_rerun_is_refused_until_it_is_sure_and_then_carries_the_journal() {
    let (app, state) = app(keyed()).await;
    let source = failed_run(&app).await;
    let path = format!("/v1/api/runs/{source}/rerun");

    let (status, body) = post(&app, EXECUTE_KEY, &path, json!({ "from_step": "charge" })).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["error"], json!("would_repeat"));
    assert_eq!(body["steps"], json!(["charge"]));
    assert!(body["message"].as_str().expect("message").contains("charge"), "{body}");

    let sure = json!({ "from_step": "charge", "repeat_at_most_once": true });
    let (status, run) = post(&app, EXECUTE_KEY, &path, sure).await;
    assert_eq!(status, StatusCode::OK, "{run}");
    assert_eq!((&run["rerun_of"], &run["rerun_from"]), (&json!(source), &json!("charge")));
    assert_eq!(run["state"], json!({ "seen": true }));
    assert_eq!(run["input"], json!({ "order": 7 }));
    let run_id = run["run_id"].as_str().expect("a run id");
    assert_eq!(claim(&app, run_id).await["input"], json!({ "amount": 12 }));

    let detail = format!("/v1/api/runs/{run_id}");
    let (_, detail) = call(&app, "GET", &detail, Some(READ_KEY), None).await;
    let attempts = detail["attempts"].as_array().expect("attempts");
    let fetch = attempts.iter().find(|a| a["step_key"] == json!("fetch")).expect("fetch");
    assert_eq!(fetch["copied_from"], json!(source));
    assert_eq!(fetch["state"], json!({ "seen": true }));
    let list = format!("/v1/api/runs?rerun_of={source}");
    let (_, list) = call(&app, "GET", &list, Some(READ_KEY), None).await;
    assert_eq!(list["runs"].as_array().map(Vec::len), Some(1), "{list}");
    assert_eq!(list["runs"][0]["run_id"], run["run_id"]);
    assert_eq!(audited(&state, "default", "rerun_run", "allowed").await, 2);
}

#[tokio::test]
async fn another_projects_key_and_a_read_key_start_nothing() {
    let (app, state) = app(keyed()).await;
    let source = failed_run(&app).await;
    let path = format!("/v1/api/runs/{source}/rerun");
    for key in [OTHER_EXECUTE_KEY, READ_KEY] {
        let (status, body) = post(&app, key, &path, json!({ "repeat_at_most_once": true })).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
        assert!(body.get("steps").is_none(), "a refusal says nothing about the run");
    }
    assert_eq!(audited(&state, "default", "rerun_run", "refused").await, 2);
    let (_, list) = call(&app, "GET", "/v1/api/runs", Some(READ_KEY), None).await;
    assert_eq!(list["runs"].as_array().map(Vec::len), Some(1), "only the source");
    let (status, _) = post(&app, EXECUTE_KEY, "/v1/api/runs/run_none/rerun", json!({})).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn the_run_list_takes_a_filter_and_names_the_one_it_cannot_read() {
    let (app, state) = app(keyed()).await;
    let run_id = failed_run(&app).await;
    let start = json!({ "definition_id": "order", "input": {}, "correlation": {
        "project": "default", "user_id": "ann", "session_id": "s1"
    } });
    let (_, ann) = post(&app, EXECUTE_KEY, "/v1/api/runs", start).await;
    let list = |query: &str| {
        let (app, path) = (app.clone(), format!("/v1/api/runs?{query}"));
        async move { call(&app, "GET", &path, Some(READ_KEY), None).await }
    };
    let (_, page) = list("user_id=ann&session_id=s1&from=-1h").await;
    assert_eq!(page["runs"].as_array().map(Vec::len), Some(1), "{page}");
    assert_eq!(page["runs"][0]["run_id"], ann["run_id"]);
    let (_, page) = list("status=failed&to=2100-01-01T00:00:00Z").await;
    assert_eq!(page["runs"][0]["run_id"], json!(run_id));
    let (_, page) = list("from=2100-01-01T00:00:00Z").await;
    assert_eq!(page["runs"], json!([]));

    let served = audited(&state, "default", "list_runs", "allowed").await;
    for (query, field) in [("from=soon", "from"), ("status=odd", "status"), ("limit=x", "limit")] {
        let (status, body) = list(query).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(body["field"], json!(field));
    }
    assert_eq!(audited(&state, "default", "list_runs", "allowed").await, served);
}
