//! Following a run: its journal, and what its bodies say while they run.
//!
//! Both are read by position, so a reader that drops goes on where it was. The
//! binding text is sections 7.11 and 8 of `internal/run-contract-v1.md`.

use crate::auth::{authorize, Scope};
use crate::error::{ApiError, ApiResult};
use crate::query::{get, parse, Params, Peer};
use crate::runs::{audited_run, claim_wait_cap, map_err, reachable_lease, runs, to_event};
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::Json;
use futures::StreamExt;
use mcpd_core as wire;
use mcpd_runs::output::StepDelta;
use mcpd_runs::RunStore;
use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;
use time::OffsetDateTime;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

/// The most rows one read takes, of events or of output.
const MAX_PAGE: usize = 1000;
/// The most items one call may send.
const MAX_ITEMS: usize = 1000;
/// The longest `wait_ms` a read of output may ask for, in milliseconds.
const MAX_WAIT_MS: u64 = 60_000;
/// How often a reader looks again when nothing woke it. A commit in this
/// process wakes it at once; this is for one made beside another replica.
const LOOK_AGAIN: Duration = Duration::from_secs(5);
/// The same for live output, which somebody is watching.
const LOOK_AGAIN_FOR_OUTPUT: Duration = Duration::from_millis(500);

fn to_delta(d: StepDelta) -> wire::StepDelta {
    wire::StepDelta {
        n: u64::try_from(d.n).unwrap_or(0),
        step_key: d.step_key,
        attempt: u32::try_from(d.attempt).unwrap_or(u32::MAX),
        index: u64::try_from(d.index).unwrap_or(0),
        items: d.items,
        at: d.at,
    }
}

/// Where a reader is: the last event it has, and the last output when it wants
/// that as well.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Place {
    after: i64,
    deltas_after: Option<i64>,
}

impl Place {
    /// What the query says, and what `Last-Event-ID` says where it is silent.
    fn of(p: &Params, headers: &HeaderMap) -> ApiResult<Self> {
        let last = headers.get("last-event-id").and_then(|v| v.to_str().ok()).unwrap_or_default();
        let (seq, n) = last.split_once(':').unwrap_or((last, ""));
        let deltas_after = parse::<u64>(p, "deltas_after")?;
        Ok(Self {
            after: parse(p, "after")?.or_else(|| seq.parse().ok()).unwrap_or(-1),
            deltas_after: deltas_after
                .map(|asked| n.parse().unwrap_or(asked).max(asked))
                .map(|n| i64::try_from(n).unwrap_or(i64::MAX)),
        })
    }

    /// The frame id a reader of this place reattaches with.
    fn id(self) -> String {
        match self.deltas_after {
            Some(n) => format!("{}:{n}", self.after),
            None => self.after.to_string(),
        }
    }
}

/// `GET /v1/api/runs/{run_id}/events`: the journal as a page, or as a stream.
///
/// With `Accept: text/event-stream` the same route stays open: it sends every
/// row after `after`, then waits for the store to signal a change and sends
/// what arrived, until the run ends. `after` is the reattach point, so a
/// client that drops reconnects at the last `id` it saw and misses nothing
/// that was committed. With `deltas_after` it carries the live output too.
pub async fn list_run_events(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Path(run_id): Path<String>,
    Query(p): Query<Params>,
) -> ApiResult<Response> {
    let store = runs(&state)?;
    // Audited once per request, a stream included: an event carries a step's
    // error message and an event's correlation key.
    let (_, (place, limit)) = audited_run(
        &state,
        &headers,
        peer.0,
        authorize(&state, &headers, Scope::Read),
        || Ok((Place::of(&p, &headers)?, parse::<usize>(&p, "limit")?.unwrap_or(500))),
        "list_run_events",
        store.as_ref(),
        &run_id,
    )
    .await?;

    let wants_stream = headers
        .get(header::ACCEPT)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.contains("text/event-stream"));
    if wants_stream {
        let reader = Follower { store, run_id, place, shutdown: state.shutdown.clone() };
        return Ok(Sse::new(reader.frames()).keep_alive(KeepAlive::default()).into_response());
    }
    let limit = limit.clamp(1, MAX_PAGE);
    let page = store.events(&run_id, place.after, limit).await.map_err(map_err)?;
    Ok(Json(wire::RunEventPage {
        events: page.events.into_iter().map(to_event).collect::<ApiResult<Vec<_>>>()?,
        has_more: page.has_more,
    })
    .into_response())
}

/// One open stream.
struct Follower {
    store: Arc<dyn RunStore>,
    run_id: String,
    place: Place,
    shutdown: CancellationToken,
}

impl Follower {
    fn frames(self) -> impl futures::Stream<Item = Result<Event, Infallible>> {
        futures::stream::unfold(Some(self), |reader| async move {
            let mut reader = reader?;
            let (frames, ended) = reader.next().await?;
            Some((frames, (!ended).then_some(reader)))
        })
        .flat_map(futures::stream::iter)
    }

    /// The next frames, and whether they are the last. `None` when the stream
    /// is over: the run had ended, the daemon stops, or the store cannot be
    /// read, which a reader finds out by asking again.
    async fn next(&mut self) -> Option<(Vec<Result<Event, Infallible>>, bool)> {
        let (changed, written) = (self.store.notify(), self.store.output().written());
        loop {
            // Registered before the read, so a commit between the read and
            // the wait wakes this waiter rather than being missed.
            let (changed, written) = (changed.notified(), written.notified());
            tokio::pin!(changed, written);
            changed.as_mut().enable();
            written.as_mut().enable();

            let mut frames = Vec::new();
            // Output before events: a body's last words are written before the
            // event that says it finished.
            if let Some(after) = self.place.deltas_after {
                let page =
                    self.store.output().read(&self.run_id, after, None, MAX_PAGE).await.ok()?;
                for delta in page.deltas {
                    self.place.deltas_after = Some(delta.n);
                    let data = serde_json::to_string(&to_delta(delta)).unwrap_or_default();
                    frames.push(Ok(Event::default()
                        .id(self.place.id())
                        .event("step_delta")
                        .data(data)));
                }
            }
            let page = self.store.events(&self.run_id, self.place.after, MAX_PAGE).await.ok()?;
            let mut ended = false;
            for event in page.events {
                self.place.after = event.seq;
                ended |= event.kind == mcpd_runs::RunEventKind::RunEnded;
                let Ok(row) = to_event(event) else { continue };
                let data = serde_json::to_string(&row).unwrap_or_default();
                let name = row.kind.as_str().to_owned();
                frames.push(Ok(Event::default().id(self.place.id()).event(name).data(data)));
            }
            if !frames.is_empty() {
                return Some((frames, ended));
            }
            // Nothing new. A run that has ended will write nothing more, so
            // the stream closes rather than holding the connection.
            match self.store.get_run(&self.run_id).await {
                Ok(run) if !run.status.is_terminal() => {}
                _ => return None,
            }
            let watched = self.place.deltas_after.is_some();
            let look_again = if watched { LOOK_AGAIN_FOR_OUTPUT } else { LOOK_AGAIN };
            tokio::select! {
                () = self.shutdown.cancelled() => return None,
                () = changed => {}
                () = written, if watched => {}
                () = tokio::time::sleep(look_again) => {}
            }
        }
    }
}

/// `GET /v1/api/runs/{run_id}/deltas`: a run's live output after a number.
pub async fn list_run_deltas(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Path(run_id): Path<String>,
    Query(p): Query<Params>,
) -> ApiResult<Json<wire::RunDeltaPage>> {
    let store = runs(&state)?;
    // Audited: it is what the bodies produced, as they produced it.
    let (_, (after, limit, wait_ms)) = audited_run(
        &state,
        &headers,
        peer.0,
        authorize(&state, &headers, Scope::Read),
        || {
            let after = i64::try_from(parse::<u64>(&p, "after")?.unwrap_or(0)).unwrap_or(i64::MAX);
            let limit = parse::<usize>(&p, "limit")?.unwrap_or(500).clamp(1, MAX_PAGE);
            Ok((after, limit, parse::<u64>(&p, "wait_ms")?.unwrap_or(0)))
        },
        "list_run_deltas",
        store.as_ref(),
        &run_id,
    )
    .await?;
    let cap = claim_wait_cap(state.config.request_timeout_seconds);
    let until = Instant::now() + Duration::from_millis(wait_ms.min(MAX_WAIT_MS).min(cap));
    let (changed, written) = (store.notify(), store.output().written());
    loop {
        let (changed, written) = (changed.notified(), written.notified());
        tokio::pin!(changed, written);
        changed.as_mut().enable();
        written.as_mut().enable();
        let page =
            store.output().read(&run_id, after, get(&p, "step"), limit).await.map_err(map_err)?;
        let now = Instant::now();
        if !page.deltas.is_empty() || page.ended || now >= until || state.shutdown.is_cancelled() {
            let next = page.deltas.last().map_or(after, |d| d.n);
            return Ok(Json(wire::RunDeltaPage {
                deltas: page.deltas.into_iter().map(to_delta).collect(),
                next: u64::try_from(next).unwrap_or(0),
                ended: page.ended,
            }));
        }
        tokio::select! {
            () = state.shutdown.cancelled() => {}
            () = changed => {}
            () = written => {}
            () = tokio::time::sleep((until - now).min(LOOK_AGAIN_FOR_OUTPUT)) => {}
        }
    }
}

/// `POST /v1/api/steps/{lease_id}/deltas`: what a body says while it runs.
pub async fn append_deltas(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(lease_id): Path<String>,
    Json(req): Json<wire::AppendDeltas>,
) -> ApiResult<Json<wire::DeltaAck>> {
    let grant = authorize(&state, &headers, Scope::Worker)?;
    let store = runs(&state)?;
    reachable_lease(&grant, store.as_ref(), &lease_id).await?;
    if req.items.len() > MAX_ITEMS {
        return Err(ApiError::BadParam {
            field: "items".to_owned(),
            message: format!("one call holds at most {MAX_ITEMS} items, got {}", req.items.len()),
        });
    }
    let index = i64::try_from(req.index).unwrap_or(i64::MAX);
    let now = OffsetDateTime::now_utc();
    let appended =
        store.output().append(&lease_id, index, req.items, now).await.map_err(map_err)?;
    Ok(Json(wire::DeltaAck {
        next: u64::try_from(appended.next).unwrap_or(0),
        full: appended.full,
    }))
}
