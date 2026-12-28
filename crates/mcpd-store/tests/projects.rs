//! Reads over several projects, on every backend.
//!
//! The three projects here hold runs with the same trace ids and the same
//! start, as they do when the services behind one request report to a project
//! each. A trace id is then not enough to tell two runs apart, and a condition
//! on what is attached to a run must look in that run's own project.

mod backends;

use backends::{reach, span, unique, Backend};
use mcpd_core::{Correlation, Feedback, FeedbackKind, LogLevel, LogRecord, Score, ScoreSource};
use mcpd_core::{SpanKind, Trace};
use mcpd_store::{
    Batch, FeedbackQuery, LogQuery, Order, Projects, ScoreQuery, SpanQuery, Store, ThreadQuery,
    TraceQuery, TraceSort,
};
use serde_json::json;
use std::collections::BTreeSet;
use time::{Duration, OffsetDateTime};

const RUNS: usize = 3;

fn hour() -> OffsetDateTime {
    OffsetDateTime::now_utc().replace_nanosecond(0).expect("a whole second") - Duration::hours(2)
}

/// `RUNS` runs of project `n` under these trace ids, each with a log. Run 0 of
/// project 1 is scored, commented on, calls a model and mentions apples.
fn batch(project: &str, n: u64, traces: &[String], at: OffsetDateTime) -> Batch {
    let mut b = Batch::default();
    for (i, trace) in traces.iter().enumerate() {
        let mut s = span(project, trace, n, None, SpanKind::AgentRun);
        s.start_time = at;
        s.end_time = Some(at + Duration::seconds(1));
        s.input = Some(json!(format!("asked in {project}")));
        s.correlation.thread_id = Some("t".into());
        if (n, i) == (1, 0) {
            s.output = Some(json!("apples"));
            s.model = Some("gpt".into());
        }
        b.spans.push(s);
        b.logs.push(LogRecord {
            log_id: unique("log"),
            trace_id: Some(trace.clone()),
            span_id: None,
            timestamp: at,
            level: LogLevel::Info,
            message: if n == 1 { "pears".into() } else { "plums".into() },
            fields: None,
            logger: None,
            correlation: Correlation::for_project(project.to_owned(), None),
            received_at: at,
        });
    }
    if n == 1 {
        let correlation = Correlation::for_project(project.to_owned(), None);
        b.scores.push(Score {
            score_id: unique("score"),
            trace_id: Some(traces[0].clone()),
            span_id: None,
            scorer_id: "tone".into(),
            scorer_version: None,
            source: ScoreSource::Live,
            value: 0.5,
            min: None,
            max: None,
            label: None,
            reason: None,
            score_trace_id: None,
            cost: None,
            metadata: None,
            timestamp: at,
            correlation: correlation.clone(),
        });
        b.feedback.push(Feedback {
            feedback_id: unique("fb"),
            trace_id: Some(traces[0].clone()),
            span_id: None,
            kind: FeedbackKind::Thumbs,
            value: json!("up"),
            comment: None,
            author_id: None,
            author_kind: None,
            timestamp: at,
            metadata: None,
            correlation,
        });
    }
    b
}

/// Three projects, and the first two of them as one read.
async fn stored(store: &dyn Store) -> ([String; 3], Projects) {
    let names = [unique("one"), unique("two"), unique("three")];
    let traces: Vec<String> = (0..RUNS).map(|_| unique("trace")).collect();
    let at = hour();
    for (n, p) in (1..).zip(&names) {
        let r = store.ingest(batch(p, n, &traces, at)).await.expect("ingest");
        assert_eq!(r.rejected, 0, "{:?}", r.errors);
    }
    let both = Projects::many(names[..2].iter().cloned()).expect("two projects");
    (names, both)
}

fn who(t: &Trace) -> (String, String) {
    (t.correlation.project.clone(), t.trace_id.clone())
}

#[tokio::test]
async fn a_walk_over_two_projects_visits_every_run_of_both_once() {
    use TraceSort::{Cost, Duration as Slow, Score, SpanCount, StartTime, Tokens};
    for Backend { store, .. } in reach("projects").await {
        let (names, both) = stored(store.as_ref()).await;
        for sort in [StartTime, Slow, Cost, SpanCount, Tokens, Score] {
            for order in [Order::Asc, Order::Desc] {
                let mut q = TraceQuery {
                    projects: both.clone(),
                    sort,
                    order,
                    limit: 2,
                    previews: true,
                    ..TraceQuery::default()
                };
                let mut seen = Vec::new();
                while seen.len() < 20 {
                    let page = store.list_traces(&q).await.expect("a page");
                    for t in &page.items {
                        let own = format!("asked in {}", t.correlation.project);
                        assert_eq!(t.input_preview.as_deref(), Some(own.as_str()));
                        seen.push(who(t));
                    }
                    match page.next_cursor {
                        Some(c) => q.cursor = Some(c),
                        None => break,
                    }
                }
                let distinct: BTreeSet<_> = seen.iter().collect();
                let b = store.name();
                assert_eq!((seen.len(), distinct.len()), (6, 6), "{b} {sort:?} {order:?}");
                assert!(
                    seen.iter().all(|(p, _)| *p != names[2]),
                    "{b}: the third was not asked for"
                );
            }
        }
    }
}

#[tokio::test]
async fn a_condition_looks_in_the_project_of_its_run() {
    for Backend { store, .. } in reach("projects").await {
        let (names, both) = stored(store.as_ref()).await;
        let all = || TraceQuery { projects: both.clone(), limit: 50, ..TraceQuery::default() };
        for (what, q) in [
            ("a score", TraceQuery { has_score: Some("tone".into()), ..all() }),
            ("feedback", TraceQuery { has_feedback: Some(true), ..all() }),
            ("a model", TraceQuery { model: Some("gpt".into()), ..all() }),
            ("words", TraceQuery { q: Some("apples".into()), ..all() }),
        ] {
            let found = store.list_traces(&q).await.expect("a list").items;
            let b = store.name();
            assert_eq!(found.len(), 1, "{b}: {what} is on one run of one project");
            assert_eq!(found[0].correlation.project, names[0], "{b}: {what}");
        }
        let without = TraceQuery { has_feedback: Some(false), ..all() };
        assert_eq!(store.list_traces(&without).await.expect("a list").items.len(), 5);
    }
}

#[tokio::test]
async fn every_signal_is_read_from_the_projects_asked_for_and_no_other() {
    for Backend { store, .. } in reach("projects").await {
        let (names, both) = stored(store.as_ref()).await;
        let b = store.name();
        let three: Projects = names[2].as_str().into();
        for (projects, runs, attached) in
            [(both.clone(), 6, 1), (three, 3, 0), (Projects::default(), 0, 0)]
        {
            let limit = 100;
            let (from, to) = (hour() - Duration::hours(1), OffsetDateTime::now_utc());
            let spans = SpanQuery { projects: projects.clone(), limit, ..SpanQuery::default() };
            assert_eq!(store.list_spans(&spans).await.expect("spans").items.len(), runs, "{b}");
            let logs = LogQuery { projects: projects.clone(), limit, ..LogQuery::default() };
            assert_eq!(store.list_logs(&logs).await.expect("logs").items.len(), runs, "{b}");
            let pears = LogQuery { q: Some("pears".into()), ..logs };
            let found = store.list_logs(&pears).await.expect("logs").items.len();
            assert_eq!(found, attached * RUNS, "{b}: words in logs");
            let scores = ScoreQuery { projects: projects.clone(), limit, ..ScoreQuery::default() };
            assert_eq!(
                store.list_scores(&scores).await.expect("scores").items.len(),
                attached,
                "{b}"
            );
            let given =
                FeedbackQuery { projects: projects.clone(), limit, ..FeedbackQuery::default() };
            let given = store.list_feedback(&given).await.expect("feedback").items.len();
            assert_eq!(given, attached, "{b}");
            let s = store
                .analytics_summary(&projects, from, to, Some("name"))
                .await
                .expect("a summary");
            assert_eq!(s.trace_count, runs as u64, "{b}");
            let cost =
                store.analytics_cost(&projects, from, to, "model", None).await.expect("cost");
            assert_eq!(cost.groups.len(), attached, "{b}: one model was called, in one project");
        }
        let (from, to) = (hour() - Duration::hours(1), OffsetDateTime::now_utc());
        let by = store.analytics_cost(&both, from, to, "project", None).await.expect("cost").groups;
        let by: BTreeSet<_> = by.into_iter().map(|g| (g.key, g.count)).collect();
        assert_eq!(by, names[..2].iter().map(|p| (p.clone(), 3)).collect(), "{b}: by project");

        // One thread id in two projects is two threads.
        let q = ThreadQuery {
            projects: both,
            filter: mcpd_core::filter::Filter::new(mcpd_core::QuerySource::Traces),
            from: None,
            to: None,
            min_runs: None,
            sort: mcpd_store::ThreadSort::LastActive,
            order: Order::Desc,
            limit: 10,
            cursor: None,
        };
        let threads = store.list_threads(&q).await.expect("threads").items;
        let of: BTreeSet<_> = threads.iter().map(|t| (t.project.clone(), t.run_count)).collect();
        assert_eq!(of, names[..2].iter().map(|p| (p.clone(), 3)).collect(), "{b}");
    }
}
