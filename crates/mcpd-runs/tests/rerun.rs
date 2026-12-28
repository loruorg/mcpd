//! Section 5.3: a new run from one that has ended.

mod common;

use common::harness::{at, done, failure, t0, Harness};
use mcpd_runs::model::{AttemptStatus, Run, RunEventKind, RunStatus, StepErrorClass, StepKind};
use mcpd_runs::store::{Rerun, RunFilter, StepCompletion};
use mcpd_runs::{Error, Result};
use serde_json::{json, Value};
use time::OffsetDateTime;

/// Three steps, each reading the one before.
fn chain() -> Value {
    json!({
        "steps": [
            { "kind": "task", "id": "fetch" },
            { "kind": "task", "id": "draft", "input": { "from": "${steps.fetch.output}" } },
            { "kind": "task", "id": "send", "input": { "text": "${steps.draft.output}" } }
        ],
        "output": "${steps.send.output}"
    })
}

async fn rerun(h: &Harness, run_id: &str, from: Option<&str>) -> Result<Run> {
    let req =
        Rerun { run_id: run_id.into(), from_step: from.map(Into::into), ..Default::default() };
    h.store.rerun(req, at(100)).await
}

async fn fail_one(h: &Harness, run_id: &str, now: OffsetDateTime) {
    let lease = h.claim_one(run_id, now).await;
    h.store.started(&lease.lease_id, now).await.expect("started");
    let error = failure(StepErrorClass::Fatal, "broken");
    h.store.fail_step(&lease.lease_id, error, now).await.expect("fail");
}

fn invalid(e: Error) -> String {
    match e {
        Error::Invalid(m) => m,
        other => panic!("expected a refusal, got {other}"),
    }
}

backend_tests! {
async fn a_failed_run_goes_on_from_the_step_that_failed() {
    let h = Harness::open().await;
    h.define("chain", chain()).await;
    let source = h.start("chain", json!({ "n": 1 })).await;
    h.finish_one(&source, json!("page"), at(1)).await;
    fail_one(&h, &source, at(2)).await;
    let before = h.run(&source).await;

    let run = rerun(&h, &source, Some("draft")).await.expect("rerun");
    assert_ne!(run.run_id, source);
    assert_ne!(run.trace_id, before.trace_id);
    assert_eq!(run.root_run_id, run.run_id);
    assert_eq!((run.rerun_of.as_deref(), run.rerun_from.as_deref()), (Some(&*source), Some("draft")));
    assert_eq!(run.input, Some(json!({ "n": 1 })));
    assert_eq!(run.correlation["user_id"], json!("u_7"));
    assert_eq!(run.correlation["run_id"], json!(run.run_id));
    assert_eq!((run.steps_used, run.cursor.index), (0, 1));

    let copied = h.attempt(&run.run_id, "fetch", 0).await;
    assert_eq!(copied.output, Some(json!("page")));
    assert_eq!(copied.copied_from.as_deref(), Some(&*source));
    assert_eq!(copied.lease_id, None, "a lease addresses the source's row and no other");
    let lease = h.claim_one(&run.run_id, at(101)).await;
    assert_eq!(lease.input, json!({ "from": "page" }));
    assert_eq!(lease.prior["fetch"]["output"], json!("page"));
    assert!(lease.prior.get("draft").is_none(), "what failed is not carried over");
    h.store.complete_step(&lease.lease_id, done(json!("text")), at(101)).await.expect("complete");
    h.finish_one(&run.run_id, json!("sent"), at(102)).await;
    assert_eq!(h.run(&run.run_id).await.output, Some(json!("sent")));

    assert_eq!(h.run(&source).await, before, "the source did not change");
    let started = h.store.events(&run.run_id, -1, 1).await.expect("events").events.remove(0);
    assert_eq!(started.kind, RunEventKind::RunStarted);
    assert_eq!(started.payload["rerun_of"], json!(source));
    assert_eq!(started.payload["from_step"], json!("draft"));
}

async fn without_a_step_it_is_the_same_start_again() {
    let h = Harness::open().await;
    h.define("chain", chain()).await;
    let source = h.start("chain", json!({ "n": 1 })).await;
    h.finish_one(&source, json!("page"), at(1)).await;
    h.store.cancel(&source, at(2)).await.expect("cancel");
    let req = Rerun {
        run_id: source.clone(),
        input: Some(json!({ "n": 2 })),
        idempotency_key: Some("again".into()),
        ..Default::default()
    };
    let run = h.store.rerun(req.clone(), at(3)).await.expect("rerun");
    assert_eq!(run.input, Some(json!({ "n": 2 })));
    assert_eq!(run.rerun_from, None);
    let attempts = h.store.attempts(&run.run_id).await.expect("attempts");
    assert_eq!(attempts.len(), 1, "nothing is copied");
    assert_eq!(attempts[0].status, AttemptStatus::Pending);
    let same = h.store.rerun(req, at(4)).await.expect("a repost");
    assert_eq!(same.run_id, run.run_id);

    let filter = RunFilter {
        project: "shop".into(),
        rerun_of: Some(source),
        ..Default::default()
    };
    let listed = h.store.list_runs(filter, 10, None).await.expect("list").runs;
    assert_eq!(listed.iter().map(|r| &r.run_id).collect::<Vec<_>>(), [&run.run_id]);
}

async fn a_run_that_is_going_and_a_step_it_did_not_reach_are_refused() {
    let h = Harness::open().await;
    h.define("chain", chain()).await;
    let source = h.start("chain", json!({})).await;
    let e = invalid(rerun(&h, &source, None).await.expect_err("running"));
    assert!(e.contains("still running"), "{e}");
    fail_one(&h, &source, at(1)).await;
    let e = invalid(rerun(&h, &source, Some("send")).await.expect_err("not reached"));
    assert!(e.contains("before it reached"), "{e}");
    let e = invalid(rerun(&h, &source, Some("nope")).await.expect_err("no such step"));
    assert!(e.contains("no step"), "{e}");
    rerun(&h, &source, Some("fetch")).await.expect("the step it failed at");
}

async fn a_step_inside_another_names_its_container() {
    let h = Harness::open().await;
    let body = json!({ "steps": [{ "kind": "parallel", "id": "checks", "branches": [
        { "kind": "task", "id": "fraud" }, { "kind": "task", "id": "stock" }
    ] }] });
    h.define("fan", body).await;
    let source = h.start("fan", json!({})).await;
    fail_one(&h, &source, at(1)).await;
    let e = invalid(rerun(&h, &source, Some("fraud")).await.expect_err("a branch"));
    assert!(e.contains("\"checks\""), "{e}");
    let run = rerun(&h, &source, Some("checks")).await.expect("rerun");
    assert_eq!(h.pending(&run.run_id).await.len(), 2, "the whole node runs again");
}

async fn a_new_version_is_taken_when_what_came_before_is_the_same() {
    let h = Harness::open().await;
    h.define("chain", chain()).await;
    let source = h.start("chain", json!({})).await;
    h.finish_one(&source, json!("page"), at(1)).await;
    fail_one(&h, &source, at(2)).await;

    let mut fixed = chain();
    fixed["steps"][1]["input"] = json!({ "page": "${steps.fetch.output}" });
    h.store.put_definition(Harness::document("chain", Some(2), fixed)).await.expect("v2");
    let mut other = chain();
    other["steps"][0]["input"] = json!({ "page": 2 });
    h.store.put_definition(Harness::document("chain", Some(3), other)).await.expect("v3");
    let mut moved = chain();
    let steps = moved["steps"].as_array_mut().expect("steps");
    steps.insert(0, json!({ "kind": "task", "id": "first" }));
    h.store.put_definition(Harness::document("chain", Some(4), moved)).await.expect("v4");

    let with = |version| Rerun {
        run_id: source.clone(),
        from_step: Some("draft".into()),
        version: Some(version),
        ..Default::default()
    };
    let run = h.store.rerun(with(2), at(3)).await.expect("the same before");
    assert_eq!(run.definition_version, 2);
    let lease = h.claim_one(&run.run_id, at(4)).await;
    assert_eq!(lease.input, json!({ "page": "page" }), "the new step reads the copied output");
    let e = invalid(h.store.rerun(with(3), at(3)).await.expect_err("fetch changed"));
    assert!(e.contains("\"fetch\"") && e.contains("version 3"), "{e}");
    h.store.rerun(with(4), at(3)).await.expect_err("draft moved");
}

async fn an_at_most_once_step_that_started_is_not_repeated_unasked() {
    let h = Harness::open().await;
    let mut body = chain();
    body["steps"][2]["effect"] = json!("at_most_once");
    h.define("chain", body).await;
    let source = h.start("chain", json!({})).await;
    h.finish_one(&source, json!("page"), at(1)).await;
    h.finish_one(&source, json!("text"), at(2)).await;
    fail_one(&h, &source, at(3)).await;

    let e = rerun(&h, &source, Some("draft")).await.expect_err("send already started");
    assert!(matches!(&e, Error::WouldRepeat { steps } if steps == &["send"]), "{e}");
    let filter = RunFilter { project: "shop".into(), ..Default::default() };
    assert_eq!(h.store.list_runs(filter, 9, None).await.expect("list").runs.len(), 1);
    let known = Rerun {
        run_id: source.clone(),
        from_step: Some("draft".into()),
        repeat_at_most_once: true,
        ..Default::default()
    };
    h.store.rerun(known, at(4)).await.expect("said so");
}

async fn an_at_most_once_step_that_never_started_is_free_to_run() {
    let h = Harness::open().await;
    let mut body = chain();
    body["steps"][0]["effect"] = json!("at_most_once");
    body["steps"][2]["effect"] = json!("at_most_once");
    h.define("chain", body).await;
    let source = h.start("chain", json!({})).await;
    h.finish_one(&source, json!("page"), at(1)).await;
    fail_one(&h, &source, at(2)).await;
    // `fetch` started and is copied, not run. `send` was never reached.
    rerun(&h, &source, Some("draft")).await.expect("rerun");
    let e = rerun(&h, &source, None).await.expect_err("fetch would run again");
    assert!(matches!(&e, Error::WouldRepeat { steps } if steps == &["fetch"]), "{e}");
}

async fn the_state_is_what_the_copied_steps_left() {
    let h = Harness::open().await;
    h.define("chain", chain()).await;
    let source = h.start("chain", json!({})).await;
    for (i, state) in [json!({ "a": 1, "b": 1 }), json!({ "b": 2 }), json!({ "c": 3 })]
        .into_iter()
        .enumerate()
    {
        let now = at(i as i64 + 1);
        let lease = h.claim_one(&source, now).await;
        let completion = StepCompletion { state: Some(state), ..done(json!(i)) };
        h.store.complete_step(&lease.lease_id, completion, now).await.expect("complete");
    }
    assert_eq!(h.run(&source).await.state, json!({ "a": 1, "b": 2, "c": 3 }));
    let run = rerun(&h, &source, Some("draft")).await.expect("rerun");
    assert_eq!(run.state, json!({ "a": 1, "b": 1 }));
    let run = rerun(&h, &source, Some("send")).await.expect("rerun");
    assert_eq!(run.state, json!({ "a": 1, "b": 2 }));
    assert_eq!(rerun(&h, &source, None).await.expect("rerun").state, json!({}));

    // A source from before attempts recorded what they sent.
    h.store.exec("UPDATE step_attempts SET state_patch = NULL", &[]).await;
    let run = rerun(&h, &source, Some("draft")).await.expect("rerun");
    assert_eq!(run.state, json!({ "a": 1, "b": 2, "c": 3 }), "the end state is all there is");
}

async fn every_kind_of_step_before_the_start_is_carried_over() {
    let h = Harness::open().await;
    h.define("child", json!({
        "steps": [{ "kind": "task", "id": "work", "effect": "at_most_once" }],
        "output": "${steps.work.output}"
    }))
    .await;
    h.define("wide", json!({
        "steps": [
            { "kind": "parallel", "id": "checks", "branches": [
                { "kind": "task", "id": "x" }, { "kind": "task", "id": "y" }] },
            { "kind": "foreach", "id": "each", "over": "input.items", "max_items": 5,
              "body": { "kind": "task", "id": "one" } },
            { "kind": "loop", "id": "poll", "max_iterations": 2,
              "body": { "kind": "task", "id": "check" } },
            { "kind": "subworkflow", "id": "sub", "definition": "child" },
            { "kind": "wait_event", "id": "approval", "event": "approved", "key": "k",
              "timeout_ms": 1_000_000 },
            { "kind": "task", "id": "never", "when": { "path": "input.no", "op": "exists" } },
            { "kind": "task", "id": "last", "input": {
                "x": "${steps.checks.x.output}", "each": "${steps.each.outputs}",
                "poll": "${steps.poll.outputs}", "sub": "${steps.sub.output}",
                "by": "${steps.approval.output}", "never": "${steps.never.status}" } }
        ]
    }))
    .await;
    let source = h.start("wide", json!({ "items": [1, 2] })).await;
    for n in 0..6 {
        let lease = h.claim_one(&source, at(1)).await;
        h.store.complete_step(&lease.lease_id, done(json!(n)), at(1)).await.expect("complete");
    }
    let filter = RunFilter {
        project: "shop".into(),
        definition_id: Some("child".into()),
        ..Default::default()
    };
    let child = h.store.list_runs(filter, 1, None).await.expect("list").runs.remove(0);
    h.finish_one(&child.run_id, json!("from the child"), at(2)).await;
    h.signal(&source, "approved", Some(json!("ops")), at(3)).await.expect("signal");
    let first = h.claim_one(&source, at(4)).await;
    h.store.started(&first.lease_id, at(4)).await.expect("started");
    let error = failure(StepErrorClass::Fatal, "broken");
    h.store.fail_step(&first.lease_id, error, at(4)).await.expect("fail");

    let run = rerun(&h, &source, Some("last")).await.expect("the child is not run again");
    let again = h.claim_one(&run.run_id, at(101)).await;
    assert_eq!(again.input, first.input);
    assert_eq!(again.input["sub"], json!("from the child"));
    assert_eq!(again.prior, first.prior);
    let sub = h.attempt(&run.run_id, "sub", 0).await;
    assert_eq!((sub.kind, sub.copied_from), (StepKind::Subworkflow, Some(child.run_id.clone())));

    // From the subworkflow, the child runs again, and it holds a started
    // at_most_once step.
    let e = rerun(&h, &source, Some("sub")).await.expect_err("the child's step");
    assert!(matches!(&e, Error::WouldRepeat { steps } if steps == &["sub > work"]), "{e}");

    // A run started again can be started again.
    h.store.cancel(&run.run_id, at(102)).await.expect("cancel");
    let third = rerun(&h, &run.run_id, Some("last")).await.expect("rerun of a rerun");
    assert_eq!(h.claim_one(&third.run_id, at(103)).await.input, first.input);
    let sub = h.attempt(&third.run_id, "sub", 0).await;
    assert_eq!(sub.copied_from, Some(child.run_id), "where the row began");
}

async fn an_input_the_version_refuses_starts_nothing() {
    let h = Harness::open().await;
    let mut body = chain();
    body["input_schema"] = json!({ "type": "object", "required": ["n"] });
    h.define("chain", body).await;
    let source = h.start_at("chain", json!({ "n": 1 }), t0()).await;
    h.store.cancel(&source, at(1)).await.expect("cancel");
    let req = Rerun { run_id: source, input: Some(json!({})), ..Default::default() };
    let e = invalid(h.store.rerun(req, at(2)).await.expect_err("refused"));
    assert!(e.contains("input_schema"), "{e}");
}

async fn a_succeeded_run_can_be_started_again_from_its_last_step() {
    let h = Harness::open().await;
    h.define("chain", chain()).await;
    let source = h.start("chain", json!({})).await;
    for n in 0..3 {
        h.finish_one(&source, json!(n), at(n + 1)).await;
    }
    let run = rerun(&h, &source, Some("send")).await.expect("rerun");
    h.finish_one(&run.run_id, json!("again"), at(101)).await;
    let ended = h.run(&run.run_id).await;
    assert_eq!((ended.status, ended.output), (RunStatus::Succeeded, Some(json!("again"))));
    assert_eq!(ended.steps_used, 1, "only what it ran itself");
}
}
