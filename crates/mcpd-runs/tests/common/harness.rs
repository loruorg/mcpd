//! The clock, the documents and the calls the contract suites share.

use super::TestStore;
use mcpd_runs::model::{
    AttemptStatus, DefinitionKind, Delivery, InboundEvent, RunEventKind, StepErrorClass, TimerKind,
};
use mcpd_runs::store::{
    DefinitionDocument, RunConfig, Signal, StartRun, StepCompletion, StepError,
};
use serde_json::{json, Value};
use std::collections::HashSet;
use time::{Duration, OffsetDateTime};

pub fn t0() -> OffsetDateTime {
    OffsetDateTime::from_unix_timestamp(1_700_000_000).expect("a valid instant")
}

pub fn at(seconds: i64) -> OffsetDateTime {
    t0() + Duration::seconds(seconds)
}

pub fn done(output: Value) -> StepCompletion {
    StepCompletion { output: Some(output), ..Default::default() }
}

pub fn failure(class: StepErrorClass, message: &str) -> StepError {
    StepError { class, message: message.into(), details: None, retry_after_ms: None }
}

pub fn event(id: &str, key: &str) -> InboundEvent {
    InboundEvent {
        project: "shop".into(),
        event: "approved".into(),
        correlation_key: key.into(),
        event_id: id.into(),
        id_is_derived: false,
        payload: Some(json!({ "by": "ops" })),
    }
}

pub fn derived(key: &str, payload: Value) -> InboundEvent {
    InboundEvent {
        project: "shop".into(),
        event: "approved".into(),
        correlation_key: key.into(),
        event_id: InboundEvent::derived_id("shop", "approved", key, Some(&payload)),
        id_is_derived: true,
        payload: Some(payload),
    }
}

pub struct Harness {
    pub store: TestStore,
}

impl Harness {
    pub async fn open() -> Self {
        Self::with_config(RunConfig::default()).await
    }

    pub async fn with_config(config: RunConfig) -> Self {
        Self { store: TestStore::open(config).await }
    }

    pub fn document(id: &str, version: Option<u32>, body: Value) -> DefinitionDocument {
        DefinitionDocument {
            project: "shop".into(),
            id: id.into(),
            kind: DefinitionKind::Workflow,
            version,
            body,
        }
    }

    pub async fn define(&self, id: &str, body: Value) {
        self.store.put_definition(Self::document(id, Some(1), body)).await.expect("put definition");
    }

    pub async fn start(&self, id: &str, input: Value) -> String {
        self.start_at(id, input, t0()).await
    }

    pub async fn start_at(&self, id: &str, input: Value, now: OffsetDateTime) -> String {
        self.store
            .start_run(
                StartRun {
                    project: "shop".into(),
                    definition_id: id.into(),
                    definition_version: None,
                    input: Some(input),
                    correlation: Some(json!({ "session_id": "sess_1", "user_id": "u_7" })),
                    idempotency_key: None,
                    ..Default::default()
                },
                now,
            )
            .await
            .expect("start run")
            .run_id
    }

    /// One lease from one run, and the whole answer when there is none.
    pub async fn claim_one(&self, run_id: &str, now: OffsetDateTime) -> mcpd_runs::model::Lease {
        let mut leases =
            self.store.claim("shop", "worker-1", 1, Some(run_id), now).await.expect("claim");
        assert_eq!(leases.len(), 1, "expected one lease for run {run_id}");
        leases.remove(0)
    }

    pub async fn claim_all(
        &self,
        run_id: &str,
        now: OffsetDateTime,
    ) -> Vec<mcpd_runs::model::Lease> {
        self.store.claim("shop", "worker-1", 20, Some(run_id), now).await.expect("claim")
    }

    pub async fn run(&self, run_id: &str) -> mcpd_runs::model::Run {
        self.store.get_run(run_id).await.expect("run")
    }

    pub async fn attempt(&self, run_id: &str, step_key: &str, n: i64) -> mcpd_runs::model::Attempt {
        self.store
            .attempts(run_id)
            .await
            .expect("attempts")
            .into_iter()
            .find(|a| a.step_key == step_key && a.attempt == n)
            .unwrap_or_else(|| panic!("no attempt {n} of {step_key}"))
    }

    pub async fn pending(&self, run_id: &str) -> HashSet<String> {
        self.store
            .attempts(run_id)
            .await
            .expect("attempts")
            .into_iter()
            .filter(|a| a.status == AttemptStatus::Pending)
            .map(|a| a.step_key)
            .collect()
    }

    pub async fn event_kinds(&self, run_id: &str) -> Vec<RunEventKind> {
        self.store
            .events(run_id, -1, 1000)
            .await
            .expect("events")
            .events
            .into_iter()
            .map(|e| e.kind)
            .collect()
    }

    pub async fn timer_kinds(&self, run_id: &str) -> HashSet<TimerKind> {
        self.store.timers(run_id).await.expect("timers").into_iter().map(|t| t.kind).collect()
    }

    /// Answer one run's wait on `event`.
    pub async fn signal(
        &self,
        run_id: &str,
        event: &str,
        payload: Option<Value>,
        now: OffsetDateTime,
    ) -> mcpd_runs::Result<Delivery> {
        let signal =
            Signal { run_id: run_id.into(), event: event.into(), payload, ..Default::default() };
        self.store.signal(signal, now).await
    }

    /// Claim the run's one runnable step and finish it.
    pub async fn finish_one(&self, run_id: &str, output: Value, now: OffsetDateTime) {
        let lease = self.claim_one(run_id, now).await;
        self.store.started(&lease.lease_id, now).await.expect("started");
        self.store.complete_step(&lease.lease_id, done(output), now).await.expect("complete");
    }
}
