//! Section 7.11: what a body says while it runs.

mod common;

use common::harness::{at, done, Harness};
use mcpd_runs::output::{DeltaPage, MAX_BYTES};
use mcpd_runs::Error;
use serde_json::{json, Value};

async fn running(h: &Harness) -> (String, String) {
    h.define("one", json!({ "steps": [{ "kind": "task", "id": "a" }] })).await;
    let run = h.start("one", json!({})).await;
    let lease = h.claim_one(&run, at(0)).await;
    (run, lease.lease_id)
}

async fn read(h: &Harness, run: &str, after: i64) -> DeltaPage {
    h.store.output().read(run, after, None, 100).await.expect("read")
}

fn said(page: &DeltaPage) -> Vec<Value> {
    page.deltas.iter().flat_map(|d| d.items.clone()).collect()
}

backend_tests! {
async fn a_reader_reattaches_where_it_was_and_learns_of_the_end() {
    let h = Harness::open().await;
    let (run, lease) = running(&h).await;
    let out = h.store.output();
    let a = out.append(&lease, 0, vec![json!("Hel"), json!("lo")], at(1)).await.expect("append");
    assert_eq!((a.next, a.full), (2, false));
    let page = read(&h, &run, 0).await;
    assert_eq!(said(&page), [json!("Hel"), json!("lo")]);
    assert_eq!((page.deltas[0].step_key.as_str(), page.deltas[0].attempt, page.ended), ("a", 0, false));
    let seen = page.deltas[0].n;
    out.append(&lease, 2, vec![json!({ "tool": "search" })], at(2)).await.expect("append");
    assert_eq!(said(&read(&h, &run, seen).await), [json!({ "tool": "search" })]);

    let events = h.event_kinds(&run).await.len();
    h.store.complete_step(&lease, done(json!("Hello")), at(3)).await.expect("complete");
    assert!(h.event_kinds(&run).await.len() > events);
    let page = read(&h, &run, seen).await;
    assert_eq!((page.deltas.len(), page.ended), (1, true));
    let one = out.read(&run, 0, None, 1).await.expect("read");
    assert!(!one.ended, "there is more to read before the end");
    let e = out.append(&lease, 3, vec![json!(1)], at(4)).await.expect_err("the run is over");
    assert!(matches!(e, Error::Conflict { .. }), "{e}");
}

async fn a_call_sent_again_keeps_nothing_twice() {
    let h = Harness::open().await;
    let (run, lease) = running(&h).await;
    let out = h.store.output();
    out.append(&lease, 0, vec![json!(0), json!(1)], at(1)).await.expect("first");
    let again = out.append(&lease, 0, vec![json!(0), json!(1)], at(1)).await.expect("again");
    assert_eq!(again.next, 2);
    // Half of it is new.
    let more = out.append(&lease, 1, vec![json!(1), json!(2)], at(1)).await.expect("overlap");
    assert_eq!(more.next, 3);
    let page = read(&h, &run, 0).await;
    assert_eq!(said(&page), [json!(0), json!(1), json!(2)]);
    assert_eq!(page.deltas[1].index, 2);
    assert_eq!(out.append(&lease, 1, vec![], at(1)).await.expect("empty").next, 3);
}

async fn an_attempt_keeps_only_so_much() {
    let h = Harness::open().await;
    let (run, lease) = running(&h).await;
    let out = h.store.output();
    let big = json!("x".repeat(MAX_BYTES as usize / 2));
    assert!(!out.append(&lease, 0, vec![big.clone()], at(1)).await.expect("half").full);
    let full = out.append(&lease, 1, vec![big], at(1)).await.expect("too much");
    assert_eq!((full.next, full.full), (2, true));
    assert_eq!(read(&h, &run, 0).await.deltas.len(), 1);
}

async fn output_is_dropped_after_a_while_and_its_numbers_are_not_used_again() {
    let h = Harness::open().await;
    let (run, lease) = running(&h).await;
    let out = h.store.output();
    out.append(&lease, 0, vec![json!("old")], at(1)).await.expect("append");
    let seen = read(&h, &run, 0).await.deltas[0].n;
    assert_eq!(out.trim(at(2)).await.expect("trim"), 1);
    assert!(read(&h, &run, 0).await.deltas.is_empty());
    out.append(&lease, 1, vec![json!("new")], at(3)).await.expect("append");
    assert_eq!(said(&read(&h, &run, seen).await), [json!("new")]);

    h.store.cancel(&run, at(4)).await.expect("cancel");
    h.store.apply_retention("shop", at(100)).await.expect("retention");
    let e = out.read(&run, 0, None, 10).await.expect_err("the run is gone");
    assert!(matches!(e, Error::NotFound { .. }), "{e}");
}

async fn branches_that_speak_at_once_share_one_order() {
    let h = Harness::open().await;
    h.define("two", json!({ "steps": [{ "kind": "parallel", "id": "p", "branches": [
        { "kind": "task", "id": "x" }, { "kind": "task", "id": "y" }] }] }))
    .await;
    let run = h.start("two", json!({})).await;
    let leases = h.store.claim("shop", "w", 2, None, at(0)).await.expect("claim");
    let out = h.store.output();
    for i in 0..5 {
        let (a, b) = tokio::join!(
            out.append(&leases[0].lease_id, i, vec![json!(i)], at(1)),
            out.append(&leases[1].lease_id, i, vec![json!(i)], at(1)),
        );
        a.expect("x");
        b.expect("y");
    }
    let page = read(&h, &run, 0).await;
    let numbers: Vec<i64> = page.deltas.iter().map(|d| d.n).collect();
    assert_eq!(numbers, (1..=10).collect::<Vec<_>>());
    let x = out.read(&run, 0, Some("p/x"), 100).await.expect("one step");
    assert_eq!(said(&x), (0..5).map(|i| json!(i)).collect::<Vec<_>>());
}
}
