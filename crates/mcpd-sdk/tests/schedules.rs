//! Schedules against a scripted daemon (contract section 7.6).

mod common;

use common::{FakeMcpd, Reply};
use mcpd_sdk::{Config, FireFilter, Mcpd, ScheduleFilter, ScheduleSpec};
use serde_json::{json, Value};
use std::time::Duration;
use time::macros::datetime;

fn ok(body: Value) -> Reply {
    Reply::Body(200, body.to_string())
}

fn stored() -> Value {
    json!({
        "project": "test", "schedule_id": "nightly", "definition_id": "report",
        "cron": "30 2 * * *", "timezone": "Europe/Rome", "overlap": "allow", "missed": "skip",
        "state": "active", "next_fire_at": "2027-01-01T01:30:00Z",
        "upcoming": ["2027-01-01T01:30:00Z", "2027-01-02T01:30:00Z"],
        "created_at": "2026-12-31T00:00:00Z", "updated_at": "2026-12-31T00:00:00Z"
    })
}

async fn client(replies: Vec<Reply>) -> (FakeMcpd, Mcpd) {
    let server = FakeMcpd::routed(replies, vec![]).await;
    let mut config = Config::default().with_endpoint(server.endpoint()).with_project("test");
    config.flush_interval = Duration::from_secs(3600);
    (server, Mcpd::with_config(config))
}

#[tokio::test]
async fn a_schedule_is_stored_whole_and_read_back() {
    let (server, mcpd) = client(vec![ok(stored()), ok(stored())]).await;
    let spec = ScheduleSpec::cron("report", "30 2 * * *")
        .timezone("Europe/Rome")
        .input(json!({ "day_of": "${fire_time}" }))
        .end_at(datetime!(2028-01-01 0:00 UTC))
        .overlap(mcpd_core::ScheduleOverlap::Allow)
        .missed(mcpd_core::ScheduleMissed::Skip);
    let schedule = mcpd.put_schedule("nightly", spec).await.expect("put");
    let once = ScheduleSpec::once("report", datetime!(2027-01-01 0:00 UTC));
    mcpd.put_schedule("once", once).await.expect("put");

    let requests = server.requests();
    assert_eq!(requests[0].method, "PUT");
    assert_eq!(requests[0].path(), "/v1/api/schedules/nightly");
    assert_eq!(
        requests[0].json(),
        json!({"definition_id": "report", "cron": "30 2 * * *", "timezone": "Europe/Rome",
               "input": {"day_of": "${fire_time}"}, "end_at": "2028-01-01T00:00:00Z",
               "overlap": "allow", "missed": "skip"})
    );
    assert_eq!(
        requests[1].json(),
        json!({"definition_id": "report", "run_at": "2027-01-01T00:00:00Z"})
    );
    assert_eq!(schedule.next_fire_at, Some(datetime!(2027-01-01 1:30 UTC)));
    assert_eq!(schedule.upcoming[1], datetime!(2027-01-02 1:30 UTC));
}

#[tokio::test]
async fn each_call_is_named_by_its_path() {
    let page = json!({"has_more": false});
    let (server, mcpd) = client(vec![
        ok(stored()),
        ok(json!({"schedules": [stored()], "page": page})),
        ok(stored()),
        ok(stored()),
        ok(json!({"run_id": "run-1"})),
        ok(json!({"fires": [], "page": page})),
        ok(json!({"deleted": 1})),
    ])
    .await;
    mcpd.get_schedule("nightly", None).await.expect("get");
    let filter = ScheduleFilter { definition_id: Some("report".into()), ..Default::default() };
    assert_eq!(mcpd.list_schedules(&filter).await.expect("list").schedules.len(), 1);
    mcpd.pause_schedule("nightly", None).await.expect("pause");
    mcpd.resume_schedule("nightly", None).await.expect("resume");
    // The scripted run is not a whole one, and the call is what is tested.
    let _ = mcpd.run_schedule("nightly", Some("click-1"), None).await;
    mcpd.list_schedule_fires("nightly", &FireFilter::default()).await.expect("fires");
    mcpd.delete_schedule("nightly", None).await.expect("delete");

    let requests = server.requests();
    let calls: Vec<String> =
        requests.iter().map(|r| format!("{} {}", r.method, r.path())).collect();
    assert_eq!(
        calls,
        [
            "GET /v1/api/schedules/nightly",
            "GET /v1/api/schedules",
            "POST /v1/api/schedules/nightly/pause",
            "POST /v1/api/schedules/nightly/resume",
            "POST /v1/api/schedules/nightly/run",
            "GET /v1/api/schedules/nightly/fires",
            "DELETE /v1/api/schedules/nightly",
        ]
    );
    assert_eq!(requests[4].json(), json!({"idempotency_key": "click-1"}));
}
