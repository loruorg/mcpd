//! Section 5.2: schedules, held by the store on both backends.
//!
//! What fires when is tested with no store in `schedule::timing`. These hold
//! what needs one: the claim and the run in one transaction, the overlap rule,
//! what an outage leaves behind, and what a second `put` keeps.

mod common;

use common::harness::Harness;
use mcpd_runs::model::{Run, RunStatus};
use mcpd_runs::schedule::{
    Fire, Missed, Outcome, Overlap, Schedule, ScheduleDocument, ScheduleReport, State, Trigger,
    When,
};
use mcpd_runs::store::{RunConfig, RunFilter};
use mcpd_runs::Error;
use serde_json::json;
use time::macros::datetime;
use time::{Duration, OffsetDateTime};

/// Half past midnight, so an hourly schedule fires next at one.
const NOW: OffsetDateTime = datetime!(2027-01-01 0:30 UTC);
const ONE: OffsetDateTime = datetime!(2027-01-01 1:00 UTC);

fn hourly() -> ScheduleDocument {
    ScheduleDocument {
        project: "shop".into(),
        schedule_id: "nightly".into(),
        definition_id: "report".into(),
        definition_version: None,
        input: Some(json!({ "for": "${fire_time}" })),
        correlation: Some(json!({ "user_id": "u_7" })),
        when: When::cron("@hourly", None).expect("cron"),
        end_at: None,
        overlap: Overlap::Skip,
        missed: Missed::RunOnce,
        on_end: Some(json!({ "destination_id": "ops" })),
    }
}

fn hours(n: i64) -> Duration {
    Duration::hours(n)
}

/// A store with the definition `report`, whose one step takes a string `for`.
async fn open() -> Harness {
    let h = Harness::open().await;
    h.define(
        "report",
        json!({
            "input_schema": { "type": "object", "properties": { "for": { "type": "string" } },
                              "required": ["for"] },
            "steps": [{ "kind": "task", "id": "work" }]
        }),
    )
    .await;
    h
}

async fn put(h: &Harness, doc: ScheduleDocument, now: OffsetDateTime) -> Schedule {
    h.store.schedules().put(doc, now).await.expect("put")
}

async fn tick(h: &Harness, now: OffsetDateTime) -> ScheduleReport {
    h.store.schedules().run_due(now).await.expect("run_due")
}

async fn runs_of(h: &Harness) -> Vec<Run> {
    let filter = RunFilter { project: "shop".into(), ..Default::default() };
    let mut runs = h.store.list_runs(filter, 100, None).await.expect("list").runs;
    runs.sort_by_key(|r| r.created_at);
    runs
}

async fn fires(h: &Harness) -> Vec<Fire> {
    h.store.schedules().fires("shop", "nightly", 100, None).await.expect("fires").fires
}

fn outcomes(fires: &[Fire]) -> Vec<Outcome> {
    fires.iter().map(|f| f.outcome).collect()
}

backend_tests! {
async fn a_fire_starts_one_run_with_its_time_and_moves_on() {
    let h = open().await;
    let s = put(&h, hourly(), NOW).await;
    assert_eq!((s.state(), s.next_fire_at), (State::Active, Some(ONE)));
    assert_eq!(s.upcoming(3), [ONE, ONE + hours(1), ONE + hours(2)]);
    assert_eq!(tick(&h, ONE - Duration::SECOND).await, ScheduleReport::default());

    let late = ONE + Duration::SECOND;
    assert_eq!(tick(&h, late).await.started, 1);
    assert_eq!(tick(&h, late).await, ScheduleReport::default(), "claimed once");
    let runs = runs_of(&h).await;
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].input, Some(json!({ "for": "2027-01-01T01:00:00Z" })));
    assert_eq!(runs[0].idempotency_key.as_deref(), Some("nightly:2027-01-01T01:00:00Z"));
    assert_eq!(runs[0].schedule_id.as_deref(), Some("nightly"));
    assert_eq!(runs[0].correlation["user_id"], json!("u_7"));

    let s = h.store.schedules().get("shop", "nightly").await.expect("get");
    assert_eq!(s.next_fire_at, Some(ONE + hours(1)));
    let last = s.last_fire.expect("a fire");
    assert_eq!((last.outcome, last.trigger), (Outcome::Started, Trigger::Schedule));
    assert_eq!((last.fire_time, last.run_id.as_ref()), (ONE, Some(&runs[0].run_id)));
}

async fn two_daemons_start_one_run() {
    let h = open().await;
    put(&h, hourly(), NOW).await;
    let other = h.store.reopen(RunConfig::default()).await;
    let store = h.store.shared();
    let (a, b) = tokio::join!(
        tokio::spawn(async move { store.schedules().run_due(ONE).await }),
        tokio::spawn(async move { other.schedules().run_due(ONE).await }),
    );
    let started = a.expect("join").expect("a").started + b.expect("join").expect("b").started;
    assert_eq!(started, 1);
    assert_eq!(runs_of(&h).await.len(), 1);
    assert_eq!(fires(&h).await.len(), 1);
}

async fn a_fire_that_cannot_commit_is_still_due() {
    let h = open().await;
    put(&h, hourly(), NOW).await;
    // The history row is the last thing a fire writes. Without its table the
    // run and the claim have to go with it.
    h.store.batch("ALTER TABLE schedule_fires RENAME TO away").await;
    let _ = h.store.schedules().run_due(ONE).await;
    assert_eq!(runs_of(&h).await.len(), 0, "the run rolled back with the claim");
    h.store.batch("ALTER TABLE away RENAME TO schedule_fires").await;
    assert_eq!(tick(&h, ONE).await.started, 1);
}

async fn overlap_skips_cancels_or_allows() {
    for (overlap, statuses, outcome) in [
        (Overlap::Skip, vec![RunStatus::Running], Outcome::Skipped),
        (Overlap::Allow, vec![RunStatus::Running, RunStatus::Running], Outcome::Started),
        (Overlap::CancelPrevious, vec![RunStatus::Cancelled, RunStatus::Running], Outcome::Started),
    ] {
        let h = open().await;
        put(&h, ScheduleDocument { overlap, ..hourly() }, NOW).await;
        tick(&h, ONE).await;
        tick(&h, ONE + hours(1)).await;
        let got: Vec<RunStatus> = runs_of(&h).await.iter().map(|r| r.status).collect();
        assert_eq!(got, statuses, "{overlap:?}");
        assert_eq!(outcomes(&fires(&h).await), [outcome, Outcome::Started], "{overlap:?}");
    }
}

async fn a_run_that_ended_does_not_hold_the_next_fire() {
    let h = open().await;
    put(&h, hourly(), NOW).await;
    tick(&h, ONE).await;
    let first = runs_of(&h).await.remove(0);
    h.finish_one(&first.run_id, json!("done"), ONE + Duration::MINUTE).await;
    assert_eq!(tick(&h, ONE + hours(1)).await.started, 1);
}

async fn an_outage_is_one_catch_up_run() {
    let h = open().await;
    put(&h, hourly(), NOW).await;
    let back = datetime!(2027-01-01 5:30 UTC);
    let report = tick(&h, back).await;
    assert_eq!((report.started, report.missed), (1, 1));
    let runs = runs_of(&h).await;
    assert_eq!(runs[0].input, Some(json!({ "for": "2027-01-01T05:00:00Z" })), "the latest");
    let rows = fires(&h).await;
    let missed = rows.iter().find(|f| f.outcome == Outcome::Missed).expect("a missed row");
    assert_eq!((missed.fire_time, missed.until), (ONE, Some(ONE + hours(3))));
    let s = h.store.schedules().get("shop", "nightly").await.expect("get");
    assert_eq!(s.next_fire_at, Some(datetime!(2027-01-01 6:00 UTC)));
}

async fn an_outage_can_start_nothing() {
    let h = open().await;
    put(&h, ScheduleDocument { missed: Missed::Skip, ..hourly() }, NOW).await;
    let report = tick(&h, datetime!(2027-01-01 5:30 UTC)).await;
    assert_eq!((report.started, report.missed), (0, 1));
    assert_eq!(runs_of(&h).await.len(), 0);
    assert_eq!(fires(&h).await[0].until, Some(datetime!(2027-01-01 5:00 UTC)));
    assert_eq!(tick(&h, datetime!(2027-01-01 6:00 UTC)).await.started, 1, "and goes on");
}

async fn a_one_time_schedule_fires_once_whatever_is_stored_again() {
    let h = open().await;
    let once = ScheduleDocument { when: When::once(ONE), ..hourly() };
    put(&h, once.clone(), NOW).await;
    assert_eq!(tick(&h, ONE).await.started, 1);
    let s = put(&h, once.clone(), ONE + hours(1)).await;
    assert_eq!(s.state(), State::Finished, "the same document again");
    assert_eq!(tick(&h, ONE + hours(2)).await, ScheduleReport::default());

    let later = ScheduleDocument { when: When::once(ONE + hours(9)), ..once.clone() };
    assert_eq!(put(&h, later, ONE + hours(1)).await.state(), State::Active);
    let past = ScheduleDocument { schedule_id: "new".into(), ..once };
    let e = h.store.schedules().put(past, ONE + hours(1)).await.expect_err("in the past");
    assert!(matches!(&e, Error::Invalid(m) if m.starts_with("run_at")), "{e}");
}

async fn storing_the_same_timing_keeps_a_fire_that_is_due() {
    let h = open().await;
    put(&h, hourly(), NOW).await;
    let back = datetime!(2027-01-01 5:30 UTC);
    let s = put(&h, ScheduleDocument { input: Some(json!({ "for": "new" })), ..hourly() }, back);
    assert_eq!(s.await.next_fire_at, Some(ONE), "a deploy does not step over an outage");
    assert_eq!(tick(&h, back).await.started, 1);
    assert_eq!(runs_of(&h).await[0].input, Some(json!({ "for": "new" })));

    let other = When::cron("0 */6 * * *", None).expect("cron");
    let s = put(&h, ScheduleDocument { when: other, ..hourly() }, back).await;
    assert_eq!(s.next_fire_at, Some(datetime!(2027-01-01 6:00 UTC)), "new timing starts afresh");
}

async fn a_paused_schedule_fires_nothing_and_misses_nothing() {
    let h = open().await;
    put(&h, hourly(), NOW).await;
    let schedules = h.store.schedules();
    let s = schedules.pause("shop", "nightly", NOW).await.expect("pause");
    assert_eq!((s.state(), s.next_fire_at), (State::Paused, None));
    assert_eq!(tick(&h, ONE).await, ScheduleReport::default());
    assert_eq!(put(&h, hourly(), ONE).await.state(), State::Paused, "a deploy keeps it paused");
    let s = schedules.resume("shop", "nightly", ONE + hours(5)).await.expect("resume");
    assert_eq!(s.next_fire_at, Some(ONE + hours(6)));
    assert!(fires(&h).await.is_empty());

    let once = ScheduleDocument { schedule_id: "once".into(), when: When::once(ONE), ..hourly() };
    put(&h, once, NOW).await;
    schedules.pause("shop", "once", NOW).await.expect("pause");
    let e = schedules.resume("shop", "once", ONE + hours(1)).await.expect_err("too late");
    assert!(matches!(e, Error::Invalid(_)), "{e}");
}

async fn a_run_now_starts_beside_a_running_one_and_moves_nothing() {
    let h = open().await;
    put(&h, hourly(), NOW).await;
    tick(&h, ONE).await;
    let schedules = h.store.schedules();
    let at = ONE + Duration::MINUTE;
    let key = Some("click".to_string());
    let run = schedules.run_now("shop", "nightly", key.clone(), at).await.expect("run now");
    assert_eq!(run.status, RunStatus::Running);
    let again = schedules.run_now("shop", "nightly", key, at + Duration::SECOND).await;
    assert_eq!(again.expect("the same run").run_id, run.run_id);
    let rows = fires(&h).await;
    assert_eq!(rows.len(), 2, "a repost is not a second fire");
    assert_eq!(rows[0].trigger, Trigger::Manual);
    let s = schedules.get("shop", "nightly").await.expect("get");
    assert_eq!(s.next_fire_at, Some(ONE + hours(1)));
}

async fn a_fire_that_cannot_start_is_recorded_and_the_next_one_runs() {
    let h = open().await;
    put(&h, hourly(), NOW).await;
    let stricter = json!({
        "input_schema": { "type": "object", "required": ["customer"] },
        "steps": [{ "kind": "task", "id": "work" }]
    });
    let v2 = Harness::document("report", Some(2), stricter);
    h.store.put_definition(v2).await.expect("v2");
    assert_eq!(tick(&h, ONE).await.failed, 1);
    let row = fires(&h).await.remove(0);
    assert_eq!(row.outcome, Outcome::Failed);
    assert!(row.message.expect("why").contains("input_schema"));

    let v3 = Harness::document("report", Some(3), json!({"steps": [{"kind": "task", "id": "w"}]}));
    h.store.put_definition(v3).await.expect("v3");
    assert_eq!(tick(&h, ONE + hours(1)).await.started, 1);
    assert_eq!(runs_of(&h).await[0].definition_version, 3, "the highest at the fire");
}

async fn what_a_schedule_cannot_do_is_refused_when_it_is_stored() {
    let h = open().await;
    let refused = |doc: ScheduleDocument| {
        let store = h.store.shared();
        async move { store.schedules().put(doc, NOW).await.expect_err("refused").to_string() }
    };
    let e = refused(ScheduleDocument { definition_id: "gone".into(), ..hourly() }).await;
    assert!(e.contains("gone"), "{e}");
    let e = refused(ScheduleDocument { definition_version: Some(9), ..hourly() }).await;
    assert!(e.contains("report@9"), "{e}");
    let e = refused(ScheduleDocument { input: Some(json!({ "for": 3 })), ..hourly() }).await;
    assert!(e.contains("input/for"), "{e}");
    let e = refused(ScheduleDocument { input: Some(json!("${input.x}")), ..hourly() }).await;
    assert!(e.contains("fire_time and schedule_id"), "{e}");
    let e = refused(ScheduleDocument { end_at: Some(NOW), ..hourly() }).await;
    assert!(e.starts_with("end_at"), "{e}");
}

async fn an_end_stops_the_fires() {
    let h = open().await;
    let end_at = Some(ONE + Duration::MINUTE);
    put(&h, ScheduleDocument { end_at, ..hourly() }, NOW).await;
    assert_eq!(tick(&h, ONE).await.started, 1);
    let s = h.store.schedules().get("shop", "nightly").await.expect("get");
    assert_eq!((s.state(), s.next_fire_at), (State::Finished, None));
    let s = put(&h, ScheduleDocument { end_at: None, ..hourly() }, ONE + hours(1)).await;
    assert_eq!(s.next_fire_at, Some(ONE + hours(2)), "a later end starts it again");
}

async fn schedules_and_their_history_are_paged_and_deleted() {
    let h = open().await;
    let schedules = h.store.schedules();
    for id in ["a", "b", "c"] {
        put(&h, ScheduleDocument { schedule_id: id.into(), ..hourly() }, NOW).await;
    }
    let page = schedules.list("shop", None, 2, None).await.expect("page");
    let ids = |p: &[Schedule]| p.iter().map(|s| s.document.schedule_id.clone()).collect::<Vec<_>>();
    assert_eq!(ids(&page.schedules), ["a", "b"]);
    let rest = schedules.list("shop", None, 2, page.next_cursor.as_deref()).await.expect("page");
    assert_eq!((ids(&rest.schedules), rest.next_cursor), (vec!["c".to_string()], None));
    assert!(schedules.list("shop", Some("other"), 9, None).await.expect("page").schedules.is_empty());
    assert!(schedules.list("other", None, 9, None).await.expect("page").schedules.is_empty());

    put(&h, ScheduleDocument { overlap: Overlap::Allow, ..hourly() }, NOW).await;
    for n in 0..3 {
        tick(&h, ONE + hours(n)).await;
    }
    let first = schedules.fires("shop", "nightly", 2, None).await.expect("page");
    let cursor = first.next_cursor.expect("more");
    let cursor = mcpd_runs::schedule::FireCursor::parse(&cursor).expect("cursor");
    let last = schedules.fires("shop", "nightly", 2, Some(cursor)).await.expect("page");
    assert_eq!((first.fires[0].fire_time, last.fires[0].fire_time), (ONE + hours(2), ONE));

    let before = runs_of(&h).await.len();
    schedules.delete("shop", "nightly").await.expect("delete");
    assert!(matches!(
        schedules.fires("shop", "nightly", 2, None).await,
        Err(Error::NotFound { kind: "schedule", .. })
    ));
    assert!(schedules.delete("shop", "nightly").await.is_err());
    assert_eq!(runs_of(&h).await.len(), before, "the runs stay");
    let left = h
        .store
        .count("SELECT COUNT(*) FROM schedule_fires WHERE schedule_id = 'nightly'", &[])
        .await;
    assert_eq!(left, 0);
}

async fn a_person_erased_takes_their_schedules_and_retention_trims_the_history() {
    let h = open().await;
    let schedules = h.store.schedules();
    put(&h, hourly(), NOW).await;
    let theirs = Some(json!({ "user_id": "u_8" }));
    let other = ScheduleDocument { schedule_id: "b".into(), correlation: theirs, ..hourly() };
    put(&h, other, NOW).await;
    tick(&h, ONE).await;
    for run in runs_of(&h).await {
        h.store.cancel(&run.run_id, ONE).await.expect("cancel");
    }
    h.store.apply_retention("shop", ONE).await.expect("retention");
    assert_eq!(fires(&h).await.len(), 1, "at the cutoff is kept");
    h.store.apply_retention("shop", ONE + Duration::SECOND).await.expect("retention");
    assert!(fires(&h).await.is_empty());

    let erased = h.store.erase_subject("shop", "u_7").await.expect("erase");
    assert_eq!(erased.schedules_erased, 1);
    assert!(schedules.get("shop", "nightly").await.is_err());
    assert!(schedules.get("shop", "b").await.is_ok());
    assert_eq!(schedules.erase_project("shop").await.expect("erase"), 1);
}

async fn history_older_than_ninety_days_goes() {
    let h = open().await;
    put(&h, hourly(), NOW).await;
    tick(&h, ONE).await;
    let run = runs_of(&h).await.remove(0);
    h.store.cancel(&run.run_id, ONE).await.expect("cancel");
    tick(&h, ONE + Duration::days(91)).await;
    let rows = fires(&h).await;
    assert!(rows.iter().all(|f| f.at > ONE), "{rows:?}");
}
}

backend_tests! {
async fn a_schedule_reads_back_as_it_was_stored() {
    let h = open().await;
    for doc in [
        ScheduleDocument {
            definition_version: Some(1),
            end_at: Some(datetime!(2028-01-01 0:00 UTC)),
            overlap: Overlap::CancelPrevious,
            missed: Missed::Skip,
            when: When::cron("30 2 * * mon-fri", Some("Europe/Rome")).expect("cron"),
            ..hourly()
        },
        ScheduleDocument {
            when: When::once(ONE),
            correlation: None,
            ..hourly()
        },
    ] {
        let stored = put(&h, doc.clone(), NOW).await;
        assert_eq!(stored.document, doc);
        let read = h.store.schedules().get("shop", "nightly").await.expect("get");
        assert_eq!(read.document, doc);
    }
}
}
