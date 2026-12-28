//! The rest of experiments (contract section 5.2): conversations, the pinned
//! version, paged scoring, pass marks and tool mocks, against a fake daemon.

mod common;

use common::{FakeMcpd, Reply};
use mcpd_sdk::testing::TestClient;
use mcpd_sdk::{pass_marks, Config, Error, RunExperiment, SpanKind, SpanStatus};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

async fn daemon(items: Value, scores: Vec<Value>, verdicts: Vec<Value>) -> FakeMcpd {
    let ok = |v: Value| Reply::Body(200, v.to_string());
    let experiment = json!({
        "experiment_id": "exp-1", "name": "talks", "dataset_id": "questions",
        "dataset_version": 7, "status": "running", "item_count": 0,
        "correlation": {"project": "shop"},
    });
    let results = json!({"experiment_id": "exp-1", "items": [], "scorers": [], "runs": 0,
                         "failed": 0});
    FakeMcpd::routed(
        Vec::new(),
        vec![
            ("/v1/api/experiments", vec![ok(experiment)]),
            ("/items", vec![ok(items)]),
            ("/score", scores.into_iter().map(ok).collect()),
            ("/results", vec![ok(results)]),
            ("/verdict", verdicts.into_iter().map(ok).collect()),
        ],
    )
    .await
}

fn recording(server: &FakeMcpd) -> TestClient {
    TestClient::with_config(Config {
        endpoint: server.endpoint(),
        project: "shop".to_owned(),
        ..Config::default()
    })
}

fn scored() -> Vec<Value> {
    vec![json!({"traces_scored": 1, "scores_written": 1, "skipped": [], "scores": []})]
}

#[tokio::test]
async fn a_conversation_sends_its_turns_in_order_and_stops_at_a_failure() {
    let talk = |id: &str, turns: &[&str]| {
        let turns: Vec<Value> = turns.iter().map(|t| json!({ "input": t })).collect();
        json!({"item_id": id, "dataset_id": "questions", "input": null, "turns": turns})
    };
    let items = json!([talk("talk", &["one", "two", "three"]), talk("cut", &["boom", "never"])]);
    let server = daemon(items, scored(), Vec::new()).await;
    let test = recording(&server);
    let mcpd = test.client();
    let seen: Mutex<BTreeMap<String, Vec<String>>> = Mutex::default();
    let target = |input: Value| {
        let seen = &seen;
        async move {
            let now = mcpd.current_case().expect("inside a case");
            let text = input.as_str().unwrap_or_default().to_owned();
            let said = format!("{}{text}", now.turn.unwrap_or(0));
            seen.lock().unwrap().entry(now.item.item_id.clone()).or_default().push(said);
            tokio::task::yield_now().await;
            if text == "boom" {
                return Err("no");
            }
            Ok(text)
        }
    };
    let none: [(&str, f64); 0] = [];
    let options = RunExperiment::new().dataset_version(7).baseline("exp-0").pass_marks(pass_marks(
        ["no_errors"],
        none,
        none,
    ));
    mcpd.run_experiment("questions", target, &options).await.unwrap();

    let seen = seen.into_inner().unwrap();
    assert_eq!(seen["talk"], ["1one", "2two", "3three"]);
    assert_eq!(seen["cut"], ["1boom"]);
    assert!(mcpd.current_case().is_none());

    let roots = test.spans(Some("talks"), None).await;
    let talk: Vec<_> =
        roots.iter().filter(|s| s.correlation.thread_id.as_deref() == Some("exp-1:talk")).collect();
    let turns: Vec<_> =
        talk.iter().map(|s| s.attributes.as_ref().unwrap()["mcpd.dataset_turn"].clone()).collect();
    assert_eq!(turns, [1, 2, 3]);
    assert!(talk[0].trace_id != talk[1].trace_id && talk[1].trace_id != talk[2].trace_id);

    let requests = server.requests();
    let items = requests.iter().find(|r| r.path().ends_with("/items")).unwrap();
    assert_eq!(items.query(), "limit=5000&version=7", "the pinned version is what runs");
    let created = requests[0].json();
    assert_eq!(created["pass_marks"], json!({"gates": ["no_errors"], "thresholds": []}));
    assert_eq!(
        (&created["dataset_version"], &created["baseline_id"]),
        (&json!(7), &json!("exp-0"))
    );
}

#[tokio::test]
async fn scoring_follows_a_cursor_to_the_last_run() {
    let pages = vec![
        json!({"traces_scored": 2, "scores_written": 2, "next_cursor": "t2", "skipped": [], "scores": []}),
        json!({"traces_scored": 1, "scores_written": 0, "scores": [],
               "skipped": [{"scorer_id": "x", "trace_id": "t3", "reason": "r"}]}),
    ];
    let server = daemon(json!([]), pages, Vec::new()).await;
    let test = recording(&server);
    let total = test.client().score_experiment("exp-1", &["x".to_owned()], None).await.unwrap();
    assert_eq!((total.traces_scored, total.scores_written, total.skipped.len()), (3, 2, 1));
    let sent: Vec<Value> = server.requests().iter().map(common::Captured::json).collect();
    assert_eq!(sent, [json!({"scorers": ["x"]}), json!({"scorers": ["x"], "cursor": "t2"})]);
}

#[tokio::test]
async fn assert_passed_names_each_mark_that_does_not_hold() {
    let mark = |scorer: &str, passed: bool, reason: &str| {
        json!({"scorer_id": scorer, "kind": "gate", "passed": passed, "n": 3, "missing": 0,
               "reason": reason})
    };
    let verdict = |status: &str, marks: Vec<Value>| json!({"status": status, "decided_at": "2026-01-01T00:00:00Z", "marks": marks});
    let verdicts = vec![
        verdict("passed", vec![mark("no_errors", true, "all")]),
        verdict("failed", vec![mark("no_errors", true, "all"), mark("contains", false, "worst 0")]),
        verdict("scored", vec![]),
    ];
    let server = daemon(json!([]), Vec::new(), verdicts).await;
    let test = recording(&server);
    let mcpd = test.client();
    let marks = pass_marks(
        ["no_errors"],
        [("faithfulness", 0.7)],
        [("faithfulness", 0.9), ("toxicity", 0.1)],
    );
    assert!(mcpd.assert_passed("exp 1", Some(&marks)).await.is_ok());
    let (path, sent) = {
        let requests = server.requests();
        (format!("{}?{}", requests[0].path(), requests[0].query()), requests[0].json())
    };
    assert_eq!(path, "/v1/api/experiments/exp%201/verdict?project=shop");
    assert_eq!(
        sent["pass_marks"],
        json!({"gates": ["no_errors"], "thresholds": [
            {"scorer_id": "faithfulness", "min": 0.7, "max": 0.9},
            {"scorer_id": "toxicity", "max": 0.1}
        ]})
    );
    let failed = mcpd.assert_passed("exp-1", None).await.unwrap_err();
    assert!(matches!(failed, Error::NotPassed(_)), "{failed:?}");
    let text = failed.to_string();
    assert!(text.contains("contains (gate): worst 0") && !text.contains("no_errors"), "{text}");
    assert_eq!(server.requests()[1].json(), json!({}), "no marks uses the stored ones");
    let unmarked = mcpd.assert_passed("exp-1", None).await.unwrap_err().to_string();
    assert!(unmarked.contains("no pass marks"), "{unmarked}");
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Place {
    city: String,
}

#[tokio::test]
async fn a_case_answers_tools_from_its_mocks_and_refuses_the_rest() {
    let mocks = json!([
        {"tool": "find", "output": {"city": "anywhere"}},
        {"tool": "find", "input": {"id": 1, "by": "x"}, "output": {"city": "Leeds"}},
        {"tool": "refund", "error": "card expired"}
    ]);
    let items = json!([
        {"item_id": "mocked", "dataset_id": "questions", "input": "mocked", "tool_mocks": mocks},
        {"item_id": "none", "dataset_id": "questions", "input": "none", "tool_mocks": []},
        {"item_id": "real", "dataset_id": "questions", "input": "real"}
    ]);
    let server = daemon(items, scored(), Vec::new()).await;
    let test = recording(&server);
    let mcpd = test.client();
    let calls = AtomicUsize::new(0);
    let real = |_: Value| {
        calls.fetch_add(1, Ordering::SeqCst);
        async { Ok::<_, String>(Place { city: "real".into() }) }
    };
    let told: Mutex<BTreeMap<String, Vec<Result<Place, Error>>>> = Mutex::default();
    let target = |input: Value| {
        let (told, real) = (&told, &real);
        async move {
            let mut out = Vec::new();
            for (tool, args) in [
                ("find", json!({"by": "x", "id": 1})),
                ("find", json!({"id": 2})),
                ("refund", json!({})),
                ("delete", json!({})),
            ] {
                let plan = mcpd.span("plan", SpanKind::Generic);
                out.push(plan.scope(mcpd.call_tool(tool, args, real)).await);
                plan.end();
            }
            told.lock().unwrap().insert(input.as_str().unwrap_or_default().to_owned(), out);
            Ok::<_, String>("done")
        }
    };
    mcpd.run_experiment("questions", target, &RunExperiment::new()).await.unwrap();

    let told = told.into_inner().unwrap();
    let city = |r: &Result<Place, Error>| r.as_ref().map(|p| p.city.clone()).unwrap_or_default();
    let mocked = &told["mocked"];
    assert_eq!((city(&mocked[0]), city(&mocked[1])), ("Leeds".into(), "anywhere".into()));
    assert!(matches!(&mocked[2], Err(Error::Tool(m)) if m == "card expired"), "{mocked:?}");
    assert!(
        matches!(&mocked[3], Err(Error::UndeclaredTool(m)) if m.contains("\"delete\"") && m.contains("find, refund")),
        "{mocked:?}"
    );
    assert!(told["none"].iter().all(|r| matches!(r, Err(Error::UndeclaredTool(_)))));
    assert!(told["real"].iter().all(|r| city(r) == "real"));
    assert_eq!(calls.load(Ordering::SeqCst), 4, "a mocked or refused call reached the real tool");

    let finds: Vec<_> = test
        .spans(Some("find"), Some(SpanKind::ToolCall))
        .await
        .into_iter()
        .filter(|s| s.attributes.as_ref().is_some_and(|a| a["mcpd.tool_mocked"] == true))
        .map(|s| s.output)
        .collect();
    assert_eq!(finds, [Some(json!({"city": "Leeds"})), Some(json!({"city": "anywhere"}))]);
    let refused = test.spans(Some("delete"), None).await;
    assert_eq!(refused.iter().filter(|s| s.status == SpanStatus::Error).count(), 2);
    let outside: Place = mcpd.call_tool("find", json!(1), real).await.unwrap();
    assert_eq!(outside.city, "real");
}
