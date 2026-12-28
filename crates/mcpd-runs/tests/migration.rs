//! A database an earlier version made, opened by this one.
//!
//! `tests/schemas` holds the schema each backend shipped first and the rows a
//! daemon of that version wrote. A daemon that upgrades has runs in flight, so
//! the test is not only that the columns arrive but that those runs go on.

mod common;

use common::harness::{done, event, Harness};
use common::TestStore;
use mcpd_runs::model::{EventOutcome, InboundEvent, RunStatus};
use mcpd_runs::store::{RunConfig, RunFilter};
use serde_json::json;
use time::{Duration, OffsetDateTime};

/// A minute after the old rows were written.
fn soon() -> OffsetDateTime {
    OffsetDateTime::from_unix_timestamp(1_790_000_000).expect("a valid instant")
        + Duration::minutes(1)
}

async fn old_run(h: &Harness, definition_id: &str) -> String {
    let filter = RunFilter {
        project: "acme".into(),
        definition_id: Some(definition_id.into()),
        ..Default::default()
    };
    let page = h.store.list_runs(filter, 10, None).await.expect("list");
    page.runs[0].run_id.clone()
}

backend_tests! {
async fn an_old_database_gains_every_column() {
    let old = TestStore::from_old_database(RunConfig::default()).await;
    let fresh = TestStore::open(RunConfig::default()).await;
    assert_ne!(old.columns().await, fresh.columns().await, "the fixture is of an older schema");
    old.migrate().await.expect("migrate");
    assert_eq!(old.columns().await, fresh.columns().await);
    old.migrate().await.expect("a second start changes nothing");
    assert_eq!(old.columns().await, fresh.columns().await);
}

async fn runs_an_older_daemon_left_in_flight_go_on() {
    let h = Harness { store: TestStore::from_old_database(RunConfig::default()).await };
    h.store.migrate().await.expect("migrate");

    let waiting = old_run(&h, "approve").await;
    let answer = InboundEvent { project: "acme".into(), ..event("e1", "o1") };
    let out = h.store.deliver_event(answer, soon()).await.expect("deliver");
    assert_eq!(out.outcome, EventOutcome::Delivered);
    finish(&h, &waiting, json!({ "by": "ops" })).await;
    assert_eq!(h.run(&waiting).await.output, Some(json!({ "by": "ops" })));

    let parent = old_run(&h, "parent").await;
    let child = old_run(&h, "child").await;
    finish(&h, &child, json!("done")).await;
    assert_eq!(h.run(&child).await.status, RunStatus::Succeeded);
    finish(&h, &parent, json!("after")).await;
    assert_eq!(h.run(&parent).await.output, Some(json!("after")));

    let fan = old_run(&h, "fan").await;
    for _ in 0..2 {
        finish(&h, &fan, json!(20)).await;
    }
    for _ in 0..3 {
        finish(&h, &fan, json!(null)).await;
    }
    let run = h.run(&fan).await;
    assert_eq!(run.status, RunStatus::Succeeded, "{:?}", run.error);
    assert_eq!(run.output, Some(json!([10, 20, 20])));
}
}

async fn finish(h: &Harness, run_id: &str, output: serde_json::Value) {
    let leases = h.store.claim("acme", "new-worker", 1, Some(run_id), soon()).await.expect("claim");
    let lease = leases.first().unwrap_or_else(|| panic!("run {run_id} offers a step"));
    h.store.complete_step(&lease.lease_id, done(output), soon()).await.expect("complete");
}
