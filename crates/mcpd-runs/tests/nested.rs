//! Child runs and waits as the branches, items and iterations of a node.

mod common;

use common::harness::{at, failure, Harness};
use mcpd_runs::model::{AttemptStatus, Run, RunStatus, StepErrorClass, StepKind};
use mcpd_runs::store::{Rerun, RunFilter};
use serde_json::{json, Value};

/// The runs `parent` started, the oldest first.
async fn children(h: &Harness, parent: &str) -> Vec<Run> {
    let filter = RunFilter {
        project: "shop".into(),
        parent_run_id: Some(parent.into()),
        ..Default::default()
    };
    let mut runs = h.store.list_runs(filter, 500, None).await.expect("list").runs;
    runs.sort_by(|a, b| a.parent_step_key.cmp(&b.parent_step_key));
    runs
}

fn keys(runs: &[Run]) -> Vec<&str> {
    runs.iter().filter_map(|r| r.parent_step_key.as_deref()).collect()
}

/// A child that answers with the one thing its step returns.
async fn define_child(h: &Harness) {
    h.define(
        "child",
        json!({
            "steps": [{ "kind": "task", "id": "work" }], "output": "${steps.work.output}"
        }),
    )
    .await;
}

async fn fail(h: &Harness, run_id: &str, second: i64) {
    let lease = h.claim_one(run_id, at(second)).await;
    h.store.started(&lease.lease_id, at(second)).await.expect("started");
    let error = failure(StepErrorClass::Fatal, "broken");
    h.store.fail_step(&lease.lease_id, error, at(second)).await.expect("fail");
}

fn each(concurrency: u32, more: Value) -> Value {
    let mut body = json!({ "kind": "subworkflow", "id": "one", "definition": "child",
                           "input": { "n": "${item}", "i": "${index}" } });
    body.as_object_mut().expect("an object").extend(more.as_object().expect("an object").clone());
    json!({
        "steps": [{ "kind": "foreach", "id": "each", "over": "input.items", "max_items": 100,
                    "concurrency": concurrency, "body": body }],
        "output": "${steps.each.outputs}"
    })
}

backend_tests! {
async fn a_parallel_joins_a_step_a_child_and_a_wait() {
    let h = Harness::open().await;
    define_child(&h).await;
    h.define("join", json!({
        "steps": [
            { "kind": "parallel", "id": "all", "branches": [
                { "kind": "task", "id": "check" },
                { "kind": "subworkflow", "id": "legal", "definition": "child",
                  "input": { "of": "${input.order}" } },
                { "kind": "wait_event", "id": "sign", "event": "signed", "key": "${input.order}",
                  "timeout_ms": 60_000 },
                { "kind": "wait_event", "id": "never", "event": "x", "key": "k", "timeout_ms": 60_000,
                  "when": { "path": "input.no", "op": "exists" } }
            ] },
            { "kind": "task", "id": "after", "input": {
                "check": "${steps.all.check.output}", "legal": "${steps.all.legal.output}",
                "sign": "${steps.all.sign.output}", "never": "${steps.all.never.status}" } }
        ]
    }))
    .await;
    let run = h.start("join", json!({ "order": "o1" })).await;
    let child = children(&h, &run).await.remove(0);
    assert_eq!(child.parent_step_key.as_deref(), Some("all/legal"));
    assert_eq!(child.input, Some(json!({ "of": "o1" })));

    h.finish_one(&run, json!("checked"), at(1)).await;
    // The reconciler finds nothing to write while two branches go on.
    let report = h.store.reconcile(at(4000)).await.expect("reconcile");
    assert_eq!(report.runs_repaired, 0, "{report:?}");
    h.signal(&run, "signed", Some(json!("ann")), at(3)).await.expect("signal");
    assert_eq!(h.run(&run).await.cursor.index, 0, "the child is still going");
    let report = h.store.reconcile(at(4000)).await.expect("reconcile");
    assert_eq!(report.runs_repaired, 0, "an answered wait is not opened again: {report:?}");
    h.finish_one(&child.run_id, json!("fine"), at(4)).await;

    let after = h.claim_one(&run, at(5)).await;
    assert_eq!(after.input, json!({
        "check": "checked", "legal": "fine", "sign": "ann", "never": "skipped"
    }));
    assert_eq!(after.prior["all"]["status"], json!("succeeded"));
    assert_eq!(h.attempt(&run, "all/never", 0).await.kind, StepKind::Wait);
}

async fn a_wait_in_a_branch_ends_the_run_or_only_itself_at_its_deadline() {
    let h = Harness::open().await;
    for (id, on_timeout) in [("strict", "fail"), ("lax", "continue")] {
        h.define(id, json!({ "steps": [{ "kind": "parallel", "id": "all", "branches": [
            { "kind": "task", "id": "a" },
            { "kind": "wait_event", "id": "b", "event": "e", "key": id, "timeout_ms": 10_000,
              "on_timeout": on_timeout }
        ] }] }))
        .await;
    }
    let (strict, lax) = (h.start("strict", json!({})).await, h.start("lax", json!({})).await);
    h.store.run_due_timers(at(11)).await.expect("tick");
    let ended = h.run(&strict).await;
    assert_eq!(ended.status, RunStatus::Failed);
    assert!(ended.error.expect("why").contains("all/b"));
    assert_eq!(h.run(&lax).await.status, RunStatus::Running, "the other branch goes on");
    h.finish_one(&lax, json!(1), at(12)).await;
    assert_eq!(h.run(&lax).await.status, RunStatus::Succeeded);
    assert_eq!(h.attempt(&lax, "all/b", 0).await.status, AttemptStatus::TimedOut);
}

async fn an_event_that_came_early_answers_a_branch_and_not_the_join() {
    let h = Harness::open().await;
    h.define("join", json!({ "steps": [{ "kind": "parallel", "id": "all", "branches": [
        { "kind": "wait_event", "id": "sign", "event": "approved", "key": "k", "timeout_ms": 60_000 },
        { "kind": "task", "id": "a" }
    ] }] }))
    .await;
    h.store.deliver_event(common::harness::event("e1", "k"), at(0)).await.expect("park");
    let run = h.start("join", json!({})).await;
    assert_eq!(h.attempt(&run, "all/sign", 0).await.status, AttemptStatus::Succeeded);
    assert_eq!(h.run(&run).await.status, RunStatus::Running);
    h.finish_one(&run, json!(1), at(1)).await;
    assert_eq!(h.run(&run).await.status, RunStatus::Succeeded);
}

async fn a_foreach_over_children_keeps_to_its_concurrency() {
    let h = Harness::open().await;
    define_child(&h).await;
    h.define("fan", each(2, json!({}))).await;
    let run = h.start("fan", json!({ "items": ["a", "b", "c"] })).await;
    let first = children(&h, &run).await;
    assert_eq!(keys(&first), ["each[0]", "each[1]"]);
    assert_eq!(first[1].input, Some(json!({ "n": "b", "i": 1 })));
    let report = h.store.reconcile(at(4000)).await.expect("reconcile");
    assert_eq!(report.runs_repaired, 0, "the one held back is not missing: {report:?}");

    h.finish_one(&first[1].run_id, json!("B"), at(1)).await;
    let now = children(&h, &run).await;
    assert_eq!(keys(&now), ["each[0]", "each[1]", "each[2]"], "one ends, one starts");
    h.finish_one(&now[2].run_id, json!("C"), at(2)).await;
    h.finish_one(&now[0].run_id, json!("A"), at(3)).await;
    assert_eq!(h.run(&run).await.output, Some(json!(["A", "B", "C"])), "in item order");
    assert_eq!(h.run(&run).await.steps_used, 3, "the root counts the whole tree");
}

async fn an_item_that_fails_follows_its_own_on_error() {
    let h = Harness::open().await;
    define_child(&h).await;
    h.define("strict", each(8, json!({}))).await;
    h.define("lax", each(8, json!({ "on_error": "continue" }))).await;
    let run = h.start("strict", json!({ "items": [1, 2] })).await;
    let kids = children(&h, &run).await;
    fail(&h, &kids[0].run_id, 1).await;
    assert_eq!(h.run(&run).await.status, RunStatus::Failed);
    assert_eq!(h.run(&kids[1].run_id).await.status, RunStatus::Cancelled);

    let run = h.start("lax", json!({ "items": [1, 2] })).await;
    let kids = children(&h, &run).await;
    fail(&h, &kids[0].run_id, 2).await;
    h.finish_one(&kids[1].run_id, json!("ok"), at(3)).await;
    assert_eq!(h.run(&run).await.output, Some(json!([null, "ok"])));
}

async fn children_that_end_where_they_start_move_the_parent_once() {
    let h = Harness::open().await;
    h.define("child", json!({
        "input_schema": { "type": "object", "required": ["ok"] },
        "steps": [{ "kind": "task", "id": "work" }]
    }))
    .await;
    let mut body = each(1, json!({ "on_error": "continue" }));
    body["steps"].as_array_mut().expect("steps").push(json!({ "kind": "task", "id": "after" }));
    h.define("fan", body).await;
    let items: Vec<u32> = (0..60).collect();
    let run = h.start("fan", json!({ "items": items })).await;
    assert_eq!(children(&h, &run).await.len(), 60, "each was refused and the next one started");
    assert_eq!(h.run(&run).await.cursor.index, 1);
    let events = h.store.events(&run, -1, 1000).await.expect("events").events;
    let moves = events.iter().filter(|e| e.kind.as_str() == "run_cursor").count();
    assert_eq!(moves, 1);
    assert_eq!(h.pending(&run).await.len(), 1);
}

async fn a_loop_runs_a_child_per_iteration_until_it_answers() {
    let h = Harness::open().await;
    define_child(&h).await;
    h.define("poll", json!({
        "steps": [{ "kind": "loop", "id": "poll", "max_iterations": 5,
                    "until": { "path": "steps.ask.output", "op": "eq", "value": "yes" },
                    "body": { "kind": "subworkflow", "id": "ask", "definition": "child",
                              "input": { "turn": "${iter.index}" } } }],
        "output": "${steps.poll.outputs}"
    }))
    .await;
    let run = h.start("poll", json!({})).await;
    for (i, answer) in ["no", "yes"].into_iter().enumerate() {
        let kids = children(&h, &run).await;
        assert_eq!(kids.len(), i + 1);
        assert_eq!(kids[i].parent_step_key, Some(format!("poll[{i}]/ask")));
        assert_eq!(kids[i].input, Some(json!({ "turn": i })));
        h.finish_one(&kids[i].run_id, json!(answer), at(i as i64 + 1)).await;
    }
    assert_eq!(h.run(&run).await.output, Some(json!(["no", "yes"])));
}

async fn a_rerun_copies_what_nested_children_answered() {
    let h = Harness::open().await;
    define_child(&h).await;
    let mut body = each(8, json!({}));
    body["steps"].as_array_mut().expect("steps").push(json!({
        "kind": "task", "id": "after", "input": "${steps.each.outputs}"
    }));
    h.define("fan", body).await;
    let run = h.start("fan", json!({ "items": [1, 2] })).await;
    for (i, kid) in children(&h, &run).await.into_iter().enumerate() {
        h.finish_one(&kid.run_id, json!(i), at(1)).await;
    }
    fail(&h, &run, 2).await;
    let req = Rerun { run_id: run, from_step: Some("after".into()), ..Default::default() };
    let again = h.store.rerun(req, at(3)).await.expect("rerun");
    assert_eq!(h.claim_one(&again.run_id, at(4)).await.input, json!([0, 1]));
    assert_eq!(children(&h, &again.run_id).await, [], "no child ran again");
}

async fn a_failed_child_in_a_branch_is_found_by_the_cause_walk() {
    let h = Harness::open().await;
    define_child(&h).await;
    h.define("join", json!({ "steps": [
        { "kind": "parallel", "id": "all", "branches": [
            { "kind": "subworkflow", "id": "legal", "definition": "child", "on_error": "continue" }
        ] },
        { "kind": "task", "id": "after", "input": { "legal": "${steps.all.legal.status}" } }
    ] }))
    .await;
    let run = h.start("join", json!({})).await;
    fail(&h, &children(&h, &run).await[0].run_id, 1).await;
    fail(&h, &run, 2).await;
    let cause = h.store.step_cause(&run, "after", 32).await.expect("cause");
    assert!(format!("{cause:?}").contains("all/legal"), "{cause:?}");
}

async fn a_body_that_is_neither_work_nor_a_child_is_refused() {
    let h = Harness::open().await;
    let wait = json!({ "kind": "wait_event", "id": "w", "event": "e", "key": "k", "timeout_ms": 1 });
    let sleep = json!({ "kind": "sleep", "id": "s", "ms": 1 });
    for (body, field) in [
        (json!({ "kind": "parallel", "id": "p", "branches": [sleep] }), "branches[0].kind"),
        (json!({ "kind": "foreach", "id": "f", "over": "input.x", "max_items": 1, "body": wait }),
         "body.kind"),
        (json!({ "kind": "loop", "id": "l", "max_iterations": 1, "body": wait }), "body.kind"),
    ] {
        let doc = Harness::document("bad", Some(1), json!({ "steps": [body] }));
        let e = h.store.put_definition(doc).await.expect_err("refused").to_string();
        assert!(e.contains(field), "{e}");
    }
}
}

#[test]
fn a_cursor_stored_before_slots_had_bodies_still_reads() {
    let slot = json!({ "step_key": "a", "kind": "task", "effect": "at_least_once",
                       "step_deadline": null });
    let old = [
        json!({ "construct": "task", "slot": slot }),
        json!({ "construct": "subworkflow", "step": "s", "child_run_id": "run_1",
                "definition_id": "d", "definition_version": 2, "span_id": "x" }),
        json!({ "construct": "wait_event", "step": "w", "event": "e", "correlation_key": "k",
                "expires_at": "2027-01-01T00:00:00Z", "accept_parked": true,
                "on_timeout": "fail" }),
        json!({ "construct": "end", "status": "succeeded" }),
    ];
    for at in old {
        let cursor = json!({ "index": 0, "at": at });
        let read: mcpd_runs::model::Cursor =
            serde_json::from_value(cursor.clone()).unwrap_or_else(|e| panic!("{e}: {cursor}"));
        let written = serde_json::to_value(&read).expect("write");
        for (key, value) in cursor["at"].as_object().expect("an object") {
            if key != "slot" {
                assert_eq!(&written["at"][key], value, "a replica on the old version reads it");
            }
        }
    }
}
