//! Editing, importing and comparing datasets.

use crate::harness::{case, daemon};
use axum::http::StatusCode;
use serde_json::{json, Value};

#[tokio::test]
async fn a_case_is_edited_field_by_field_and_its_history_kept() {
    let d = daemon().await;
    let mut first = case("one", json!("q"));
    first["expected"] = json!("a");
    first["metadata"] = json!({"level": "hard"});
    let id = d.dataset(json!({}), json!([first])).await;
    let uri = format!("/v1/api/datasets/{id}/items/one");

    let changed = d.ok("PATCH", &uri, Some(json!({"input": "q2", "expected": null}))).await;
    assert_eq!(changed["input"], "q2");
    assert_eq!(changed.get("expected"), None, "null removes the field");
    assert_eq!(changed["metadata"], json!({"level": "hard"}), "an absent field is kept");

    let why = d.refused("PATCH", &uri, Some(json!({"answer": 1})), StatusCode::BAD_REQUEST).await;
    assert!(why.contains("\"answer\"") && why.contains("expected"), "{why}");
    d.refused("PATCH", &uri, Some(json!({"turns": []})), StatusCode::BAD_REQUEST).await;
    let missing = format!("/v1/api/datasets/{id}/items/two");
    d.refused("PATCH", &missing, Some(json!({})), StatusCode::NOT_FOUND).await;

    d.ok("DELETE", &uri, None).await;
    d.refused("DELETE", &uri, None, StatusCode::NOT_FOUND).await;
    let history = d.ok("GET", &format!("{uri}/history"), None).await;
    let kinds: Vec<&str> =
        history.as_array().unwrap().iter().map(|c| c["change"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["deleted", "updated", "created"]);
    assert!(history[0]["changed_by"].as_str().is_some_and(|k| !k.contains("a-write")));
    d.ok("DELETE", &format!("{uri}?purge=true"), None).await;
    assert_eq!(d.ok("GET", &format!("{uri}/history"), None).await, json!([]));
    assert_eq!(d.ok("GET", &format!("/v1/api/datasets/{id}/items"), None).await, json!([]));
}

#[tokio::test]
async fn a_schema_is_checked_on_every_way_in() {
    let d = daemon().await;
    let schema =
        json!({"type": "object", "required": ["q"], "properties": {"q": {"type": "string"}}});
    let id = d
        .dataset(
            json!({"input_schema": schema, "expected_schema": {"type": "string"}}),
            json!([case("ok", json!({"q": "x"}))]),
        )
        .await;
    let items = format!("/v1/api/datasets/{id}/items");
    let bad = d
        .refused(
            "POST",
            &items,
            Some(json!([case("a", json!({"q": "x"})), case("b", json!({"q": 3}))])),
            StatusCode::BAD_REQUEST,
        )
        .await;
    assert!(bad.contains("case 1") && bad.contains("/q"), "{bad}");
    let mut turns = case("t", Value::Null);
    turns["turns"] = json!([{"input": {"q": "hi"}}, {"input": {"q": "more"}, "expected": 5}]);
    let bad = d.refused("POST", &items, Some(json!([turns])), StatusCode::BAD_REQUEST).await;
    assert!(bad.contains("turn 2"), "{bad}");
    d.refused(
        "PATCH",
        &format!("{items}/ok"),
        Some(json!({"input": "text"})),
        StatusCode::BAD_REQUEST,
    )
    .await;
    assert_eq!(d.ok("GET", &items, None).await.as_array().unwrap().len(), 1);

    let set = format!("/v1/api/datasets/{id}");
    let tighter = json!({"input_schema": {"type": "object", "required": ["q", "lang"]}});
    let bad = d.refused("PATCH", &set, Some(tighter), StatusCode::BAD_REQUEST).await;
    assert!(bad.contains("case ok"), "{bad}");
    let broken = json!({"input_schema": {"type": "no-such-type"}});
    d.refused("PATCH", &set, Some(broken), StatusCode::BAD_REQUEST).await;
    let renamed = d
        .ok("PATCH", &set, Some(json!({"name": "better", "description": "", "input_schema": {}})))
        .await;
    assert_eq!((&renamed["name"], renamed.get("input_schema")), (&json!("better"), None));
    assert_eq!(renamed["expected_schema"], json!({"type": "string"}), "the other is kept");
    d.ok("PATCH", &format!("{items}/ok"), Some(json!({"input": "text"}))).await;
}

#[tokio::test]
async fn an_import_previews_then_stores_all_of_a_file_or_none() {
    let d = daemon().await;
    let id = d.dataset(json!({"expected_schema": {"type": "string"}}), json!([])).await;
    let uri = format!("/v1/api/datasets/{id}/import");
    let csv = "id,question,answer,topic\n1,where,Leeds,orders\n2,,none,orders\n";
    let mapping =
        json!({"input": ["question"], "expected": ["answer"], "metadata": [], "item_id": "id"});
    let file = |content: &str, dry: bool| json!({"format": "csv", "content": content, "mapping": mapping, "dry_run": dry});
    let seen = d.ok("POST", &uri, Some(file(csv, true))).await;
    assert_eq!((&seen["rows"], &seen["imported"]), (&json!(2), &json!(0)));
    assert_eq!(seen["columns"], json!(["id", "question", "answer", "topic"]));
    assert_eq!(seen["sample"][0]["metadata"], json!({"topic": "orders"}));
    assert_eq!(seen["errors"][0]["line"], 3);
    let refused = d.ok("POST", &uri, Some(file(csv, false))).await;
    assert_eq!(refused["imported"], 0, "a file with a bad row stores nothing");
    let items = format!("/v1/api/datasets/{id}/items");
    assert_eq!(d.ok("GET", &items, None).await, json!([]));

    let good = csv.replace("2,,", "2,when,");
    assert_eq!(d.ok("POST", &uri, Some(file(&good, false))).await["imported"], 2);
    // The same file again replaces its own cases rather than adding copies.
    assert_eq!(d.ok("POST", &uri, Some(file(&good, false))).await["imported"], 2);
    assert_eq!(d.ok("GET", &items, None).await.as_array().unwrap().len(), 2);
    let history = d.ok("GET", &format!("{items}/1/history"), None).await;
    assert_eq!(history.as_array().unwrap().len(), 1, "an unchanged repeat is not a change");

    let exported: Vec<String> =
        d.ok("GET", &items, None).await.as_array().unwrap().iter().map(Value::to_string).collect();
    let other = d.dataset(json!({}), json!([])).await;
    let body = json!({"format": "jsonl", "content": exported.join("\n")});
    let taken = d
        .refused(
            "POST",
            &format!("/v1/api/datasets/{other}/import"),
            Some(body),
            StatusCode::CONFLICT,
        )
        .await;
    assert!(taken.contains("another dataset"), "{taken}");
}

#[tokio::test]
async fn versions_are_compared_with_each_other_and_with_now() {
    let d = daemon().await;
    let id = d
        .dataset(json!({}), json!([case("a", json!(1)), case("b", json!(1)), case("c", json!(1))]))
        .await;
    let set = format!("/v1/api/datasets/{id}");
    d.ok("POST", &format!("{set}/versions"), Some(json!({"note": "first"}))).await;
    d.ok("PATCH", &format!("{set}/items/a"), Some(json!({"input": 2}))).await;
    d.ok("DELETE", &format!("{set}/items/b"), None).await;
    d.ok("POST", &format!("{set}/items"), Some(json!([case("z", json!(1))]))).await;
    d.ok("POST", &format!("{set}/versions"), Some(json!({}))).await;
    let ids = |v: &Value| -> Vec<String> {
        v.as_array().unwrap().iter().map(|i| i["item_id"].as_str().unwrap().to_owned()).collect()
    };
    for uri in ["from=1&to=2", "from=1"] {
        let diff = d.ok("GET", &format!("{set}/versions/diff?{uri}"), None).await;
        assert_eq!(ids(&diff["added"]), ["z"], "{uri}");
        assert_eq!(ids(&diff["removed"]), ["b"], "{uri}");
        assert_eq!(ids(&diff["changed"]), ["a"], "{uri}");
        assert_eq!(diff["changed"][0]["before"]["input"], 1);
        assert_eq!(diff["changed"][0]["after"]["input"], 2);
        assert_eq!(diff["unchanged"], 1, "{uri}");
    }
    d.refused("GET", &format!("{set}/versions/diff"), None, StatusCode::BAD_REQUEST).await;
    d.refused("GET", &format!("{set}/versions/diff?from=9"), None, StatusCode::NOT_FOUND).await;
}

#[tokio::test]
async fn no_dataset_route_serves_another_team() {
    let d = daemon().await;
    let id = d.dataset(json!({}), json!([case("a", json!("secret"))])).await;
    let set = format!("/v1/api/datasets/{id}");
    d.ok("POST", &format!("{set}/versions"), Some(json!({}))).await;
    let routes = [
        ("PATCH", set.clone(), Some(json!({"name": "mine"}))),
        ("GET", format!("{set}/items"), None),
        ("POST", format!("{set}/items"), Some(json!([case("x", json!(1))]))),
        ("PATCH", format!("{set}/items/a"), Some(json!({"input": 1}))),
        ("DELETE", format!("{set}/items/a"), None),
        ("GET", format!("{set}/items/a/history"), None),
        ("POST", format!("{set}/import"), Some(json!({"format": "csv", "content": "input\nx\n"}))),
        ("GET", format!("{set}/versions"), None),
        ("GET", format!("{set}/versions/diff?from=1"), None),
        ("DELETE", set.clone(), None),
    ];
    d.closed_to_others(&routes).await;
    let held = d.ok("GET", &format!("{set}/items"), None).await;
    assert_eq!(held[0]["input"], "secret", "a refused request changed something");
    // A refusal is a row too, for the reads of a payload and the deletions.
    for action in [
        "delete_dataset",
        "delete_dataset_item",
        "list_dataset_item_changes",
        "diff_dataset_versions",
    ] {
        let rows = d.audited(action).await;
        assert!(rows.len() >= 2 && rows.iter().all(|r| r == "refused"), "{action}: {rows:?}");
    }
    d.ok("DELETE", &set, None).await;
    assert_eq!(d.audited("delete_dataset").await[0], "allowed");
    d.refused("GET", &format!("{set}/items"), None, StatusCode::NOT_FOUND).await;
    assert_eq!(d.ok("GET", "/v1/api/datasets?project=a", None).await, json!([]));
}

#[tokio::test]
async fn a_case_is_redacted_and_checked_wherever_its_payload_is() {
    let d = daemon().await;
    let mut c = case("t", json!({"password": "hunter2"}));
    c["turns"] = json!([{"input": {"password": "hunter2"}, "expected": {"password": "hunter2"}}]);
    c["tool_mocks"] = json!([{"tool": "login", "output": {"password": "hunter2"}}]);
    let id = d.dataset(json!({}), json!([c])).await;
    let items = format!("/v1/api/datasets/{id}/items");
    let held = d.ok("GET", &items, None).await;
    assert!(!held.to_string().contains("hunter2"), "{held}");
    let history = d.ok("GET", &format!("{items}/t/history"), None).await;
    assert!(!history.to_string().contains("hunter2"), "{history}");

    let mut both = case("m", json!(1));
    both["tool_mocks"] = json!([{"tool": "x", "output": 1, "error": "no"}]);
    d.refused("POST", &items, Some(json!([both])), StatusCode::BAD_REQUEST).await;
    let mut typo = case("s", json!(1));
    typo["scorers"] = json!(["exact_mtach"]);
    let why = d.refused("POST", &items, Some(json!([typo])), StatusCode::BAD_REQUEST).await;
    assert!(why.contains("exact_mtach"), "{why}");
}

#[tokio::test]
async fn an_experiment_pins_the_cases_it_ran_against() {
    let d = daemon().await;
    let mut one = case("a", json!("q"));
    one["expected"] = json!("old answer");
    let id = d.dataset(json!({}), json!([one])).await;
    let post = |body: Value| {
        let mut e = json!({
            "experiment_id": "", "name": "v1", "dataset_id": id, "status": "running",
            "item_count": 0, "correlation": {"project": "a"}
        });
        for (k, v) in body.as_object().unwrap() {
            e[k] = v.clone();
        }
        e
    };
    let e = d.ok("POST", "/v1/api/experiments", Some(post(json!({})))).await;
    assert_eq!(e["dataset_version"], 1, "the cases are frozen and the version recorded");
    let exp = e["experiment_id"].as_str().unwrap().to_owned();
    let span = json!({
        "trace_id": "a0000000000000000000000000000001", "span_id": "a000000000000001",
        "name": "v1", "kind": "agent_run", "status": "ok", "is_root": true, "is_event": false,
        "start_time": "2026-10-01T00:00:00Z", "end_time": "2026-10-01T00:00:01Z",
        "received_at": "2026-10-01T00:00:01Z", "input": "q", "output": "old answer",
        "attributes": {"mcpd.dataset_item_id": "a"},
        "correlation": {"project": "a", "experiment_id": exp}
    });
    let (s, v) = d.call("POST", "/v1/ingest", "a-ingest", Some(json!({"spans": [span]}))).await;
    assert_eq!(s, StatusCode::OK, "{v}");

    // The case changes under the experiment, and its results do not.
    d.ok("PATCH", &format!("/v1/api/datasets/{id}/items/a"), Some(json!({"expected": "new"})))
        .await;
    d.ok(
        "POST",
        &format!("/v1/api/experiments/{exp}/score?project=a"),
        Some(json!({"scorers": ["exact_match"]})),
    )
    .await;
    let results = d.ok("GET", &format!("/v1/api/experiments/{exp}/results?project=a"), None).await;
    assert_eq!(results["items"][0]["expected"], "old answer");
    assert_eq!(results["items"][0]["scores"]["exact_match"], 1.0);

    // Posting the record again, as a runner does to finish, keeps the version.
    let done = post(json!({"experiment_id": exp, "status": "succeeded"}));
    assert_eq!(d.ok("POST", "/v1/api/experiments", Some(done)).await["dataset_version"], 1);
    let next = d.ok("POST", "/v1/api/experiments", Some(post(json!({})))).await;
    assert_eq!(next["dataset_version"], 2, "the changed cases are a new version");
    let again = d.ok("POST", "/v1/api/experiments", Some(post(json!({})))).await;
    assert_eq!(again["dataset_version"], 2, "unchanged cases are the same version");
    let named =
        d.ok("POST", "/v1/api/experiments", Some(post(json!({"dataset_version": 1})))).await;
    assert_eq!(named["dataset_version"], 1);
    d.refused(
        "POST",
        "/v1/api/experiments",
        Some(post(json!({"dataset_version": 9}))),
        StatusCode::NOT_FOUND,
    )
    .await;
}

#[tokio::test]
async fn a_dataset_needs_only_a_name() {
    let d = daemon().await;
    let made = d.ok("POST", "/v1/api/datasets", Some(json!({ "name": "Regressions" }))).await;
    assert_eq!(made["item_count"], json!(0));
    assert_eq!(made["correlation"]["project"], json!("a"), "the project the key reaches");
    assert!(!made["dataset_id"].as_str().expect("an id").is_empty());
    assert!(made["created_at"].as_str().is_some_and(|t| t.starts_with("20")));
    d.closed_to_others(&[(
        "POST",
        "/v1/api/datasets".to_owned(),
        Some(json!({ "name": "x", "correlation": { "project": "a" } })),
    )])
    .await;
}
