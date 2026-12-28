//! The judged rubrics, stored rubrics, single steps and conversations.
//!
//! The judge is scripted: it answers each prompt by what the prompt asks, so
//! a test reads both what the judge was shown and what was made of its reply.

use crate::harness::{case, daemon_with, run, slow_judge, Daemon};
use axum::http::StatusCode;
use mcpd_server::ServerConfig;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// A daemon whose judge answers with `reply`, and every prompt it was sent.
async fn judged(
    reply: impl Fn(&str) -> Value + Clone + Send + Sync + 'static,
) -> (Daemon, Arc<Mutex<Vec<String>>>) {
    let seen: Arc<Mutex<Vec<String>>> = Arc::default();
    let log = Arc::clone(&seen);
    let judge = slow_judge(Duration::ZERO, move |prompt| {
        log.lock().unwrap().push(prompt.to_owned());
        reply(prompt).to_string()
    })
    .await;
    let d = daemon_with(ServerConfig { judge: Some(judge), ..ServerConfig::default() }).await;
    (d, seen)
}

fn items(verdicts: &[&str]) -> Value {
    json!({"items": verdicts.iter().map(|v| json!({"item": "x", "verdict": v})).collect::<Vec<_>>()})
}

/// One turn of a thread, as a run of its own.
fn turn(n: u32, thread: &str, user: &str, answer: &str) -> Value {
    let mut r = run("", n, "", json!(user), json!(answer));
    r["attributes"] = json!({});
    r["correlation"] = json!({"project": "a", "thread_id": thread});
    r
}

#[tokio::test]
async fn a_stored_rubric_is_marked_criterion_by_criterion() {
    let (d, seen) = judged(|_| items(&["yes", "no"])).await;
    let define = |change: Value| {
        let mut b = json!({
            "id": "refund_policy", "kind": "rubric", "description": "Follows the refund policy.",
            "rubric": [{"text": "Names the policy", "required": true}, {"text": "Is polite", "weight": 3}]
        });
        for (k, v) in change.as_object().unwrap() {
            b[k] = v.clone();
        }
        b
    };
    let uri = "/v1/api/scorer-definitions";
    for bad in [
        json!({"rubric": []}),
        json!({"rubric": [{"text": ""}]}),
        json!({"prompt": "is it good"}),
        json!({"scope": "thread"}),
        json!({"kind": "judge", "prompt": "is it good"}),
    ] {
        d.refused("POST", uri, Some(define(bad)), StatusCode::BAD_REQUEST).await;
    }
    let made = d.ok("POST", uri, Some(define(json!({})))).await;
    assert_eq!(made["rubric"][1], json!({"text": "Is polite", "required": false, "weight": 3.0}));
    let listed = d.ok("GET", "/v1/api/scorers?project=a", None).await;
    let ours = listed.as_array().unwrap().iter().find(|s| s["id"] == "refund_policy").unwrap();
    assert_eq!((&ours["kind"], &ours["scope"]), (&json!("custom"), &json!("run")));

    d.ingest(&[turn(1, "t", "refund me", "Done, see policy 4.")]).await;
    let score = |scorers: Value, config: Value| json!({"project": "a", "limit": 1, "scorers": scorers, "config": config});
    let r = d.ok("POST", "/v1/api/score", Some(score(json!(["refund_policy"]), json!({})))).await;
    let s = &r["scores"][0];
    assert_eq!((&s["scorer_id"], &s["value"]), (&json!("refund_policy"), &json!(0.25)), "{r}");
    assert!(s["reason"].as_str().unwrap().contains("Is polite"), "{s}");
    assert_eq!(s["scorer_version"], "1:a-judge");
    assert!(seen.lock().unwrap()[0].contains("[1] Names the policy\n[2] Is polite"));

    // The library's own rubric takes its criteria from the request.
    let why = d
        .refused(
            "POST",
            "/v1/api/score",
            Some(score(json!(["rubric"]), json!({}))),
            StatusCode::BAD_REQUEST,
        )
        .await;
    assert!(why.contains("rubric"), "{why}");
    let own = json!({"rubric": [{"text": "A"}, {"text": "B"}]});
    let r = d.ok("POST", "/v1/api/score", Some(score(json!(["rubric"]), own))).await;
    assert_eq!(r["scores"][0]["value"], 0.5, "{r}");
}

#[tokio::test]
async fn one_step_is_scored_as_a_run_of_its_own() {
    let (d, seen) = judged(|_| items(&["yes"])).await;
    let trace = format!("{:032x}", 5);
    let step = |id: &str, parent: Option<&str>, kind: &str, name: &str, io: [&str; 2]| {
        let mut s = run("", 5, "", json!(io[0]), json!(io[1]));
        s["attributes"] = json!({});
        s["correlation"] = json!({"project": "a"});
        s["span_id"] = json!(id);
        s["parent_span_id"] = json!(parent);
        s["is_root"] = json!(parent.is_none());
        s["kind"] = json!(kind);
        s["name"] = json!(name);
        s
    };
    let failed = {
        let mut s =
            step("00000000000000a3", Some("00000000000000a2"), "tool_call", "search", ["q", "r"]);
        s["status"] = json!("error");
        s["error"] = json!({"message": "timeout"});
        s
    };
    d.ingest(&[
        step("00000000000000a1", None, "agent_run", "agent", ["the question", "the answer"]),
        step(
            "00000000000000a2",
            Some("00000000000000a1"),
            "agent_run",
            "researcher",
            ["find it", "found it"],
        ),
        failed,
        step("00000000000000a4", Some("00000000000000a1"), "agent_run", "writer", ["write it", ""]),
    ])
    .await;
    let body = |scorers: Value, span: Value| json!({"project": "a", "trace_ids": [trace], "scorers": scorers, "span": span});
    let span = json!({"kind": "agent_run", "name": "researcher"});
    let r = d
        .ok("POST", "/v1/api/score", Some(body(json!(["no_errors", "answer_relevance"]), span)))
        .await;
    let told: Vec<_> = r["scores"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| (s["scorer_id"].clone(), s["span_id"].clone(), s["value"].clone()))
        .collect();
    let id = json!("00000000000000a2");
    assert_eq!(
        told,
        [(json!("no_errors"), id.clone(), json!(0.0)), (json!("answer_relevance"), id, json!(1.0))],
        "the step's own children are its steps"
    );
    let prompt = seen.lock().unwrap()[0].clone();
    assert!(prompt.contains("find it") && prompt.contains("found it"), "{prompt}");
    assert!(!prompt.contains("the question"), "the judge was shown the run: {prompt}");

    let r = d
        .ok("POST", "/v1/api/score", Some(body(json!(["answered"]), json!({"name": "writer"}))))
        .await;
    assert_eq!(
        r["scores"][0]["value"], 0.0,
        "the writer gave no answer, whatever the run did: {r}"
    );
    let r = d
        .ok("POST", "/v1/api/score", Some(body(json!(["answered"]), json!({"name": "nobody"}))))
        .await;
    assert_eq!(r["skipped"][0]["reason"], "no step of this run is of the kind and name asked for");
    d.refused(
        "POST",
        "/v1/api/score",
        Some(body(json!(["answered"]), json!({}))),
        StatusCode::BAD_REQUEST,
    )
    .await;

    let rule = json!({"id": "steps", "scorers": ["no_errors"], "span": {"name": "researcher"}});
    let stored = d.ok("POST", "/v1/api/evaluation-rules?project=a", Some(rule.clone())).await;
    assert_eq!(stored["span"], json!({"name": "researcher"}));
    let mut empty = rule;
    empty["span"] = json!({});
    d.refused("POST", "/v1/api/evaluation-rules?project=a", Some(empty), StatusCode::BAD_REQUEST)
        .await;
}

#[tokio::test]
async fn a_conversation_is_scored_as_one_and_marked_on_its_last_run() {
    let (d, seen) = judged(|p| {
        if p.contains("Criterion:") {
            json!({"value": 0.4, "reason": "it was curt"})
        } else {
            items(&["yes", "no"])
        }
    })
    .await;
    d.ingest(&[
        turn(1, "chat", "I am Ada", "Hello Ada"),
        turn(2, "chat", "where is order 7", "In Leeds"),
        turn(3, "other", "unrelated", "yes"),
    ])
    .await;
    let define = json!({"id": "warmth", "kind": "judge", "description": "Is warm throughout.",
                        "prompt": "The assistant is warm throughout.", "scope": "thread"});
    d.ok("POST", "/v1/api/scorer-definitions", Some(define)).await;
    let uri = "/v1/api/threads/chat/score";
    let body = json!({"scorers": ["conversation_completeness", "warmth", "answered"]});
    let r = d.ok("POST", uri, Some(body.clone())).await;
    assert_eq!((&r["traces_scored"], &r["scores_written"]), (&json!(2), &json!(3)), "{r}");
    for s in r["scores"].as_array().unwrap() {
        assert_eq!(s["trace_id"], json!(format!("{:032x}", 2)), "marked on the last run: {s}");
        assert_eq!(s["correlation"]["thread_id"], "chat");
    }
    let by = |id: &str| {
        r["scores"].as_array().unwrap().iter().find(|s| s["scorer_id"] == id).cloned().unwrap()
    };
    assert_eq!(by("conversation_completeness")["value"], 0.5);
    assert_eq!(
        by("conversation_completeness")["metadata"]["thread"],
        json!({"id": "chat", "runs": 2})
    );
    assert_eq!(
        (&by("warmth")["value"], &by("warmth")["reason"]),
        (&json!(0.4), &json!("it was curt"))
    );
    for p in seen.lock().unwrap().iter() {
        assert!(
            p.contains("I am Ada") && p.contains("In Leeds") && !p.contains("unrelated"),
            "{p}"
        );
    }

    // The judge's own calls are no turn of the thread they are about.
    let threads = d.ok("GET", "/v1/api/threads?project=a", None).await;
    let chat = threads["threads"].as_array().unwrap().iter().find(|t| t["thread_id"] == "chat");
    assert_eq!(chat.expect("the thread is listed")["run_count"], 2, "{threads}");
    let again = d.ok("POST", uri, Some(body.clone())).await;
    assert_eq!(again["traces_scored"], 2);
    d.refused("POST", uri, Some(json!({"scorers": []})), StatusCode::BAD_REQUEST).await;
    d.refused("POST", "/v1/api/threads/none/score", Some(body.clone()), StatusCode::NOT_FOUND)
        .await;
    d.closed_to_others(&[("POST", format!("{uri}?project=a"), Some(body.clone()))]).await;
    let theirs = json!({"scorers": ["answered"]});
    let (status, v) = d.call("POST", uri, "b-write", Some(theirs)).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "team b has no such thread: {v}");
}

#[tokio::test]
async fn an_experiment_marks_each_turn_and_then_the_whole_conversation() {
    let (d, seen) = judged(|_| items(&["yes"])).await;
    let mut talk = case("talk", Value::Null);
    talk["turns"] = json!([
        {"input": "one", "expected": "ONE"},
        {"input": "two", "expected": "TWO", "scorers": ["not_a_refusal"]}
    ]);
    talk["expected"] = json!("Both numbers in capitals");
    let set = d.dataset(json!({}), json!([talk])).await;
    let marks = json!({"gates": ["conversation_completeness", "exact_match"], "thresholds": []});
    let exp = d
        .experiment(
            &set,
            json!({"scorers": ["exact_match", "conversation_completeness"], "pass_marks": marks}),
        )
        .await;
    let answer = |n: u32, turn: u32, user: &str, text: &str| {
        let mut r = run(&exp, n, "talk", json!(user), json!(text));
        r["attributes"]["mcpd.dataset_turn"] = json!(turn);
        r["correlation"]["thread_id"] = json!(format!("{exp}:talk"));
        r
    };
    d.ingest(&[answer(1, 1, "one", "ONE"), answer(2, 2, "two", "TWO")]).await;
    let uri = format!("/v1/api/experiments/{exp}");
    d.ok("POST", &format!("{uri}/score"), Some(json!({"scorers": []}))).await;
    let r = d.ok("GET", &format!("{uri}/results"), None).await;
    let rows: Vec<_> = r["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| (i["turn"].clone(), i["scores"].clone()))
        .collect();
    assert_eq!(
        rows,
        [
            (json!(1), json!({"exact_match": 1.0})),
            (
                json!(2),
                json!({"exact_match": 1.0, "conversation_completeness": 1.0, "not_a_refusal": 1.0})
            ),
        ]
    );
    assert_eq!(r["items"][0]["thread_id"], format!("{exp}:talk"));
    assert_eq!(
        r["verdict"]["status"], "passed",
        "one mark per conversation is not a missing one: {r}"
    );
    {
        let seen = seen.lock().unwrap();
        assert_eq!(seen.len(), 1);
        assert!(seen[0].contains("USER: one\nASSISTANT: ONE"), "{}", seen[0]);
        assert!(seen[0].contains("EXPECTED:\nBoth numbers in capitals"), "{}", seen[0]);
    }

    // A conversation that broke off has no mark for the whole, and a gate says so.
    let mut broken = answer(3, 1, "one", "");
    broken["correlation"]["thread_id"] = json!("elsewhere");
    broken["status"] = json!("error");
    broken["error"] = json!({"message": "no"});
    d.ingest(&[broken]).await;
    let v = d.ok("POST", &format!("{uri}/verdict"), Some(json!({}))).await;
    assert_eq!((&v["status"], &v["marks"][0]["missing"]), (&json!("failed"), &json!(1)), "{v}");
}
