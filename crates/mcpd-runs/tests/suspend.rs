//! A body that asks to wait, and one that ends the run. Sections 7.9 and 7.10.

mod common;

use common::harness::{at, done, event, failure, Harness};
use mcpd_runs::model::{AttemptStatus, Lease, Resume, RunStatus, StepErrorClass, WaitTimeout};
use mcpd_runs::store::{StepCompletion, Suspension, Then, WaitFilter};
use mcpd_runs::Error;
use serde_json::{json, Value};

fn asking() -> Suspension {
    Suspension {
        event: None,
        key: None,
        timeout_ms: 60_000,
        message: Some("Refund 240?".into()),
        payload_schema: None,
        accept_parked: true,
        on_timeout: WaitTimeout::Fail,
    }
}

fn suspend(kept: Value, on: Suspension) -> StepCompletion {
    StepCompletion { then: Then::Suspend(on), ..done(kept) }
}

fn one(more: Value) -> Value {
    let mut step = json!({ "kind": "task", "id": "refund" });
    step.as_object_mut().expect("an object").extend(more.as_object().expect("an object").clone());
    json!({ "steps": [step], "output": "${steps.refund.output}" })
}

async fn asked(h: &Harness, run: &str, second: i64, on: Suspension) -> Lease {
    let lease = h.claim_one(run, at(second)).await;
    let c = suspend(json!({ "quote": 240 }), on);
    let out = h.store.complete_step(&lease.lease_id, c, at(second)).await.expect("suspend");
    assert_eq!(out.run_status, RunStatus::Running);
    lease
}

backend_tests! {
async fn a_body_asks_waits_without_a_worker_and_goes_on_with_the_answer() {
    let h = Harness::open().await;
    let schema = json!({ "type": "object", "required": ["ok"] });
    h.define("refund", one(json!({ "effect": "at_most_once" }))).await;
    let run = h.start("refund", json!({})).await;
    let first = h.claim_one(&run, at(1)).await;
    assert_eq!(first.resume, None);
    h.store.started(&first.lease_id, at(1)).await.expect("started");
    let on = Suspension { payload_schema: Some(schema), ..asking() };
    let c = StepCompletion {
        state: Some(json!({ "asked": true })),
        ..suspend(json!({ "quote": 240 }), on)
    };
    h.store.complete_step(&first.lease_id, c.clone(), at(1)).await.expect("suspend");

    assert_eq!(h.attempt(&run, "refund", 0).await.status, AttemptStatus::Suspended);
    assert!(h.store.claim("shop", "w", 5, None, at(2)).await.expect("claim").is_empty());
    let filter = WaitFilter { project: "shop".into(), ..Default::default() };
    let inbox = h.store.open_waits(filter, 10, None, at(2)).await.expect("inbox").waits;
    assert_eq!(inbox[0].step_key, "refund");
    assert_eq!(inbox[0].message.as_deref(), Some("Refund 240?"));
    // The reply was lost and the worker says it again.
    let e = h.store.complete_step(&first.lease_id, c, at(2)).await.expect_err("again");
    assert!(matches!(&e, Error::Conflict { reason, .. } if reason.as_str() == "already_applied"), "{e}");
    let report = h.store.reconcile(at(4000)).await.expect("reconcile");
    assert_eq!(report.runs_repaired, 0, "{report:?}");

    let e = h.signal(&run, "resume", Some(json!({})), at(3)).await.expect_err("no ok");
    assert!(e.to_string().contains("ok"), "{e}");
    h.signal(&run, "resume", Some(json!({ "ok": true })), at(3)).await.expect("signal");
    let second = h.claim_one(&run, at(4)).await;
    assert_eq!(second.attempt, 1);
    assert_eq!(second.idempotency_key, first.idempotency_key);
    assert_eq!(second.state, json!({ "asked": true }));
    let resume = second.resume.clone().expect("an answer");
    assert_eq!(resume.payload, Some(json!({ "ok": true })));
    assert_eq!((resume.timed_out, resume.output), (false, Some(json!({ "quote": 240 }))));
    h.store.started(&second.lease_id, at(4)).await.expect("started");
    h.store.complete_step(&second.lease_id, done(json!("paid")), at(4)).await.expect("complete");
    let ended = h.run(&run).await;
    assert_eq!((ended.status, ended.output), (RunStatus::Succeeded, Some(json!("paid"))));
    assert_eq!(ended.steps_used, 2);
}

async fn a_resumed_attempt_that_is_retried_still_has_the_answer() {
    let h = Harness::open().await;
    let retry = json!({ "retry": { "max_attempts": 2, "initial_ms": 1000 } });
    h.define("refund", one(retry)).await;
    let run = h.start("refund", json!({})).await;
    asked(&h, &run, 1, asking()).await;
    h.signal(&run, "resume", Some(json!("yes")), at(2)).await.expect("signal");
    let lease = h.claim_one(&run, at(3)).await;
    let error = failure(StepErrorClass::Retryable, "busy");
    let out = h.store.fail_step(&lease.lease_id, error, at(3)).await.expect("fail");
    assert_eq!(out.attempts_left, 1, "a suspension is not a failure and spends no retry");
    h.store.run_due_timers(at(10)).await.expect("tick");
    let again = h.claim_one(&run, at(10)).await;
    assert_eq!(again.resume.and_then(|r| r.payload), Some(json!("yes")));
}

async fn the_deadline_fails_the_step_or_resumes_it_empty_handed() {
    let h = Harness::open().await;
    h.define("refund", one(json!({}))).await;
    h.define("lax", {
        let mut body = one(json!({ "on_error": "continue" }));
        body["steps"].as_array_mut().expect("steps").push(json!({ "kind": "task", "id": "after" }));
        body
    })
    .await;
    let strict = h.start("refund", json!({})).await;
    let lax = h.start("lax", json!({})).await;
    let resumed = h.start("refund", json!({})).await;
    asked(&h, &strict, 1, asking()).await;
    asked(&h, &lax, 1, asking()).await;
    asked(&h, &resumed, 1, Suspension { on_timeout: WaitTimeout::Continue, ..asking() }).await;
    h.store.run_due_timers(at(62)).await.expect("tick");

    let ended = h.run(&strict).await;
    assert_eq!(ended.status, RunStatus::Failed);
    assert!(ended.error.expect("why").contains("timed out"));
    assert_eq!(h.attempt(&strict, "refund", 0).await.status, AttemptStatus::TimedOut);
    let after = h.claim_one(&lax, at(63)).await;
    assert_eq!(after.prior["refund"]["status"], json!("timed_out"));
    let lease = h.claim_one(&resumed, at(63)).await;
    let kept = Some(json!({ "quote": 240 }));
    assert_eq!(lease.resume, Some(Resume { timed_out: true, output: kept, ..Default::default() }));
}

async fn an_event_with_a_key_of_its_own_resumes_a_step_and_may_come_first() {
    let h = Harness::open().await;
    h.define("refund", one(json!({}))).await;
    let run = h.start("refund", json!({})).await;
    h.store.deliver_event(event("e1", "o1"), at(0)).await.expect("park");
    let on = Suspension { event: Some("approved".into()), key: Some("o1".into()), ..asking() };
    asked(&h, &run, 1, on.clone()).await;
    let lease = h.claim_one(&run, at(1)).await;
    assert!(lease.resume.expect("resumed at once").event_id.is_some());
    let again = suspend(json!(null), Suspension { accept_parked: false, ..on });
    h.store.complete_step(&lease.lease_id, again, at(2)).await.expect("a second time");
    h.store.deliver_event(event("e2", "o1"), at(3)).await.expect("deliver");
    assert_eq!(h.claim_one(&run, at(4)).await.attempt, 2);
}

async fn a_branch_that_waits_does_not_hold_up_the_others() {
    let h = Harness::open().await;
    h.define("both", json!({
        "steps": [{ "kind": "parallel", "id": "both", "branches": [
            { "kind": "task", "id": "x" }, { "kind": "task", "id": "y" }] }]
    }))
    .await;
    let run = h.start("both", json!({})).await;
    asked(&h, &run, 1, asking()).await;
    h.finish_one(&run, json!(1), at(2)).await;
    assert_eq!(h.run(&run).await.status, RunStatus::Running);
    h.signal(&run, "resume", None, at(3)).await.expect("signal");
    h.finish_one(&run, json!(2), at(4)).await;
    assert_eq!(h.run(&run).await.status, RunStatus::Succeeded);
}

async fn a_cancelled_run_leaves_no_question_open() {
    let h = Harness::open().await;
    h.define("refund", one(json!({}))).await;
    let run = h.start("refund", json!({})).await;
    asked(&h, &run, 1, asking()).await;
    h.store.cancel(&run, at(2)).await.expect("cancel");
    assert!(h.store.waits(&run).await.expect("waits").is_empty());
    assert!(h.store.timers(&run).await.expect("timers").is_empty());
}

async fn a_question_that_cannot_be_kept_writes_nothing() {
    let h = Harness::open().await;
    h.define("refund", one(json!({}))).await;
    let run = h.start("refund", json!({})).await;
    let lease = h.claim_one(&run, at(1)).await;
    for (on, field) in [
        (Suspension { timeout_ms: 0, ..asking() }, "wait.timeout_ms"),
        (Suspension { event: Some(String::new()), ..asking() }, "wait.event"),
        (Suspension { payload_schema: Some(json!(3)), ..asking() }, "wait.payload_schema"),
    ] {
        let c = suspend(json!(null), on);
        let e = h.store.complete_step(&lease.lease_id, c, at(1)).await.expect_err("refused");
        assert!(e.to_string().contains(field), "{e}");
    }
    h.store.complete_step(&lease.lease_id, done(json!(1)), at(1)).await.expect("still held");
}

async fn a_body_ends_the_run_with_its_own_output() {
    let h = Harness::open().await;
    h.define("child", json!({
        "steps": [{ "kind": "task", "id": "look" }, { "kind": "task", "id": "work" }],
        "output": "${steps.work.output}"
    }))
    .await;
    h.define("outer", json!({
        "steps": [
            { "kind": "subworkflow", "id": "sub", "definition": "child" },
            { "kind": "parallel", "id": "both", "branches": [
                { "kind": "task", "id": "x" },
                { "kind": "wait_event", "id": "y", "event": "e", "key": "k", "timeout_ms": 9000 }] },
            { "kind": "task", "id": "never" }
        ]
    }))
    .await;
    let run = h.start("outer", json!({})).await;
    let end = |v: Value| StepCompletion { then: Then::EndRun, ..done(v) };
    let look = h.store.claim("shop", "w", 1, None, at(1)).await.expect("claim").remove(0);
    h.store.complete_step(&look.lease_id, end(json!("nothing to do")), at(1)).await.expect("end");
    let child = h.run(&look.run_id).await;
    assert_eq!((child.status, &child.output), (RunStatus::Succeeded, &Some(json!("nothing to do"))));
    assert_eq!(child.cursor.at.step(), Some("look"));

    let x = h.claim_one(&run, at(2)).await;
    assert_eq!(x.prior["sub"]["output"], json!("nothing to do"), "the parent goes on");
    h.store.complete_step(&x.lease_id, end(json!({ "done": "early" })), at(2)).await.expect("end");
    let ended = h.run(&run).await;
    assert_eq!((ended.status, ended.output), (RunStatus::Succeeded, Some(json!({ "done": "early" }))));
    assert!(h.store.waits(&run).await.expect("waits").is_empty());
    let last = h.store.events(&run, -1, 1000).await.expect("events").events.pop().expect("one");
    assert_eq!(last.payload["ended_by"], json!("both/x"));
}
}
