//! Notifications: alerts and run events, sent to where a project asked.
//!
//! One sender for all of them. Whatever has something to say calls
//! [`enqueue`] or [`enqueue_url`], which write the notification to the outbox in the
//! store and return; a background job on one replica sends it. A receiver
//! that is down, or a daemon that restarts, delays a notification rather
//! than losing it: a failed attempt is made again on [`RETRY_AFTER`], and
//! when those are spent the delivery is marked dead and stays listed with the
//! reason, where its owner can see it and send it again.
//!
//! A notification is sent at least once. Its `id` is the same on every
//! attempt, so a receiver that must act once can tell a repeat.
//!
//! Nothing secret is written to the outbox. A delivery names a saved
//! destination or a monitor in the configuration file, and its URL and keys
//! are read when it is sent.

pub mod api;
mod channel;
mod reach;

pub use channel::{may_mail, Channel, Destination, Event, Phase, SIGNATURE_HEADER};
pub use reach::{is_public, CustomerClient, Reach};

use crate::error::{ApiError, ApiResult};
use crate::forward::deliver::Outcome;
use crate::sealed::{Sealed, Sealer};
use crate::state::{AppState, ServerConfig};
use futures::StreamExt;
use mcpd_store::{project_documents, Delivery, DeliveryState};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use time::OffsetDateTime;

/// The wait before each attempt after the first. When the last one fails the
/// delivery is dead, about 21 hours after it was written.
pub const RETRY_AFTER: [Duration; 7] = [
    Duration::from_secs(10),
    Duration::from_secs(60),
    Duration::from_secs(5 * 60),
    Duration::from_secs(30 * 60),
    Duration::from_secs(2 * 3600),
    Duration::from_secs(6 * 3600),
    Duration::from_secs(12 * 3600),
];

/// How long a delivery stays listed after it ended.
pub const KEEP_DAYS: i64 = 14;

/// The most deliveries one project may have waiting. A project past it has a
/// receiver that has been down for a long time and something that keeps
/// writing; the rest of the daemon's customers share the outbox with it.
pub const MAX_PENDING: u64 = 1_000;

/// How often the job looks for due deliveries.
const EVERY: Duration = Duration::from_secs(5);

/// How often it deletes the ones that ended long ago.
const PRUNE_EVERY: time::Duration = time::Duration::hours(1);

/// The name of the lease whose holder sends.
pub const JOB: &str = "deliveries";

/// Due deliveries read at once, and requests open at once.
const BATCH: u32 = 64;
const AT_ONCE: usize = 16;

/// The purpose a webhook's signing secret is sealed for.
pub const WEBHOOK_SECRET: &str = "webhook-secret";

/// The longest summary PagerDuty takes.
const PAGERDUTY_SUMMARY_CHARS: usize = 1024;

/// PagerDuty's Events API v2.
const PAGERDUTY_URL: &str = "https://events.pagerduty.com/v2/enqueue";

/// What the daemon keeps for sending.
#[derive(Debug)]
pub struct Outbound {
    /// The client for URLs that customers typed.
    pub client: CustomerClient,
    /// Seals and opens the secrets that projects save.
    pub sealer: Sealer,
    /// Where PagerDuty events go. A field so a test can receive them.
    pub pagerduty_url: String,
    last_prune: Mutex<Option<OffsetDateTime>>,
}

impl Outbound {
    /// Build from the configuration.
    ///
    /// A key that cannot be used was refused by `main.rs` before this, so only
    /// an embedder reaches the fallback, which stores no secrets.
    #[must_use]
    pub fn new(config: &ServerConfig) -> Self {
        Self {
            client: CustomerClient::new(config),
            sealer: Sealer::new(&config.secret_keys).unwrap_or_else(|e| {
                tracing::error!("secrets cannot be stored: {e}");
                Sealer::default()
            }),
            pagerduty_url: PAGERDUTY_URL.to_owned(),
            last_prune: Mutex::new(None),
        }
    }
}

/// Where one delivery goes, as the outbox stores it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Address {
    /// A saved destination, and for email one recipient of it.
    Destination {
        id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        recipient: Option<String>,
    },
    /// A URL a customer gave with the thing that notifies, such as a run.
    Url {
        url: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        secret: Option<Sealed>,
    },
    /// The webhook of a monitor in the configuration file.
    ConfigMonitor { id: String },
    /// The webhook of an objective in the configuration file.
    ConfigSlo { id: String },
}

/// Which webhook in the configuration file a notification goes to.
#[derive(Debug, Clone, Copy)]
pub enum ConfigWebhook<'a> {
    /// The monitor with this id.
    Monitor(&'a str),
    /// The objective with this id.
    Slo(&'a str),
}

/// Queue `event` for one of the project's saved destinations. Returns the ids
/// of the deliveries, one for each recipient of an email destination and one
/// for any other.
///
/// The same event queued twice for one destination is sent once, so a job
/// that repeats its work after a crash does not repeat its alerts.
///
/// # Errors
/// [`ApiError::NotFound`] when the project has no such destination,
/// [`ApiError::Conflict`] when it has [`MAX_PENDING`] deliveries waiting, or a
/// storage error.
pub async fn enqueue(
    state: &AppState,
    project: &str,
    destination_id: &str,
    event: &Event,
) -> ApiResult<Vec<String>> {
    enqueue_at(state, project, destination_id, event, OffsetDateTime::now_utc()).await
}

async fn enqueue_at(
    state: &AppState,
    project: &str,
    destination_id: &str,
    event: &Event,
    due: OffsetDateTime,
) -> ApiResult<Vec<String>> {
    let saved =
        project_documents::get::<Destination, _>(state.store.as_ref(), project, destination_id)
            .await?
            .ok_or_else(|| {
                ApiError::NotFound(format!(
                    "no destination {destination_id:?} in project {project:?}"
                ))
            })?;
    let recipients: Vec<Option<String>> = match saved.body.channel {
        Channel::Email { to } => to.into_iter().map(Some).collect(),
        _ => vec![None],
    };
    let mut ids = Vec::with_capacity(recipients.len());
    for recipient in recipients {
        let address = Address::Destination { id: destination_id.to_owned(), recipient };
        ids.push(write(state, project, &address, event, due).await?);
    }
    Ok(ids)
}

/// Send `event` to a saved destination now, once, and answer with what became
/// of it. For a person who is waiting to see.
///
/// The rows are queued as due a minute from now, so the background job does
/// not send them as well while the attempts here are under way. A failed one
/// is not tried again: a test that arrives an hour later tells nobody
/// anything.
///
/// # Errors
/// As [`enqueue`].
pub async fn send_now(
    state: &AppState,
    project: &str,
    destination_id: &str,
    event: &Event,
) -> ApiResult<Vec<Delivery>> {
    let later = OffsetDateTime::now_utc() + time::Duration::minutes(1);
    let ids = enqueue_at(state, project, destination_id, event, later).await?;
    let mut out = Vec::with_capacity(ids.len());
    for id in ids {
        let Some(mut d) = state.store.get_delivery(project, &id).await? else { continue };
        d.attempts = u32::try_from(RETRY_AFTER.len()).unwrap_or(u32::MAX);
        attempt(state, d, OffsetDateTime::now_utc()).await;
        if let Some(mut done) = state.store.get_delivery(project, &id).await? {
            done.attempts = 1;
            state.store.update_delivery(&done).await?;
            out.push(done);
        }
    }
    Ok(out)
}

/// Queue `event` for a URL a customer gave. `secret` signs it, sealed for
/// [`WEBHOOK_SECRET`]. Check the URL with [`CustomerClient::check`] when it is
/// saved.
///
/// # Errors
/// As [`enqueue`].
pub async fn enqueue_url(
    state: &AppState,
    project: &str,
    url: &str,
    secret: Option<Sealed>,
    event: &Event,
) -> ApiResult<String> {
    let now = OffsetDateTime::now_utc();
    write(state, project, &Address::Url { url: url.to_owned(), secret }, event, now).await
}

/// Queue `event` for a webhook in the configuration file.
///
/// # Errors
/// As [`enqueue`].
pub async fn enqueue_config(
    state: &AppState,
    project: &str,
    webhook: ConfigWebhook<'_>,
    event: &Event,
) -> ApiResult<String> {
    let address = match webhook {
        ConfigWebhook::Monitor(id) => Address::ConfigMonitor { id: id.to_owned() },
        ConfigWebhook::Slo(id) => Address::ConfigSlo { id: id.to_owned() },
    };
    write(state, project, &address, event, OffsetDateTime::now_utc()).await
}

async fn write(
    state: &AppState,
    project: &str,
    address: &Address,
    event: &Event,
    due: OffsetDateTime,
) -> ApiResult<String> {
    let json = |v: serde_json::Result<Value>| v.map_err(|e| ApiError::Internal(e.to_string()));
    let address_json = json(serde_json::to_value(address))?;
    // From the event and the receiver, so a repeat of either finds the first.
    // A sealed secret has a fresh nonce each time and is left out of it.
    let receiver = match address {
        Address::Url { url, .. } => url.clone(),
        _ => address_json.to_string(),
    };
    let digest = Sha256::new().chain_update(&event.id).chain_update([0]).chain_update(receiver);
    let id = hex::encode(&digest.finalize()[..16]);

    if state.store.pending_deliveries(project).await? >= MAX_PENDING {
        return Err(ApiError::Conflict(format!(
            "project {project:?} has {MAX_PENDING} notifications waiting to be sent, which is the \
             most one project may have; fix or delete the destination that does not answer"
        )));
    }
    let now = OffsetDateTime::now_utc();
    state
        .store
        .enqueue_delivery(&Delivery {
            project: project.to_owned(),
            id: id.clone(),
            destination_id: match address {
                Address::Destination { id, .. } => Some(id.clone()),
                _ => None,
            },
            address: address_json,
            event: json(serde_json::to_value(event))?,
            state: DeliveryState::Pending,
            attempts: 0,
            next_attempt_at: due,
            last_error: None,
            created_at: now,
            updated_at: now,
        })
        .await?;
    Ok(id)
}

/// Send what is due on a timer, for the life of the process, on one replica.
pub fn spawn(state: Arc<AppState>) {
    let duty = Arc::new(crate::lease::Duty::new(JOB, crate::lease::ttl_for(EVERY)));
    let looped = Arc::clone(&state);
    crate::lease::spawn_leased(&state, duty, EVERY, crate::FirstPass::AtStart, move |granted| {
        let state = Arc::clone(&looped);
        async move {
            if granted.is_some() {
                send_due(&state, OffsetDateTime::now_utc()).await;
                prune(&state, OffsetDateTime::now_utc()).await;
            }
        }
    });
}

/// Attempt every delivery that is due at `now`. Returns how many attempts
/// were made.
pub async fn send_due(state: &AppState, now: OffsetDateTime) -> usize {
    let mut made = 0;
    while !state.shutdown.is_cancelled() {
        let due = match state.store.due_deliveries(now, BATCH).await {
            Ok(due) => due,
            Err(e) => {
                tracing::error!("the outbox could not be read; it is tried again shortly: {e}");
                return made;
            }
        };
        if due.is_empty() {
            return made;
        }
        let results: Vec<bool> = futures::stream::iter(due)
            .map(|d| attempt(state, d, now))
            .buffer_unordered(AT_ONCE)
            .collect()
            .await;
        made += results.len();
        // A row whose attempt was not recorded is still due. Reading it again
        // now would send it again and again for as long as the store refuses.
        if results.contains(&false) {
            return made;
        }
    }
    made
}

/// One attempt, recorded. `false` when it could not be recorded.
async fn attempt(state: &AppState, mut d: Delivery, now: OffsetDateTime) -> bool {
    let outcome = send(state, &d).await;
    d.attempts = d.attempts.saturating_add(1);
    d.updated_at = OffsetDateTime::now_utc().max(d.updated_at + time::Duration::nanoseconds(1));
    let wait = RETRY_AFTER.get(d.attempts as usize - 1).copied();
    match (outcome, wait) {
        (Outcome::Delivered, _) => {
            d.state = DeliveryState::Delivered;
            d.last_error = None;
            state.metrics.deliveries_sent.fetch_add(1, Ordering::Relaxed);
        }
        (Outcome::Retry { why, after }, Some(wait)) => {
            // Up to a tenth more, so receivers that failed together are not
            // all asked again together.
            let wait = wait.max(after.unwrap_or_default());
            d.next_attempt_at = now + wait + wait.mul_f64(rand::random::<f64>() / 10.0);
            d.last_error = Some(why);
        }
        (Outcome::Retry { why, .. } | Outcome::Refused { why }, _) => {
            tracing::warn!(project = %d.project, delivery = %d.id, attempts = d.attempts,
                "gave up on a notification: {why}");
            d.state = DeliveryState::Dead;
            d.last_error = Some(why);
            state.metrics.deliveries_dead.fetch_add(1, Ordering::Relaxed);
        }
    }
    if let Err(e) = state.store.update_delivery(&d).await {
        tracing::error!(project = %d.project, delivery = %d.id,
            "an attempt to send a notification could not be recorded: {e}");
        return false;
    }
    true
}

/// Resolve the address and make the request.
async fn send(state: &AppState, d: &Delivery) -> Outcome {
    let refused = |why: String| Outcome::Refused { why };
    let Ok(event) = serde_json::from_value::<Event>(d.event.clone()) else {
        return refused("this version of mcpd cannot read the notification".to_owned());
    };
    let Ok(address) = serde_json::from_value::<Address>(d.address.clone()) else {
        return refused("this version of mcpd cannot read the address".to_owned());
    };
    let open = |purpose: &str, s: &Sealed| {
        state.notifications.sealer.open(&d.project, purpose, s).map_err(|e| e.to_string())
    };
    match address {
        Address::Destination { id, recipient } => {
            let found =
                project_documents::get::<Destination, _>(state.store.as_ref(), &d.project, &id)
                    .await;
            let destination = match found {
                Ok(Some(s)) => s.body,
                Ok(None) => return refused("the destination was deleted".to_owned()),
                Err(e) => return Outcome::Retry { why: e.to_string(), after: None },
            };
            destination.channel.send(state, d, &event, recipient.as_deref()).await
        }
        Address::Url { url, secret } => {
            let secret = match secret.as_ref().map(|s| open(WEBHOOK_SECRET, s)).transpose() {
                Ok(s) => s,
                Err(why) => return refused(why),
            };
            match state.notifications.client.open(&url) {
                Ok(client) => channel::webhook(client, &url, secret.as_deref(), d, &event).await,
                Err(why) => refused(why),
            }
        }
        // The operator wrote these URLs, so they may point anywhere.
        Address::ConfigMonitor { id } => {
            let m = state.config.monitors.iter().find(|m| m.id == id);
            config_webhook(state, m.and_then(|m| m.webhook.as_deref()), d, &event).await
        }
        Address::ConfigSlo { id } => {
            let s = state.config.slos.iter().find(|s| s.id == id);
            config_webhook(state, s.and_then(|s| s.webhook.as_deref()), d, &event).await
        }
    }
}

async fn config_webhook(
    state: &AppState,
    url: Option<&str>,
    d: &Delivery,
    event: &Event,
) -> Outcome {
    match url {
        Some(url) => channel::webhook(&state.outbound, url, None, d, event).await,
        None => Outcome::Refused {
            why: "the webhook is no longer in the configuration file".to_owned(),
        },
    }
}

/// Delete the deliveries that ended [`KEEP_DAYS`] ago, at most once an hour.
async fn prune(state: &AppState, now: OffsetDateTime) {
    {
        let Ok(mut last) = state.notifications.last_prune.lock() else { return };
        if last.is_some_and(|at| now - at < PRUNE_EVERY) {
            return;
        }
        *last = Some(now);
    }
    match state.store.prune_deliveries(now - time::Duration::days(KEEP_DAYS)).await {
        Ok(0) => {}
        Ok(n) => tracing::info!("deleted {n} old notifications from the outbox"),
        Err(e) => tracing::warn!("old notifications could not be deleted: {e}"),
    }
}
