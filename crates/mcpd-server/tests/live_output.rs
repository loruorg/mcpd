//! What a body says while it runs, from the worker's call to a reader's stream.

mod runs_harness;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use futures::StreamExt;
use runs_harness::{
    app, audited, call, keyed, EXECUTE_KEY, OTHER_READ_KEY, OTHER_WORKER_KEY, READ_KEY, WORKER_KEY,
    WRITE_KEY,
};
use serde_json::{json, Value};
use std::time::Duration;
use tower::ServiceExt;

async fn running(app: &Router) -> (String, String) {
    let doc = json!({ "id": "say", "body": { "steps": [{ "kind": "agent", "id": "say" }] } });
    call(app, "POST", "/v1/api/definitions", Some(WRITE_KEY), Some(doc)).await;
    let body = json!({ "definition_id": "say", "input": {} });
    let (_, run) = call(app, "POST", "/v1/api/runs", Some(EXECUTE_KEY), Some(body)).await;
    let ask = json!({ "worker_id": "w", "max": 1, "wait_ms": 0 });
    let (_, claim) = call(app, "POST", "/v1/api/steps/claim", Some(WORKER_KEY), Some(ask)).await;
    let text = |v: &Value| v.as_str().expect("an id").to_owned();
    (text(&run["run_id"]), text(&claim["leases"][0]["lease_id"]))
}

async fn say(
    app: &Router,
    key: &str,
    lease: &str,
    index: u64,
    items: Value,
) -> (StatusCode, Value) {
    let path = format!("/v1/api/steps/{lease}/deltas");
    call(app, "POST", &path, Some(key), Some(json!({ "index": index, "items": items }))).await
}

async fn complete(app: &Router, lease: &str) {
    let path = format!("/v1/api/steps/{lease}/complete");
    let body = json!({ "output": "Hello" });
    let (status, body) = call(app, "POST", &path, Some(WORKER_KEY), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

/// Read a stream to its end: each frame as (id, name, data).
async fn stream(app: Router, path: String, last: Option<String>) -> Vec<(String, String, Value)> {
    let mut req = Request::get(path)
        .header("authorization", format!("Bearer {READ_KEY}"))
        .header("accept", "text/event-stream");
    if let Some(last) = last {
        req = req.header("last-event-id", last);
    }
    let res = app.oneshot(req.body(Body::empty()).expect("a request")).await.expect("a response");
    assert_eq!(res.status(), StatusCode::OK);
    let mut text = String::new();
    let mut chunks = res.into_body().into_data_stream();
    let read = async {
        while let Some(chunk) = chunks.next().await {
            text.push_str(std::str::from_utf8(&chunk.expect("a chunk")).expect("text"));
        }
    };
    tokio::time::timeout(Duration::from_secs(20), read).await.expect("the stream ends");
    let field = |frame: &str, name: &str| {
        let line = frame.lines().find_map(|l| l.strip_prefix(name)?.strip_prefix(": "));
        line.unwrap_or_default().to_owned()
    };
    text.split("\n\n")
        .filter(|frame| frame.contains("data: "))
        .map(|frame| {
            let data = serde_json::from_str(&field(frame, "data")).expect("JSON");
            (field(frame, "id"), field(frame, "event"), data)
        })
        .collect()
}

#[tokio::test]
async fn a_stream_carries_the_output_and_goes_on_where_it_was() {
    let (app, _) = app(keyed()).await;
    let (run, lease) = running(&app).await;
    let path = format!("/v1/api/runs/{run}/events?deltas_after=0");
    let reader = tokio::spawn(stream(app.clone(), path.clone(), None));
    assert_eq!(say(&app, WORKER_KEY, &lease, 0, json!(["Hel"])).await.1["next"], json!(1));
    tokio::time::sleep(Duration::from_millis(100)).await;
    let (_, ack) = say(&app, WORKER_KEY, &lease, 1, json!(["lo", { "tool": "x" }])).await;
    assert_eq!(ack, json!({ "next": 3, "full": false }));
    complete(&app, &lease).await;

    let frames = reader.await.expect("the reader");
    let deltas: Vec<_> = frames.iter().filter(|f| f.1 == "step_delta").collect();
    let items: Vec<Value> =
        deltas.iter().flat_map(|f| f.2["items"].as_array().expect("items").clone()).collect();
    assert_eq!(items, [json!("Hel"), json!("lo"), json!({ "tool": "x" })]);
    assert_eq!(deltas[0].2["step_key"], json!("say"));
    assert_eq!(frames.last().expect("frames").1, "run_ended");
    let finished = frames.iter().position(|f| f.1 == "step_finished").expect("finished");
    let last_word = frames.iter().rposition(|f| f.1 == "step_delta").expect("a delta");
    assert!(last_word < finished, "the last words come before the end of the step");

    // From the first delta on, by the header an EventSource sends.
    let again = stream(app.clone(), path, Some(deltas[0].0.clone())).await;
    // Output and events are two orders, and each goes on exactly where it was.
    let split = |frames: &[(String, String, Value)]| {
        let (output, events): (Vec<_>, Vec<_>) =
            frames.iter().map(|f| f.2.clone()).partition(|data| data.get("n").is_some());
        (output, events)
    };
    let from = frames.iter().position(|f| f.0 == deltas[0].0).expect("the frame") + 1;
    assert_eq!(split(&again), split(&frames[from..]), "nothing twice and nothing lost");

    let plain = stream(app, format!("/v1/api/runs/{run}/events"), None).await;
    assert!(plain.iter().all(|f| f.1 != "step_delta"), "only who asks gets output");
    assert_eq!(plain[0].0, "0", "the id a reader of events alone always had");
}

#[tokio::test]
async fn a_long_poll_waits_for_the_next_words_and_says_when_there_are_no_more() {
    let (app, state) = app(keyed()).await;
    let (run, lease) = running(&app).await;
    let read = |query: String| {
        let (app, path) = (app.clone(), format!("/v1/api/runs/{run}/deltas?{query}"));
        async move { call(&app, "GET", &path, Some(READ_KEY), None).await }
    };
    let (_, page) = read(String::new()).await;
    assert_eq!(page, json!({ "deltas": [], "next": 0, "ended": false }));
    let waiting = tokio::spawn(read("wait_ms=10000".into()));
    tokio::time::sleep(Duration::from_millis(100)).await;
    say(&app, WORKER_KEY, &lease, 0, json!(["Hel"])).await;
    let (_, page) = waiting.await.expect("the reader");
    assert_eq!((&page["deltas"][0]["items"], &page["next"]), (&json!(["Hel"]), &json!(1)));

    let waiting = tokio::spawn(read("after=1&wait_ms=10000".into()));
    complete(&app, &lease).await;
    let (_, page) = waiting.await.expect("the reader");
    assert_eq!(page, json!({ "deltas": [], "next": 1, "ended": true }));
    let (_, page) = read("step=other".into()).await;
    assert_eq!(page["deltas"], json!([]));
    assert_eq!(audited(&state, "default", "list_run_deltas", "allowed").await, 4);
}

#[tokio::test]
async fn another_projects_keys_neither_speak_nor_listen() {
    let (app, state) = app(keyed()).await;
    let (run, lease) = running(&app).await;
    assert_eq!(say(&app, OTHER_WORKER_KEY, &lease, 0, json!(["x"])).await.0, StatusCode::FORBIDDEN);
    assert_eq!(say(&app, READ_KEY, &lease, 0, json!(["x"])).await.0, StatusCode::FORBIDDEN);
    for path in ["deltas", "events?deltas_after=0"] {
        let path = format!("/v1/api/runs/{run}/{path}");
        let (status, _) = call(&app, "GET", &path, Some(OTHER_READ_KEY), None).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
    }
    assert_eq!(audited(&state, "default", "list_run_deltas", "refused").await, 1);
    let many = json!(vec!["x"; 1001]);
    let (status, body) = say(&app, WORKER_KEY, &lease, 0, many).await;
    assert_eq!((status, &body["field"]), (StatusCode::BAD_REQUEST, &json!("items")));
    complete(&app, &lease).await;
    let (status, body) = say(&app, WORKER_KEY, &lease, 0, json!(["x"])).await;
    assert_eq!((status, &body["reason"]), (StatusCode::CONFLICT, &json!("run_terminal")));
}
