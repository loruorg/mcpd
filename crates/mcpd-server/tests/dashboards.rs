//! Dashboards through the router: what is stored, what is refused, and whose
//! project it is in.

mod two_projects;

use axum::http::StatusCode;
use serde_json::{json, Value};
use two_projects::{app, delete, get, post, put};

const ONE: &str = "/v1/api/dashboards?project=one";

fn widget(more: Value) -> Value {
    let mut w = json!({ "title": "Runs", "kind": "number", "source": "traces",
                        "measures": [{ "agg": "count" }] });
    for (k, v) in more.as_object().into_iter().flatten() {
        w[k] = v.clone();
    }
    w
}

fn at(id: &str, project: &str) -> String {
    format!("/v1/api/dashboards/{id}?project={project}")
}

#[tokio::test]
async fn a_dashboard_is_kept_changed_and_deleted() {
    let (app, _) = app().await;
    let widgets = json!([
        widget(json!({ "compare_previous": true })),
        widget(
            json!({ "title": " By tier ", "kind": "table", "group_by": ["metadata.tier"], "wide": true,
            "measures": [{ "agg": "count", "label": "runs" },
                         { "agg": "p95", "field": "duration_ms" }] })
        ),
        widget(json!({ "kind": "series", "group_by": ["outcome"], "limit": 4 })),
        widget(json!({ "kind": "breakdown", "source": "scores", "group_by": ["scorer_id"],
            "measures": [{ "agg": "mean", "field": "value" }],
            "filter": { "field": "value", "op": "gt", "value": 0 } })),
    ]);
    let body = json!({ "name": "  Support ", "widgets": widgets });
    let (status, made) = post(&app, ONE, "one-write", &body).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    assert_eq!(
        (&made["name"], &made["window"], &made["version"]),
        (&json!("Support"), &json!("-7d"), &json!(1))
    );
    assert_eq!(made["widgets"][1]["title"], "By tier");
    assert_eq!(made["widgets"][3]["filter"], widgets[3]["filter"], "a filter is kept as written");
    let id = made["id"].as_str().expect("an id");

    let (status, read) = get(&app, &at(id, "one"), "one-read").await;
    assert_eq!((status, &read), (StatusCode::OK, &made));
    let (_, list) = get(&app, ONE, "one-read").await;
    assert_eq!(list, json!([made]));

    let mut change = json!({ "name": "Support", "window": "-24h", "widgets": [], "version": 1 });
    let (status, changed) = put(&app, &at(id, "one"), "one-write", &change).await;
    assert_eq!((status, &changed["version"]), (StatusCode::OK, &json!(2)), "{changed}");
    assert_eq!(changed["created_at"], made["created_at"]);
    let (status, _) = put(&app, &at(id, "one"), "one-write", &change).await;
    assert_eq!(status, StatusCode::CONFLICT, "version 1 is gone");
    change["version"] = Value::Null;
    let (status, r) = put(&app, &at(id, "one"), "one-write", &change).await;
    assert_eq!((status, &r["field"]), (StatusCode::BAD_REQUEST, &json!("version")));

    assert_eq!(delete(&app, &at(id, "one"), "one-write").await.0, StatusCode::OK);
    assert_eq!(delete(&app, &at(id, "one"), "one-write").await.0, StatusCode::NOT_FOUND);
    assert_eq!(get(&app, &at(id, "one"), "one-read").await.0, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_dashboard_stays_in_its_project() {
    let (app, _) = app().await;
    let body = json!({ "name": "Mine", "widgets": [] });
    let (_, made) = post(&app, ONE, "one-write", &body).await;
    let id = made["id"].as_str().expect("an id");
    for (path, key) in [(at(id, "one"), "two-read"), (ONE.to_owned(), "two-read")] {
        assert_eq!(get(&app, &path, key).await.0, StatusCode::FORBIDDEN, "{path}");
    }
    assert_eq!(get(&app, &at(id, "two"), "two-read").await.0, StatusCode::NOT_FOUND);
    let change = json!({ "name": "Yours", "widgets": [], "version": 1 });
    assert_eq!(put(&app, &at(id, "one"), "two-write", &change).await.0, StatusCode::FORBIDDEN);
    assert_eq!(put(&app, &at(id, "two"), "two-write", &change).await.0, StatusCode::NOT_FOUND);
    assert_eq!(delete(&app, &at(id, "two"), "two-write").await.0, StatusCode::NOT_FOUND);
    assert_eq!(
        post(&app, ONE, "one-read", &body).await.0,
        StatusCode::FORBIDDEN,
        "read is not write"
    );
    let (status, r) = get(&app, "/v1/api/dashboards?project=*", "both-read").await;
    assert_eq!((status, &r["field"]), (StatusCode::BAD_REQUEST, &json!("project")));
    let (_, own) = get(&app, &at(id, "one"), "one-read").await;
    assert_eq!(own["name"], "Mine");
}

#[tokio::test]
async fn a_widget_that_could_never_be_drawn_is_refused_with_its_place() {
    let (app, _) = app().await;
    let count = json!({ "agg": "count" });
    for (bad, field, says) in [
        (json!({ "title": " " }), "widgets[1].title", "1 to 200"),
        (json!({ "group_by": ["name"] }), "widgets[1].group_by", "one figure"),
        (json!({ "kind": "breakdown" }), "widgets[1].group_by", "needs a field"),
        (json!({ "measures": [count, count] }), "widgets[1].measures", "one measure"),
        (json!({ "measures": [] }), "widgets[1].measures", "one measure"),
        (json!({ "bucket": "1h" }), "widgets[1].bucket", "only a series"),
        (json!({ "kind": "series", "bucket": "1s" }), "widgets[1].bucket", "wider bucket"),
        (
            json!({ "kind": "table", "group_by": ["colour"] }),
            "widgets[1].group_by[0]",
            "not a field",
        ),
        (
            json!({ "kind": "table", "group_by": ["name"], "limit": 51 }),
            "widgets[1].limit",
            "1 to 50",
        ),
        (
            json!({ "measures": [{ "agg": "sum", "field": "name" }] }),
            "widgets[1].measures[0].field",
            "not a number",
        ),
        (
            json!({ "measures": [{ "agg": "share" }] }),
            "widgets[1].measures[0].filter",
            "needs a filter",
        ),
        (json!({ "filter": { "field": "colour" } }), "widgets[1].filter", "not a field"),
    ] {
        let body = json!({ "name": "x", "widgets": [widget(json!({})), widget(bad.clone())] });
        let (status, r) = post(&app, ONE, "one-write", &body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{bad}: {r}");
        assert_eq!(r["field"], field, "{bad}: {r}");
        assert!(r["message"].as_str().is_some_and(|m| m.contains(says)), "{bad}: {r}");
    }
    for (body, field) in [
        (json!({ "name": "", "widgets": [] }), "name"),
        (json!({ "name": "x", "window": "7d", "widgets": [] }), "window"),
        (json!({ "name": "x", "window": "-7 days", "widgets": [widget(json!({}))] }), "window"),
        (json!({ "name": "x", "window": "-7 days", "widgets": [] }), "window"),
        (json!({ "name": "x", "widgets": vec![widget(json!({})); 25] }), "widgets"),
    ] {
        let (status, r) = post(&app, ONE, "one-write", &body).await;
        assert_eq!((status, &r["field"]), (StatusCode::BAD_REQUEST, &json!(field)), "{r}");
    }
    let (_, list) = get(&app, ONE, "one-read").await;
    assert_eq!(list, json!([]), "nothing refused was stored");
}
