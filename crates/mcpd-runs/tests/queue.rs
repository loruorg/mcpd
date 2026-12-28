//! Section 5.4: how many runs are under way at once, and which go first.

mod common;

use common::harness::{at, done, failure, Harness};
use mcpd_runs::model::{Lease, RunStatus, StepErrorClass};
use mcpd_runs::store::{Rerun, RunFilter, StartRun};
use mcpd_runs::Error;
use serde_json::{json, Value};

/// Two steps, held to `rule`.
fn held_to(rule: Value) -> Value {
    json!({
        "concurrency": rule,
        "steps": [{ "kind": "task", "id": "first" }, { "kind": "task", "id": "second" }]
    })
}

async fn start(h: &Harness, definition: &str, input: Value, priority: Option<i64>) -> String {
    let req = StartRun {
        project: "shop".into(),
        definition_id: definition.into(),
        input: Some(input),
        priority,
        ..Default::default()
    };
    h.store.start_run(req, at(0)).await.expect("start").run_id
}

async fn claim(h: &Harness, max: usize) -> Vec<Lease> {
    h.store.claim("shop", "w", max, None, at(1)).await.expect("claim")
}

async fn finish(h: &Harness, lease: &Lease) {
    h.store.complete_step(&lease.lease_id, done(json!(1)), at(2)).await.expect("complete");
}

fn runs_of(leases: &[Lease]) -> Vec<&str> {
    leases.iter().map(|l| l.run_id.as_str()).collect()
}

backend_tests! {
async fn runs_of_one_key_share_a_limit_until_they_end() {
    let h = Harness::open().await;
    h.define("sync", held_to(json!({ "limit": 1, "key": "${input.shop}" }))).await;
    let a1 = start(&h, "sync", json!({ "shop": "a" }), None).await;
    let a2 = start(&h, "sync", json!({ "shop": "a" }), None).await;
    let b1 = start(&h, "sync", json!({ "shop": "b" }), None).await;

    let mut leases = claim(&h, 10).await;
    leases.sort_by_key(|l| l.run_id != a1 && l.run_id != a2);
    assert_eq!(leases.len(), 2, "one run of each shop");
    let (first, other) = if leases[0].run_id == a1 { (&a1, &a2) } else { (&a2, &a1) };
    assert_eq!(leases[1].run_id, b1);
    assert!(h.run(first).await.slot_at.is_some());
    assert_eq!(h.run(other).await.slot_at, None);
    assert_eq!(h.run(other).await.status, RunStatus::Running, "it waits, it does not fail");
    assert_eq!(claim(&h, 10).await, []);

    // Between its steps the run keeps the slot.
    finish(&h, &leases[0]).await;
    let next = claim(&h, 10).await;
    assert_eq!(runs_of(&next), [first.as_str()]);
    finish(&h, &next[0]).await;
    assert_eq!(h.run(first).await.status, RunStatus::Succeeded);
    assert_eq!(runs_of(&claim(&h, 10).await), [other.as_str()], "the end gives it back");
}

async fn a_failed_and_a_cancelled_run_give_their_slot_back() {
    let h = Harness::open().await;
    h.define("sync", held_to(json!({ "limit": 1 }))).await;
    for _ in 0..3 {
        start(&h, "sync", json!({}), None).await;
    }
    let lease = claim(&h, 10).await.remove(0);
    h.store.started(&lease.lease_id, at(1)).await.expect("started");
    let error = failure(StepErrorClass::Fatal, "broken");
    h.store.fail_step(&lease.lease_id, error, at(2)).await.expect("fail");
    let lease = claim(&h, 10).await.remove(0);
    h.store.cancel(&lease.run_id, at(3)).await.expect("cancel");
    assert_eq!(claim(&h, 10).await.len(), 1);
}

async fn a_rule_per_step_counts_what_workers_hold() {
    let h = Harness::open().await;
    h.define("call", json!({
        "concurrency": { "limit": 2, "per": "step" },
        "steps": [{ "kind": "parallel", "id": "both", "branches": [
            { "kind": "task", "id": "x" }, { "kind": "task", "id": "y" }] }]
    }))
    .await;
    start(&h, "call", json!({}), None).await;
    start(&h, "call", json!({}), None).await;
    let held = claim(&h, 10).await;
    assert_eq!(held.len(), 2);
    assert_eq!(claim(&h, 10).await, []);
    finish(&h, &held[0]).await;
    assert_eq!(claim(&h, 10).await.len(), 1, "one place, one step");
}

async fn a_run_that_waits_keeps_its_slot_and_holds_no_step() {
    let h = Harness::open().await;
    for (id, per) in [("by_run", "run"), ("by_step", "step")] {
        h.define(id, json!({
            "concurrency": { "limit": 1, "per": per },
            "steps": [
                { "kind": "task", "id": "ask" },
                { "kind": "wait_event", "id": "answer", "event": "e", "key": "k", "timeout_ms": 9_000_000 }
            ]
        }))
        .await;
        start(&h, id, json!({}), None).await;
        start(&h, id, json!({}), None).await;
        let lease = claim(&h, 10).await.remove(0);
        finish(&h, &lease).await;
        assert_eq!(claim(&h, 10).await.len(), usize::from(per == "step"), "{per}");
        for run in h.store.list_runs(
            RunFilter { project: "shop".into(), ..Default::default() }, 10, None,
        ).await.expect("list").runs {
            h.store.cancel(&run.run_id, at(3)).await.expect("cancel");
        }
    }
}

async fn a_reached_limit_hides_no_other_run() {
    let h = Harness::open().await;
    h.define("sync", held_to(json!({ "limit": 1 }))).await;
    h.define("fan", json!({ "steps": [{
        "kind": "foreach", "id": "each", "over": "input.items", "max_items": 20, "concurrency": 1,
        "body": { "kind": "task", "id": "one" }
    }] }))
    .await;
    h.define("free", json!({ "steps": [{ "kind": "task", "id": "a" }] })).await;
    for _ in 0..5 {
        start(&h, "sync", json!({}), Some(1)).await;
    }
    start(&h, "fan", json!({ "items": (0..20).collect::<Vec<_>>() }), Some(1)).await;
    let free = start(&h, "free", json!({}), None).await;
    let mut seen = Vec::new();
    for _ in 0..3 {
        let lease = claim(&h, 1).await.pop().expect("each claim finds what it may offer");
        seen.push(lease.definition_id);
    }
    seen.sort();
    assert_eq!(seen, ["fan", "free", "sync"]);
    assert_eq!(h.run(&free).await.concurrency, None);
    assert_eq!(claim(&h, 1).await, []);
}

async fn a_child_works_in_the_slot_of_the_ancestor_it_would_wait_for() {
    let h = Harness::open().await;
    let rule = json!({ "limit": 1, "key": "${input.shop}" });
    h.define("outer", json!({
        "concurrency": rule.clone(),
        "steps": [
            { "kind": "task", "id": "begin" },
            { "kind": "subworkflow", "id": "sub", "definition": "middle", "input": "${input}",
              "when": { "path": "input.deep", "op": "eq", "value": true } }
        ]
    }))
    .await;
    h.define("middle", json!({
        "concurrency": rule,
        "steps": [{ "kind": "subworkflow", "id": "sub", "definition": "outer",
                    "input": { "shop": "${input.shop}" } }]
    }))
    .await;
    let root = start(&h, "outer", json!({ "shop": "a", "deep": true }), Some(7)).await;
    finish(&h, &claim(&h, 1).await[0]).await;
    let inner = claim(&h, 1).await.pop().expect("the inner run is not stuck");
    let run = h.run(&inner.run_id).await;
    assert_eq!((run.definition_id.as_str(), run.concurrency, run.priority), ("outer", None, 7));
    finish(&h, &inner).await;
    assert_eq!(h.run(&root).await.status, RunStatus::Succeeded);
}

async fn the_higher_priority_goes_first_and_then_the_older() {
    let h = Harness::open().await;
    h.define("low", json!({ "priority": -5, "steps": [{ "kind": "task", "id": "a" }] })).await;
    let low = start(&h, "low", json!({}), None).await;
    let raised = start(&h, "low", json!({}), Some(20)).await;
    h.define("usual", json!({ "steps": [{ "kind": "task", "id": "a" }] })).await;
    let usual = start(&h, "usual", json!({}), None).await;
    let order = claim(&h, 10).await;
    assert_eq!(runs_of(&order), [raised.as_str(), &usual, &low]);

    h.store.cancel(&raised, at(2)).await.expect("cancel");
    let req = Rerun { run_id: raised, ..Default::default() };
    assert_eq!(h.store.rerun(req, at(3)).await.expect("rerun").priority, 20);
    let req = StartRun {
        project: "shop".into(),
        definition_id: "low".into(),
        priority: Some(101),
        ..Default::default()
    };
    let e = h.store.start_run(req, at(3)).await.expect_err("out of range");
    assert!(matches!(&e, Error::Invalid(m) if m.contains("-100 and 100")), "{e}");
}

async fn a_rule_that_cannot_be_kept_is_refused() {
    let h = Harness::open().await;
    let step = json!([{ "kind": "task", "id": "a" }]);
    for (body, field) in [
        (json!({ "concurrency": { "limit": 0 }, "steps": step }), "concurrency.limit"),
        (json!({ "concurrency": { "limit": 1, "key": "${steps.a.output}" }, "steps": step }), "concurrency.key"),
        (json!({ "concurrency": { "limit": 1, "per": "day" }, "steps": step }), "day"),
        (json!({ "priority": 1000, "steps": step }), "priority"),
    ] {
        let e = h.store.put_definition(Harness::document("bad", Some(1), body)).await;
        let e = e.expect_err("refused").to_string();
        assert!(e.contains(field), "{e}");
    }
}

async fn many_claims_at_once_keep_the_limit() {
    let h = Harness::open().await;
    h.define("sync", held_to(json!({ "limit": 3 }))).await;
    for _ in 0..12 {
        start(&h, "sync", json!({}), None).await;
    }
    let one = || h.store.claim("shop", "w", 2, None, at(1));
    let (a, b, c, d) = tokio::join!(one(), one(), one(), one());
    // A claim that lost every race answers with an error and took nothing.
    let taken: usize = [a, b, c, d].into_iter().map(|c| c.map_or(0, |leases| leases.len())).sum();
    let rest = claim(&h, 10).await.len();
    assert_eq!(taken + rest, 3);
}
}
