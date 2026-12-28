//! The retention pass, over a real store: each signal of each project goes on
//! its own window, and nobody else's goes with it.

use mcpd_core::{Correlation, LogLevel, LogRecord, Score, ScoreSource, Span, SpanKind, SpanStatus};
use mcpd_server::state::{AppState, ProjectConfig, ServerConfig};
use mcpd_store::{Batch, LogQuery, RetentionPolicy, ScoreQuery, SqliteStore, Store, TraceQuery};
use std::sync::Arc;
use time::{Duration, OffsetDateTime};

/// A run, a log line and a score of this project, this many days old. They
/// arrived a moment ago, as imported history does.
fn aged(project: &str, days: i64, now: OffsetDateTime) -> Batch {
    let at = now - Duration::days(days);
    let id = format!("{project}-{days}");
    let correlation = Correlation::for_project(project.to_owned(), None);
    let mut span: Span = serde_json::from_value(serde_json::json!({
        "trace_id": id, "span_id": id, "name": "answer", "kind": SpanKind::AgentRun,
        "status": SpanStatus::Ok, "start_time": "2026-01-01T00:00:00Z",
        "is_root": true, "is_event": false, "received_at": "2026-01-01T00:00:00Z",
        "correlation": correlation,
    }))
    .expect("a span");
    span.start_time = at;
    span.end_time = Some(at + Duration::seconds(1));
    span.received_at = now;
    Batch {
        spans: vec![span],
        logs: vec![LogRecord {
            log_id: id.clone(),
            trace_id: Some(id.clone()),
            span_id: None,
            timestamp: at,
            level: LogLevel::Info,
            message: "answered".into(),
            fields: None,
            logger: None,
            correlation: correlation.clone(),
            received_at: now,
        }],
        scores: vec![Score {
            score_id: id.clone(),
            trace_id: Some(id),
            span_id: None,
            scorer_id: "tone".into(),
            scorer_version: None,
            source: ScoreSource::Live,
            value: 1.0,
            min: None,
            max: None,
            label: None,
            reason: None,
            score_trace_id: None,
            cost: None,
            metadata: None,
            timestamp: at,
            correlation,
        }],
        ..Batch::default()
    }
}

/// How many runs, log lines and scores a project still has.
async fn held(store: &SqliteStore, project: &str) -> (usize, usize, usize) {
    let limit = 100;
    let traces = TraceQuery { projects: project.into(), limit, ..TraceQuery::default() };
    let logs = LogQuery { projects: project.into(), limit, ..LogQuery::default() };
    let scores = ScoreQuery { projects: project.into(), limit, ..ScoreQuery::default() };
    (
        store.list_traces(&traces).await.expect("runs").items.len(),
        store.list_logs(&logs).await.expect("logs").items.len(),
        store.list_scores(&scores).await.expect("scores").items.len(),
    )
}

#[tokio::test]
async fn each_signal_of_each_project_goes_on_its_own_window() {
    let dir = std::env::temp_dir().join(format!("mcpd-retention-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a scratch directory");
    let store = Arc::new(SqliteStore::open(dir.join("r.db"), 2).expect("open the store"));
    store.migrate().await.expect("migrate");
    let now = OffsetDateTime::now_utc();
    for project in ["default", "audited", "stranger"] {
        for days in [1, 10, 40, 400] {
            let r = store.ingest(aged(project, days, now)).await.expect("ingest");
            assert_eq!(r.rejected, 0, "{:?}", r.errors);
        }
    }
    let config = ServerConfig {
        retention_days: Some(30),
        retention: RetentionPolicy { logs: Some(7), ..RetentionPolicy::default() },
        projects: [(
            "audited".to_owned(),
            ProjectConfig {
                retention: RetentionPolicy {
                    scores: Some(500),
                    logs: Some(20),
                    ..Default::default()
                },
                ..ProjectConfig::default()
            },
        )]
        .into(),
        ..ServerConfig::default()
    };
    let plan = mcpd_server::retention::plan(&config);
    let state = Arc::new(AppState::new(Arc::clone(&store) as Arc<dyn Store>, config));
    for _ in 0..2 {
        mcpd_server::retention::pass(&state, &plan, now).await;
        assert_eq!(held(&store, "default").await, (2, 1, 2), "runs 30, logs 7, scores 30");
        assert_eq!(held(&store, "audited").await, (2, 2, 4), "runs 30, logs 20, scores 500");
        assert_eq!(held(&store, "stranger").await, (4, 4, 4), "nobody set a window for it");
    }
    let _ = std::fs::remove_dir_all(dir);
}
