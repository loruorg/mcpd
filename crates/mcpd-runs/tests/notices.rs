//! Section 5.5: which ended runs somebody is still to be told about.

mod common;

use common::harness::{at, failure, Harness};
use mcpd_runs::model::StepErrorClass;
use mcpd_runs::store::{Rerun, StartRun};
use serde_json::{json, Value};

async fn start(h: &Harness, definition: &str, on_end: Option<Value>) -> String {
    let req = StartRun {
        project: "shop".into(),
        definition_id: definition.into(),
        on_end,
        ..Default::default()
    };
    h.store.start_run(req, at(0)).await.expect("start").run_id
}

async fn due(h: &Harness, second: i64) -> Vec<String> {
    let runs = h.store.runs_to_notify(10, at(second)).await.expect("read");
    runs.into_iter().map(|r| r.run_id).collect()
}

backend_tests! {
async fn a_run_is_due_from_its_end_until_somebody_was_told() {
    let h = Harness::open().await;
    h.define("one", json!({ "steps": [{ "kind": "task", "id": "a" }] })).await;
    let target = json!({ "destination_id": "ops" });
    let told = start(&h, "one", Some(target.clone())).await;
    let silent = start(&h, "one", None).await;
    assert_eq!(due(&h, 1).await, [] as [String; 0], "it has not ended");
    h.finish_one(&told, json!(1), at(2)).await;
    h.finish_one(&silent, json!(1), at(2)).await;
    assert_eq!(due(&h, 3).await, std::slice::from_ref(&told));
    assert_eq!(h.run(&told).await.on_end, Some(target.clone()));

    h.store.settle_notice(&told, Some(at(60))).await.expect("later");
    assert_eq!(due(&h, 59).await, [] as [String; 0]);
    assert_eq!(due(&h, 60).await, std::slice::from_ref(&told));
    h.store.settle_notice(&told, None).await.expect("told");
    assert_eq!(due(&h, 1000).await, [] as [String; 0]);

    let again = Rerun { run_id: told, ..Default::default() };
    let again = h.store.rerun(again, at(1001)).await.expect("rerun");
    assert_eq!(again.on_end, Some(target), "a rerun tells the same receiver");
}

async fn every_way_to_end_is_due_and_a_child_is_not() {
    let h = Harness::open().await;
    h.define("child", json!({ "steps": [{ "kind": "task", "id": "a" }] })).await;
    h.define("parent", json!({
        "limits": { "run_timeout_ms": 60_000 },
        "steps": [{ "kind": "subworkflow", "id": "sub", "definition": "child" }]
    }))
    .await;
    let target = || Some(json!({ "destination_id": "ops" }));
    let timed_out = start(&h, "parent", target()).await;
    let cancelled = start(&h, "parent", target()).await;
    let failed = start(&h, "child", target()).await;
    h.store.cancel(&cancelled, at(1)).await.expect("cancel");
    let lease = h.claim_one(&failed, at(2)).await;
    h.store.started(&lease.lease_id, at(2)).await.expect("started");
    let error = failure(StepErrorClass::Fatal, "broken");
    h.store.fail_step(&lease.lease_id, error, at(2)).await.expect("fail");
    h.store.run_due_timers(at(61)).await.expect("tick");
    assert_eq!(due(&h, 100).await, [cancelled, failed, timed_out]);
}
}
