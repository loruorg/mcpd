//! Annotation fields and reviews, and taking one judgement back out.

use crate::harness::{daemon, run, Daemon};
use axum::http::StatusCode;
use serde_json::{json, Value};

const FIELDS: &str = "/v1/api/annotation-fields?project=a";

fn trace(n: u32) -> String {
    format!("{n:032x}")
}

async fn one_run(d: &Daemon) {
    let mut r = run("", 1, "", json!("where is order 7"), json!("in Leeds"));
    r["attributes"] = json!({});
    r["correlation"] = json!({"project": "a"});
    d.ingest(&[r]).await;
}

async fn ask(d: &Daemon) -> Value {
    d.ok(
        "PUT",
        FIELDS,
        Some(json!({"fields": [
            {"name": "tone", "kind": "choice", "options": ["warm", "curt"], "required": true},
            {"name": "quality", "kind": "number", "min": 1, "max": 5},
            {"name": "grounded", "kind": "boolean"},
            {"name": "notes", "kind": "text", "description": "What to change."}
        ]})),
    )
    .await
}

fn annotation(id: &str, field: &str, value: Value) -> Value {
    json!({"feedback_id": id, "trace_id": trace(1), "kind": "annotation",
           "value": {"field": field, "value": value},
           "timestamp": "2026-01-01T00:00:00Z", "correlation": {"project": "a"}})
}

/// The answers on the run, as `field=value`, sorted.
async fn answers(d: &Daemon) -> Vec<String> {
    let r = d.ok("GET", "/v1/api/feedback?project=a&kind=annotation", None).await;
    let mut out: Vec<String> = r["feedback"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            assert_eq!(f["trace_id"], trace(1), "{f}");
            format!("{}={}", f["value"]["field"].as_str().unwrap(), f["value"]["value"])
        })
        .collect();
    out.sort();
    out
}

#[tokio::test]
async fn a_project_sets_its_fields_as_one_list() {
    let d = daemon().await;
    let none = d.ok("GET", FIELDS, None).await;
    assert_eq!((&none["version"], &none["fields"]), (&json!(0), &json!([])));
    let set = ask(&d).await;
    assert_eq!((&set["version"], set["fields"].as_array().unwrap().len()), (&json!(1), 4));
    assert_eq!(d.ok("GET", FIELDS, None).await, set);

    let bad = json!({"fields": [{"name": "tone", "kind": "choice", "options": []}]});
    let why = d.refused("PUT", FIELDS, Some(bad), StatusCode::BAD_REQUEST).await;
    assert!(why.contains("tone: a choice needs"), "{why}");
    let two = json!({"fields": [{"name": "notes", "kind": "text"}], "version": 1});
    assert_eq!(d.ok("PUT", FIELDS, Some(two.clone())).await["version"], 2);
    let why = d.refused("PUT", FIELDS, Some(two.clone()), StatusCode::CONFLICT).await;
    assert!(why.contains("version 2"), "{why}");

    d.closed_to_others(&[("GET", FIELDS.into(), None), ("PUT", FIELDS.into(), Some(two))]).await;
    let theirs = d.call("GET", "/v1/api/annotation-fields", "b-read", None).await.1;
    assert_eq!(theirs["fields"], json!([]), "team b has fields of its own");
}

#[tokio::test]
async fn a_finished_review_puts_its_answers_on_the_run() {
    let d = daemon().await;
    one_run(&d).await;
    ask(&d).await;
    let queue = "/v1/api/review-queue?project=a";
    let item = d.ok("POST", queue, Some(json!({"trace_id": trace(1)}))).await;
    assert_eq!(item.get("annotations").filter(|a| !a.is_null()), None);
    let uri = format!("/v1/api/review-queue/{}?project=a", item["review_id"].as_str().unwrap());
    let patch = |body: Value| d.ok("PATCH", &uri, Some(body));

    for (bad, says) in [
        (json!({"annotations": {"tone": "rude"}}), "one of warm, curt"),
        (json!({"annotations": {"quality": 6}}), "from 1 to 5"),
        (json!({"annotations": {"colour": "red"}}), "no such annotation field"),
        (json!({"annotations": ["warm"]}), "by field name"),
        (json!({"annotations": {"quality": 4}, "status": "reviewed"}), "an answer to tone"),
        (json!({"status": "reviewed"}), "an answer to tone"),
    ] {
        let why = d.refused("PATCH", &uri, Some(bad), StatusCode::BAD_REQUEST).await;
        assert!(why.contains(says), "{why}");
    }
    let held = patch(json!({"annotations": {"tone": "warm", "quality": 4}})).await;
    assert_eq!(held["annotations"], json!({"tone": "warm", "quality": 4}));
    assert!(answers(&d).await.is_empty(), "an unfinished review says nothing about the run");

    let done = patch(json!({"annotations": {"grounded": true}, "status": "reviewed"})).await;
    assert_eq!(done["annotations"], json!({"tone": "warm", "quality": 4, "grounded": true}));
    assert_eq!(answers(&d).await, ["grounded=true", "quality=4", r#"tone="warm""#]);

    // A changed answer replaces the one before it, and a cleared one goes.
    patch(json!({"annotations": {"tone": "curt", "quality": null}})).await;
    assert_eq!(answers(&d).await, ["grounded=true", r#"tone="curt""#]);
    let why = d
        .refused(
            "PATCH",
            &uri,
            Some(json!({"annotations": {"tone": null}})),
            StatusCode::BAD_REQUEST,
        )
        .await;
    assert!(
        why.contains("an answer to tone"),
        "a finished review keeps its required answers: {why}"
    );
    patch(json!({"assignee": "ada"})).await;
    assert_eq!(answers(&d).await.len(), 2);

    // A field taken away keeps the answers it was given.
    d.ok("PUT", FIELDS, Some(json!({"fields": [{"name": "notes", "kind": "text"}]}))).await;
    let kept = patch(json!({"annotations": {"notes": "say which depot"}})).await;
    assert_eq!(kept["annotations"]["tone"], "curt");
    assert_eq!(answers(&d).await.len(), 3);

    patch(json!({"status": "pending"})).await;
    assert!(answers(&d).await.is_empty(), "a reopened review takes its answers back");
    d.closed_to_others(&[("PATCH", uri.clone(), Some(json!({"annotations": {}})))]).await;
}

#[tokio::test]
async fn an_annotation_is_checked_at_every_door() {
    let d = daemon().await;
    one_run(&d).await;
    let uri = "/v1/api/feedback";
    let why = d
        .refused(
            "POST",
            uri,
            Some(annotation("f0", "tone", json!("warm"))),
            StatusCode::BAD_REQUEST,
        )
        .await;
    assert!(why.contains("no annotation fields"), "{why}");
    ask(&d).await;
    d.ok("POST", uri, Some(annotation("f1", "tone", json!("warm")))).await;
    d.refused("POST", uri, Some(annotation("f2", "tone", json!("rude"))), StatusCode::BAD_REQUEST)
        .await;

    let thumbs = {
        let mut f = annotation("f3", "", Value::Null);
        f["kind"] = json!("thumbs");
        f["value"] = json!("up");
        f
    };
    let batch = json!({"feedback": [
        thumbs, annotation("f4", "quality", json!(9)), annotation("f5", "quality", json!(3))
    ]});
    let (status, v) = d.call("POST", "/v1/ingest", "a-ingest", Some(batch)).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!((&v["accepted"], &v["rejected"]), (&json!(2), &json!(1)), "{v}");
    assert_eq!(
        (&v["errors"][0]["signal"], &v["errors"][0]["index"]),
        (&json!("feedback"), &json!(1))
    );
    assert!(v["errors"][0]["message"].as_str().unwrap().contains("from 1 to 5"), "{v}");
    assert_eq!(answers(&d).await, ["quality=3", r#"tone="warm""#]);
}

#[tokio::test]
async fn one_judgement_is_deleted_and_the_rest_stay() {
    let d = daemon().await;
    one_run(&d).await;
    ask(&d).await;
    let r = d
        .ok(
            "POST",
            "/v1/api/score",
            Some(json!({"project": "a", "scorers": ["answered", "no_errors"], "limit": 5})),
        )
        .await;
    let score = r["scores"][0]["score_id"].as_str().unwrap().to_owned();
    d.ok("POST", "/v1/api/feedback", Some(annotation("f1", "tone", json!("warm")))).await;
    d.ok("POST", "/v1/api/feedback", Some(annotation("f2", "tone", json!("curt")))).await;
    let score_uri = format!("/v1/api/scores/{score}?project=a");
    let feedback_uri = "/v1/api/feedback/f1?project=a".to_owned();
    d.closed_to_others(&[
        ("DELETE", score_uri.clone(), None),
        ("DELETE", feedback_uri.clone(), None),
    ])
    .await;
    // The same ids, asked for in a project that does not hold them.
    for uri in [format!("/v1/api/scores/{score}"), "/v1/api/feedback/f1".to_owned()] {
        let (status, v) = d.call("DELETE", &uri, "b-write", None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{v}");
    }

    for (uri, action) in [(&score_uri, "delete_score"), (&feedback_uri, "delete_feedback")] {
        let (status, v) = d.call("DELETE", uri, "a-write", None).await;
        assert_eq!((status, &v["deleted"]), (StatusCode::OK, &json!(1)), "{v}");
        d.refused("DELETE", uri, None, StatusCode::NOT_FOUND).await;
        let rows = d.audited(action).await;
        assert_eq!(rows.iter().filter(|r| *r == "allowed").count(), 2, "{action}: {rows:?}");
        assert!(rows.iter().any(|r| r == "refused"), "{action}: {rows:?}");
    }
    let detail =
        d.ok("GET", &format!("/v1/api/traces/{}?project=a&include=all", trace(1)), None).await;
    let left: Vec<_> =
        detail["scores"].as_array().unwrap().iter().map(|s| &s["score_id"]).collect();
    assert_eq!(left, [&r["scores"][1]["score_id"]]);
    assert_eq!(detail["trace"]["score_summary"].as_object().unwrap().len(), 1, "{detail}");
    assert_eq!(answers(&d).await, [r#"tone="curt""#]);
}
