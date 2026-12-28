//! Destinations and deliveries over HTTP.

use super::{Channel, Destination, Event, Phase, WEBHOOK_SECRET};
use crate::auth::{authorize, authorize_project, principal, Grant, Scope};
use crate::error::{ApiError, ApiResult};
use crate::monitor::{Monitor, Slo};
use crate::query::{audited, webhook_host, Peer};
use crate::runs::select_project;
use crate::sealed::Sealed;
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::Json;
use mcpd_core::{DeleteResult, DestinationChannel, PutDestinationRequest};
use mcpd_store::project_documents::{self, Expected, Saved};
use mcpd_store::{Delivery, DeliveryQuery, DeliveryState};
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;
use time::{Duration, OffsetDateTime};

/// Most destinations one project may store.
pub const MAX_DESTINATIONS: usize = 50;
/// Most recipients of one email destination.
const MAX_RECIPIENTS: usize = 20;
/// The shortest signing secret taken, in characters.
const MIN_SECRET_CHARS: usize = 16;
/// The longest secret taken, in bytes.
const MAX_SECRET_BYTES: usize = 1024;
const MAX_NAME_CHARS: usize = 200;

/// The query every route here takes.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DestinationQuery {
    project: Option<String>,
}

/// The query the delivery list takes.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeliveriesQuery {
    project: Option<String>,
    state: Option<mcpd_core::DeliveryState>,
    destination_id: Option<String>,
    limit: Option<u32>,
}

fn bad(field: &str, message: impl Into<String>) -> ApiError {
    ApiError::BadParam { field: field.to_owned(), message: message.into() }
}

fn shown(d: &Saved<Destination>) -> mcpd_core::Destination {
    let (kind, host, signed, to) = match &d.body.channel {
        Channel::Webhook { url, secret } => {
            (DestinationChannel::Webhook, webhook_host(Some(url)), secret.is_some(), Vec::new())
        }
        Channel::Slack { .. } => (DestinationChannel::Slack, None, false, Vec::new()),
        Channel::Pagerduty { .. } => (DestinationChannel::Pagerduty, None, false, Vec::new()),
        Channel::Email { to } => (DestinationChannel::Email, None, false, to.clone()),
    };
    mcpd_core::Destination {
        id: d.id.clone(),
        project: d.project.clone(),
        name: d.body.name.clone(),
        channel: kind,
        host,
        signed,
        to,
        version: d.version,
        created_at: d.created_at,
        updated_at: d.updated_at,
    }
}

fn shown_delivery(d: Delivery) -> mcpd_core::Delivery {
    let text = |k: &str| d.event.get(k).and_then(|v| v.as_str()).unwrap_or_default().to_owned();
    mcpd_core::Delivery {
        event: text("type"),
        summary: text("summary"),
        state: match d.state {
            DeliveryState::Pending => mcpd_core::DeliveryState::Pending,
            DeliveryState::Delivered => mcpd_core::DeliveryState::Delivered,
            DeliveryState::Dead => mcpd_core::DeliveryState::Dead,
        },
        next_attempt_at: (d.state == DeliveryState::Pending).then_some(d.next_attempt_at),
        id: d.id,
        project: d.project,
        destination_id: d.destination_id,
        attempts: d.attempts,
        last_error: d.last_error,
        created_at: d.created_at,
        updated_at: d.updated_at,
    }
}

/// Check and seal a secret. Trimmed, because one is usually pasted.
fn seal(
    state: &AppState,
    project: &str,
    field: &str,
    purpose: &str,
    raw: &str,
) -> ApiResult<Sealed> {
    let raw = raw.trim();
    if raw.is_empty() || raw.len() > MAX_SECRET_BYTES {
        return Err(bad(field, format!("must be 1 to {MAX_SECRET_BYTES} bytes")));
    }
    state
        .notifications
        .sealer
        .seal(project, purpose, raw)
        .map_err(|e| ApiError::Conflict(e.to_string()))
}

/// Check and seal the secret that signs what is posted to a URL.
pub(crate) fn signing_secret(
    state: &AppState,
    project: &str,
    field: &str,
    raw: &str,
) -> ApiResult<Sealed> {
    if raw.trim().chars().count() < MIN_SECRET_CHARS {
        return Err(bad(field, format!("use {MIN_SECRET_CHARS} characters or more")));
    }
    seal(state, project, field, WEBHOOK_SECRET, raw)
}

/// Read a request into a channel. `held` is what a change replaces, and gives
/// back each secret the request leaves out.
async fn channel_of(
    state: &AppState,
    project: &str,
    r: &PutDestinationRequest,
    held: Option<&Channel>,
) -> ApiResult<Channel> {
    let missing =
        |field: &str| bad(field, format!("a {} destination needs it", r.channel.as_str()));
    let checked = |raw: &str| {
        let raw = raw.trim().to_owned();
        async move { state.notifications.client.check("url", &raw).await.map(|()| raw) }
    };
    for (field, given, takes) in [
        ("url", r.url.is_some(), &[DestinationChannel::Webhook, DestinationChannel::Slack][..]),
        ("secret", r.secret.is_some(), &[DestinationChannel::Webhook][..]),
        ("routing_key", r.routing_key.is_some(), &[DestinationChannel::Pagerduty][..]),
        ("to", r.to.is_some(), &[DestinationChannel::Email][..]),
    ] {
        if given && !takes.contains(&r.channel) {
            return Err(bad(
                field,
                format!("a {} destination does not take it", r.channel.as_str()),
            ));
        }
    }
    Ok(match (r.channel, held) {
        (DestinationChannel::Webhook, held) => {
            let (old_url, old_secret) = match held {
                Some(Channel::Webhook { url, secret }) => (Some(url.clone()), secret.clone()),
                _ => (None, None),
            };
            let url = match &r.url {
                Some(u) => checked(u).await?,
                None => old_url.ok_or_else(|| missing("url"))?,
            };
            let secret = match r.secret.as_deref().map(str::trim) {
                None => old_secret,
                Some("") => None,
                Some(s) => Some(signing_secret(state, project, "secret", s)?),
            };
            Channel::Webhook { url, secret }
        }
        (DestinationChannel::Slack, held) => match (&r.url, held) {
            (Some(u), _) => {
                let u = checked(u).await?;
                Channel::Slack { url: seal(state, project, "url", Channel::SLACK_URL, &u)? }
            }
            (None, Some(Channel::Slack { url })) => Channel::Slack { url: url.clone() },
            (None, _) => return Err(missing("url")),
        },
        (DestinationChannel::Pagerduty, held) => match (&r.routing_key, held) {
            (Some(k), _) => Channel::Pagerduty {
                routing_key: seal(state, project, "routing_key", Channel::ROUTING_KEY, k)?,
            },
            (None, Some(Channel::Pagerduty { routing_key })) => {
                Channel::Pagerduty { routing_key: routing_key.clone() }
            }
            (None, _) => return Err(missing("routing_key")),
        },
        (DestinationChannel::Email, held) => match (&r.to, held) {
            (Some(to), _) => Channel::Email { to: recipients(state, project, to).await? },
            (None, Some(Channel::Email { to })) => Channel::Email { to: to.clone() },
            (None, _) => return Err(missing("to")),
        },
    })
}

async fn recipients(state: &AppState, project: &str, to: &[String]) -> ApiResult<Vec<String>> {
    if !state.account_runtime.mailer.can_send() {
        return Err(ApiError::Conflict(
            "this daemon has no mail server, so it cannot send alerts by email".to_owned(),
        ));
    }
    let mut out: Vec<String> = to.iter().map(|t| t.trim().to_ascii_lowercase()).collect();
    out.sort();
    out.dedup();
    if out.is_empty() || out.len() > MAX_RECIPIENTS {
        return Err(bad("to", format!("name 1 to {MAX_RECIPIENTS} recipients")));
    }
    for t in &out {
        if t.parse::<lettre::Address>().is_err() {
            return Err(bad("to", format!("{t:?} is not an email address")));
        }
        if !super::may_mail(state, project, t).await.map_err(ApiError::Internal)? {
            return Err(bad("to", format!("{t} is not a member who can read this project")));
        }
    }
    Ok(out)
}

fn name_of(raw: &str) -> ApiResult<String> {
    let n = raw.trim();
    if n.is_empty() || n.chars().count() > MAX_NAME_CHARS || n.chars().any(char::is_control) {
        return Err(bad(
            "name",
            format!("a name is 1 to {MAX_NAME_CHARS} characters with no control characters"),
        ));
    }
    Ok(n.to_owned())
}

/// Authorise a change to where a project's alerts go, and record it: what is
/// sent there leaves the daemon.
async fn admin(
    state: &AppState,
    headers: &HeaderMap,
    peer: Peer,
    (grant, asked): (Grant, Option<&str>),
    action: &str,
    id: Option<&str>,
) -> ApiResult<String> {
    let project = select_project(state, &grant, asked)?;
    let decision = authorize_project(state, headers, Scope::Admin, &project);
    audited(state, headers, peer.0, decision, action, &project, id).await?;
    Ok(project)
}

async fn found(state: &AppState, project: &str, id: &str) -> ApiResult<Saved<Destination>> {
    project_documents::get::<Destination, _>(state.store.as_ref(), project, id)
        .await?
        .ok_or_else(|| ApiError::NotFound(format!("no destination {id:?} in project {project:?}")))
}

/// `GET /v1/api/destinations`
pub async fn list_destinations(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<DestinationQuery>,
) -> ApiResult<Json<Vec<mcpd_core::Destination>>> {
    let grant = authorize(&state, &headers, Scope::Read)?;
    let project = select_project(&state, &grant, q.project.as_deref())?;
    let mut held =
        project_documents::list::<Destination, _>(state.store.as_ref(), &project).await?;
    held.sort_by(|a, b| a.body.name.cmp(&b.body.name));
    Ok(Json(held.iter().map(shown).collect()))
}

/// `POST /v1/api/destinations`
pub async fn create_destination(
    State(state): State<Arc<AppState>>,
    peer: Peer,
    headers: HeaderMap,
    Query(q): Query<DestinationQuery>,
    Json(req): Json<PutDestinationRequest>,
) -> ApiResult<Json<mcpd_core::Destination>> {
    let id = format!("dst_{}", &mcpd_core::ids::new_trace_id()[..16]);
    let who = (authorize(&state, &headers, Scope::Admin)?, q.project.as_deref());
    let project = admin(&state, &headers, peer, who, "create_destination", Some(&id)).await?;
    let store = state.store.as_ref();
    let held = project_documents::list::<Destination, _>(store, &project).await?;
    if held.len() >= MAX_DESTINATIONS {
        return Err(ApiError::Conflict(format!(
            "project {project:?} has {MAX_DESTINATIONS} destinations, which is the most it may \
             store"
        )));
    }
    let d = Destination {
        name: name_of(&req.name)?,
        channel: channel_of(&state, &project, &req, None).await?,
    };
    let by = principal(&headers);
    let s = project_documents::put(store, &project, &id, &d, Expected::Absent, Some(&by)).await?;
    Ok(Json(shown(&s)))
}

/// `PUT /v1/api/destinations/{id}`
pub async fn update_destination(
    State(state): State<Arc<AppState>>,
    peer: Peer,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<DestinationQuery>,
    Json(req): Json<PutDestinationRequest>,
) -> ApiResult<Json<mcpd_core::Destination>> {
    let who = (authorize(&state, &headers, Scope::Admin)?, q.project.as_deref());
    let project = admin(&state, &headers, peer, who, "update_destination", Some(&id)).await?;
    let held = found(&state, &project, &id).await?;
    let version = req.version.ok_or_else(|| {
        bad("version", "a change names the version it replaces, from the answer that was read")
    })?;
    if shown(&held).channel != req.channel {
        return Err(bad("channel", "a destination keeps its channel; create another one"));
    }
    let d = Destination {
        name: name_of(&req.name)?,
        channel: channel_of(&state, &project, &req, Some(&held.body.channel)).await?,
    };
    let by = principal(&headers);
    let expected = Expected::Version(version);
    let store = state.store.as_ref();
    let s = project_documents::put(store, &project, &id, &d, expected, Some(&by)).await?;
    Ok(Json(shown(&s)))
}

/// `DELETE /v1/api/destinations/{id}`
pub async fn delete_destination(
    State(state): State<Arc<AppState>>,
    peer: Peer,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<DestinationQuery>,
) -> ApiResult<Json<DeleteResult>> {
    let who = (authorize(&state, &headers, Scope::Admin)?, q.project.as_deref());
    let project = admin(&state, &headers, peer, who, "delete_destination", Some(&id)).await?;
    found(&state, &project, &id).await?;
    let store = state.store.as_ref();
    let monitors = project_documents::list::<Monitor, _>(store, &project).await?;
    let slos = project_documents::list::<Slo, _>(store, &project).await?;
    let names = monitors.iter().filter(|m| m.body.destinations.contains(&id)).map(|m| &m.body.name);
    let users: Vec<&String> = names
        .chain(slos.iter().filter(|s| s.body.destinations.contains(&id)).map(|s| &s.body.name))
        .collect();
    if let Some(first) = users.first() {
        return Err(ApiError::Conflict(format!(
            "{first:?}{} still sends here; take the destination off it first",
            if users.len() > 1 { format!(" and {} more", users.len() - 1) } else { String::new() }
        )));
    }
    let deleted = project_documents::delete::<Destination, _>(store, &project, &id).await?;
    Ok(Json(DeleteResult { deleted: u32::from(deleted) }))
}

/// `POST /v1/api/destinations/{id}/test`
pub async fn test_destination(
    State(state): State<Arc<AppState>>,
    peer: Peer,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<DestinationQuery>,
) -> ApiResult<Json<Vec<mcpd_core::Delivery>>> {
    let who = (authorize(&state, &headers, Scope::Admin)?, q.project.as_deref());
    let project = admin(&state, &headers, peer, who, "test_destination", Some(&id)).await?;
    let d = found(&state, &project, &id).await?;
    let now = OffsetDateTime::now_utc();
    let test = mcpd_core::ids::new_trace_id();
    let event = Event {
        id: format!("test:{test}"),
        kind: "test".to_owned(),
        at: now,
        summary: format!("Test from mcpd: alerts for {project} reach {}", d.body.name),
        detail: None,
        link: None,
        // An incident of its own, closed as it is opened, so a test pages
        // nobody and leaves nothing standing.
        subject: format!("test:{test}"),
        phase: Phase::Closed,
        data: json!({ "test": true }),
    };
    let sent = super::send_now(&state, &project, &id, &event).await?;
    Ok(Json(sent.into_iter().map(shown_delivery).collect()))
}

/// `GET /v1/api/deliveries`
pub async fn list_deliveries(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<DeliveriesQuery>,
) -> ApiResult<Json<Vec<mcpd_core::Delivery>>> {
    let grant = authorize(&state, &headers, Scope::Read)?;
    let project = select_project(&state, &grant, q.project.as_deref())?;
    let limit = q.limit.unwrap_or(100);
    if !(1..=500).contains(&limit) {
        return Err(bad("limit", format!("must be between 1 and 500, got {limit}")));
    }
    let listed = state
        .store
        .list_deliveries(&DeliveryQuery {
            project,
            state: q.state.and_then(|s| DeliveryState::parse(s.as_str())),
            destination_id: q.destination_id.filter(|d| !d.is_empty()),
            limit,
        })
        .await?;
    Ok(Json(listed.into_iter().map(shown_delivery).collect()))
}

/// `POST /v1/api/deliveries/{id}/retry`
pub async fn retry_delivery(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<DestinationQuery>,
) -> ApiResult<Json<mcpd_core::Delivery>> {
    let grant = authorize(&state, &headers, Scope::Write)?;
    let project = select_project(&state, &grant, q.project.as_deref())?;
    let mut d = state.store.get_delivery(&project, &id).await?.ok_or_else(|| {
        ApiError::NotFound(format!("no notification {id:?} in project {project:?}"))
    })?;
    if d.state != DeliveryState::Dead {
        return Err(ApiError::Conflict(format!(
            "notification {id:?} is {}, so there is nothing to send again",
            d.state.as_str()
        )));
    }
    let now = OffsetDateTime::now_utc();
    d.state = DeliveryState::Pending;
    d.attempts = 0;
    d.next_attempt_at = now;
    d.updated_at = now.max(d.updated_at + Duration::nanoseconds(1));
    state.store.update_delivery(&d).await?;
    Ok(Json(shown_delivery(d)))
}
