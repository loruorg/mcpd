//! What the store keeps of `mcpd_core::facts`, on every backend.
//!
//! Two halves. The first writes spans through this build and reads them back:
//! the first token's delay filters, sorts and pages, and a run carries the
//! outcome its steps add up to. The second opens a database the released schema
//! wrote and proves that the migration reads the same facts out of the rows
//! already there, because a filter that only finds runs recorded after an
//! upgrade answers "nothing matched" about the ones before it.
//!
//! SQLite always runs. The other two run when their URL is set, and
//! `MCPD_REQUIRE_LIVE` turns a missing one into a failure.

mod backends;

use backends::{reach, span, unique, Backend};
use mcpd_core::{ModelParameters, SpanKind, SpanOutcome, SpanStatus};
use mcpd_store::{Batch, Include, Order, SpanQuery, SpanSort, Store};
use serde_json::json;
use time::Duration;

/// A run whose spans carry every fact: two streamed calls, one that did not
/// stream, a tool with a version, an MCP call and a guardrail that tripped.
fn run(project: &str, trace: &str) -> Batch {
    let mut spans = vec![span(project, trace, 1, None, SpanKind::AgentRun)];
    spans[0].metadata = Some(json!({ "tier": "gold" }));
    spans[0].correlation.resource_id = Some("acme".into());
    spans[0].correlation.run_id = Some("run-7".into());
    let child = |n: u64, kind, attributes| {
        let mut s = span(project, trace, n, Some(1), kind);
        s.attributes = Some(attributes);
        s
    };
    spans.push(child(
        2,
        SpanKind::ModelGeneration,
        json!({ "mcpd.time_to_first_token_ms": 120.25, "gen_ai.response.finish_reasons": ["stop"] }),
    ));
    spans.push(child(
        3,
        SpanKind::ModelGeneration,
        json!({ "gen_ai.response.time_to_first_chunk": 0.9, "gen_ai.response.finish_reasons": ["length"] }),
    ));
    spans.push(child(4, SpanKind::ModelGeneration, json!({ "finish_reason": "tool_calls" })));
    spans.push(child(5, SpanKind::ToolCall, json!({ "mcpd.tool.version": "2.1.0" })));
    spans.push(child(6, SpanKind::McpToolCall, json!({ "server.address": "files.internal" })));
    spans.push(child(7, SpanKind::Guardrail, json!({ "mcpd.guardrail.tripped": true })));
    Batch { spans, ..Batch::default() }
}

/// Every fact of the run above, read back through the span list and the run.
async fn check(store: &dyn Store, project: &str, trace: &str, when: &str) {
    let q = SpanQuery {
        projects: project.into(),
        sort: SpanSort::TimeToFirstToken,
        order: Order::Desc,
        limit: 100,
        ..SpanQuery::default()
    };
    let b = store.name();
    let all = store.list_spans(&q).await.expect("list").items;
    let ms: Vec<f64> = all.iter().filter_map(|s| s.time_to_first_token_ms).collect();
    assert_eq!(ms, [900.0, 120.25], "{b} {when}: slowest first token first");

    let slow = SpanQuery { min_time_to_first_token_ms: Some(500.0), ..q.clone() };
    let fast = SpanQuery { max_time_to_first_token_ms: Some(500.0), ..q.clone() };
    assert_eq!(store.list_spans(&slow).await.expect("slow").items.len(), 1, "{b} {when}");
    assert_eq!(
        store.list_spans(&fast).await.expect("fast").items.len(),
        1,
        "{b} {when}: a step that timed no first token is not a fast one"
    );

    let detail = store.get_trace(project, trace, &Include::default()).await.expect("the run");
    let fact = |f: fn(&mcpd_core::Span) -> Option<String>| {
        let mut v: Vec<String> = detail.spans.iter().filter_map(f).collect();
        v.sort();
        v.join(",")
    };
    assert_eq!(fact(|s| s.finish_reason.clone()), "length,stop,tool_calls", "{b} {when}");
    assert_eq!(fact(|s| s.tool_version.clone()), "2.1.0", "{b} {when}");
    assert_eq!(fact(|s| s.mcp_server.clone()), "files.internal", "{b} {when}");
    assert_eq!(
        fact(|s| s.outcome.map(|o| o.to_string())),
        "blocked,succeeded,succeeded,succeeded,succeeded,succeeded,succeeded",
        "{b} {when}"
    );
    let t = detail.trace;
    assert_eq!((t.outcome, t.blocked_count), (Some(SpanOutcome::Blocked), 1), "{b} {when}");
    assert_eq!(t.correlation.resource_id.as_deref(), Some("acme"), "{b} {when}");
    assert_eq!(t.correlation.run_id.as_deref(), Some("run-7"), "{b} {when}");
}

#[tokio::test]
async fn a_new_span_is_stored_with_its_facts() {
    for Backend { store, .. } in reach("facts").await {
        let (p, t) = (unique("facts"), unique("trace"));
        store.ingest(run(&p, &t)).await.expect("ingest");
        check(store.as_ref(), &p, &t, "when written by this build").await;
    }
}

#[tokio::test]
async fn a_model_call_keeps_the_settings_it_was_made_with() {
    let sent = ModelParameters {
        temperature: Some(0.2),
        top_p: Some(0.95),
        top_k: Some(40),
        max_tokens: Some(1024),
        seed: Some(-7),
        stop_sequences: Some(vec!["END".into(), "\n\n".into()]),
        has_response_format: true,
    };
    for Backend { store, .. } in reach("facts").await {
        let (p, t) = (unique("settings"), unique("trace"));
        let mut call = span(&p, &t, 1, None, SpanKind::ModelGeneration);
        call.model_parameters = Some(sent.clone());
        let without = span(&p, &t, 2, Some(1), SpanKind::ToolCall);
        // Twice, because the second write of a span takes another path.
        for _ in 0..2 {
            let batch = Batch { spans: vec![call.clone(), without.clone()], ..Batch::default() };
            store.ingest(batch).await.expect("ingest");
        }
        let read = store.get_trace(&p, &t, &Include::default()).await.expect("the run").spans;
        let settings: Vec<_> = read.iter().map(|s| s.model_parameters.clone()).collect();
        assert_eq!(settings, [Some(sent.clone()), None], "{}", store.name());
    }
}

#[tokio::test]
async fn a_walk_over_first_token_times_visits_every_step_once() {
    for Backend { store, .. } in reach("facts").await {
        let (p, t) = (unique("walk"), unique("trace"));
        let mut batch = run(&p, &t);
        for n in 10..40 {
            let mut s = span(&p, &t, n, Some(1), SpanKind::ModelGeneration);
            // Many equal values, so the tie-break has to carry the walk.
            s.attributes = Some(json!({ "mcpd.time_to_first_token_ms": (n % 3) as f64 + 0.1 }));
            batch.spans.push(s);
        }
        let total = batch.spans.len();
        store.ingest(batch).await.expect("ingest");
        let mut q = SpanQuery {
            projects: p.into(),
            sort: SpanSort::TimeToFirstToken,
            limit: 7,
            ..SpanQuery::default()
        };
        let mut seen = std::collections::BTreeSet::new();
        loop {
            let page = store.list_spans(&q).await.expect("a page");
            for s in page.items {
                assert!(seen.insert(s.span_id.clone()), "{}: {} twice", store.name(), s.span_id);
            }
            match page.next_cursor {
                Some(c) => q.cursor = Some(c),
                None => break,
            }
        }
        assert_eq!(seen.len(), total, "{}", store.name());
    }
}

#[tokio::test]
async fn a_run_ends_as_its_worst_step_did() {
    for Backend { store, .. } in reach("facts").await {
        let p = unique("outcome");
        let outcome = |edit: fn(&mut Vec<mcpd_core::Span>)| {
            let (p, t) = (p.clone(), unique("trace"));
            let store = &store;
            async move {
                let mut b = run(&p, &t);
                edit(&mut b.spans);
                store.ingest(b).await.expect("ingest");
                let d = store.get_trace(&p, &t, &Include::default()).await.expect("the run");
                d.trace.outcome.map(|o| o.to_string()).unwrap_or_default()
            }
        };
        let b = store.name();
        assert_eq!(outcome(|_| {}).await, "blocked", "{b}");
        assert_eq!(outcome(|s| s.truncate(3)).await, "succeeded", "{b}");
        assert_eq!(outcome(|s| s[2].status = SpanStatus::Error).await, "failed", "{b}");
        assert_eq!(outcome(|s| s[0].status = SpanStatus::Cancelled).await, "cancelled", "{b}");
        let open = |s: &mut Vec<mcpd_core::Span>| {
            s.truncate(3);
            s[0].end_time = None;
        };
        assert_eq!(outcome(open).await, "running", "{b}");
    }
}

/// A database the released schema wrote, holding rows from before the columns
/// existed, answers the same questions once this build has opened it.
#[tokio::test]
async fn a_released_database_gains_the_facts_of_the_spans_it_holds() {
    for b in backends::released().await {
        let (p, t) = ("old", "aaaa0000000000000000000000000009");
        b.insert_as_released(&run(p, t)).await;
        let store = b.open().await;
        store.migrate().await.expect("migrate the released database");
        check(store.as_ref(), p, t, "after the migration").await;
        store.migrate().await.expect("a second start changes nothing");
        // The migrated tables take new rows as a new database does.
        let next = unique("trace");
        let mut late = run("new", &next);
        for s in &mut late.spans {
            s.start_time += Duration::seconds(5);
        }
        store.ingest(late).await.expect("ingest after the migration");
        check(store.as_ref(), "new", &next, "written after the migration").await;
        b.drop(store).await;
    }
}
