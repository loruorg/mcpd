//! Scoring an experiment, its verdict, and changing or deleting it.

use crate::harness::{case, daemon, daemon_with, run, slow_judge};
use axum::http::StatusCode;
use mcpd_server::ServerConfig;
use serde_json::{json, Value};

fn expecting(id: &str, input: &str, expected: &str) -> Value {
    let mut c = case(id, json!(input));
    c["expected"] = json!(expected);
    c
}

#[tokio::test]
async fn a_verdict_holds_an_experiment_to_its_own_marks_with_no_baseline() {
    let d = daemon().await;
    let set =
        d.dataset(json!({}), json!([expecting("a", "1+1", "2"), expecting("b", "2+2", "4")])).await;
    let marks =
        json!({"gates": ["no_errors"], "thresholds": [{"scorer_id": "exact_match", "min": 0.9}]});
    let exp = d
        .experiment(&set, json!({"scorers": ["no_errors", "exact_match"], "pass_marks": marks}))
        .await;
    d.ingest(&[
        run(&exp, 1, "a", json!("1+1"), json!("2")),
        run(&exp, 2, "b", json!("2+2"), json!("5")),
    ])
    .await;
    let uri = format!("/v1/api/experiments/{exp}");
    let scored = d.ok("POST", &format!("{uri}/score"), Some(json!({"scorers": []}))).await;
    assert_eq!(scored["scores_written"], 4, "the experiment's own scorers run: {scored}");

    // Scoring decided it, because it has pass marks.
    let r = d.ok("GET", &format!("{uri}/results"), None).await;
    assert_eq!(r["verdict"]["status"], "failed");
    let told: Vec<(&str, bool)> = r["verdict"]["marks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| (m["scorer_id"].as_str().unwrap(), m["passed"].as_bool().unwrap()))
        .collect();
    assert_eq!(told, [("no_errors", true), ("exact_match", false)]);
    assert_eq!(r["items"][1]["output_preview"], "5", "a reader sees the answer, not only its mark");

    // Lower marks are stored with the verdict they lead to.
    let lower = json!({"pass_marks": {"gates": [], "thresholds": [{"scorer_id": "exact_match", "min": 0.5}]}});
    let v = d.ok("POST", &format!("{uri}/verdict"), Some(lower)).await;
    assert_eq!(v["status"], "passed", "{v}");
    let held = d.ok("GET", "/v1/api/experiments?project=a", None).await;
    assert_eq!(held[0]["verdict"], v);
    assert_eq!(held[0]["pass_marks"]["thresholds"][0]["min"], 0.5);
    let again = d.ok("POST", &format!("{uri}/verdict"), Some(json!({}))).await;
    assert_eq!(again["status"], "passed", "no marks in the request uses the stored ones");
    for bad in [
        json!({"pass_marks": {"gates": [], "thresholds": []}}),
        json!({"pass_marks": {"gates": [], "thresholds": [{"scorer_id": "x"}]}}),
    ] {
        d.refused("POST", &format!("{uri}/verdict"), Some(bad), StatusCode::BAD_REQUEST).await;
    }

    // A runner's last post does not wipe what the daemon decided, and cannot
    // write a verdict of its own.
    let done = json!({"experiment_id": exp, "status": "succeeded",
        "verdict": {"status": "failed", "marks": [], "decided_at": "2026-10-01T00:00:00Z"}});
    d.experiment(&set, done).await;
    let held = d.ok("GET", "/v1/api/experiments?project=a", None).await;
    assert_eq!(
        (&held[0]["status"], &held[0]["verdict"]["status"]),
        (&json!("succeeded"), &json!("passed"))
    );
}

#[tokio::test]
async fn a_scorer_a_case_names_runs_on_that_case_and_is_expected_nowhere_else() {
    let d = daemon().await;
    let mut strict = expecting("a", "q", "yes");
    strict["scorers"] = json!(["exact_match"]);
    let set = d.dataset(json!({}), json!([strict, case("b", json!("q"))])).await;
    let marks = json!({"gates": ["answered", "exact_match"], "thresholds": []});
    let exp = d.experiment(&set, json!({"scorers": ["answered"], "pass_marks": marks})).await;
    d.ingest(&[
        run(&exp, 1, "a", json!("q"), json!("yes")),
        run(&exp, 2, "b", json!("q"), json!("no")),
    ])
    .await;
    let uri = format!("/v1/api/experiments/{exp}");
    d.ok("POST", &format!("{uri}/score"), Some(json!({"scorers": []}))).await;
    let r = d.ok("GET", &format!("{uri}/results"), None).await;
    assert_eq!(r["items"][0]["scores"], json!({"answered": 1.0, "exact_match": 1.0}));
    assert_eq!(r["items"][1]["scores"], json!({"answered": 1.0}));
    assert_eq!(r["verdict"]["status"], "passed", "{}", r["verdict"]);

    // A run the experiment's own scorer did not mark is missing, and a gate
    // does not pass over it.
    d.ingest(&[run(&exp, 3, "b", json!("q"), json!("late"))]).await;
    let v = d.ok("POST", &format!("{uri}/verdict"), Some(json!({}))).await;
    assert_eq!(v["status"], "failed");
    assert_eq!(v["marks"][0]["missing"], 1, "{v}");
    assert_eq!(v["marks"][1]["missing"], 0, "{v}");
}

#[tokio::test]
async fn judged_scoring_stops_in_time_and_goes_on_from_its_cursor() {
    let slow = slow_judge(std::time::Duration::from_millis(600), |_| {
        json!({"items": [{"item": "x", "verdict": "yes"}]}).to_string()
    })
    .await;
    let config =
        ServerConfig { judge: Some(slow), request_timeout_seconds: 2, ..ServerConfig::default() };
    let d = daemon_with(config).await;
    let ids: Vec<String> = (0..10).map(|n| format!("c{n}")).collect();
    let cases: Vec<Value> = ids.iter().map(|i| case(i, json!("q"))).collect();
    let set = d.dataset(json!({}), json!(cases)).await;
    let exp = d.experiment(&set, json!({})).await;
    let runs: Vec<Value> = ids
        .iter()
        .zip(1..)
        .map(|(id, n)| run(&exp, n, id, json!("q"), json!("an answer")))
        .collect();
    d.ingest(&runs).await;
    let uri = format!("/v1/api/experiments/{exp}");
    let mut body = json!({"scorers": ["answer_relevance"]});
    let (mut calls, mut written) = (0, 0);
    loop {
        let r = d.ok("POST", &format!("{uri}/score"), Some(body.clone())).await;
        calls += 1;
        written += r["scores_written"].as_u64().unwrap();
        match r["next_cursor"].as_str() {
            Some(c) => body["cursor"] = json!(c),
            None => break,
        }
        assert!(calls < 10, "it never finished");
    }
    assert!(calls > 1, "ten slow calls do not fit in one request");
    assert_eq!(written, 10, "every run is scored once");
    let r = d.ok("GET", &format!("{uri}/results"), None).await;
    assert_eq!(r["runs"], 10, "the judge's own calls are not answers to a case");
    d.refused(
        "POST",
        &format!("{uri}/score"),
        Some(json!({"scorers": [], "cursor": "nope"})),
        StatusCode::BAD_REQUEST,
    )
    .await;
}

#[tokio::test]
async fn an_experiment_is_changed_and_deleted_and_its_runs_stay() {
    let d = daemon().await;
    let set = d.dataset(json!({}), json!([case("a", json!("q"))])).await;
    let exp = d.experiment(&set, json!({"metadata": {"prompt": 3}})).await;
    d.ingest(&[run(&exp, 1, "a", json!("q"), json!("x"))]).await;
    let uri = format!("/v1/api/experiments/{exp}");
    let e = d
        .ok(
            "PATCH",
            &uri,
            Some(json!({"name": "renamed", "baseline_id": "v0", "status": "failed"})),
        )
        .await;
    assert_eq!(
        (&e["name"], &e["baseline_id"], &e["status"]),
        (&json!("renamed"), &json!("v0"), &json!("failed"))
    );
    assert!(e["finished_at"].is_string());
    assert_eq!(e["metadata"], json!({"prompt": 3}), "an absent field is kept");
    let e = d.ok("PATCH", &uri, Some(json!({"baseline_id": ""}))).await;
    assert_eq!(e.get("baseline_id"), None);
    d.refused("PATCH", &uri, Some(json!({"name": " "})), StatusCode::BAD_REQUEST).await;

    d.closed_to_others(&[
        ("PATCH", format!("{uri}?project=a"), Some(json!({"name": "mine"}))),
        ("GET", format!("{uri}/results?project=a"), None),
        ("POST", format!("{uri}/score?project=a"), Some(json!({"scorers": []}))),
        ("POST", format!("{uri}/verdict?project=a"), Some(json!({}))),
        ("DELETE", format!("{uri}?project=a"), None),
    ])
    .await;
    // Another team that names no project looks in its own.
    for (method, path) in [("GET", format!("{uri}/results")), ("DELETE", uri.clone())] {
        let key = if method == "GET" { "b-read" } else { "b-write" };
        let (status, v) = d.call(method, &path, key, None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{v}");
    }

    d.ok("DELETE", &uri, None).await;
    d.refused("GET", &format!("{uri}/results"), None, StatusCode::NOT_FOUND).await;
    let left = d.ok("GET", &format!("/v1/api/traces?project=a&experiment_id={exp}"), None).await;
    assert_eq!(left["traces"].as_array().unwrap().len(), 1);
    assert_eq!(d.audited("delete_experiment").await[0], "allowed");
    assert!(d.audited("get_experiment_results").await.contains(&"refused".to_owned()));
}

#[tokio::test]
async fn results_do_not_show_the_cases_of_a_dataset_the_key_cannot_reach() {
    let d = daemon().await;
    let set = d.dataset(json!({}), json!([expecting("a", "q", "team a's answer")])).await;
    let theirs = json!({
        "experiment_id": "x", "name": "peek", "dataset_id": set, "status": "running",
        "item_count": 0, "correlation": {"project": "b"}
    });
    let (status, v) = d.call("POST", "/v1/api/experiments", "b-write", Some(theirs.clone())).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{v}");
    // One stored before the check, or by a key that reached both projects.
    d.state
        .store
        .put_experiment(&serde_json::from_value(theirs).unwrap())
        .await
        .expect("store it past the door");
    let mut answer = run("x", 1, "a", json!("q"), json!("guess"));
    answer["correlation"]["project"] = json!("b");
    let (status, v) =
        d.call("POST", "/v1/ingest", "b-ingest", Some(json!({"spans": [answer]}))).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let (status, r) = d.call("GET", "/v1/api/experiments/x/results", "b-read", None).await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(r["runs"], 1);
    assert!(!r.to_string().contains("team a's answer"), "{r}");
}
