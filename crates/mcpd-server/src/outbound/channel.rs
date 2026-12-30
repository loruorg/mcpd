//! The channels a notification goes out on, and what each one is sent.

use super::PAGERDUTY_SUMMARY_CHARS;
use crate::forward::deliver::{self, Outcome};
use crate::sealed::Sealed;
use crate::state::AppState;
use aws_lc_rs::hmac;
use mcpd_store::{Delivery, DocumentBody, ProjectDocumentKind};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

/// Something to tell a project's owner.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    /// Its id. The same id is one notification, however often it is queued,
    /// and reaches the receiver as `id`.
    pub id: String,
    /// What happened, such as `monitor.tripped` or `run.failed`.
    #[serde(rename = "type")]
    pub kind: String,
    /// When it happened.
    #[serde(with = "time::serde::rfc3339")]
    pub at: OffsetDateTime,
    /// One line for a person.
    pub summary: String,
    /// More for a person, when one line is not enough.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// Where to look, when the daemon knows its own address.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    /// What this is about. Two events with one subject belong together, so
    /// PagerDuty closes the incident the first one opened.
    pub subject: String,
    /// Whether it starts or ends a problem.
    pub phase: Phase,
    /// The fields a program reads, an object. A webhook receives them beside
    /// `id`, `type`, `at` and `project`. Never a prompt or a completion: this
    /// leaves the daemon.
    pub data: Value,
}

/// Whether an event starts or ends a problem.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    /// Something needs attention.
    Open,
    /// It no longer does.
    Closed,
}

/// Somewhere a project sends notifications.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Destination {
    /// What a person calls it.
    pub name: String,
    /// How it is reached.
    pub channel: Channel,
}

impl DocumentBody for Destination {
    const KIND: ProjectDocumentKind = ProjectDocumentKind::Destination;
}

/// How a destination is reached. Every value that lets its holder post is
/// sealed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Channel {
    /// A JSON POST, signed when a secret is set.
    Webhook {
        /// Where to post.
        url: String,
        /// What to sign with.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        secret: Option<Sealed>,
    },
    /// A Slack incoming webhook. Whoever holds its URL can post.
    Slack {
        /// The URL.
        url: Sealed,
    },
    /// PagerDuty, through the Events API v2.
    Pagerduty {
        /// The integration's routing key.
        routing_key: Sealed,
    },
    /// Mail, through the daemon's own mail server.
    Email {
        /// The recipients.
        to: Vec<String>,
    },
}

impl Channel {
    /// The purpose a Slack URL is sealed for.
    pub const SLACK_URL: &'static str = "slack-url";
    /// The purpose a PagerDuty routing key is sealed for.
    pub const ROUTING_KEY: &'static str = "pagerduty-routing-key";

    /// Send one event.
    pub(super) async fn send(
        &self,
        state: &AppState,
        d: &Delivery,
        event: &Event,
        recipient: Option<&str>,
    ) -> Outcome {
        self.try_send(state, d, event, recipient)
            .await
            .unwrap_or_else(|why| Outcome::Refused { why })
    }

    /// The error is a reason that no retry changes.
    async fn try_send(
        &self,
        state: &AppState,
        d: &Delivery,
        event: &Event,
        recipient: Option<&str>,
    ) -> Result<Outcome, String> {
        let out = &state.notifications;
        let open = |purpose: &str, s: &Sealed| {
            out.sealer.open(&d.project, purpose, s).map_err(|e| e.to_string())
        };
        Ok(match self {
            Self::Webhook { url, secret } => {
                let secret = secret.as_ref().map(|s| open(super::WEBHOOK_SECRET, s)).transpose()?;
                webhook(out.client.open(url)?, url, secret.as_deref(), d, event).await
            }
            Self::Slack { url } => {
                let url = open(Self::SLACK_URL, url)?;
                post(out.client.open(&url)?, &url, &[], &slack_body(&d.project, event)).await
            }
            Self::Pagerduty { routing_key } => {
                let key = open(Self::ROUTING_KEY, routing_key)?;
                let body = pagerduty_body(&key, &d.project, event);
                post(&state.outbound, &out.pagerduty_url, &[], &body).await
            }
            Self::Email { .. } => {
                let to = recipient.ok_or("the notification names no recipient")?;
                if !may_mail(state, &d.project, to).await? {
                    return Err("the recipient can no longer read this project".to_owned());
                }
                let mailer = &state.account_runtime.mailer;
                match mailer
                    .deliver(to, &event.summary, mail_body(&d.project, event), None, None)
                    .await
                {
                    Ok(()) => Outcome::Delivered,
                    Err(why) => Outcome::Retry { why, after: None },
                }
            }
        })
    }
}

/// Whether mail about `project` may go to `to`.
///
/// On a daemon with accounts, only to an account that can read the project.
/// Anyone may sign up there, and a form that mailed any address would be a way
/// to send mail in the daemon's name. Asked again at every send, so a person
/// who left the organisation stops receiving its alerts.
///
/// # Errors
/// A reason, when the accounts cannot be read.
pub async fn may_mail(state: &AppState, project: &str, to: &str) -> Result<bool, String> {
    if !state.config.accounts_enabled() {
        return Ok(true);
    }
    let Some(accounts) = state.accounts.clone() else { return Ok(false) };
    let (project, to) = (project.to_owned(), to.to_owned());
    crate::accounts::blocking(move || accounts.reads_project(&to, &project))
        .await
        .map_err(|e| e.to_string())
}

/// POST the event as JSON, signed when there is a secret.
///
/// The header is `mcpd-signature: t=<unix seconds>,v1=<hex>`, where the hex is
/// HMAC-SHA256 of `<unix seconds>.<body>`. The time is inside what is signed,
/// so a receiver that checks it is recent cannot be sent an old copy again.
pub(super) async fn webhook(
    client: &reqwest::Client,
    url: &str,
    secret: Option<&str>,
    d: &Delivery,
    event: &Event,
) -> Outcome {
    let body = webhook_body(&d.project, event);
    let headers: Vec<(String, String)> = secret
        .map(|s| {
            let t = OffsetDateTime::now_utc().unix_timestamp();
            (SIGNATURE_HEADER.to_owned(), signature(s, t, body.to_string().as_bytes()))
        })
        .into_iter()
        .collect();
    post(client, url, &headers, &body).await
}

/// The header that carries a webhook's signature.
pub const SIGNATURE_HEADER: &str = "mcpd-signature";

fn signature(secret: &str, at: i64, body: &[u8]) -> String {
    let key = hmac::Key::new(hmac::HMAC_SHA256, secret.as_bytes());
    let mut signed = format!("{at}.").into_bytes();
    signed.extend_from_slice(body);
    format!("t={at},v1={}", hex::encode(hmac::sign(&key, &signed)))
}

async fn post(
    client: &reqwest::Client,
    url: &str,
    headers: &[(String, String)],
    body: &Value,
) -> Outcome {
    let body = body.to_string().into_bytes();
    deliver::post(client, url, headers, "application/json", body, false).await
}

fn webhook_body(project: &str, event: &Event) -> Value {
    let mut body = event.data.as_object().cloned().unwrap_or_default();
    body.insert("id".into(), json!(event.id));
    body.insert("type".into(), json!(event.kind));
    body.insert("at".into(), json!(event.at.format(&Rfc3339).unwrap_or_default()));
    body.insert("project".into(), json!(project));
    body.insert("summary".into(), json!(event.summary));
    if let Some(link) = &event.link {
        body.insert("link".into(), json!(link));
    }
    Value::Object(body)
}

/// Slack reads `&`, `<` and `>` as markup, and a name typed by a user could
/// otherwise mention a whole channel.
fn slack_text(raw: &str) -> String {
    raw.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn slack_body(project: &str, event: &Event) -> Value {
    let mut text = format!("*{}*\nProject {}", slack_text(&event.summary), slack_text(project));
    if let Some(detail) = &event.detail {
        text.push('\n');
        text.push_str(&slack_text(detail));
    }
    if let Some(link) = &event.link {
        text.push_str(&format!("\n<{link}|Open in mcpd>"));
    }
    json!({ "text": text, "unfurl_links": false })
}

fn pagerduty_body(routing_key: &str, project: &str, event: &Event) -> Value {
    let action = match event.phase {
        Phase::Open => "trigger",
        Phase::Closed => "resolve",
    };
    let mut body = json!({
        "routing_key": routing_key,
        "event_action": action,
        "dedup_key": format!("mcpd:{project}:{}", event.subject)
            .chars().take(255).collect::<String>(),
        "client": "mcpd",
        "payload": {
            "summary": event.summary.chars().take(PAGERDUTY_SUMMARY_CHARS).collect::<String>(),
            "source": project,
            "severity": "critical",
            "timestamp": event.at.format(&Rfc3339).unwrap_or_default(),
            "custom_details": event.data,
        },
    });
    if let Some(link) = &event.link {
        body["client_url"] = json!(link);
    }
    body
}

fn mail_body(project: &str, event: &Event) -> String {
    let mut text = format!("{}\n\nProject: {project}\n", event.summary);
    if let Some(detail) = &event.detail {
        text.push_str(&format!("{detail}\n"));
    }
    if let Some(link) = &event.link {
        text.push_str(&format!("\n{link}\n"));
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(phase: Phase) -> Event {
        Event {
            id: "e1".into(),
            kind: "monitor.tripped".into(),
            at: OffsetDateTime::UNIX_EPOCH,
            summary: "Errors <!channel> & more".into(),
            detail: None,
            link: Some("https://mcpd.example/app".into()),
            subject: "monitor:errors".into(),
            phase,
            data: json!({ "value": 0.4, "id": "not mine to set" }),
        }
    }

    /// The expected value was computed with `openssl dgst -sha256 -hmac`, not
    /// with this code.
    #[test]
    fn the_signature_is_hmac_sha256_over_the_time_and_the_body() {
        assert_eq!(
            signature("whsec_test", 1_700_000_000, b"{\"a\":1}"),
            "t=1700000000,v1=38877139021993b830af32feea6e18a8da83eb2f6e49ee50bd9e4cf4ca4d3789"
        );
    }

    #[test]
    fn a_webhook_carries_the_data_beside_the_envelope() {
        let b = webhook_body("shop", &event(Phase::Open));
        assert_eq!(b["id"], "e1", "the envelope wins over a field of the same name");
        assert_eq!((&b["type"], &b["value"]), (&json!("monitor.tripped"), &json!(0.4)));
        assert_eq!(b["project"], "shop");
    }

    #[test]
    fn slack_text_cannot_mention_a_channel() {
        let text = slack_body("shop", &event(Phase::Open))["text"].as_str().unwrap().to_owned();
        assert!(text.contains("&lt;!channel&gt; &amp; more"), "{text}");
        assert!(text.contains("<https://mcpd.example/app|Open in mcpd>"));
    }

    #[test]
    fn pagerduty_opens_and_closes_one_incident() {
        let open = pagerduty_body("k", "shop", &event(Phase::Open));
        let closed = pagerduty_body("k", "shop", &event(Phase::Closed));
        assert_eq!(
            (&open["event_action"], &closed["event_action"]),
            (&json!("trigger"), &json!("resolve"))
        );
        assert_eq!(open["dedup_key"], closed["dedup_key"]);
    }
}
