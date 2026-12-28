//! Schedules: runs the daemon starts by itself. Section 5.2 of the contract.
//!
//! [`timing`] works out when a schedule fires and what an outage comes to,
//! with no clock and no database. The engine claims each fire in the
//! transaction that starts its run, which is the promise the rest hangs on.

pub(crate) mod timing;

use crate::model::{Run, RunId};
use crate::{Error, Result};
use async_trait::async_trait;
use serde_json::Value;
use time::{Duration, OffsetDateTime};

pub use timing::When;

/// How long a fire stays in a schedule's history.
pub const HISTORY: Duration = Duration::days(90);

/// An enum that is written to a column and to the wire, from one list, so a
/// value cannot have a spelling and be missing from `ALL`.
macro_rules! wire_enum {
    ($(#[$meta:meta])* $name:ident { $($(#[$doc:meta])* $variant:ident = $text:literal,)+ }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name { $($(#[$doc])* $variant,)+ }

        impl $name {
            /// Every value, in one place.
            pub const ALL: &'static [Self] = &[$(Self::$variant,)+];

            /// The wire and column spelling.
            #[must_use]
            pub fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $text,)+ }
            }

            /// Parse a wire or column value.
            #[must_use]
            pub fn parse(s: &str) -> Option<Self> {
                match s { $($text => Some(Self::$variant),)+ _ => None }
            }
        }
    };
}

wire_enum! {
    /// What a fire does while a run of the same schedule is still running.
    Overlap {
        /// Start nothing.
        Skip = "skip",
        /// Cancel the running ones, then start.
        CancelPrevious = "cancel_previous",
        /// Start beside them.
        Allow = "allow",
    }
}

wire_enum! {
    /// What the fires that passed while no daemon ran come to.
    Missed {
        /// One run, for the latest of them.
        RunOnce = "run_once",
        /// Nothing.
        Skip = "skip",
    }
}

wire_enum! {
    /// Where a schedule is.
    State {
        /// It will fire again.
        Active = "active",
        /// It fires nothing until it is resumed.
        Paused = "paused",
        /// It has nothing left to fire.
        Finished = "finished",
    }
}

wire_enum! {
    /// What asked for a fire.
    Trigger {
        /// Its time came.
        Schedule = "schedule",
        /// Somebody asked for a run now.
        Manual = "manual",
    }
}

wire_enum! {
    /// What became of a fire.
    Outcome {
        /// It started a run.
        Started = "started",
        /// A run of the schedule was still running.
        Skipped = "skipped",
        /// No daemon was running at its time.
        Missed = "missed",
        /// The run could not be started.
        Failed = "failed",
    }
}

/// A schedule as it is stored: what to start, and when.
#[derive(Debug, Clone, PartialEq)]
pub struct ScheduleDocument {
    /// Which project.
    pub project: String,
    /// The caller's own name for it, unique per project.
    pub schedule_id: String,
    /// Which definition to run.
    pub definition_id: String,
    /// Which version, or none for the highest stored one at each fire.
    pub definition_version: Option<u32>,
    /// The run's input, a template over `fire_time` and `schedule_id`.
    pub input: Option<Value>,
    /// The `Correlation` each run is started with.
    pub correlation: Option<Value>,
    /// When it fires.
    pub when: When,
    /// The last instant it may fire at.
    pub end_at: Option<OffsetDateTime>,
    /// What a fire does while a run of the schedule is still running.
    pub overlap: Overlap,
    /// What an outage comes to.
    pub missed: Missed,
    /// Whom to tell when a run it started ends, as on a start.
    pub on_end: Option<Value>,
}

/// A stored schedule and where it is.
#[derive(Debug, Clone, PartialEq)]
pub struct Schedule {
    /// What was stored.
    pub document: ScheduleDocument,
    /// Whether it is paused.
    pub paused: bool,
    /// When it fires next, or none when it is paused or has nothing left.
    pub next_fire_at: Option<OffsetDateTime>,
    /// The latest row of its history.
    pub last_fire: Option<Fire>,
    /// When it was first stored.
    pub created_at: OffsetDateTime,
    /// When it was last changed.
    pub updated_at: OffsetDateTime,
}

impl Schedule {
    /// Where it is.
    #[must_use]
    pub fn state(&self) -> State {
        match (self.paused, self.next_fire_at) {
            (true, _) => State::Paused,
            (false, Some(_)) => State::Active,
            (false, None) => State::Finished,
        }
    }

    /// The next `n` times it fires, the first of them `next_fire_at`.
    #[must_use]
    pub fn upcoming(&self, n: usize) -> Vec<OffsetDateTime> {
        let Some(next) = self.next_fire_at else { return Vec::new() };
        let mut out = vec![next];
        out.extend(self.document.when.upcoming(next, self.document.end_at, n.saturating_sub(1)));
        out
    }
}

/// One row of a schedule's history.
#[derive(Debug, Clone, PartialEq)]
pub struct Fire {
    /// Its identifier.
    pub fire_id: String,
    /// Which schedule.
    pub schedule_id: String,
    /// The time it was for.
    pub fire_time: OffsetDateTime,
    /// The last of the fire times the row stands for, on a `missed` row.
    pub until: Option<OffsetDateTime>,
    /// What asked for it.
    pub trigger: Trigger,
    /// What became of it.
    pub outcome: Outcome,
    /// The run it started.
    pub run_id: Option<RunId>,
    /// Why it started none.
    pub message: Option<String>,
    /// When the daemon handled it.
    pub at: OffsetDateTime,
}

/// One page of a project's schedules, by id.
#[derive(Debug, Clone, PartialEq)]
pub struct SchedulePage {
    /// The rows.
    pub schedules: Vec<Schedule>,
    /// Pass back to get the next page, or none when this was the last.
    pub next_cursor: Option<String>,
}

/// One page of a schedule's history, newest first.
#[derive(Debug, Clone, PartialEq)]
pub struct FirePage {
    /// The rows.
    pub fires: Vec<Fire>,
    /// Pass back to get the next page, or none when this was the last.
    pub next_cursor: Option<String>,
}

/// Where a page of a schedule's history ended: `nanoseconds:fire_id`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FireCursor {
    pub(crate) at: i64,
    pub(crate) fire_id: String,
}

impl FireCursor {
    /// Read a cursor back.
    ///
    /// # Errors
    /// Fails on text no page of a history ended with.
    pub fn parse(text: &str) -> Result<Self> {
        text.split_once(':')
            .and_then(|(at, id)| Some(Self { at: at.parse().ok()?, fire_id: id.to_owned() }))
            .ok_or_else(|| {
                Error::Invalid(format!("cursor \"{text}\" is not one this store issued"))
            })
    }
}

impl std::fmt::Display for FireCursor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}", self.at, self.fire_id)
    }
}

/// What one pass over the due schedules did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ScheduleReport {
    /// How many fires started a run.
    pub started: usize,
    /// How many fires were passed over because a run was still running.
    pub skipped: usize,
    /// How many outages were recorded.
    pub missed: usize,
    /// How many fires could not start a run.
    pub failed: usize,
}

/// The schedules of a run store.
#[async_trait]
pub trait ScheduleStore: Send + Sync {
    /// Create a schedule, or replace it whole. A paused one stays paused, and
    /// one whose timing did not change keeps the fire it was waiting for.
    async fn put(&self, document: ScheduleDocument, now: OffsetDateTime) -> Result<Schedule>;

    /// One schedule.
    async fn get(&self, project: &str, schedule_id: &str) -> Result<Schedule>;

    /// The schedules of a project by id, of one definition when it is named.
    async fn list(
        &self,
        project: &str,
        definition_id: Option<&str>,
        limit: usize,
        cursor: Option<&str>,
    ) -> Result<SchedulePage>;

    /// Delete a schedule and its history. Its runs stay.
    async fn delete(&self, project: &str, schedule_id: &str) -> Result<()>;

    /// Stop a schedule's fires.
    async fn pause(
        &self,
        project: &str,
        schedule_id: &str,
        now: OffsetDateTime,
    ) -> Result<Schedule>;

    /// Start them again, from the first after `now`.
    async fn resume(
        &self,
        project: &str,
        schedule_id: &str,
        now: OffsetDateTime,
    ) -> Result<Schedule>;

    /// Start one run at once, whatever `overlap` says.
    async fn run_now(
        &self,
        project: &str,
        schedule_id: &str,
        idempotency_key: Option<String>,
        now: OffsetDateTime,
    ) -> Result<Run>;

    /// A schedule's history, newest first.
    async fn fires(
        &self,
        project: &str,
        schedule_id: &str,
        limit: usize,
        cursor: Option<FireCursor>,
    ) -> Result<FirePage>;

    /// Handle every schedule that is due, each in a transaction of its own.
    async fn run_due(&self, now: OffsetDateTime) -> Result<ScheduleReport>;

    /// Delete every schedule of a project, with its history.
    async fn erase_project(&self, project: &str) -> Result<usize>;
}
