//! Sections 6.1 and 6.2: a wait that says what it asks, refuses an answer it
//! did not ask for, and is listed for whoever answers.

mod common;

use common::harness::{at, event, t0, Harness};
use mcpd_runs::model::{EventOutcome, InboundEvent, RunStatus};
use mcpd_runs::store::{Signal, WaitFilter};
use mcpd_runs::Error;
use serde_json::{json, Value};

/// One wait that asks for a boolean `approved`, keyed by the order.
fn approval() -> Value {
    json!({
        "steps": [{
            "kind": "wait_event", "id": "approval", "event": "approved",
            "key": "${input.order}", "timeout_ms": 86_400_000,
            "message": "Refund ${input.amount} for ${input.order}?",
            "payload_schema": {
                "type": "object",
                "properties": { "approved": { "type": "boolean" } },
                "required": ["approved"]
            }
        }],
        "output": "${steps.approval.output}"
    })
}

fn answer(id: &str, key: &str, payload: Option<Value>) -> InboundEvent {
    InboundEvent { payload, ..event(id, key) }
}

async fn start(h: &Harness, order: &str) -> String {
    h.start("approver", json!({ "order": order, "amount": 40 })).await
}

backend_tests! {
async fn a_payload_the_schema_refuses_leaves_the_wait_open_and_spends_no_id() {
    let h = Harness::open().await;
    h.define("approver", approval()).await;
    let run_id = start(&h, "o1").await;

    for payload in [Some(json!({ "approved": "yes" })), Some(json!({})), None] {
        let refused =
            h.store.deliver_event(answer("e1", "o1", payload), at(1)).await.expect_err("refused");
        assert!(matches!(&refused, Error::Invalid(m) if m.contains("approval")), "got {refused}");
    }
    assert_eq!(h.run(&run_id).await.status, RunStatus::Running);
    assert_eq!(h.store.waits(&run_id).await.expect("waits").len(), 1);

    let good = answer("e1", "o1", Some(json!({ "approved": true })));
    let out = h.store.deliver_event(good, at(2)).await.expect("the same id, corrected");
    assert_eq!(out.outcome, EventOutcome::Delivered);
    assert_eq!(h.run(&run_id).await.output, Some(json!({ "approved": true })));
}

async fn a_signal_is_checked_the_same_way() {
    let h = Harness::open().await;
    h.define("approver", approval()).await;
    let run_id = start(&h, "o1").await;
    let refused = h
        .signal(&run_id, "approved", Some(json!({ "approved": 1 })), at(1))
        .await
        .expect_err("refused");
    assert!(matches!(&refused, Error::Invalid(m) if m.contains("payload/approved")), "{refused}");
    let out = h
        .signal(&run_id, "approved", Some(json!({ "approved": false })), at(1))
        .await
        .expect("signal");
    assert_eq!(out.outcome, EventOutcome::Delivered);
}

async fn a_signal_can_name_the_step_that_waits() {
    let h = Harness::open().await;
    h.define("approver", approval()).await;
    let run_id = start(&h, "o1").await;
    let signal = |step: &str| Signal {
        run_id: run_id.clone(),
        event: "approved".into(),
        step_key: Some(step.into()),
        payload: Some(json!({ "approved": true })),
        event_id: None,
    };
    let missing = h.store.signal(signal("other"), at(1)).await.expect_err("no such step");
    assert!(matches!(missing, Error::NotFound { kind: "wait", .. }), "got {missing}");
    h.store.signal(signal("approval"), at(1)).await.expect("signal");
    assert_eq!(h.run(&run_id).await.status, RunStatus::Succeeded);
}

async fn a_parked_event_the_schema_refuses_stays_on_the_shelf() {
    let h = Harness::open().await;
    h.define("approver", approval()).await;
    for (id, payload) in [("bad", json!({ "note": "?" })), ("good", json!({ "approved": true }))] {
        let out = h.store.deliver_event(answer(id, "o1", Some(payload)), t0()).await.expect("park");
        assert_eq!(out.outcome, EventOutcome::Parked, "nothing waits, so nothing is checked");
    }
    let run_id = start(&h, "o1").await;
    let run = h.run(&run_id).await;
    assert_eq!(run.status, RunStatus::Succeeded, "the older event was passed over");
    assert_eq!(run.output, Some(json!({ "approved": true })));
    let left = h
        .store
        .count("SELECT COUNT(*) FROM parked_events WHERE consumed_by_run_id IS NULL", &[])
        .await;
    assert_eq!(left, 1);
}

async fn an_event_goes_to_a_wait_that_accepts_it() {
    let h = Harness::open().await;
    h.define("approver", approval()).await;
    let mut other = approval();
    other["steps"][0]["payload_schema"] = json!({ "type": "string" });
    other["steps"][0]["timeout_ms"] = json!(1_000_000);
    h.define("texter", other).await;
    let first = h.start("texter", json!({ "order": "o1", "amount": 1 })).await;
    let second = start(&h, "o1").await;
    let event = answer("e1", "o1", Some(json!({ "approved": true })));
    h.store.deliver_event(event, at(1)).await.expect("deliver");
    assert_eq!(h.run(&first).await.status, RunStatus::Running, "expires sooner, refuses it");
    assert_eq!(h.run(&second).await.status, RunStatus::Succeeded);
}

async fn the_open_waits_of_a_project_are_listed_soonest_first() {
    let h = Harness::open().await;
    h.define("approver", approval()).await;
    let mut ids = Vec::new();
    for (i, order) in ["o1", "o2", "o3"].into_iter().enumerate() {
        let input = json!({ "order": order, "amount": 40 });
        ids.push(h.start_at("approver", input, at(i as i64)).await);
    }
    let filter = || WaitFilter { project: "shop".into(), event: None };
    let page = h.store.open_waits(filter(), 2, None, at(5)).await.expect("page");
    assert_eq!(page.waits.iter().map(|w| w.run_id.clone()).collect::<Vec<_>>(), ids[..2]);
    let first = &page.waits[0];
    assert_eq!(first.message.as_deref(), Some("Refund 40 for o1?"));
    assert_eq!(first.definition_id, "approver");
    assert_eq!(first.created_at, t0());
    assert_eq!(first.payload_schema.as_ref().expect("schema")["required"], json!(["approved"]));
    let rest = h.store.open_waits(filter(), 2, page.next_cursor, at(5)).await.expect("page");
    assert_eq!(rest.waits.iter().map(|w| w.run_id.clone()).collect::<Vec<_>>(), ids[2..]);
    assert_eq!(rest.next_cursor, None);

    // Another project, another event, an ended run and a passed deadline are
    // each not something to answer.
    let elsewhere = WaitFilter { project: "other".into(), event: None };
    assert!(h.store.open_waits(elsewhere, 9, None, at(5)).await.expect("page").waits.is_empty());
    let declined = WaitFilter { event: Some("declined".into()), ..filter() };
    assert!(h.store.open_waits(declined, 9, None, at(5)).await.expect("page").waits.is_empty());
    h.store.cancel(&ids[0], at(6)).await.expect("cancel");
    assert_eq!(h.store.open_waits(filter(), 9, None, at(6)).await.expect("page").waits.len(), 2);
    let late = at(2 * 86_400);
    assert!(h.store.open_waits(filter(), 9, None, late).await.expect("page").waits.is_empty());
}
}
