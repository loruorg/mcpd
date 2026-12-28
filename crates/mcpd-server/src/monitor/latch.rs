//! Where a monitor or an objective stands, kept across restarts.
//!
//! The condition used to live in the process that evaluated it, so a daemon
//! that restarted with an alert standing forgot it, tripped again at its next
//! pass and announced the same thing twice. It is a document now. One replica
//! evaluates and writes it, and every replica answers from it.

use crate::outbound::Event;
use mcpd_core::MonitorCondition as Condition;
use mcpd_store::{project_documents, DocumentBody, Expected, Saved, Store};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use time::OffsetDateTime;

/// How many times a write is tried again when somebody acknowledged the alert
/// between the read and the write.
const ATTEMPTS: usize = 4;

/// One evaluation, as far as the latch cares.
pub trait Evaluation: Serialize + DeserializeOwned + Clone + Send + Sync {
    /// The condition it found.
    fn condition(&self) -> Condition;
    /// When it was made.
    fn at(&self) -> OffsetDateTime;
}

/// The condition one thing is latched in.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Latch<R> {
    /// Its current condition.
    pub condition: Condition,
    /// The most recent reading.
    pub last: Option<R>,
    /// When it first tripped, while it stays tripped.
    #[serde(with = "time::serde::rfc3339::option")]
    pub tripped_at: Option<OffsetDateTime>,
}

/// Which way a latch moved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Moved {
    /// Into an alert.
    Tripped,
    /// Out of one.
    Recovered,
}

impl<R> Default for Latch<R> {
    /// Not evaluated yet: `insufficient`, not `nominal`. Reporting "all
    /// clear" before the first evaluation would be a claim nothing supports.
    fn default() -> Self {
        Self { condition: Condition::Insufficient, last: None, tripped_at: None }
    }
}

impl<R: Evaluation> Latch<R> {
    /// Whether an alert stands, acknowledged or not.
    #[must_use]
    pub fn standing(&self) -> bool {
        matches!(self.condition, Condition::Tripped | Condition::Acknowledged)
    }

    /// Fold a new reading in, applying the latching rule.
    ///
    /// Answers only on the way into an alert and on the way out of one, never
    /// in between. An alert that fires at every evaluation while a condition
    /// lasts is one people filter out.
    pub fn apply(&mut self, reading: R) -> Option<Moved> {
        let was = self.standing();
        self.condition = match (self.condition, reading.condition()) {
            // An acknowledged alert stays acknowledged while it still breaches.
            (Condition::Acknowledged, Condition::Tripped) => Condition::Acknowledged,
            // Too little data does not clear a standing alert: silence is not
            // recovery, and treating it as such is how an outage goes
            // unnoticed.
            (held, Condition::Insufficient) if was => held,
            (_, found) => found,
        };
        let stands = self.standing();
        if !stands {
            self.tripped_at = None;
        } else if self.tripped_at.is_none() {
            self.tripped_at = Some(reading.at());
        }
        self.last = Some(reading);
        match (was, stands) {
            (false, true) => Some(Moved::Tripped),
            (true, false) => Some(Moved::Recovered),
            _ => None,
        }
    }

    /// Acknowledge a tripped alert. It stays acknowledged until it recovers.
    pub fn acknowledge(&mut self) {
        if self.condition == Condition::Tripped {
            self.condition = Condition::Acknowledged;
        }
    }
}

/// What is stored for one monitor or objective.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(bound = "R: Evaluation")]
pub struct AlertState<R> {
    /// What the latches below were measured against. A monitor that is changed
    /// to measure something else starts again, because a latched breach of the
    /// old condition says nothing about the new one.
    pub measures: String,
    /// One latch for each group, or one under the empty key for a condition
    /// that is not grouped.
    pub latches: BTreeMap<String, Latch<R>>,
    /// Notifications that go out with this state. Stored in the same write as
    /// the move that caused them, so a crash between the two loses neither;
    /// queued after it, and queued again harmlessly if that was interrupted.
    #[serde(default)]
    pub outgoing: Vec<Event>,
}

impl<R> AlertState<R> {
    /// A condition that has never been evaluated.
    #[must_use]
    pub fn new(measures: String) -> Self {
        Self { measures, latches: BTreeMap::new(), outgoing: Vec::new() }
    }
}

/// Read, change and write one state, again when somebody else wrote it in
/// between.
///
/// `held` is what the caller already read, so the usual pass reads every
/// state in one query. `change` starts from a new state when nothing is
/// stored, and from a new one as well when what is stored was measured
/// against something else.
///
/// # Errors
/// A storage error, or [`mcpd_store::Error::Conflict`] when every attempt lost.
pub(super) async fn update<R: Evaluation, T>(
    store: &dyn Store,
    (project, id, measures): (&str, &str, &str),
    held: Option<Saved<AlertState<R>>>,
    mut change: impl FnMut(&mut AlertState<R>) -> T,
) -> mcpd_store::Result<(AlertState<R>, T)>
where
    AlertState<R>: DocumentBody,
{
    let mut held = held;
    let mut attempt = 1;
    loop {
        let expected = held.as_ref().map_or(Expected::Absent, |h| Expected::Version(h.version));
        let mut next = held
            .map(|h| h.body)
            .filter(|b| b.measures == measures)
            .unwrap_or_else(|| AlertState::new(measures.to_owned()));
        let out = change(&mut next);
        match project_documents::put(store, project, id, &next, expected, None).await {
            Ok(_) => return Ok((next, out)),
            Err(mcpd_store::Error::Conflict(_)) if attempt < ATTEMPTS => {
                attempt += 1;
                held = project_documents::get(store, project, id).await?;
            }
            Err(e) => return Err(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, Serialize, Deserialize)]
    struct Found(Condition);

    impl Evaluation for Found {
        fn condition(&self) -> Condition {
            self.0
        }
        fn at(&self) -> OffsetDateTime {
            OffsetDateTime::UNIX_EPOCH
        }
    }

    fn after(readings: &[Condition]) -> (Latch<Found>, Vec<Option<Moved>>) {
        let mut l = Latch::default();
        let moves = readings.iter().map(|c| l.apply(Found(*c))).collect();
        (l, moves)
    }

    #[test]
    fn an_alert_moves_once_in_and_once_out() {
        use Condition::{Nominal, Tripped};
        let (l, moves) = after(&[Nominal, Tripped, Tripped, Nominal, Nominal]);
        assert_eq!(moves, [None, Some(Moved::Tripped), None, Some(Moved::Recovered), None]);
        assert!(l.tripped_at.is_none());
    }

    #[test]
    fn the_first_reading_of_a_healthy_thing_is_not_a_recovery() {
        assert_eq!(after(&[Condition::Nominal]).1, [None]);
    }

    #[test]
    fn silence_does_not_clear_an_alert_and_an_acknowledged_one_does_not_trip_again() {
        let (mut l, _) = after(&[Condition::Tripped]);
        assert_eq!(l.apply(Found(Condition::Insufficient)), None);
        assert_eq!(l.condition, Condition::Tripped);
        l.acknowledge();
        for c in [Condition::Tripped, Condition::Insufficient] {
            assert_eq!(l.apply(Found(c)), None);
            assert_eq!(l.condition, Condition::Acknowledged);
        }
        assert_eq!(l.apply(Found(Condition::Nominal)), Some(Moved::Recovered));
        assert_eq!(l.apply(Found(Condition::Tripped)), Some(Moved::Tripped));
    }

    #[test]
    fn acknowledging_what_never_tripped_changes_nothing() {
        let mut l = Latch::<Found>::default();
        l.acknowledge();
        assert_eq!(l.condition, Condition::Insufficient);
    }
}
