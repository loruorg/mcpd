//! What a body says while it runs: its live output, kept for a short time.
//! Section 7.11 of the contract.
//!
//! None of it decides anything. The step's `output` on `complete` is what the
//! run goes on with; this is for whoever is watching.

use crate::model::StepKey;
use crate::Result;
use async_trait::async_trait;
use serde_json::Value;
use std::sync::Arc;
use time::{Duration, OffsetDateTime};
use tokio::sync::Notify;

/// How long a delta is kept after it was written.
pub const KEEP: Duration = Duration::hours(1);

/// The most one attempt may keep, in bytes of JSON. A body past it runs on and
/// its later output is not kept.
pub const MAX_BYTES: i64 = 4 * 1024 * 1024;

/// Some output of one attempt, as one call sent it.
#[derive(Debug, Clone, PartialEq)]
pub struct StepDelta {
    /// Its number in the run, from one, across every step. The place a reader
    /// reattaches at.
    pub n: i64,
    /// Which step.
    pub step_key: StepKey,
    /// Which attempt. A later attempt starts its output over.
    pub attempt: i64,
    /// How many items the attempt had sent before these.
    pub index: i64,
    /// What it said.
    pub items: Vec<Value>,
    /// When it was written.
    pub at: OffsetDateTime,
}

/// What became of an append.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Appended {
    /// The index the next item has.
    pub next: i64,
    /// Whether the attempt has kept all it may. Nothing sent after is kept.
    pub full: bool,
}

/// One read of a run's live output.
#[derive(Debug, Clone, PartialEq)]
pub struct DeltaPage {
    /// The deltas after the asked number, in order.
    pub deltas: Vec<StepDelta>,
    /// Whether the run has ended, so that no more will come.
    pub ended: bool,
}

/// Live output in a run store.
#[async_trait]
pub trait OutputStore: Send + Sync {
    /// Signalled after output was written, in this process. A reader beside
    /// another replica finds it by looking again.
    fn written(&self) -> Arc<Notify>;

    /// Keep `items`, the first of which is number `index` of the attempt the
    /// lease holds. Items that were kept before are left out, so a call that is
    /// sent again changes nothing.
    async fn append(
        &self,
        lease_id: &str,
        index: i64,
        items: Vec<Value>,
        now: OffsetDateTime,
    ) -> Result<Appended>;

    /// The run's output after number `after`, of one step or of all.
    async fn read(
        &self,
        run_id: &str,
        after: i64,
        step_key: Option<&str>,
        limit: usize,
    ) -> Result<DeltaPage>;

    /// Delete what was written before `cutoff`, and answer how much that was.
    async fn trim(&self, cutoff: OffsetDateTime) -> Result<usize>;
}
