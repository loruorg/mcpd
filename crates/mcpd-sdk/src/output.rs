//! What a body says while it runs, sent beside it, and reading it back.
//!
//! [`StepContext::emit`](crate::StepContext::emit) returns at once. What was
//! emitted goes to the daemon in order, a batch at a time, and what cannot be
//! sent is tried again until the step ends. The body never hears about any of
//! it: this is for whoever is watching, and the step's output is what the run
//! goes on with.

use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use mcpd_core::{AppendDeltas, DeltaAck, RunDeltaPage, StepDelta};
use serde_json::Value;
use tokio::runtime::Handle;
use tokio::sync::Notify;
use tokio::task::JoinHandle;

use crate::client::{Mcpd, NO_PARAMS};
use crate::Error;

/// How long the first item of a batch waits for others.
const GATHER: Duration = Duration::from_millis(100);
/// How long a batch that could not be sent waits.
const AGAIN: Duration = Duration::from_secs(1);
/// How long the end of a step waits for the last of it to be sent.
const FLUSH: Duration = Duration::from_secs(5);
/// The most items one call takes.
const BATCH: usize = 500;
/// The most items kept while the daemon cannot be reached.
const HELD: usize = 10_000;
/// Text is joined to the text before it up to this many bytes.
const JOINED: usize = 8_192;
/// How long one read of a run's output waits for more.
const POLL: Duration = Duration::from_secs(20);
/// How many reads in a row may fail before a watch gives up.
const RECONNECTS: u32 = 5;

#[derive(Default)]
struct Held {
    items: Vec<Value>,
    /// Whether text may join the newest item. Not once it was sent: the daemon
    /// may have it.
    open: bool,
    index: u64,
    stopped: bool,
    finishing: bool,
    task: Option<JoinHandle<()>>,
}

/// Sends one attempt's live output.
#[derive(Clone)]
pub(crate) struct OutputSender {
    mcpd: Mcpd,
    /// Where the sending runs, so a body may emit from any thread.
    runtime: Handle,
    lease_id: Arc<str>,
    held: Arc<Mutex<Held>>,
    changed: Arc<Notify>,
}

impl OutputSender {
    pub(crate) fn new(mcpd: Mcpd, lease_id: &str) -> Self {
        Self {
            mcpd,
            runtime: Handle::current(),
            lease_id: lease_id.into(),
            held: Arc::default(),
            changed: Arc::default(),
        }
    }

    fn held(&self) -> MutexGuard<'_, Held> {
        self.held.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(crate) fn push(&self, item: Value) {
        let mut held = self.held();
        if held.finishing || held.stopped {
            return;
        }
        let open = held.open;
        let joined = match (held.items.last_mut(), &item) {
            (Some(Value::String(last)), Value::String(text))
                if open && last.len() + text.len() <= JOINED =>
            {
                last.push_str(text);
                true
            }
            _ => false,
        };
        if !joined && held.items.len() < HELD {
            held.items.push(item);
            held.open = true;
        }
        if held.task.is_none() {
            let sender = self.clone();
            held.task = Some(self.runtime.spawn(sender.run()));
        }
        drop(held);
        self.changed.notify_one();
    }

    /// Send what is left, once, and take nothing more.
    pub(crate) async fn finish(&self) {
        let task = {
            let mut held = self.held();
            held.finishing = true;
            held.task.take()
        };
        self.changed.notify_one();
        if let Some(task) = task {
            let _ = tokio::time::timeout(FLUSH, task).await;
        }
        self.stop();
    }

    /// Take nothing more and send nothing more.
    pub(crate) fn stop(&self) {
        let mut held = self.held();
        held.stopped = true;
        held.items.clear();
        drop(held);
        self.changed.notify_one();
    }

    /// Wait out `pause`, or less when the step ends first.
    async fn gather(&self, pause: Duration) {
        let until = tokio::time::Instant::now() + pause;
        while !{
            let held = self.held();
            held.finishing || held.stopped
        } {
            tokio::select! {
                () = self.changed.notified() => {}
                () = tokio::time::sleep_until(until) => return,
            }
        }
    }

    async fn run(self) {
        let mut pause = GATHER;
        loop {
            while self.held().items.is_empty() {
                if self.held().finishing || self.held().stopped {
                    return;
                }
                self.changed.notified().await;
            }
            self.gather(pause).await;
            let last = self.held().finishing;
            pause = if self.drain().await { GATHER } else { AGAIN };
            if last || self.held().stopped {
                return;
            }
        }
    }

    /// Send what is held. False when some of it has to be tried again.
    async fn drain(&self) -> bool {
        loop {
            let deltas = {
                let mut held = self.held();
                if held.stopped || held.items.is_empty() {
                    return true;
                }
                let n = held.items.len().min(BATCH);
                AppendDeltas { index: held.index, items: held.items.drain(..n).collect() }
            };
            match self.mcpd.append_deltas(&self.lease_id, &deltas).await {
                Ok(ack) => {
                    self.held().index += deltas.items.len() as u64;
                    if ack.full {
                        self.stop();
                    }
                }
                Err(e) if may_pass(&e) => {
                    let mut held = self.held();
                    if !held.stopped {
                        held.items.splice(0..0, deltas.items);
                        held.open = false;
                    }
                    return false;
                }
                // An answer that will not change: the lease is lost, or this
                // daemon does not take the call.
                Err(_) => self.stop(),
            }
        }
    }
}

/// Whether asking again may be answered differently.
fn may_pass(error: &Error) -> bool {
    match error {
        Error::Http(_) => true,
        Error::Api { status, .. } => matches!(status, 429 | 502 | 503 | 504),
        _ => false,
    }
}

/// What [`Mcpd::run_deltas`] takes.
#[derive(Debug, Clone, Default)]
pub struct DeltaFilter {
    /// The number of the last delta that was read. Zero starts at the oldest
    /// that is kept.
    pub after: u64,
    /// Only the output of this step, by its step key.
    pub step: Option<String>,
    /// Page size.
    pub limit: Option<u32>,
    /// How long the daemon may wait for output when there is none.
    pub wait: Duration,
}

impl Mcpd {
    /// Send some of what a body says while it runs. A worker does this for
    /// [`StepContext::emit`](crate::StepContext::emit).
    ///
    /// # Errors
    /// As [`Mcpd::step_started`].
    pub async fn append_deltas(
        &self,
        lease_id: &str,
        deltas: &AppendDeltas,
    ) -> Result<DeltaAck, Error> {
        self.post(&format!("/v1/api/steps/{lease_id}/deltas"), NO_PARAMS, deltas).await
    }

    /// What the bodies of a run have said while they run. What was said is kept
    /// for one hour.
    ///
    /// # Errors
    /// As [`Mcpd::list_traces`].
    pub async fn run_deltas(
        &self,
        run_id: &str,
        filter: &DeltaFilter,
    ) -> Result<RunDeltaPage, Error> {
        let mut params = vec![
            ("after", filter.after.to_string()),
            ("wait_ms", filter.wait.as_millis().to_string()),
        ];
        if let Some(step) = &filter.step {
            params.push(("step", step.clone()));
        }
        if let Some(limit) = filter.limit {
            params.push(("limit", limit.to_string()));
        }
        let path = format!("/v1/api/runs/{run_id}/deltas");
        self.transport()?.get_held(&path, &params, filter.wait).await
    }

    /// Hand what the bodies of a run say to `f` as they say it, after the delta
    /// numbered `after`, until the run ends. A connection that is lost is made
    /// again and goes on where it was. Reads that keep failing end it with the
    /// last error, and passing the `n` of the last delta goes on from there.
    ///
    /// # Errors
    /// As [`Mcpd::list_traces`].
    pub async fn watch_output(
        &self,
        run_id: &str,
        after: u64,
        mut f: impl FnMut(StepDelta),
    ) -> Result<(), Error> {
        let mut filter = DeltaFilter { after, wait: POLL, ..Default::default() };
        let mut failed = 0;
        loop {
            match self.run_deltas(run_id, &filter).await {
                Ok(page) => {
                    failed = 0;
                    filter.after = page.next;
                    page.deltas.into_iter().for_each(&mut f);
                    if page.ended {
                        return Ok(());
                    }
                }
                Err(e) => {
                    failed += 1;
                    if !may_pass(&e) || failed > RECONNECTS {
                        return Err(e);
                    }
                    tokio::time::sleep(AGAIN).await;
                }
            }
        }
    }
}
