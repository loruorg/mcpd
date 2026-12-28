//! What a monitor and an objective have in common.

use super::latch::Evaluation;
use super::{Condition, Monitor, Reading, Slo, SloReading};
use crate::outbound::ConfigWebhook;
use crate::state::AppState;
use mcpd_store::DocumentBody;
use serde_json::{json, Value};

/// Something with a condition, defined in the configuration file or stored for
/// a project.
pub(super) trait Watched: DocumentBody + Clone {
    /// What one evaluation of it produces.
    type Reading: Evaluation;
    /// The start of the event names and of the subject.
    const WHAT: &'static str;
    /// What a person calls it.
    const NOUN: &'static str;

    /// The ones in the configuration file.
    fn configured(state: &AppState) -> &[Self];
    /// Its id.
    fn id(&self) -> &str;
    /// The project it watches.
    fn project(&self) -> &str;
    /// Its name.
    fn name(&self) -> &str;
    /// Whether it is evaluated.
    fn enabled(&self) -> bool;
    /// The saved destinations it notifies.
    fn destinations(&self) -> &[String];
    /// Its webhook in the configuration file.
    fn webhook(&self) -> Option<ConfigWebhook<'_>>;
    /// Give a stored body the identity of the row it was in.
    fn named(self, project: &str, id: &str) -> Self;
    /// What it measures, as text. A change to anything in it starts the
    /// latch again.
    fn measures(&self) -> String;
    /// The fields a webhook carries.
    fn data(&self, group: &str, condition: Condition, reading: Option<&Self::Reading>) -> Value;
    /// The sentence a person reads.
    fn detail(reading: &Self::Reading) -> &str;
}

impl Watched for Monitor {
    type Reading = Reading;
    const WHAT: &'static str = "monitor";
    const NOUN: &'static str = "monitor";

    fn configured(state: &AppState) -> &[Self] {
        &state.config.monitors
    }
    fn id(&self) -> &str {
        &self.id
    }
    fn project(&self) -> &str {
        &self.project
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn enabled(&self) -> bool {
        self.enabled
    }
    fn destinations(&self) -> &[String] {
        &self.destinations
    }
    fn webhook(&self) -> Option<ConfigWebhook<'_>> {
        self.webhook.as_ref().map(|_| ConfigWebhook::Monitor(&self.id))
    }
    fn named(self, project: &str, id: &str) -> Self {
        Self { project: project.to_owned(), id: id.to_owned(), webhook: None, ..self }
    }
    fn measures(&self) -> String {
        // Not the threshold: moving it on a standing alert should clear the
        // alert or keep it, which the next reading decides.
        json!([
            self.watch,
            self.scorer_id,
            self.metric,
            self.aggregation,
            self.query_source,
            self.measure,
            self.compare,
            self.filter,
            self.group_by
        ])
        .to_string()
    }
    fn data(&self, group: &str, condition: Condition, r: Option<&Reading>) -> Value {
        json!({
            "monitor_id": self.id,
            "name": self.name,
            "group": Some(group).filter(|g| !g.is_empty()),
            "condition": condition,
            "watch": self.watch,
            "threshold": self.threshold,
            "value": r.and_then(|r| r.value),
            "samples": r.map_or(0, |r| r.samples),
            "detail": r.map(|r| &r.detail),
        })
    }
    fn detail(r: &Reading) -> &str {
        &r.detail
    }
}

impl Watched for Slo {
    type Reading = SloReading;
    const WHAT: &'static str = "slo";
    const NOUN: &'static str = "objective";

    fn configured(state: &AppState) -> &[Self] {
        &state.config.slos
    }
    fn id(&self) -> &str {
        &self.id
    }
    fn project(&self) -> &str {
        &self.project
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn enabled(&self) -> bool {
        self.enabled
    }
    fn destinations(&self) -> &[String] {
        &self.destinations
    }
    fn webhook(&self) -> Option<ConfigWebhook<'_>> {
        self.webhook.as_ref().map(|_| ConfigWebhook::Slo(&self.id))
    }
    fn named(self, project: &str, id: &str) -> Self {
        Self { project: project.to_owned(), id: id.to_owned(), webhook: None, ..self }
    }
    fn measures(&self) -> String {
        json!([self.objective, self.window_days]).to_string()
    }
    fn data(&self, _: &str, condition: Condition, r: Option<&SloReading>) -> Value {
        json!({
            "slo_id": self.id,
            "name": self.name,
            "condition": condition,
            "objective": self.objective,
            "window_days": self.window_days,
            "success_rate": r.and_then(|r| r.success_rate),
            "budget_remaining": r.and_then(|r| r.budget_remaining),
            "burn_fast": r.and_then(|r| r.burn_fast),
            "burn_slow": r.and_then(|r| r.burn_slow),
            "detail": r.map(|r| &r.detail),
        })
    }
    fn detail(r: &SloReading) -> &str {
        &r.detail
    }
}
