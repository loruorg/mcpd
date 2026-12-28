//! What the run list can be narrowed to.

mod common;

use common::harness::{at, Harness};
use mcpd_runs::store::{RunFilter, StartRun};
use serde_json::{json, Value};

async fn start(h: &Harness, definition: &str, minute: i64, correlation: Value) -> String {
    let req = StartRun {
        project: "shop".into(),
        definition_id: definition.into(),
        correlation: Some(correlation),
        ..Default::default()
    };
    h.store.start_run(req, at(minute * 60)).await.expect("start").run_id
}

async fn ids(h: &Harness, filter: RunFilter) -> Vec<String> {
    let filter = RunFilter { project: "shop".into(), ..filter };
    let page = h.store.list_runs(filter, 50, None).await.expect("list");
    page.runs.into_iter().map(|r| r.run_id).collect()
}

backend_tests! {
async fn a_list_is_narrowed_by_who_and_what_a_run_was_for() {
    let h = Harness::open().await;
    h.define("one", json!({ "steps": [{ "kind": "task", "id": "a" }] })).await;
    let ann = start(&h, "one", 1, json!({ "user_id": "ann", "session_id": "s1" })).await;
    let bob = start(&h, "one", 2, json!({ "user_id": "bob", "resource_id": "acme" })).await;
    let both = start(&h, "one", 3, json!({ "user_id": "ann", "resource_id": "acme" })).await;
    // Text is matched with text: a number is not the user of that name.
    start(&h, "one", 4, json!({ "user_id": 7 })).await;

    let user = |u: &str| RunFilter { user_id: Some(u.into()), ..Default::default() };
    assert_eq!(ids(&h, user("ann")).await, [both.clone(), ann.clone()]);
    assert_eq!(ids(&h, user("7")).await, [] as [String; 0]);
    let session = RunFilter { session_id: Some("s1".into()), ..Default::default() };
    assert_eq!(ids(&h, session).await, std::slice::from_ref(&ann));
    let resource = RunFilter { resource_id: Some("acme".into()), ..Default::default() };
    assert_eq!(ids(&h, resource.clone()).await, [both.clone(), bob]);
    assert_eq!(ids(&h, RunFilter { user_id: Some("ann".into()), ..resource }).await, [both]);

    let first = RunFilter { project: "shop".into(), ..user("ann") };
    let page = h.store.list_runs(first.clone(), 1, None).await.expect("page 1");
    let rest = h.store.list_runs(first, 1, page.next_cursor).await.expect("page 2");
    assert_eq!(rest.runs[0].run_id, ann, "a filtered list pages like any other");
    assert_eq!(rest.next_cursor, None);
}

async fn a_list_is_narrowed_by_when_a_run_started() {
    let h = Harness::open().await;
    h.define("one", json!({ "steps": [{ "kind": "task", "id": "a" }] })).await;
    let mut runs = Vec::new();
    for minute in 0..4 {
        runs.push(start(&h, "one", minute, json!({})).await);
    }
    // The oldest moves last. It still started when it started.
    h.store.cancel(&runs[0], at(600)).await.expect("cancel");
    let window = RunFilter { from: Some(at(60)), to: Some(at(180)), ..Default::default() };
    assert_eq!(ids(&h, window).await, [runs[2].clone(), runs[1].clone()]);
    let until = RunFilter { to: Some(at(60)), ..Default::default() };
    assert_eq!(ids(&h, until).await, [runs[0].clone()]);
}

async fn the_children_of_a_run_are_a_list_of_their_own() {
    let h = Harness::open().await;
    h.define("child", json!({ "steps": [{ "kind": "task", "id": "a" }] })).await;
    h.define("parent", json!({
        "steps": [{ "kind": "subworkflow", "id": "sub", "definition": "child" }]
    }))
    .await;
    let parent = start(&h, "parent", 1, json!({ "user_id": "ann" })).await;
    start(&h, "child", 2, json!({})).await;
    let filter = RunFilter { parent_run_id: Some(parent.clone()), ..Default::default() };
    let children = ids(&h, filter).await;
    assert_eq!(children.len(), 1);
    assert_eq!(h.run(&children[0]).await.parent_run_id, Some(parent));
}
}
