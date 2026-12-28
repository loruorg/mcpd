//! What a cursor requires, derived once.
//!
//! [`cursor_requirements`] is an exhaustive match over [`Construct`] and
//! [`attempt_requirements`] is an exhaustive match over [`AttemptStatus`].
//! Neither has a catch-all arm, so a new construct or a new attempt state is a
//! compile error rather than a review finding. The materialiser applies these
//! rows when the cursor moves and the reconciler applies the same rows when it
//! finds a run that stopped moving. They are not two code paths that agree:
//! they are one function called from two places, and
//! `crates/mcpd-runs/src/sqlite.rs` calls it exactly once.

use crate::model::{
    AttemptStatus, Body, ChildRef, Construct, ConstructKind, Cursor, RunStatus, Slot, StepKey,
    StepKind, TimerKind,
};
use serde_json::Value;
use time::OffsetDateTime;

/// One row a cursor position requires to exist.
///
/// Every variant is idempotent to apply: applying it to a run that already has
/// the row changes nothing and counts nothing. That property is what lets the
/// reconciler run the materialiser's own code against a healthy run.
#[derive(Debug, Clone, PartialEq)]
pub enum Requirement {
    /// A deadline. `step_key` is empty for a run-level one.
    Timer {
        /// Which step, or empty.
        step_key: StepKey,
        /// Which deadline.
        kind: TimerKind,
        /// When it fires.
        due_at: OffsetDateTime,
    },
    /// The row an inbound event finds a waiting run by.
    Wait {
        /// Which step is waiting.
        step_key: StepKey,
        /// The event name.
        event: String,
        /// The key that picks this run out.
        correlation_key: String,
        /// When waiting stops.
        expires_at: OffsetDateTime,
        /// What is being asked.
        message: Option<String>,
        /// What an answer has to satisfy.
        payload_schema: Option<Value>,
    },
    /// Consume an event that arrived before the run reached the wait, so the
    /// run never enters `waiting` at all.
    ParkedLookup {
        /// Which step is waiting.
        step_key: StepKey,
        /// The event name.
        event: String,
        /// The key that picks this run out.
        correlation_key: String,
        /// What the event has to satisfy to be taken.
        payload_schema: Option<Value>,
    },
    /// Claimable work on disk. The fan-out is written before anything is
    /// offered, so a crash between the cursor move and the offer costs a
    /// repair rather than a run nothing selects.
    AttemptSlot {
        /// Everything the row needs.
        slot: Slot,
    },
    /// A child run, minted by the parent's transaction.
    ChildRun {
        /// The step the child hangs off.
        step_key: StepKey,
        /// Which child.
        child: ChildRef,
        /// The most children of the run that may be going when this one
        /// starts. A fan-out over children starts the next as one ends.
        at_once: usize,
    },
    /// The attempt row a false guard leaves behind: attempt 0, `skipped`.
    Skipped {
        /// The node that was skipped.
        step_key: StepKey,
        /// What kind of step it would have been, so the journal says a wait
        /// was skipped and not a task.
        kind: StepKind,
    },
    /// The end of the graph: the terminal status, the output, and the deletion
    /// of this run's `waits` and `timers` rows.
    Terminal {
        /// How the run ended.
        status: RunStatus,
    },
}

/// Everything one position requires.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Requirements(pub Vec<Requirement>);

impl Requirements {
    /// The slots this position expects claimable rows for.
    pub fn attempt_slots(&self) -> impl Iterator<Item = &Slot> {
        self.0.iter().filter_map(|r| match r {
            Requirement::AttemptSlot { slot } => Some(slot),
            Requirement::Timer { .. }
            | Requirement::Wait { .. }
            | Requirement::ParkedLookup { .. }
            | Requirement::ChildRun { .. }
            | Requirement::Skipped { .. }
            | Requirement::Terminal { .. } => None,
        })
    }
}

fn slot_rows(slot: &Slot, at_once: usize, rows: &mut Vec<Requirement>) {
    let step_key = slot.step_key.clone();
    match &slot.body {
        Body::Claim => {
            if let Some(due_at) = slot.step_deadline.filter(|_| !slot.skipped) {
                let kind = TimerKind::StepTimeout;
                rows.push(Requirement::Timer { step_key, kind, due_at });
            }
            rows.push(Requirement::AttemptSlot { slot: slot.clone() });
        }
        Body::Child(_) | Body::Wait(_) if slot.skipped => {
            rows.push(Requirement::Skipped { step_key, kind: slot.kind });
        }
        Body::Child(child) => {
            rows.push(Requirement::ChildRun { step_key, child: child.clone(), at_once });
        }
        Body::Wait(wait) => {
            rows.push(Requirement::Wait {
                step_key: step_key.clone(),
                event: wait.event.clone(),
                correlation_key: wait.correlation_key.clone(),
                expires_at: wait.expires_at,
                message: wait.message.clone(),
                payload_schema: wait.payload_schema.clone(),
            });
            // The deadline is a row here for the same reason a sleep's is. A
            // wait whose only record of expiry was a column on `waits` was
            // reachable by no tick in the daemon, for ever.
            rows.push(Requirement::Timer {
                step_key: step_key.clone(),
                kind: TimerKind::WaitTimeout,
                due_at: wait.expires_at,
            });
            if wait.accept_parked {
                rows.push(Requirement::ParkedLookup {
                    step_key,
                    event: wait.event.clone(),
                    correlation_key: wait.correlation_key.clone(),
                    payload_schema: wait.payload_schema.clone(),
                });
            }
        }
    }
}

/// What the transaction that advances a cursor onto `cursor` must write.
///
/// `run_deadline` is the run's own ceiling, which is required at every position
/// except the end of the graph. It is derived here rather than only at run
/// start so that the reconciler re-derives it too: a `run_timeout` row lost to
/// a crash is otherwise a run with no ceiling at all, and nothing else in the
/// daemon would notice.
#[must_use]
pub fn cursor_requirements(run_deadline: Option<OffsetDateTime>, cursor: &Cursor) -> Requirements {
    let mut rows = Vec::new();

    if cursor.at.kind() != ConstructKind::End {
        if let Some(due_at) = run_deadline {
            rows.push(Requirement::Timer {
                step_key: String::new(),
                kind: TimerKind::RunTimeout,
                due_at,
            });
        }
    }

    // A node whose guard was false requires one row: attempt 0, skipped. The
    // position then settles on arrival.
    if cursor.skipped {
        if let Some(step) = cursor.at.step() {
            // Exhaustive, so a construct added later has to say what kind of
            // row its skip leaves.
            let kind = match &cursor.at {
                Construct::Agent { .. } => StepKind::Agent,
                Construct::WaitEvent { .. } => StepKind::Wait,
                Construct::Task { .. }
                | Construct::Sleep { .. }
                | Construct::SleepUntil { .. }
                | Construct::Parallel { .. }
                | Construct::Foreach { .. }
                | Construct::Loop { .. }
                | Construct::Subworkflow { .. }
                | Construct::End { .. } => StepKind::Task,
            };
            rows.push(Requirement::Skipped { step_key: step.to_string(), kind });
        }
        return Requirements(rows);
    }

    // One arm per construct, no catch-all. Adding a construct to the graph
    // vocabulary stops this file compiling until somebody decides what it has
    // to write, and the reconciler inherits that decision for free.
    let at_once = if let Construct::Foreach { concurrency, .. } = &cursor.at {
        *concurrency
    } else {
        usize::MAX
    };
    for slot in cursor.at.slots() {
        slot_rows(&slot, at_once, &mut rows);
    }
    match &cursor.at {
        Construct::Sleep { step, due_at } | Construct::SleepUntil { step, due_at } => {
            rows.push(Requirement::Timer {
                step_key: step.clone(),
                kind: TimerKind::Sleep,
                due_at: *due_at,
            });
        }
        // What fills a slot is on the slot.
        Construct::Task { .. }
        | Construct::Agent { .. }
        | Construct::WaitEvent { .. }
        | Construct::Parallel { .. }
        | Construct::Foreach { .. }
        | Construct::Loop { .. }
        | Construct::Subworkflow { .. } => {}
        Construct::End { status, by: _ } => {
            rows.push(Requirement::Terminal { status: *status });
        }
    }

    Requirements(rows)
}

/// Whether a position is over the moment its rows are written, as far as the
/// cursor alone can tell.
///
/// A skipped node, a fan-out with no branches and a `foreach` over no items
/// write no claimable slot, so no completion ever arrives, and they hold no
/// deadline and no wait either. Without this the run stops at that position
/// for ever and the reconciler reports it healthy, because there is nothing
/// missing to repair. The materialiser also settles a position whose every
/// slot is already terminal, which is what moves a run whose slots were all
/// skipped by their own guards.
///
/// Exhaustive with no catch-all, for the same reason the requirements match is:
/// a new construct has to answer this question rather than inherit "no".
#[must_use]
pub fn settles_on_arrival(cursor: &Cursor) -> bool {
    if cursor.skipped {
        return true;
    }
    match &cursor.at {
        Construct::Parallel { slots, .. } | Construct::Foreach { slots, .. } => slots.is_empty(),
        Construct::Task { .. }
        | Construct::Agent { .. }
        | Construct::Sleep { .. }
        | Construct::SleepUntil { .. }
        | Construct::WaitEvent { .. }
        | Construct::Loop { .. }
        | Construct::Subworkflow { .. }
        | Construct::End { .. } => false,
    }
}

/// What one attempt's state requires to exist.
///
/// The two deadlines a cursor never names live here, and they live in a
/// function rather than at their write sites for the same reason: the claim
/// path, the expiry branch and the reconciler all call this, so a state whose
/// deadline is missing is repairable by the same code that wrote it.
#[must_use]
pub fn attempt_requirements(
    step_key: &str,
    status: AttemptStatus,
    lease_until: Option<OffsetDateTime>,
    reclaim_until: Option<OffsetDateTime>,
) -> Requirements {
    let mut rows = Vec::new();
    match status {
        AttemptStatus::Pending => {}
        AttemptStatus::Leased | AttemptStatus::Started => {
            if let Some(due_at) = lease_until {
                rows.push(Requirement::Timer {
                    step_key: step_key.to_string(),
                    kind: TimerKind::LeaseExpiry,
                    due_at,
                });
            }
        }
        AttemptStatus::Orphaned => {
            if let Some(due_at) = reclaim_until {
                rows.push(Requirement::Timer {
                    step_key: step_key.to_string(),
                    kind: TimerKind::Reclaim,
                    due_at,
                });
            }
        }
        AttemptStatus::Succeeded
        | AttemptStatus::Failed
        | AttemptStatus::TimedOut
        | AttemptStatus::Skipped
        | AttemptStatus::Suspended => {}
    }
    Requirements(rows)
}
