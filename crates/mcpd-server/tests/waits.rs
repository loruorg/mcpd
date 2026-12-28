//! Open waits and the answers to them, through the real router.

mod runs_harness;

use axum::http::StatusCode;
use runs_harness::{
    app, audited, call, keyed, EXECUTE_KEY, OTHER_EXECUTE_KEY, OTHER_READ_KEY, READ_KEY,
    WORKER_KEY, WRITE_KEY,
};
use serde_json::{json, Value};

fn approval() -> Value {
    json!({
        "id": "refund",
        "body": { "steps": [{
            "kind": "wait_event", "id": "approval", "event": "approved",
            "key": "${input.order}", "timeout_ms": 60000,
            "message": "Refund ${input.order}?",
            "payload_schema": {
                "type": "object",
                "properties": { "approved": { "type": "boolean" } },
                "required": ["approved"]
            }
        }] }
    })
}

async fn start(app: &axum::Router, order: &str) -> String {
    let body = json!({ "definition_id": "refund", "input": { "order": order } });
    let (status, run) = call(app, "POST", "/v1/api/runs", Some(EXECUTE_KEY), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{run}");
    run["run_id"].as_str().expect("a run id").to_owned()
}

#[tokio::test]
async fn an_approval_is_found_in_the_inbox_refused_when_malformed_and_then_given() {
    let (app, state) = app(keyed()).await;
    let (status, body) =
        call(&app, "POST", "/v1/api/definitions", Some(WRITE_KEY), Some(approval())).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let run_id = start(&app, "o1").await;
    start(&app, "o2").await;

    let (status, page) =
        call(&app, "GET", "/v1/api/waits?event=approved&limit=1", Some(READ_KEY), None).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    let wait = &page["waits"][0];
    assert_eq!(wait["run_id"], json!(run_id));
    assert_eq!(wait["definition_id"], json!("refund"));
    assert_eq!(wait["message"], json!("Refund o1?"));
    assert_eq!(wait["payload_schema"]["required"], json!(["approved"]));
    assert_eq!(page["page"]["has_more"], json!(true));
    let next = page["page"]["next_cursor"].as_str().expect("a cursor");
    let (_, rest) =
        call(&app, "GET", &format!("/v1/api/waits?cursor={next}"), Some(READ_KEY), None).await;
    assert_eq!(rest["waits"].as_array().map(Vec::len), Some(1), "{rest}");
    assert_eq!(audited(&state, "default", "list_waits", "allowed").await, 2);

    let (status, body) =
        call(&app, "GET", "/v1/api/waits?cursor=nonsense", Some(READ_KEY), None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(audited(&state, "default", "list_waits", "allowed").await, 2, "nothing was served");

    let signal = format!("/v1/api/runs/{run_id}/signal");
    let answer = |approved: Value| {
        json!({ "event": "approved", "step_key": "approval",
                "payload": { "approved": approved }, "event_id": "click-1" })
    };
    let (status, body) =
        call(&app, "POST", &signal, Some(EXECUTE_KEY), Some(answer(json!("yes")))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert!(body["message"].as_str().expect("message").contains("payload/approved"), "{body}");
    let (status, body) =
        call(&app, "POST", &signal, Some(EXECUTE_KEY), Some(answer(json!(true)))).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["outcome"], json!("delivered"));
    assert_eq!(audited(&state, "default", "signal_run", "allowed").await, 2);
}

#[tokio::test]
async fn another_projects_key_neither_lists_nor_answers() {
    let (app, state) = app(keyed()).await;
    call(&app, "POST", "/v1/api/definitions", Some(WRITE_KEY), Some(approval())).await;
    let run_id = start(&app, "o1").await;

    let (status, _) =
        call(&app, "GET", "/v1/api/waits?project=default", Some(OTHER_READ_KEY), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, page) = call(&app, "GET", "/v1/api/waits", Some(OTHER_READ_KEY), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page["waits"], json!([]), "its own project holds none");
    assert_eq!(audited(&state, "default", "list_waits", "refused").await, 1);

    let body = json!({ "event": "approved", "payload": { "approved": true } });
    let path = format!("/v1/api/runs/{run_id}/signal");
    let (status, _) = call(&app, "POST", &path, Some(OTHER_EXECUTE_KEY), Some(body.clone())).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = call(&app, "POST", &path, Some(READ_KEY), Some(body)).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "a read key answers nothing");
    assert_eq!(audited(&state, "default", "signal_run", "refused").await, 2);
}

#[tokio::test]
async fn a_body_that_asks_is_in_the_inbox_and_its_next_lease_has_the_answer() {
    let (app, _) = app(keyed()).await;
    let doc = json!({ "id": "pay", "body": { "steps": [{ "kind": "task", "id": "pay" }] } });
    call(&app, "POST", "/v1/api/definitions", Some(WRITE_KEY), Some(doc)).await;
    let body = json!({ "definition_id": "pay", "input": {} });
    let (_, run) = call(&app, "POST", "/v1/api/runs", Some(EXECUTE_KEY), Some(body)).await;
    let run_id = run["run_id"].as_str().expect("a run id");
    let claim = || {
        let ask = json!({ "worker_id": "w", "max": 1, "wait_ms": 0 });
        let app = app.clone();
        async move { call(&app, "POST", "/v1/api/steps/claim", Some(WORKER_KEY), Some(ask)).await.1 }
    };
    let complete = |lease: &Value, body: Value| {
        let path = format!("/v1/api/steps/{}/complete", lease["lease_id"].as_str().expect("id"));
        let app = app.clone();
        async move { call(&app, "POST", &path, Some(WORKER_KEY), Some(body)).await }
    };

    let lease = claim().await["leases"][0].clone();
    let (status, body) =
        complete(&lease, json!({ "end_run": true, "wait": { "timeout_ms": 1000 } })).await;
    assert_eq!((status, &body["field"]), (StatusCode::BAD_REQUEST, &json!("wait")), "{body}");
    let (status, body) = complete(&lease, json!({ "wait": { "timeout_ms": 0 } })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["message"].as_str().expect("why").contains("wait.timeout_ms"), "{body}");
    let ask = json!({ "output": { "quote": 9 }, "wait": {
        "timeout_ms": 60000, "message": "Pay 9?", "payload_schema": { "type": "boolean" } } });
    assert_eq!(complete(&lease, ask).await.0, StatusCode::OK);

    let (_, page) = call(&app, "GET", "/v1/api/waits", Some(READ_KEY), None).await;
    assert_eq!(page["waits"][0]["message"], json!("Pay 9?"));
    let event = page["waits"][0]["event"].clone();
    let answer = json!({ "event": event, "step_key": "pay", "payload": true });
    let path = format!("/v1/api/runs/{run_id}/signal");
    let (status, body) = call(&app, "POST", &path, Some(EXECUTE_KEY), Some(answer)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let lease = claim().await["leases"][0].clone();
    assert_eq!(lease["resume"]["payload"], json!(true));
    assert_eq!(lease["resume"]["output"], json!({ "quote": 9 }));

    let (_, ack) = complete(&lease, json!({ "output": "paid", "end_run": true })).await;
    assert_eq!(ack["run_status"], json!("succeeded"));
    let path = format!("/v1/api/runs/{run_id}");
    let (_, detail) = call(&app, "GET", &path, Some(READ_KEY), None).await;
    assert_eq!(detail["run"]["output"], json!("paid"));
    assert_eq!(detail["run"]["cursor"]["step_key"], json!("pay"));
    assert_eq!(detail["attempts"][0]["status"], json!("suspended"));
    assert_eq!(detail["attempts"][1]["resume"]["timed_out"], json!(false));
}
