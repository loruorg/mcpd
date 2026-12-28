//! How long the queries take over 125,000 steps, on every backend.
//!
//! Ignored, because it is a measurement: it writes for a minute and passes or
//! fails on how busy the machine is. Run it in release, with the live servers:
//!
//! ```text
//! cargo test --release -p mcpd-store --test timings -- --ignored --nocapture
//! ```

mod backends;

use backends::{reach, span, unique, Backend};
use mcpd_core::filter::{Field, Filter};
use mcpd_core::{QuerySource, Score, ScoreSource, SpanKind, SpanStatus, TokenUsage};
use mcpd_store::{
    AggregateQuery, Batch, Counted, Fold, Measure, Order, Projects, SpanQuery, SpanSort, Store,
    ThreadQuery, ThreadSort, TraceQuery, TraceSort,
};
use serde_json::{json, Value};
use std::future::Future;
use std::time::{Duration as Wall, Instant};
use time::{Duration, OffsetDateTime};

const RUNS: usize = 25_000;
const PER_BATCH: usize = 250;
/// The slowest one query may be. The store itself gives up at twenty.
const LIMIT: Wall = Wall::from_secs(5);

/// Run `i`: an agent, a retrieval, two model calls and a tool, over thirty days
/// and two projects.
fn run(projects: &[String; 2], prefix: &str, i: usize, now: OffsetDateTime, b: &mut Batch) {
    let project = &projects[i % 2];
    let trace = format!("{prefix}-{i}");
    let at = now - Duration::seconds((i * 103 % (30 * 86_400)) as i64);
    for (n, kind) in [
        SpanKind::AgentRun,
        SpanKind::Retrieval,
        SpanKind::ModelGeneration,
        SpanKind::ToolCall,
        SpanKind::ModelGeneration,
    ]
    .into_iter()
    .enumerate()
    {
        let mut s = span(project, &trace, n as u64 + 1, (n > 0).then_some(1), kind);
        s.start_time = at + Duration::milliseconds(n as i64 * 200);
        s.end_time = Some(s.start_time + Duration::milliseconds((i * 7 % 4_000) as i64 + 20));
        s.received_at = s.start_time;
        s.input = Some(json!({ "messages": [{ "role": "user",
            "content": format!("Where is order {i}? It left the depot {} days ago.", i % 9) }] }));
        s.output = Some(json!("It is on its way and arrives tomorrow. ".repeat(8)));
        if kind == SpanKind::ModelGeneration {
            s.model = Some(["large", "small", "tiny"][i % 3].into());
            s.provider = Some("p".into());
            s.usage = Some(TokenUsage {
                input_tokens: Some(400 + i as u64 % 900),
                output_tokens: Some(80),
                total_tokens: None,
                input_details: None,
                output_details: None,
            });
            s.attributes = Some(json!({ "mcpd.time_to_first_token_ms": (i * 13 % 1_500) as f64,
                                        "gen_ai.response.finish_reasons": ["stop"] }));
        }
        if kind == SpanKind::ToolCall {
            s.entity_name = Some(format!("tool-{}", i % 12));
            s.attributes = Some(json!({ "mcpd.tool.version": format!("{}.0", i % 4) }));
            if i % 17 == 0 {
                s.status = SpanStatus::Error;
            }
        }
        if n == 0 {
            s.metadata =
                Some(json!({ "tier": (["gold", "silver", "free"][i % 3]), "seats": (i % 50) }));
            s.tags = Some(vec![format!("team-{}", i % 6)]);
            s.correlation.thread_id = Some(format!("thread-{}", i % 3_000));
            s.correlation.user_id = Some(format!("user-{}", i % 2_000));
        }
        b.spans.push(s);
    }
    b.scores.push(Score {
        score_id: trace.clone(),
        trace_id: Some(trace),
        span_id: None,
        scorer_id: ["faithfulness", "tone"][i % 2].into(),
        scorer_version: None,
        source: ScoreSource::Live,
        value: (i % 100) as f64 / 100.0,
        min: Some(0.0),
        max: Some(1.0),
        label: None,
        reason: None,
        score_trace_id: None,
        cost: None,
        metadata: None,
        timestamp: at,
        correlation: b.spans[b.spans.len() - 1].correlation.clone(),
    });
}

fn filter(source: QuerySource, json: Value) -> Option<Filter> {
    Some(Filter::parse(source, &json, OffsetDateTime::now_utc()).expect("a filter"))
}

fn number(source: QuerySource, fold: Fold, field: &str) -> Measure {
    let of = Counted::Number(fold, Field::parse(source, field, "field").expect("a field"));
    Measure { name: format!("{fold:?} {field}"), of, only: None }
}

/// One line of the report.
struct Taken {
    what: &'static str,
    took: Wall,
    rows: usize,
}

/// Time `ask` three times and keep the middle one, so one hiccup is not the
/// figure.
async fn timed<F: Future<Output = usize>>(what: &'static str, ask: impl Fn() -> F) -> Taken {
    let mut took = Vec::new();
    let mut rows = 0;
    for _ in 0..3 {
        let t = Instant::now();
        rows = ask().await;
        took.push(t.elapsed());
    }
    took.sort();
    Taken { what, took: took[1], rows }
}

async fn measure(store: &dyn Store, one: &Projects, both: &Projects) -> Vec<Taken> {
    use QuerySource::{Scores, Spans, Traces};
    let to = OffsetDateTime::now_utc() + Duration::hours(1);
    let from = to - Duration::days(31);
    let traces = |projects: &Projects, f: Option<Value>, sort| TraceQuery {
        projects: projects.clone(),
        filter: f.and_then(|f| filter(Traces, f)),
        sort,
        limit: 50,
        ..TraceQuery::default()
    };
    let spans = |f: Value, sort| SpanQuery {
        projects: one.clone(),
        filter: filter(Spans, f),
        sort,
        limit: 50,
        ..SpanQuery::default()
    };
    let list = async |q: TraceQuery| store.list_traces(&q).await.expect("runs").items.len();
    let steps = async |q: SpanQuery| store.list_spans(&q).await.expect("steps").items.len();
    let total = async |projects: &Projects,
                       source,
                       f: Option<Value>,
                       m: Vec<Measure>,
                       by: &[&str],
                       bucket| {
        let q = AggregateQuery {
            projects: projects.clone(),
            source,
            filter: f.and_then(|f| filter(source, f)),
            from,
            to,
            measures: m,
            group_by: by.iter().map(|g| Field::parse(source, g, "g").expect("a group")).collect(),
            bucket_seconds: bucket,
            rank: (0, Order::Desc),
            limit: 20,
            compare: false,
        };
        store.aggregate(&q).await.expect("an aggregate").groups.len()
    };
    let count = || Measure { name: "count".into(), of: Counted::Rows, only: None };
    let distinct = || Measure {
        name: "users".into(),
        of: Counted::Distinct(Field::parse(Traces, "user_id", "f").expect("a field")),
        only: None,
    };
    let gold = || json!({ "field": "metadata.tier", "value": "gold" });
    let deep = || {
        json!({ "and": [gold(), { "not": { "field": "tag", "value": "team-5" } },
            { "some_span": { "and": [{ "field": "tool_version", "value": "2.0" },
                                     { "field": "status", "value": "error" }] } }] })
    };
    vec![
        timed("newest runs", || list(traces(one, None, TraceSort::StartTime))).await,
        timed("newest runs, two projects", || list(traces(both, None, TraceSort::StartTime))).await,
        timed("runs by a metadata key", || list(traces(one, Some(gold()), TraceSort::Duration)))
            .await,
        timed("runs by metadata, not a tag, some step", || {
            list(traces(one, Some(deep()), TraceSort::StartTime))
        })
        .await,
        timed("runs with two words", || {
            list(TraceQuery {
                q: Some("order 4242".into()),
                ..traces(one, None, TraceSort::StartTime)
            })
        })
        .await,
        timed("steps by first token", || {
            steps(spans(json!({ "field": "model", "value": "large" }), SpanSort::TimeToFirstToken))
        })
        .await,
        timed("steps of gold runs", || {
            steps(spans(json!({ "in_trace": gold() }), SpanSort::StartTime))
        })
        .await,
        timed("threads", || async {
            let q = ThreadQuery {
                projects: one.clone(),
                filter: Filter::new(Traces),
                from: None,
                to: None,
                min_runs: None,
                sort: ThreadSort::LastActive,
                order: Order::Desc,
                limit: 50,
                cursor: None,
            };
            store.list_threads(&q).await.expect("threads").items.len()
        })
        .await,
        timed("summary", || async {
            let s = store.analytics_summary(one, from, to, None).await.expect("a summary");
            s.trace_count as usize
        })
        .await,
        timed("cost by model, by day", || async {
            let c = store.analytics_cost(both, from, to, "model", Some(86_400)).await;
            c.expect("cost").groups.len()
        })
        .await,
        timed("users by metadata key", || {
            total(one, Traces, None, vec![distinct()], &["metadata.tier"], None)
        })
        .await,
        timed("p95 of steps by tool and version, by hour", || {
            let m = vec![number(Spans, Fold::Quantile(0.95), "duration_ms"), count()];
            let tools = json!({ "field": "kind", "value": "tool_call" });
            total(one, Spans, Some(tools), m, &["entity_name", "tool_version"], Some(21_600))
        })
        .await,
        timed("score means by scorer, by day", || {
            let m = vec![number(Scores, Fold::Mean, "value")];
            total(both, Scores, None, m, &["scorer_id"], Some(86_400))
        })
        .await,
    ]
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "a measurement; see the top of the file"]
async fn every_query_is_quick_over_a_hundred_thousand_steps() {
    let mut slow = Vec::new();
    for Backend { store, .. } in reach("timings").await {
        let names = [unique("one"), unique("two")];
        let prefix = unique("t");
        let now = OffsetDateTime::now_utc();
        let start = Instant::now();
        let mut quarters = Vec::new();
        for first in (0..RUNS).step_by(PER_BATCH) {
            if first % (RUNS / 4) == 0 {
                quarters.push(start.elapsed());
            }
            let mut b = Batch::default();
            (first..first + PER_BATCH).for_each(|i| run(&names, &prefix, i, now, &mut b));
            assert_eq!(store.ingest(b).await.expect("ingest").rejected, 0);
        }
        quarters.push(start.elapsed());
        // A write that slows down as the store fills shows in the last quarter.
        let each: Vec<String> =
            quarters.windows(2).map(|q| format!("{:.1?}", q[1] - q[0])).collect();
        println!("\n{}: {} steps written, by quarter {}", store.name(), RUNS * 5, each.join(", "));
        let one: Projects = names[0].as_str().into();
        let both = Projects::many(names.clone()).expect("two projects");
        for t in measure(store.as_ref(), &one, &both).await {
            println!("{:>8.1} ms  {} ({} rows)", t.took.as_secs_f64() * 1e3, t.what, t.rows);
            assert!(t.rows > 0, "{}: {} found nothing", store.name(), t.what);
            if t.took > LIMIT {
                slow.push(format!("{}: {} took {:?}", store.name(), t.what, t.took));
            }
        }
    }
    assert!(slow.is_empty(), "{slow:#?}");
}
