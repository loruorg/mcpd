//! Running a run again, against a scripted daemon (contract section 7.4).

mod common;

use common::{FakeMcpd, Reply};
use mcpd_sdk::{Config, Error, Mcpd, OnEnd, Rerun, RunFilter, RunStatus, ScheduleSpec, StartRun};
use serde_json::{json, Value};
use std::time::Duration;

async fn client(replies: Vec<(u16, Value)>) -> (FakeMcpd, Mcpd) {
    let replies = replies.into_iter().map(|(s, b)| Reply::Body(s, b.to_string())).collect();
    let server = FakeMcpd::routed(replies, vec![]).await;
    let mut config = Config::default().with_endpoint(server.endpoint()).with_project("test");
    config.flush_interval = Duration::from_secs(3600);
    (server, Mcpd::with_config(config))
}

#[tokio::test]
async fn a_rerun_sends_what_it_was_given_and_nothing_else() {
    let empty = json!({ "runs": [], "page": { "has_more": false } });
    let (server, mcpd) = client(vec![(200, json!({})), (200, json!({})), (200, empty)]).await;
    let req = Rerun {
        input: Some(json!({ "n": 2 })),
        version: Some(3),
        repeat_at_most_once: true,
        idempotency_key: Some("click-1".into()),
        ..Rerun::from_step("draft")
    };
    // The scripted run is not a whole one, and the call is what is tested.
    let _ = mcpd.rerun_run("run-1", req).await;
    let _ = mcpd.rerun_run("run-1", Rerun::default()).await;
    let filter = RunFilter {
        user_id: Some("u-1".into()),
        from: Some(time::macros::datetime!(2027-01-01 0:00 UTC)),
        schedule_id: Some("nightly".into()),
        rerun_of: Some("run-1".into()),
        ..Default::default()
    };
    mcpd.list_runs(&filter).await.expect("list");

    let requests = server.requests();
    assert_eq!((&*requests[0].method, requests[0].path()), ("POST", "/v1/api/runs/run-1/rerun"));
    assert_eq!(
        requests[0].json(),
        json!({ "from_step": "draft", "input": { "n": 2 }, "version": 3,
                "repeat_at_most_once": true, "idempotency_key": "click-1" })
    );
    assert_eq!(requests[1].json(), json!({}));
    assert_eq!(
        requests[2].query(),
        "project=test&user_id=u-1&schedule_id=nightly&rerun_of=run-1&from=2027-01-01T00%3A00%3A00Z"
    );
}

#[tokio::test]
async fn a_rerun_names_the_steps_that_would_run_twice() {
    let refusal = json!({
        "error": "would_repeat", "message": "would repeat charge", "steps": ["charge"]
    });
    let (_server, mcpd) = client(vec![(409, refusal)]).await;
    let err = mcpd.rerun_run("run-1", Rerun::default()).await.expect_err("refused");
    let Error::WouldRepeat(refusal) = &err else { panic!("got {err:?}") };
    assert_eq!(refusal.steps, ["charge"]);
    assert_eq!(err.to_string(), "would repeat charge");
}

#[tokio::test]
async fn a_start_and_a_schedule_say_whom_to_tell() {
    let (server, mcpd) = client(vec![(200, json!({})), (200, json!({}))]).await;
    let to = OnEnd::url("https://x.test/h").signed("sixteen characters").only([RunStatus::Failed]);
    let _ = mcpd.start_run(StartRun::new("order").priority(3).on_end(to)).await;
    let spec = ScheduleSpec::cron("order", "@daily").on_end(OnEnd::destination("dst_1"));
    let _ = mcpd.put_schedule("nightly", spec).await;
    let requests = server.requests();
    assert_eq!(requests[0].json()["priority"], json!(3));
    assert_eq!(
        requests[0].json()["on_end"],
        json!({ "url": "https://x.test/h", "secret": "sixteen characters", "statuses": ["failed"] })
    );
    assert_eq!(requests[1].json()["on_end"], json!({ "destination_id": "dst_1" }));
}
