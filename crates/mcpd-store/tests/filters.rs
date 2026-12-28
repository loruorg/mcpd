//! One table of filters and aggregates, and the answer each has, on every
//! backend.
//!
//! The answers are written from the rules in `mcpd_core::filter`, not read off
//! one backend and compared with the others: three backends that agree on a
//! wrong row are the failure this file exists to catch.

mod backends;

use backends::{reach, span, unique, Backend};
use mcpd_core::filter::{Field, Filter};
use mcpd_core::{Cost, Feedback, FeedbackKind, MetricKind, MetricPoint, QuerySource, Score};
use mcpd_core::{ScoreSource, Span, SpanKind, SpanStatus, TokenUsage};
use mcpd_store::{
    AggregateQuery, Aggregates, Batch, Counted, Fold, Measure, Order, Projects, SpanQuery, Store,
    TraceQuery,
};
use serde_json::{json, Value};
use time::{Duration, OffsetDateTime};

fn usage(input: u64, output: u64) -> Option<TokenUsage> {
    Some(TokenUsage {
        input_tokens: Some(input),
        output_tokens: Some(output),
        total_tokens: None,
        input_details: None,
        output_details: None,
    })
}

fn cost(total: f64) -> Option<Cost> {
    Some(Cost {
        currency: "USD".into(),
        input_cost: None,
        output_cost: None,
        total_cost: Some(total),
        price_book: None,
        is_estimated: true,
    })
}

/// The start of an hour, so buckets fall where the table below says.
fn hour() -> OffsetDateTime {
    let now = OffsetDateTime::now_utc().unix_timestamp();
    OffsetDateTime::from_unix_timestamp(now - now % 3600).expect("an hour") - Duration::hours(6)
}

/// Four runs. Every trace id ends in its letter.
///
/// run  hour  root metadata                 resource  tags     user  the steps under the root
/// a    0     tier gold, seats 3, vip true  acme      x, y     ann   model gpt/stop 100ms, tool 1.0
/// b    0     tier "3", note "50% o'clock"  acme      x        bob   model gpt/length 300ms, tool 2.0
/// c    1     none                          none      none     ann   mcp files.internal, guardrail tripped
/// d    3     tier silver, seats 30         globex    y        none  model claude/stop 200ms, failed
fn fixture(project: &str) -> (Batch, Vec<String>) {
    let ids: Vec<String> = "abcd"
        .chars()
        .map(|c| format!("{:0>32}", unique(&c.to_string()).replace('-', "") + &c.to_string()))
        .map(|s| s[s.len() - 32..].to_owned())
        .collect();
    let mut spans = Vec::new();
    let mut step = |run: usize, n: u64, kind: SpanKind, ms: i64, attributes: Value| -> usize {
        let mut s = span(project, &ids[run], n, (n > 1).then_some(1), kind);
        s.start_time = hour() + Duration::hours([0, 0, 1, 3][run]) + Duration::minutes(run as i64);
        s.end_time = Some(s.start_time + Duration::milliseconds(ms));
        s.received_at = s.start_time;
        s.name = format!("{}-{}", kind.as_str(), ["a", "b", "c", "d"][run]);
        s.attributes = Some(attributes);
        spans.push(s);
        spans.len() - 1
    };
    let roots: Vec<usize> =
        (0..4).map(|r| step(r, 1, SpanKind::AgentRun, 1000 * (r as i64 + 1), json!({}))).collect();
    let stop = |reason: &str, ttft: f64| json!({ "gen_ai.response.finish_reasons": [reason], "mcpd.time_to_first_token_ms": ttft });
    let models = [
        step(0, 2, SpanKind::ModelGeneration, 100, stop("stop", 10.0)),
        step(1, 2, SpanKind::ModelGeneration, 300, stop("length", 30.0)),
        step(3, 2, SpanKind::ModelGeneration, 200, stop("stop", 20.0)),
    ];
    let tool = |v: &str| json!({ "mcpd.tool.version": v });
    let tools = [
        step(0, 3, SpanKind::ToolCall, 50, tool("1.0")),
        step(1, 3, SpanKind::ToolCall, 60, tool("2.0")),
    ];
    step(2, 2, SpanKind::McpToolCall, 70, json!({ "server.address": "files.internal" }));
    step(2, 3, SpanKind::Guardrail, 5, json!({ "mcpd.guardrail.tripped": true }));

    let mut root = |run: usize, f: &dyn Fn(&mut Span)| f(&mut spans[roots[run]]);
    root(0, &|s| {
        s.metadata = Some(json!({ "tier": "gold", "seats": 3, "vip": true, "a.b": "dotted" }));
        s.tags = Some(vec!["x".into(), "y".into()]);
        s.correlation.resource_id = Some("acme".into());
        s.correlation.user_id = Some("ann".into());
        s.correlation.release = Some("r1".into());
    });
    root(1, &|s| {
        // An escaped NUL is ordinary in model output, and must not make the
        // whole document unreadable to one backend.
        s.metadata = Some(json!({ "tier": "3", "note": "50% o'clock", "raw": "a\u{0}b" }));
        s.tags = Some(vec!["x".into()]);
        s.correlation.resource_id = Some("acme".into());
        s.correlation.user_id = Some("bob".into());
    });
    root(2, &|s| s.correlation.user_id = Some("ann".into()));
    root(3, &|s| {
        s.metadata = Some(json!({ "tier": "silver", "seats": 30 }));
        s.tags = Some(vec!["y".into()]);
        s.correlation.resource_id = Some("globex".into());
    });
    for (i, model, u, c) in [
        (models[0], "gpt", usage(100, 10), cost(0.1)),
        (models[1], "gpt", usage(200, 20), cost(0.2)),
        (models[2], "claude", usage(400, 40), cost(0.4)),
    ] {
        spans[i].model = Some(model.into());
        spans[i].provider = Some("p".into());
        spans[i].usage = u;
        spans[i].cost = c;
        spans[i].input = Some(json!({ "q": "Where is the café order?" }));
    }
    spans[models[2]].status = SpanStatus::Error;
    spans[tools[0]].entity_name = Some("search".into());
    spans[tools[1]].entity_name = Some("search".into());
    (Batch { spans, ..Batch::default() }, ids)
}

/// Filters over runs, and the runs each one matches.
fn over_runs() -> Vec<(Value, &'static str)> {
    let f =
        |field: &str, op: &str, value: Value| json!({ "field": field, "op": op, "value": value });
    vec![
        (json!({ "and": [f("cost", "gte", json!(0))] }), "abcd"),
        (f("metadata.tier", "eq", json!("gold")), "a"),
        // The text form of a number and of a boolean.
        (f("metadata.seats", "eq", json!("3")), "a"),
        (f("metadata.vip", "eq", json!(true)), "a"),
        (f("metadata.vip", "eq", json!("true")), "a"),
        // A JSON number compares numbers only, so the text "3" is not one.
        (f("metadata.tier", "eq", json!(3)), ""),
        (f("metadata.seats", "gt", json!(3)), "d"),
        (f("metadata.seats", "gte", json!(3)), "ad"),
        (f("metadata.tier", "in", json!(["gold", "silver"])), "ad"),
        // No value is not that value.
        (f("metadata.tier", "ne", json!("gold")), "bcd"),
        (f("metadata.tier", "not_in", json!(["gold", "3"])), "cd"),
        (f("metadata.tier", "exists", json!(true)), "abd"),
        (f("metadata.tier", "exists", json!(false)), "c"),
        (f("metadata.a.b", "eq", json!("dotted")), "a"),
        // Neither a wildcard nor a quote means anything here.
        (f("metadata.note", "contains", json!("0% o'c")), "b"),
        (f("metadata.note", "contains", json!("%")), "b"),
        (f("metadata.note", "starts_with", json!("50")), "b"),
        (f("metadata.note", "contains", json!("O'CLOCK")), ""),
        (f("resource_id", "eq", json!("acme")), "ab"),
        (f("resource_id", "ne", json!("acme")), "cd"),
        (f("resource_id", "exists", json!(false)), "c"),
        (f("resource_id", "starts_with", json!("glo")), "d"),
        (f("release", "exists", json!(true)), "a"),
        (f("user_id", "in", json!(["ann", "nobody"])), "ac"),
        (f("tag", "eq", json!("x")), "ab"),
        (f("tag", "in", json!(["x", "y"])), "abd"),
        (f("tag", "ne", json!("x")), "cd"),
        (f("tag", "exists", json!(false)), "c"),
        (f("outcome", "eq", json!("blocked")), "c"),
        (f("outcome", "eq", json!("failed")), "d"),
        (f("outcome", "ne", json!("succeeded")), "cd"),
        (f("blocked_count", "gt", json!(0)), "c"),
        (f("is_complete", "eq", json!(true)), "abcd"),
        (f("duration_ms", "gte", json!(3000)), "cd"),
        (f("duration_ms", "in", json!([1000, 4000])), "ad"),
        (f("total_tokens", "gt", json!(200)), "bd"),
        (f("cost", "lt", json!(0.3)), "abc"),
        (f("min_score", "exists", json!(true)), "a"),
        (f("min_score", "lt", json!(0.5)), "a"),
        (f("text", "eq", json!("CAFÉ order")), "abd"),
        (json!({ "not": f("text", "eq", json!("café")) }), "c"),
        (
            json!({ "or": [f("tag", "eq", json!("x")), f("outcome", "eq", json!("blocked"))] }),
            "abc",
        ),
        (
            json!({ "and": [
                f("resource_id", "eq", json!("acme")),
                { "not": { "or": [f("metadata.vip", "eq", json!(true)), f("name", "eq", json!("z"))] } }
            ] }),
            "b",
        ),
        (json!({ "some_span": f("finish_reason", "eq", json!("length")) }), "b"),
        (json!({ "some_span": f("mcp_server", "exists", json!(true)) }), "c"),
        // Both conditions on one step, which no step of run a meets.
        (
            json!({ "some_span": { "and": [
                f("model", "eq", json!("gpt")), f("tool_version", "eq", json!("1.0"))
            ] } }),
            "",
        ),
        // The same two on any two steps, which run a does meet.
        (
            json!({ "and": [
                { "some_span": f("model", "eq", json!("gpt")) },
                { "some_span": f("tool_version", "eq", json!("1.0")) }
            ] }),
            "a",
        ),
        (json!({ "not": { "some_span": f("model", "exists", json!(true)) } }), "c"),
    ]
}

/// Filters over steps, and the names of the steps each one matches.
fn over_steps() -> Vec<(Value, &'static str)> {
    let f =
        |field: &str, op: &str, value: Value| json!({ "field": field, "op": op, "value": value });
    vec![
        (f("finish_reason", "eq", json!("stop")), "model_generation-a model_generation-d"),
        (f("tool_version", "in", json!(["1.0", "2.0"])), "tool_call-a tool_call-b"),
        (f("time_to_first_token_ms", "gte", json!(20)), "model_generation-b model_generation-d"),
        (f("duration_ms", "lte", json!(60)), "guardrail-c tool_call-a tool_call-b"),
        (f("outcome", "eq", json!("blocked")), "guardrail-c"),
        (f("attributes.server.address", "eq", json!("files.internal")), "mcp_tool_call-c"),
        (f("attributes.mcpd.guardrail.tripped", "eq", json!(true)), "guardrail-c"),
        (
            f("total_tokens", "exists", json!(true)),
            "model_generation-a model_generation-b model_generation-d",
        ),
        // The root alone names the resource, and the steps under it are found by it.
        (
            json!({ "and": [
                { "in_trace": f("resource_id", "eq", json!("acme")) },
                f("kind", "in", json!(["tool_call", "guardrail"]))
            ] }),
            "tool_call-a tool_call-b",
        ),
        (
            json!({ "and": [
            { "not": { "in_trace": f("metadata.tier", "exists", json!(true)) } },
            f("is_root", "eq", json!(false))
        ] }),
            "guardrail-c mcp_tool_call-c",
        ),
        (f("is_root", "eq", json!(true)), "agent_run-a agent_run-b agent_run-c agent_run-d"),
        (f("text", "eq", json!("mcp_tool_call-c")), "mcp_tool_call-c"),
        (
            json!({ "and": [f("kind", "eq", json!("tool_call")), f("entity_name", "eq", json!("search")),
                            f("tool_version", "ne", json!("1.0"))] }),
            "tool_call-b",
        ),
    ]
}

/// The fixture on one backend, with two scores on run a and feedback on b.
async fn stored(store: &dyn Store) -> (String, Vec<String>) {
    let p = unique("filters");
    let (mut batch, ids) = fixture(&p);
    let corr = mcpd_core::Correlation::for_project(p.clone(), Some("prod".into()));
    let score = |scorer: &str, value: f64, at: i64| Score {
        score_id: unique("score"),
        trace_id: Some(ids[0].clone()),
        span_id: None,
        scorer_id: scorer.into(),
        scorer_version: None,
        source: ScoreSource::Live,
        value,
        min: Some(0.0),
        max: Some(1.0),
        label: None,
        reason: None,
        score_trace_id: None,
        cost: None,
        metadata: None,
        timestamp: hour() + Duration::hours(at),
        correlation: corr.clone(),
    };
    batch.scores = vec![
        score("faithfulness", 0.25, 0),
        score("faithfulness", 0.75, 1),
        score("tone", 1.0, 1),
        score("faithfulness", 0.5, -5),
    ];
    let given = |kind, value: Value, author: &str| Feedback {
        feedback_id: unique("fb"),
        trace_id: Some(ids[1].clone()),
        span_id: None,
        kind,
        value,
        comment: None,
        author_id: Some(author.into()),
        author_kind: Some("end_user".into()),
        timestamp: hour() + Duration::hours(1),
        metadata: None,
        correlation: corr.clone(),
    };
    batch.feedback = vec![
        given(FeedbackKind::Rating, json!(4), "ann"),
        given(FeedbackKind::Rating, json!(2), "bob"),
        given(FeedbackKind::Thumbs, json!("up"), "ann"),
        given(FeedbackKind::Thumbs, json!(true), "ann"),
    ];
    batch.metrics = [("gpt", 10.0), ("gpt", 30.0), ("claude", 5.0)]
        .into_iter()
        .map(|(model, value)| MetricPoint {
            metric_id: unique("m"),
            name: "queue.depth".into(),
            kind: MetricKind::Gauge,
            value,
            unit: None,
            timestamp: hour(),
            labels: Some(json!({ "gen_ai.model": model })),
            buckets: None,
            trace_id: None,
            span_id: None,
            correlation: corr.clone(),
            received_at: hour(),
        })
        .collect();
    let r = store.ingest(batch).await.expect("ingest");
    assert_eq!(r.rejected, 0, "{:?}", r.errors);
    (p, ids)
}

fn parsed(source: QuerySource, json: &Value) -> Filter {
    Filter::parse(source, json, OffsetDateTime::now_utc()).unwrap_or_else(|e| panic!("{json}: {e}"))
}

#[tokio::test]
async fn every_filter_matches_the_same_runs_on_every_backend() {
    let mut wrong = Vec::new();
    for Backend { store, .. } in reach("filters").await {
        let (p, ids) = stored(store.as_ref()).await;
        for (json, want) in over_runs() {
            let q = TraceQuery {
                projects: p.clone().into(),
                filter: Some(parsed(QuerySource::Traces, &json)),
                order: Order::Asc,
                limit: 100,
                ..TraceQuery::default()
            };
            let got = match store.list_traces(&q).await {
                Ok(page) => page
                    .items
                    .iter()
                    .filter_map(|t| "abcd".chars().nth(ids.iter().position(|i| *i == t.trace_id)?))
                    .collect(),
                Err(e) => e.to_string(),
            };
            if got != want {
                wrong.push(format!("{}: {json}\n    want {want:?}, got {got:?}", store.name()));
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
}

#[tokio::test]
async fn every_filter_matches_the_same_steps_on_every_backend() {
    let mut wrong = Vec::new();
    for Backend { store, .. } in reach("filters_steps").await {
        let (p, _) = stored(store.as_ref()).await;
        for (json, want) in over_steps() {
            let q = SpanQuery {
                projects: p.clone().into(),
                filter: Some(parsed(QuerySource::Spans, &json)),
                limit: 100,
                ..SpanQuery::default()
            };
            let got = match store.list_spans(&q).await {
                Ok(page) => {
                    let mut names: Vec<String> = page.items.into_iter().map(|s| s.name).collect();
                    names.sort();
                    names.join(" ")
                }
                Err(e) => e.to_string(),
            };
            if got != want {
                wrong.push(format!("{}: {json}\n    want {want:?}, got {got:?}", store.name()));
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
}

/// A filtered list pages like any other, in every order there is.
#[tokio::test]
async fn a_filtered_walk_visits_each_run_once_on_every_backend() {
    use mcpd_store::TraceSort::{Cost, Duration as Slow, Score, SpanCount, StartTime, Tokens};
    for Backend { store, .. } in reach("filters_walk").await {
        let (p, _) = stored(store.as_ref()).await;
        for sort in [StartTime, Slow, Cost, SpanCount, Tokens, Score] {
            for order in [Order::Asc, Order::Desc] {
                let mut q = TraceQuery {
                    projects: p.clone().into(),
                    filter: Some(parsed(
                        QuerySource::Traces,
                        &json!({ "field": "metadata.tier", "op": "ne", "value": "gold" }),
                    )),
                    sort,
                    order,
                    limit: 1,
                    ..TraceQuery::default()
                };
                let mut seen = Vec::new();
                while seen.len() < 9 {
                    let page = store.list_traces(&q).await.expect("a page");
                    seen.extend(page.items.into_iter().map(|t| t.trace_id));
                    match page.next_cursor {
                        Some(c) => q.cursor = Some(c),
                        None => break,
                    }
                }
                let distinct: std::collections::BTreeSet<_> = seen.iter().collect();
                assert_eq!(
                    (seen.len(), distinct.len()),
                    (3, 3),
                    "{} {sort:?} {order:?}: {seen:?}",
                    store.name()
                );
            }
        }
    }
}

fn number(source: QuerySource, fold: Fold, field: &str) -> Measure {
    let f = Field::parse(source, field, "field").expect("a field");
    Measure { name: format!("{fold:?} {field}"), of: Counted::Number(fold, f), only: None }
}

fn ask(source: QuerySource, project: &str, measures: Vec<Measure>, by: &[&str]) -> AggregateQuery {
    AggregateQuery {
        projects: Projects::one(project),
        source,
        filter: None,
        from: hour(),
        to: hour() + Duration::hours(4),
        measures,
        group_by: by.iter().map(|f| Field::parse(source, f, "by").expect("a field")).collect(),
        bucket_seconds: None,
        rank: (0, Order::Desc),
        limit: 50,
        compare: false,
    }
}

fn count() -> Measure {
    Measure { name: "count".into(), of: Counted::Rows, only: None }
}

/// The answer as text: `group=value,value`, with `-` for nothing.
fn shown(a: &Aggregates) -> String {
    let nums = |v: &[Option<f64>]| {
        v.iter()
            .map(|n| n.map_or("-".to_owned(), |n| format!("{}", (n * 1e4).round() / 1e4)))
            .collect::<Vec<_>>()
            .join(",")
    };
    let row = |r: &mcpd_store::AggregateRow| {
        let at = r.timestamp.map_or(String::new(), |t| format!("@{} ", (t - hour()).whole_hours()));
        let key: Vec<&str> = r.group.iter().map(|g| g.as_deref().unwrap_or("-")).collect();
        let was = r.previous.as_deref().map_or(String::new(), |p| format!(" was {}", nums(p)));
        format!("{at}{}={}{was}", key.join("/"), nums(&r.values))
    };
    let groups: Vec<String> = a.groups.iter().map(row).collect();
    let series: Vec<String> = a.series.iter().map(row).collect();
    let cut = if a.truncated { " ..." } else { "" };
    let series =
        if series.is_empty() { String::new() } else { format!(" | {}", series.join("; ")) };
    format!("{}{cut}{series}", groups.join("; "))
}

/// Questions, and the answer each one has over the fixture.
fn questions(p: &str) -> Vec<(&'static str, AggregateQuery, &'static str)> {
    use Fold::{Max, Mean, Min, Quantile, Sum};
    use QuerySource::{Feedback as Fb, Metrics, Scores, Spans, Traces};
    let blocked = parsed(Traces, &json!({ "field": "outcome", "value": "blocked" }));
    let distinct = |source, field: &str| Measure {
        name: field.into(),
        of: Counted::Distinct(Field::parse(source, field, "f").expect("a field")),
        only: None,
    };
    let share = Measure { name: "share".into(), of: Counted::Share(blocked.clone()), only: None };
    let only = Measure { name: "only".into(), of: Counted::Rows, only: Some(blocked.clone()) };
    vec![
        (
            "runs, users, and how many were blocked",
            ask(Traces, p, vec![count(), distinct(Traces, "user_id"), only, share], &[]),
            "=4,2,1,0.25",
        ),
        (
            "one measure of each kind",
            ask(
                Traces,
                p,
                vec![
                    number(Traces, Sum, "cost"),
                    number(Traces, Mean, "duration_ms"),
                    number(Traces, Min, "duration_ms"),
                    number(Traces, Max, "duration_ms"),
                    number(Traces, Quantile(0.5), "duration_ms"),
                    number(Traces, Quantile(0.9), "duration_ms"),
                ],
                &[],
            ),
            "=0.7,2500,1000,4000,2500,3700",
        ),
        (
            "a run with two tags counts in both",
            ask(Traces, p, vec![count()], &["tag"]),
            "x=2; y=2; -=1",
        ),
        (
            "by a metadata key, text and number alike",
            ask(Traces, p, vec![count()], &["metadata.seats"]),
            "-=2; 3=1; 30=1",
        ),
        (
            "by two things at once",
            ask(Traces, p, vec![count()], &["resource_id", "outcome"]),
            "acme/succeeded=2; -/blocked=1; globex/failed=1",
        ),
        (
            "steps by tool version",
            {
                let mut q = ask(Spans, p, vec![count()], &["tool_version"]);
                q.filter = Some(parsed(Spans, &json!({ "field": "kind", "value": "tool_call" })));
                q
            },
            "1.0=1; 2.0=1",
        ),
        (
            "first token by model",
            {
                let mut q = ask(
                    Spans,
                    p,
                    vec![number(Spans, Quantile(0.5), "time_to_first_token_ms"), count()],
                    &["model"],
                );
                q.filter = Some(parsed(Spans, &json!({ "field": "model", "op": "exists" })));
                q
            },
            "claude=20,1; gpt=20,2",
        ),
        (
            "a series starts its buckets on the hour, and leaves empty ones out",
            {
                let mut q = ask(Traces, p, vec![count(), number(Traces, Sum, "cost")], &[]);
                q.bucket_seconds = Some(3600);
                q
            },
            "=4,0.7 | @0 =2,0.3; @1 =1,0; @3 =1,0.4",
        ),
        (
            "a series holds only the groups it ranked",
            {
                let mut q = ask(Traces, p, vec![number(Traces, Sum, "cost")], &["resource_id"]);
                q.bucket_seconds = Some(3600);
                q.limit = 1;
                q
            },
            "globex=0.4 ... | @3 globex=0.4",
        ),
        (
            "scores against the hours before",
            {
                let mut q =
                    ask(Scores, p, vec![number(Scores, Mean, "value"), count()], &["scorer_id"]);
                q.from = hour() - Duration::hours(1);
                q.to = hour() + Duration::hours(4);
                q.compare = true;
                q
            },
            "tone=1,1 was -,0; faithfulness=0.5,2 was 0.5,1",
        ),
        (
            "a compared series keeps a point that only the earlier window has",
            {
                let mut q = ask(Scores, p, vec![count()], &[]);
                q.from = hour() - Duration::hours(1);
                q.to = hour() + Duration::hours(4);
                q.bucket_seconds = Some(3600);
                q.compare = true;
                q
            },
            "=3 was 1 | @0 =1 was 1; @1 =2 was 0",
        ),
        (
            "feedback as it was given",
            ask(Fb, p, vec![count()], &["kind", "value"]),
            "rating/2=1; rating/4=1; thumbs/true=1; thumbs/up=1",
        ),
        (
            "ratings average, and a thumb is not a zero",
            ask(Fb, p, vec![number(Fb, Mean, "rating"), distinct(Fb, "author_id")], &[]),
            "=3,2",
        ),
        (
            "metric points by a label with a dot in it",
            ask(Metrics, p, vec![number(Metrics, Max, "value")], &["labels.gen_ai.model"]),
            "gpt=30; claude=5",
        ),
        (
            "nothing in the window is zero, and no mean",
            {
                let mut q = ask(
                    Traces,
                    p,
                    vec![
                        count(),
                        number(Traces, Sum, "cost"),
                        number(Traces, Mean, "cost"),
                        number(Traces, Max, "cost"),
                        number(Traces, Quantile(0.95), "cost"),
                        distinct(Traces, "user_id"),
                    ],
                    &[],
                );
                q.from = hour() - Duration::days(9);
                q.to = hour() - Duration::days(8);
                q
            },
            "=0,0,-,-,-,0",
        ),
        (
            "nothing in the window has no groups",
            {
                let mut q = ask(Traces, p, vec![count()], &["name"]);
                q.from = hour() - Duration::days(9);
                q.to = hour() - Duration::days(8);
                q.bucket_seconds = Some(3600);
                q.compare = true;
                q
            },
            "",
        ),
    ]
}

#[tokio::test]
async fn every_aggregate_has_the_same_answer_on_every_backend() {
    let mut wrong = Vec::new();
    for Backend { store, .. } in reach("filters_sums").await {
        let (p, _) = stored(store.as_ref()).await;
        for (what, q, want) in questions(&p) {
            let got = match store.aggregate(&q).await {
                Ok(a) => shown(&a),
                Err(e) => e.to_string(),
            };
            if got != want {
                wrong.push(format!("{}: {what}\n    want {want}\n    got  {got}", store.name()));
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
}

/// Three threads over seven runs, listed with totals, sorted every way there is
/// and walked a row at a time.
#[tokio::test]
async fn threads_are_listed_with_the_totals_of_their_runs() {
    use mcpd_store::ThreadSort::{Cost, Errors, LastActive, Runs, Started, Tokens};
    use mcpd_store::{ThreadQuery, ThreadSort};
    for Backend { store, .. } in reach("filters_threads").await {
        let p = unique("threads");
        // (thread, hour, minutes long, cost, tokens in, failed, user)
        let runs = [
            ("a|b", 0, 1, 0.1, 10, false, "ann"),
            ("a|b", 1, 1, 0.2, 20, true, "bob"),
            ("a|b", 2, 1, 0.3, 30, false, "bob"),
            ("quiet", 0, 1, 1.0, 5, false, "ann"),
            ("long", 1, 90, 0.0, 100, false, "ann"),
            ("long", 0, 1, 0.0, 100, false, "ann"),
        ];
        let mut spans = Vec::new();
        for (i, (thread, at, minutes, price, tokens, failed, user)) in runs.iter().enumerate() {
            let mut s = span(&p, &unique("t"), 1, None, SpanKind::AgentRun);
            s.name = format!("run-{i}");
            s.start_time = hour() + Duration::hours(*at);
            s.end_time = Some(s.start_time + Duration::minutes(*minutes));
            s.cost = cost(*price);
            s.usage = usage(*tokens, 1);
            s.status = if *failed { SpanStatus::Error } else { SpanStatus::Ok };
            s.correlation.thread_id = Some((*thread).to_owned());
            s.correlation.user_id = Some((*user).to_owned());
            s.correlation.resource_id = Some(format!("org-{i}"));
            spans.push(s);
        }
        // A run in no thread is in no row, and one with an empty id is in none.
        spans.push(span(&p, &unique("t"), 1, None, SpanKind::AgentRun));
        let mut blank = span(&p, &unique("t"), 1, None, SpanKind::AgentRun);
        blank.correlation.thread_id = Some(String::new());
        spans.push(blank);
        store.ingest(Batch { spans, ..Batch::default() }).await.expect("ingest");

        let b = store.name();
        let q = ThreadQuery {
            projects: Projects::one(&p),
            filter: Filter::new(QuerySource::Traces),
            from: None,
            to: None,
            min_runs: None,
            sort: LastActive,
            order: Order::Desc,
            limit: 50,
            cursor: None,
        };
        let all = store.list_threads(&q).await.expect("threads").items;
        let t = all.iter().find(|t| t.thread_id == "a|b").expect("the thread");
        assert_eq!(
            (t.run_count, t.error_count, t.user_count, t.input_tokens, t.output_tokens),
            (3, 1, 2, 60, 3),
            "{b}"
        );
        assert_eq!(t.total_cost.map(|c| (c * 10.0).round()), Some(6.0), "{b}");
        assert_eq!(
            (t.started_at, t.last_active_at),
            (hour(), hour() + Duration::minutes(121)),
            "{b}"
        );
        assert_eq!(t.last_name.as_deref(), Some("run-2"), "{b}: the newest run names the thread");
        assert_eq!(t.resource_id.as_deref(), Some("org-2"), "{b}");
        assert_eq!(t.last_outcome, Some(mcpd_core::SpanOutcome::Succeeded), "{b}");
        let unpriced = all.iter().find(|t| t.thread_id == "long").expect("the thread");
        assert_eq!(unpriced.total_cost, None, "{b}: not priced is not free");

        let orders: [(ThreadSort, [&str; 3]); 6] = [
            (LastActive, ["long", "a|b", "quiet"]),
            // Three equal starts, so the id decides.
            (Started, ["quiet", "long", "a|b"]),
            (Runs, ["a|b", "long", "quiet"]),
            (Errors, ["a|b", "quiet", "long"]),
            (Cost, ["quiet", "a|b", "long"]),
            (Tokens, ["long", "a|b", "quiet"]),
        ];
        for (sort, want) in orders {
            for (order, flip) in [(Order::Desc, false), (Order::Asc, true)] {
                let mut q = ThreadQuery { sort, order, limit: 1, ..q.clone() };
                let mut seen = Vec::new();
                while seen.len() < 5 {
                    let page = store.list_threads(&q).await.expect("a page");
                    seen.extend(page.items.into_iter().map(|t| t.thread_id));
                    match page.next_cursor {
                        Some(c) => q.cursor = Some(c),
                        None => break,
                    }
                }
                let mut want = want.to_vec();
                if flip {
                    want.reverse();
                }
                assert_eq!(seen, want, "{b} {sort:?} {order:?}");
            }
        }

        // The filters choose the runs, so the totals are of those runs.
        let bob = parsed(QuerySource::Traces, &json!({ "field": "user_id", "value": "bob" }));
        let some = store.list_threads(&ThreadQuery { filter: bob, ..q.clone() }).await.expect("ok");
        assert_eq!((some.items.len(), some.items[0].run_count), (1, 2), "{b}");
        let late = ThreadQuery { from: Some(hour() + Duration::hours(1)), ..q.clone() };
        assert_eq!(store.list_threads(&late).await.expect("ok").items.len(), 2, "{b}");
        let busy = ThreadQuery { min_runs: Some(3), ..q.clone() };
        assert_eq!(store.list_threads(&busy).await.expect("ok").items.len(), 1, "{b}");
        let other = ThreadQuery { projects: Projects::one(unique("nobody")), ..q };
        assert_eq!(store.list_threads(&other).await.expect("ok").items.len(), 0, "{b}");
    }
}

/// The metric endpoint splits and filters by a label whose name holds a dot, and
/// says so when a point has no such label.
#[tokio::test]
async fn a_metric_label_with_a_dot_in_its_name_is_one_label() {
    for Backend { store, .. } in reach("filters_labels").await {
        let (p, _) = stored(store.as_ref()).await;
        let ask = |by: &str, filter: Vec<(String, String)>| mcpd_store::MetricQuery {
            project: p.clone(),
            name: "queue.depth".into(),
            from: hour(),
            to: hour() + Duration::hours(1),
            bucket_seconds: 3600,
            agg: mcpd_store::Aggregation::Max,
            group_by: vec![by.into()],
            filter,
        };
        let shown = |r: mcpd_core::MetricSeriesResponse| {
            let mut all: Vec<String> = r
                .series
                .iter()
                .map(|s| format!("{} {}", s.labels.clone().unwrap_or_default(), s.points[0].value))
                .collect();
            all.sort();
            all.join("; ")
        };
        let b = store.name();
        let r = store.query_metrics(&ask("gen_ai.model", vec![])).await.expect("a series");
        assert_eq!(shown(r), r#"{"gen_ai.model":"claude"} 5; {"gen_ai.model":"gpt"} 30"#, "{b}");
        let only = vec![("gen_ai.model".to_owned(), "gpt".to_owned())];
        let r = store.query_metrics(&ask("absent", only)).await.expect("a series");
        assert_eq!(shown(r), r#"{"absent":"(none)"} 30"#, "{b}");
    }
}

/// A read is scoped to the projects it names, in every shape a query takes.
#[tokio::test]
async fn no_shape_of_query_reads_another_project() {
    for Backend { store, .. } in reach("filters_scope").await {
        let (mine, _) = stored(store.as_ref()).await;
        let (theirs, _) = stored(store.as_ref()).await;
        let b = store.name();
        let n = |q: AggregateQuery| {
            let store = &store;
            async move { store.aggregate(&q).await.expect("an answer").groups[0].values[0] }
        };
        let q = ask(QuerySource::Traces, &mine, vec![count()], &[]);
        assert_eq!(n(q.clone()).await, Some(4.0), "{b}");
        let both = Projects::many([mine.clone(), theirs.clone(), mine.clone()]).expect("two");
        assert_eq!(n(AggregateQuery { projects: both, ..q.clone() }).await, Some(8.0), "{b}");
        for json in [
            json!({ "some_span": { "field": "model", "value": "gpt" } }),
            json!({ "field": "text", "value": "café" }),
            json!({ "or": [{ "field": "tag", "value": "x" }, { "field": "name", "value": "z" }] }),
        ] {
            // An empty project, and a filter the other one's rows match.
            let filter = Some(parsed(QuerySource::Traces, &json));
            let nobody = Projects::one(unique("nobody"));
            let q = AggregateQuery { projects: nobody, filter, ..q.clone() };
            assert_eq!(n(q).await, Some(0.0), "{b} {json}");
        }
    }
}
