//! Telling somebody when a run ends: what a request may ask for, how it is
//! kept, and the pass that hands each ended run to the outbox.
//!
//! The binding text is section 5.5 of `internal/run-contract-v1.md`. The run
//! store marks a run as due in the transaction that ends it and knows nothing
//! else about it. Delivery is [`crate::outbound`].

use crate::error::{ApiError, ApiResult};
use crate::outbound::{self, Destination, Event, Phase};
use crate::query::webhook_host;
use crate::sealed::Sealed;
use crate::state::AppState;
use mcpd_core as wire;
use mcpd_runs::{Run, RunStatus, RunStore};
use mcpd_store::project_documents;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use time::{Duration, OffsetDateTime};

/// How many ended runs one pass hands over. The next pass is a second away.
const BATCH: usize = 64;

/// How long a notice waits when the outbox did not take it.
const AGAIN_AFTER: Duration = Duration::minutes(1);

/// Whom to tell, as a run's row holds it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct OnEnd {
    to: Receiver,
    /// Only these endings. Empty means every one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    statuses: Vec<wire::RunStatus>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Receiver {
    Destination(String),
    Url {
        url: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        secret: Option<Sealed>,
    },
}

fn bad(field: &str, message: impl Into<String>) -> ApiError {
    ApiError::BadParam { field: format!("on_end.{field}"), message: message.into() }
}

/// What a start may name: a saved destination, or a URL with its secret.
pub(crate) async fn read(state: &AppState, project: &str, req: wire::OnEnd) -> ApiResult<Value> {
    let given = |s: Option<String>| s.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty());
    let to = match (given(req.destination_id), given(req.url)) {
        (Some(id), None) => {
            if req.secret.is_some() {
                return Err(bad("secret", "goes with url; a destination has its own"));
            }
            let found =
                project_documents::get::<Destination, _>(state.store.as_ref(), project, &id);
            if found.await?.is_none() {
                return Err(bad(
                    "destination_id",
                    format!("no destination {id:?} in this project"),
                ));
            }
            Receiver::Destination(id)
        }
        (None, Some(url)) => {
            state.notifications.client.check("on_end.url", &url).await?;
            let secret = given(req.secret)
                .map(|s| outbound::api::signing_secret(state, project, "on_end.secret", &s))
                .transpose()?;
            Receiver::Url { url, secret }
        }
        (Some(_), Some(_)) => return Err(bad("url", "give destination_id or url, not both")),
        (None, None) => return Err(bad("destination_id", "give destination_id or url")),
    };
    let statuses = req.statuses.unwrap_or_default();
    if statuses.contains(&wire::RunStatus::Running) {
        return Err(bad("statuses", "running is not a way to end"));
    }
    serde_json::to_value(OnEnd { to, statuses }).map_err(|e| ApiError::Internal(e.to_string()))
}

/// What a schedule may name: a saved destination and nothing else.
pub(crate) async fn read_for_schedule(
    state: &AppState,
    project: &str,
    req: wire::OnEnd,
) -> ApiResult<Value> {
    if req.url.is_some() || req.secret.is_some() {
        return Err(bad("url", "a schedule names a saved destination; save the URL as one first"));
    }
    read(state, project, req).await
}

/// A stored one as it may be shown. The URL and the secret stay here.
pub(crate) fn shown(stored: Option<&Value>) -> Option<wire::OnEndTarget> {
    let held = OnEnd::deserialize(stored?).ok()?;
    let (destination_id, host, signed) = match held.to {
        Receiver::Destination(id) => (Some(id), None, false),
        Receiver::Url { url, secret } => (None, webhook_host(Some(&url)), secret.is_some()),
    };
    Some(wire::OnEndTarget { destination_id, host, signed, statuses: held.statuses })
}

/// What the receiver is told. Which run and how it ended, never what it was
/// given or what it answered.
fn event(state: &AppState, run: &Run) -> Event {
    let status = run.status.as_str();
    let outcome = match run.status {
        RunStatus::TimedOut => "timed out",
        RunStatus::Cancelled => "was cancelled",
        RunStatus::Running | RunStatus::Succeeded | RunStatus::Failed => status,
    };
    let public_url = state.config.account_settings.public_url.as_deref();
    Event {
        id: format!("run:{}", run.run_id),
        kind: format!("run.{status}"),
        at: run.updated_at,
        summary: format!("{} {outcome} ({})", run.definition_id, run.run_id),
        detail: run.error.clone(),
        link: public_url.map(|u| {
            format!("{}/app?screen=workflows&run={}", u.trim_end_matches('/'), run.run_id)
        }),
        subject: format!("run:{}", run.run_id),
        phase: match run.status {
            RunStatus::Failed | RunStatus::TimedOut => Phase::Open,
            RunStatus::Running | RunStatus::Succeeded | RunStatus::Cancelled => Phase::Closed,
        },
        data: json!({
            "run_id": run.run_id,
            "status": status,
            "definition_id": run.definition_id,
            "definition_version": run.definition_version,
            "trace_id": run.trace_id,
            "idempotency_key": run.idempotency_key,
            "schedule_id": run.schedule_id,
            "rerun_of": run.rerun_of,
            "error": run.error,
            "cost_usd": run.cost_usd,
            "started_at": rfc3339(run.created_at),
            "ended_at": rfc3339(run.updated_at),
        }),
    }
}

fn rfc3339(at: OffsetDateTime) -> String {
    at.format(&time::format_description::well_known::Rfc3339).unwrap_or_default()
}

/// Hand every run that is due to the outbox. Every replica runs this pass: the
/// outbox takes one event once for each receiver, so a run handed over twice is
/// told once.
pub(crate) async fn tell(state: &AppState, store: &dyn RunStore, now: OffsetDateTime) {
    let due = match store.runs_to_notify(BATCH, now).await {
        Ok(due) => due,
        Err(e) => {
            tracing::error!(error = %e, "the ended runs to tell about could not be read");
            return;
        }
    };
    for run in due {
        let again = match hand_over(state, &run).await {
            Ok(()) => None,
            // Nothing a later pass could do better.
            Err(ApiError::NotFound(why) | ApiError::BadRequest(why)) => {
                tracing::warn!(run_id = %run.run_id, "nobody was told that a run ended: {why}");
                None
            }
            Err(e) => {
                tracing::warn!(run_id = %run.run_id, error = %e, "a notice waits for the outbox");
                Some(now + AGAIN_AFTER)
            }
        };
        if let Err(e) = store.settle_notice(&run.run_id, again).await {
            tracing::error!(run_id = %run.run_id, error = %e, "a notice could not be settled");
        }
    }
}

async fn hand_over(state: &AppState, run: &Run) -> ApiResult<()> {
    let held = run.on_end.as_ref().and_then(|v| OnEnd::deserialize(v).ok()).ok_or_else(|| {
        ApiError::BadRequest("this version of mcpd cannot read whom to tell".to_owned())
    })?;
    if !held.statuses.is_empty() && !held.statuses.iter().any(|s| s.as_str() == run.status.as_str())
    {
        return Ok(());
    }
    let event = event(state, run);
    match held.to {
        Receiver::Destination(id) => {
            outbound::enqueue(state, &run.project, &id, &event).await.map(drop)
        }
        Receiver::Url { url, secret } => {
            outbound::enqueue_url(state, &run.project, &url, secret, &event).await.map(drop)
        }
    }
}
