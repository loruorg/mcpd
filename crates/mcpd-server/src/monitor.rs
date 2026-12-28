//! Monitors and objectives: a condition over stored signals, evaluated on a
//! timer.
//!
//! A monitor is not a second query language. It is a saved question with a
//! threshold, evaluated on a schedule, that **latches** when it trips: it stays
//! tripped until the number recovers, or someone acknowledges it. An alert that
//! clears itself while nobody was looking is an alert that never happened.
//!
//! One is defined in the product, where its project's members create and
//! change it, or in the daemon's configuration file, where it is read only.
//! Both are evaluated by the same pass and latched the same way.
//!
//! * [`measure`] turns a monitor into a query and the answer into readings.
//! * [`shape`] is the two watches over durable runs.
//! * [`slo`] is the objectives and their burn rates.
//! * [`definition`] is what a monitor and an objective have in common.
//! * [`latch`] is the condition, and how it is stored.
//! * [`pass`] is the timer: evaluate, latch, store, announce.
//! * [`api`] and [`backtest`] are the HTTP side.

pub mod api;
mod backtest;
mod definition;
mod latch;
mod measure;
mod pass;
mod shape;
mod slo;

pub use latch::{AlertState, Latch, Moved};
pub use mcpd_core::{
    MonitorCompare as Compare, MonitorCondition as Condition, MonitorGroupBy as GroupBy,
    MonitorReading as Reading, MonitorWatch as Watch, SloReading,
};
pub use measure::{evaluate, evaluate_groups, MAX_GROUPS};
pub use pass::{spawn, tick, tick_slos, JOB, MAX_STANDING, MIN_INTERVAL_SECONDS};
pub(crate) use shape::diverged_in_window;
pub use slo::{check_config, evaluate_slo, Slo, INTERVAL_SECONDS_MAX, SLO_WINDOW_DAYS_MAX};

use latch::Evaluation;
use mcpd_store::{DocumentBody, ProjectDocumentKind};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use shape::DEFAULT_Z_BOUND;
use time::OffsetDateTime;

/// A saved condition, as the configuration file writes it and the store keeps
/// it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Monitor {
    /// Stable identifier. A stored monitor takes it from its row.
    #[serde(default)]
    pub id: String,
    /// What a person should read when it trips.
    pub name: String,
    /// Which project it watches. A stored monitor takes it from its row.
    #[serde(default)]
    pub project: String,
    /// What it measures.
    pub watch: Watch,
    /// Which scorer, when `watch` is `score_mean`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scorer_id: Option<String>,
    /// Which metric, when `watch` is `metric`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metric: Option<String>,
    /// How that metric is reduced over the window. A mean when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aggregation: Option<String>,
    /// Which signal is read, when `watch` is `measure`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub query_source: Option<mcpd_core::QuerySource>,
    /// The number, when `watch` is `measure`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub measure: Option<mcpd_core::Measure>,
    /// Which direction trips it.
    pub compare: Compare,
    /// The threshold.
    pub threshold: f64,
    /// Where a tripped monitor recovers. The threshold when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recovery_threshold: Option<f64>,
    /// How far back each evaluation looks, in seconds.
    #[serde(default = "default_window")]
    pub window_seconds: u32,
    /// The fewest runs the window must contain before the monitor will trip.
    ///
    /// Without this a single failed run in a quiet hour is a 100% error rate,
    /// and the first thing anyone does with an alert that cries wolf is mute it.
    #[serde(default = "default_min_samples")]
    pub min_samples: u64,
    /// How far one run may stray from its definition's usual step count before
    /// it counts as divergent, as a modified z-score.
    ///
    /// Read only by `step_count_divergence`, and separate from `threshold`
    /// because the two answer different questions. This one asks how far is too
    /// far for a single run, and it is a standardised score, so the same 3.5
    /// serves a definition that usually takes four steps and one that usually
    /// takes four hundred. `threshold` then asks how many such runs a window
    /// may hold before anyone is told, which is an operational choice and not a
    /// statistical one.
    #[serde(default = "default_z_bound")]
    pub z_bound: f64,
    /// Only what matches this filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<Value>,
    /// Judge each agent, tool or model by itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_by: Option<GroupBy>,
    /// The project's destinations to notify.
    #[serde(default)]
    pub destinations: Vec<String>,
    /// Where to POST when it trips or clears. Only in the configuration file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub webhook: Option<String>,
    /// Whether it is evaluated at all.
    #[serde(default = "yes")]
    pub enabled: bool,
}

fn default_window() -> u32 {
    300
}
fn default_min_samples() -> u64 {
    20
}
fn default_z_bound() -> f64 {
    DEFAULT_Z_BOUND
}
fn yes() -> bool {
    true
}

impl DocumentBody for Monitor {
    const KIND: ProjectDocumentKind = ProjectDocumentKind::Monitor;
}

impl Evaluation for Reading {
    fn condition(&self) -> Condition {
        self.condition
    }
    fn at(&self) -> OffsetDateTime {
        self.at
    }
}

impl DocumentBody for AlertState<Reading> {
    const KIND: ProjectDocumentKind = ProjectDocumentKind::MonitorState;
}

/// One value of a grouped monitor and the condition it is latched in.
#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    /// The value, such as a model id.
    pub key: String,
    /// Where it stands.
    pub latch: Latch<Reading>,
}

/// A monitor and the condition it is latched in.
#[derive(Debug, Clone, PartialEq)]
pub struct MonitorState {
    /// The monitor.
    pub monitor: Monitor,
    /// Where it stands. For a grouped monitor, where its worst group does.
    pub latch: Latch<Reading>,
    /// Each group, the worst first.
    pub groups: Vec<Group>,
}

/// How urgent a condition is, the most urgent first.
const fn urgency(c: Condition) -> u8 {
    match c {
        Condition::Tripped => 0,
        Condition::Acknowledged => 1,
        Condition::Nominal => 2,
        Condition::Insufficient => 3,
    }
}

impl MonitorState {
    /// Read a stored state as `monitor`'s. One that was measured against
    /// something else reads as not evaluated yet.
    #[must_use]
    pub fn of(monitor: Monitor, state: AlertState<Reading>) -> Self {
        let mut groups: Vec<Group> =
            state.latches.into_iter().map(|(key, latch)| Group { key, latch }).collect();
        groups.sort_by(|a, b| {
            urgency(a.latch.condition)
                .cmp(&urgency(b.latch.condition))
                .then_with(|| a.key.cmp(&b.key))
        });
        let latch = groups.first().map(|g| g.latch.clone()).unwrap_or_default();
        if monitor.group_by.is_none() {
            groups.clear();
        }
        Self { monitor, latch, groups }
    }
}

/// An objective and the condition it is latched in.
#[derive(Debug, Clone, PartialEq)]
pub struct SloState {
    /// The objective.
    pub slo: Slo,
    /// Where it stands.
    pub latch: Latch<SloReading>,
}

impl SloState {
    /// Read a stored state as `slo`'s.
    #[must_use]
    pub fn of(slo: Slo, mut state: AlertState<SloReading>) -> Self {
        Self { slo, latch: state.latches.remove("").unwrap_or_default() }
    }
}
