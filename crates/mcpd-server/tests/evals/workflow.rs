//! Experiments the daemon runs through a workflow definition.
//!
//! A scripted worker serves the runs through the run store, as a real one does
//! over HTTP, and each test drives the passes itself rather than waiting for
//! a timer.

use crate::harness::{case, daemon, Daemon};
use axum::http::StatusCode;
use mcpd_runs::{StepCompletion, StepError, StepErrorClass};
use mcpd_server::experiments::workflow::pass;
use mcpd_server::runs::drain_once;
use serde_json::{json, Value};
use time::OffsetDateTime;

/// One step that echoes its input, so the answer is whatever the worker says.
async fn define(d: &Daemon) {
    let body = json!({
        "id": "answer", "kind": "workflow",
        "body": {
            "limits": {"max_steps": 5, "run_timeout_ms": 600_000},
            "input_schema": {"type": "object", "required": ["q"]},
            "steps": [{"kind": "task", "id": "reply", "input": {"q": "${input.q}"},
                       "retry": {"max_attempts": 1}}],
            "output": "${steps.reply.output.text}"
        }
    });
    d.ok("POST", "/v1/api/definitions", Some(body)).await;
}

/// Serve every step that is waiting. Returns how many there were.
async fn serve(d: &Daemon, answer: impl Fn(&str) -> Result<&'static str, &'static str>) -> usize {
    let store = d.state.runs.clone().expect("a run store");
    let now = OffsetDateTime::now_utc();
    let leases = store.claim("a", "worker", 100, None, now).await.expect("claim");
    let n = leases.len();
    for l in leases {
        store.started(&l.lease_id, now).await.expect("started");
        match answer(l.input["q"].as_str().expect("a question")) {
            Ok(text) => {
                let done = StepCompletion {
                    output: Some(json!({ "text": text })),
                    state: None,
                    usage: None,
                    cost_usd: Some(0.25),
                    ..Default::default()
                };
                store.complete_step(&l.lease_id, done, now).await.expect("complete");
            }
            Err(message) => {
                let failed = StepError {
                    class: StepErrorClass::Fatal,
                    message: message.to_owned(),
                    details: None,
                    retry_after_ms: None,
                };
                store.fail_step(&l.lease_id, failed, now).await.expect("fail");
            }
        }
    }
    while drain_once(&d.state).await > 0 {}
    n
}

fn ask(id: &str, q: &str, expected: &str) -> Value {
    let mut c = case(id, json!({ "q": q }));
    c["expected"] = json!(expected);
    c
}

async fn held(d: &Daemon) -> Value {
    d.ok("GET", "/v1/api/experiments?project=a", None).await[0].clone()
}

#[tokio::test]
async fn a_dataset_runs_through_a_definition_and_is_scored_when_the_last_run_ends() {
    let d = daemon().await;
    define(&d).await;
    let cases = json!([ask("a", "1+1", "2"), ask("b", "2+2", "4"), ask("c", "boom", "x")]);
    let set = d.dataset(json!({}), cases).await;
    let e = d
        .ok(
            "POST",
            "/v1/api/experiments/run",
            Some(json!({
                "dataset_id": set, "definition_id": "answer", "scorers": ["exact_match", "no_errors"],
                "concurrency": 2, "pass_marks": {"gates": [],
                    "thresholds": [{"scorer_id": "exact_match", "min": 0.6}]}
            })),
        )
        .await;
    assert_eq!((&e["status"], &e["item_count"]), (&json!("running"), &json!(3)));
    assert_eq!(e["workflow"], json!({"definition_id": "answer", "version": 1, "concurrency": 2}));
    assert_eq!(e["dataset_version"], 1);

    let reply = |q: &str| match q {
        "1+1" => Ok("2"),
        "2+2" => Ok("4"),
        _ => Err("the model refused"),
    };
    assert_eq!(pass(&d.state).await.unwrap(), 1);
    assert_eq!(pass(&d.state).await.unwrap(), 1, "a pass with nothing new starts nothing");
    assert_eq!(serve(&d, reply).await, 2, "no more than `concurrency` cases run at once");
    pass(&d.state).await.unwrap();
    assert_eq!(serve(&d, reply).await, 1);
    assert_eq!(pass(&d.state).await.unwrap(), 0, "scored and finished in the same pass");

    let e = held(&d).await;
    assert_eq!(e["status"], "succeeded", "a failed case is a result: {e}");
    assert_eq!(e["verdict"]["status"], "passed", "{}", e["verdict"]);
    // The run that failed answered nothing, so it has no `exact_match` to
    // average, and the verdict says so.
    assert_eq!(e["summary"]["exact_match"], 1.0);
    assert_eq!(e["verdict"]["marks"][0]["missing"], 1);
    let id = e["experiment_id"].as_str().unwrap();
    let r = d.ok("GET", &format!("/v1/api/experiments/{id}/results"), None).await;
    assert_eq!((&r["runs"], &r["failed"]), (&json!(3), &json!(1)));
    let row = |item: &str| {
        r["items"].as_array().unwrap().iter().find(|i| i["item_id"] == item).cloned().unwrap()
    };
    assert_eq!((&row("a")["output_preview"], &row("a")["expected"]), (&json!("2"), &json!("2")));
    assert_eq!(row("c")["status"], "error");
    assert_eq!(row("c")["scores"]["no_errors"], 0.0);
    assert_eq!(pass(&d.state).await.unwrap(), 0, "a finished experiment is left alone");
}

#[tokio::test]
async fn turns_run_one_after_another_on_one_thread_and_stop_at_a_failure() {
    let d = daemon().await;
    define(&d).await;
    let turns = |id: &str, qs: &[&str]| {
        let mut c = case(id, Value::Null);
        c["turns"] =
            qs.iter().map(|q| json!({"input": {"q": q}, "expected": q.to_uppercase()})).collect();
        c
    };
    let set = d
        .dataset(json!({}), json!([turns("ok", &["one", "two"]), turns("bad", &["boom", "never"])]))
        .await;
    let body = json!({"dataset_id": set, "definition_id": "answer", "scorers": ["exact_match"]});
    let e = d.ok("POST", "/v1/api/experiments/run", Some(body)).await;
    let id = e["experiment_id"].as_str().unwrap().to_owned();
    let reply = |q: &str| match q {
        "one" => Ok("ONE"),
        "two" => Ok("nope"),
        "boom" => Err("no"),
        other => panic!("the turn {other:?} was sent after one that failed"),
    };
    pass(&d.state).await.unwrap();
    assert_eq!(serve(&d, reply).await, 2, "only the first turn of each case");
    pass(&d.state).await.unwrap();
    assert_eq!(serve(&d, reply).await, 1);
    assert_eq!(pass(&d.state).await.unwrap(), 0);
    let r = d.ok("GET", &format!("/v1/api/experiments/{id}/results"), None).await;
    let of = |item: &str| -> Vec<Value> {
        r["items"].as_array().unwrap().iter().filter(|i| i["item_id"] == item).cloned().collect()
    };
    assert_eq!(of("ok").iter().map(|i| i["expected"].clone()).collect::<Vec<_>>(), ["ONE", "TWO"]);
    assert_eq!(
        of("ok").iter().map(|i| i["scores"]["exact_match"].clone()).collect::<Vec<_>>(),
        [1.0, 0.0],
        "each turn is marked against its own answer"
    );
    assert_eq!(of("bad").len(), 1);
    let traces = d.ok("GET", &format!("/v1/api/traces?project=a&experiment_id={id}"), None).await;
    let thread = format!("{id}:ok");
    let on: usize = traces["traces"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| t["correlation"]["thread_id"] == json!(thread))
        .count();
    assert_eq!(on, 2, "{traces}");
}

#[tokio::test]
async fn a_cancelled_experiment_cancels_its_runs_and_a_restart_loses_nothing() {
    let d = daemon().await;
    define(&d).await;
    let set = d.dataset(json!({}), json!([ask("a", "1", "1"), ask("b", "2", "2")])).await;
    let body =
        json!({"dataset_id": set, "definition_id": "answer", "scorers": [], "concurrency": 1});
    let e = d.ok("POST", "/v1/api/experiments/run", Some(body)).await;
    let id = e["experiment_id"].as_str().unwrap().to_owned();
    pass(&d.state).await.unwrap();
    // A crash after the run started and before the case was recorded: the same
    // key finds the same run.
    let first = d.state.store.list_experiment_cases("a", &id).await.unwrap();
    assert_eq!(first.len(), 1);
    d.state.store.delete_experiment("a", &id).await.unwrap();
    d.state.store.put_experiment(&serde_json::from_value(e).unwrap()).await.unwrap();
    pass(&d.state).await.unwrap();
    assert_eq!(d.state.store.list_experiment_cases("a", &id).await.unwrap(), first);

    let uri = format!("/v1/api/experiments/{id}");
    d.refused("PATCH", &uri, Some(json!({"status": "succeeded"})), StatusCode::CONFLICT).await;
    let e = d.ok("PATCH", &uri, Some(json!({"status": "cancelled"}))).await;
    assert_eq!(e["status"], "cancelled");
    let run = d.state.runs.as_ref().unwrap().get_run(&first[0].run_id).await.unwrap();
    assert_eq!(run.status.as_str(), "cancelled");
    assert_eq!(pass(&d.state).await.unwrap(), 0);
    assert_eq!(held(&d).await["status"], "cancelled");
}

#[tokio::test]
async fn what_cannot_run_is_refused_or_ends_the_experiment_with_its_reason() {
    let d = daemon().await;
    define(&d).await;
    let set = d.dataset(json!({}), json!([case("odd", json!("not an object"))])).await;
    let start = |change: Value| {
        let mut b =
            json!({"project": "a", "dataset_id": set, "definition_id": "answer", "scorers": []});
        for (k, v) in change.as_object().unwrap() {
            b[k] = v.clone();
        }
        b
    };
    let uri = "/v1/api/experiments/run";
    for (change, want) in [
        (json!({"dataset_id": "nope"}), StatusCode::NOT_FOUND),
        (json!({"definition_id": "nope"}), StatusCode::NOT_FOUND),
        (json!({"dataset_version": 7}), StatusCode::NOT_FOUND),
        (json!({"scorers": ["nope"]}), StatusCode::BAD_REQUEST),
        (json!({"concurrency": 0}), StatusCode::BAD_REQUEST),
        (json!({"pass_marks": {"gates": [], "thresholds": []}}), StatusCode::BAD_REQUEST),
    ] {
        d.refused("POST", uri, Some(start(change)), want).await;
    }
    let empty = d.dataset(json!({}), json!([])).await;
    d.refused("POST", uri, Some(start(json!({"dataset_id": empty}))), StatusCode::BAD_REQUEST)
        .await;
    d.closed_to_others(&[("POST", uri.to_owned(), Some(start(json!({}))))]).await;
    let (status, v) = d.call("POST", uri, "a-write-only", Some(start(json!({})))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "a key that may not start runs started one: {v}");
    assert_eq!(d.ok("GET", "/v1/api/experiments?project=a", None).await, json!([]));

    // The definition refuses this case's input, which waiting will not fix.
    d.ok("POST", uri, Some(start(json!({})))).await;
    assert_eq!(pass(&d.state).await.unwrap(), 0);
    let e = held(&d).await;
    assert_eq!(e["status"], "failed");
    let why = e["error"].as_str().unwrap();
    assert!(why.contains("case odd") && why.contains("input_schema"), "{why}");
}
