//! The daemon an import writes to, through the native ingest door.

use super::http;
use super::shape::{digest, Item, Tally};
use anyhow::{bail, Context, Result};
use mcpd_core::{IngestBatch, IngestResult};
use reqwest::StatusCode;
use std::time::Duration;
use time::OffsetDateTime;

/// The most signals in one request.
const BATCH: usize = 500;
/// About how large a request may be. The daemon's own limit is 32 MiB unless
/// its operator changed it.
const BYTES: usize = 8 * 1024 * 1024;
/// How long a per-minute allowance takes to come back.
const MINUTE: Duration = Duration::from_secs(60);

pub(super) struct Target {
    client: reqwest::Client,
    endpoint: String,
    api_key: Option<String>,
    /// How long to wait for a ceiling. A test does not have a minute.
    minute: Duration,
}

/// What became of one request.
enum Sent {
    /// All of it is stored.
    Stored,
    /// The daemon reads no request this large.
    TooLarge,
    /// A per-minute ceiling took part of it.
    OverCeiling,
}

impl Target {
    pub(super) fn new(endpoint: &str, api_key: Option<&str>) -> Self {
        Self {
            client: http::client(),
            endpoint: endpoint.trim_end_matches('/').to_owned(),
            api_key: api_key.map(str::to_owned),
            minute: MINUTE,
        }
    }

    pub(super) fn endpoint(&self) -> &str {
        &self.endpoint
    }

    /// Store a page. A batch the daemon finds too large, or a ceiling cut into,
    /// goes again in halves: a repeated signal replaces itself.
    pub(super) async fn send(&self, items: Vec<Item>, tally: &mut Tally) -> Result<()> {
        let mut waiting = batches(items)?;
        waiting.reverse();
        while let Some(mut batch) = waiting.pop() {
            match self.once(&batch, tally).await? {
                Sent::Stored => continue,
                Sent::TooLarge if batch.len() == 1 => {
                    tally.skip("larger than the daemon accepts in one request");
                    continue;
                }
                Sent::TooLarge => {}
                Sent::OverCeiling => {
                    eprintln!("the project's ceiling per minute is full; waiting a minute");
                    tokio::time::sleep(self.minute).await;
                }
            }
            if batch.len() > 1 {
                waiting.push(batch.split_off(batch.len() / 2));
            }
            waiting.push(batch);
        }
        Ok(())
    }

    async fn once(&self, items: &[Item], tally: &mut Tally) -> Result<Sent> {
        let body = body(items)?;
        let url = format!("{}/v1/ingest", self.endpoint);
        let answer = http::json("the daemon", || {
            let request = self.client.post(&url).json(&body);
            match &self.api_key {
                Some(key) => request.bearer_auth(key),
                None => request,
            }
        })
        .await;
        let answer = match answer {
            Err(e) if e.status == Some(StatusCode::PAYLOAD_TOO_LARGE) => return Ok(Sent::TooLarge),
            other => other?,
        };
        let result: IngestResult = serde_json::from_value(answer)
            .context("the daemon's answer is not an ingest result")?;
        if result.rejected == 0 {
            tally.stored += u64::from(result.accepted);
            tally.already += u64::from(result.duplicate);
            return Ok(Sent::Stored);
        }
        let why: Vec<String> =
            result.errors.unwrap_or_default().into_iter().map(|e| e.message).collect();
        let why = why.join("; ");
        if why.contains("per minute") {
            return Ok(Sent::OverCeiling);
        }
        bail!("the daemon refused {} signals: {why}", result.rejected)
    }
}

/// Cut a page into requests of a sensible size.
fn batches(items: Vec<Item>) -> Result<Vec<Vec<Item>>> {
    let mut out: Vec<Vec<Item>> = Vec::new();
    let mut size = 0;
    for item in items {
        let bytes = item.bytes()?;
        match out.last_mut() {
            Some(batch) if batch.len() < BATCH && size + bytes <= BYTES => {
                size += bytes;
                batch.push(item);
            }
            _ => {
                size = bytes;
                out.push(vec![item]);
            }
        }
    }
    Ok(out)
}

/// One ingest batch. Its key is a digest of the content without the time of
/// arrival, so the same page sent again is recognised, and one the source has
/// since changed is not taken for the old one.
fn body(items: &[Item]) -> Result<IngestBatch> {
    let mut batch = IngestBatch {
        spans: Some(Vec::new()),
        logs: None,
        metrics: None,
        scores: Some(Vec::new()),
        feedback: Some(Vec::new()),
        aspect_notes: None,
        ingest_key: None,
    };
    let mut content = Vec::new();
    let now = OffsetDateTime::now_utc();
    for item in items {
        content.extend(item.json()?);
        match item {
            Item::Span(s) => {
                let mut span = s.as_ref().clone();
                span.received_at = now;
                batch.spans.get_or_insert_default().push(span);
            }
            Item::Score(s) => batch.scores.get_or_insert_default().push(s.as_ref().clone()),
            Item::Feedback(f) => batch.feedback.get_or_insert_default().push(f.as_ref().clone()),
        }
    }
    batch.ingest_key = Some(format!("import-{}", digest(&content, 16)));
    Ok(batch)
}

#[cfg(test)]
mod tests {
    use super::super::shape::{correlation, span, Place};
    use super::*;
    use axum::extract::State;
    use axum::http::StatusCode as Code;
    use axum::Json;
    use mcpd_core::SpanKind;
    use serde_json::{json, Value};
    use std::sync::{Arc, Mutex};
    use time::macros::datetime;

    fn spans(n: usize) -> Vec<Item> {
        (1..=n)
            .map(|i| {
                let place = Place {
                    trace_id: format!("{i:032x}"),
                    span_id: format!("{i:016x}"),
                    parent_span_id: None,
                    start: datetime!(2026-12-01 00:00 UTC),
                    end: None,
                };
                let span = span(place, "s".to_owned(), SpanKind::Generic, correlation("p"));
                Item::Span(Box::new(span))
            })
            .collect()
    }

    /// A daemon that answers each batch as `answer` says, by how many spans it
    /// has, and keeps what it stored.
    async fn daemon(
        answer: fn(usize) -> (Code, Value),
    ) -> (Target, Arc<Mutex<Vec<String>>>, tokio::task::JoinHandle<()>) {
        type Stored = Arc<Mutex<Vec<String>>>;
        let stored = Stored::default();
        let app = axum::Router::new()
            .route(
                "/v1/ingest",
                axum::routing::post(
                    move |State(stored): State<Stored>, Json(batch): Json<IngestBatch>| async move {
                        let spans = batch.spans.unwrap_or_default();
                        let (code, body) = answer(spans.len());
                        if code == Code::OK && body["rejected"] == 0 {
                            stored.lock().unwrap().extend(spans.into_iter().map(|s| s.span_id));
                        }
                        (code, Json(body))
                    },
                ),
            )
            .with_state(Arc::clone(&stored));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let mut target = Target::new(&format!("http://{}", listener.local_addr().unwrap()), None);
        target.minute = Duration::from_millis(5);
        let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        (target, stored, server)
    }

    fn all(n: usize) -> Vec<String> {
        (1..=n).map(|i| format!("{i:016x}")).collect()
    }

    #[tokio::test]
    async fn a_batch_a_ceiling_cuts_goes_again_smaller_until_all_of_it_is_stored() {
        let (target, stored, server) = daemon(|n| {
            let over = n.saturating_sub(3);
            let errors = json!([{
                "signal": "span", "index": 0,
                "message": format!("{over} signal(s) were over project p's ceiling of 3 per minute"),
            }]);
            (Code::OK, json!({"accepted": n - over, "rejected": over, "duplicate": 0, "errors": errors}))
        })
        .await;
        let mut tally = Tally::default();
        target.send(spans(10), &mut tally).await.unwrap();
        assert_eq!(*stored.lock().unwrap(), all(10), "in order, each once");
        assert_eq!(tally.stored, 10);
        server.abort();
    }

    #[tokio::test]
    async fn a_request_too_large_is_halved_and_one_signal_too_large_is_counted() {
        let (target, stored, server) = daemon(|n| {
            if n > 2 {
                return (Code::PAYLOAD_TOO_LARGE, json!({"message": "too large"}));
            }
            (Code::OK, json!({"accepted": n, "rejected": 0, "duplicate": 0}))
        })
        .await;
        let mut tally = Tally::default();
        target.send(spans(9), &mut tally).await.unwrap();
        assert_eq!(*stored.lock().unwrap(), all(9));
        assert!(tally.skipped.is_empty());
        server.abort();

        let (target, stored, server) =
            daemon(|_| (Code::PAYLOAD_TOO_LARGE, json!({"message": "too large"}))).await;
        target.send(spans(2), &mut tally).await.unwrap();
        assert!(stored.lock().unwrap().is_empty());
        assert_eq!(tally.skipped.values().sum::<u64>(), 2);
        server.abort();
    }

    #[tokio::test]
    async fn a_refusal_that_no_wait_ends_stops_the_import_with_the_reason() {
        let (target, _, server) = daemon(|n| {
            let errors = json!([{"signal": "span", "index": 0, "message": "the plan is spent"}]);
            (Code::OK, json!({"accepted": 0, "rejected": n, "duplicate": 0, "errors": errors}))
        })
        .await;
        let e = target.send(spans(2), &mut Tally::default()).await.unwrap_err().to_string();
        assert!(e.contains("the plan is spent"), "{e}");
        server.abort();
    }

    #[test]
    fn the_same_page_has_the_same_key_and_a_changed_one_another() {
        let key = |items: &[Item]| body(items).unwrap().ingest_key.unwrap();
        let (one, mut two) = (spans(3), spans(3));
        assert_eq!(key(&one), key(&two));
        if let Item::Span(s) = &mut two[1] {
            s.name = "renamed".to_owned();
        }
        assert_ne!(key(&one), key(&two));
    }
}
