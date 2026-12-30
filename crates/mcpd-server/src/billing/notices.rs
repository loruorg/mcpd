//! The mails an owner can turn off, and the first one: to somebody who signed
//! up and has sent nothing for three days.

use super::{now, screen, Billing};
use crate::accounts::{self, blocking};
use crate::state::AppState;
use std::sync::Arc;

/// Where the API of hosted mcpd is. Plans are sold only there, so a mail from
/// this module comes from there.
const API: &str = "https://api.mcpd.sh";

const DAY: i64 = 86_400;
/// How long after sign-up the first mail goes, in seconds.
const AFTER: i64 = 3 * DAY;
/// When it is too late for it, so an outage does not end in a mail about a
/// sign-up nobody remembers.
const TOO_LATE: i64 = 10 * DAY;

/// Send an organisation's owner a mail they can turn off.
pub(super) async fn send(
    state: &AppState,
    b: &Billing,
    org_id: &str,
    to: &[String],
    subject: &str,
    body: &str,
) {
    let (accounts, org) = (Arc::clone(&b.accounts), org_id.to_owned());
    match blocking(move || accounts.mail_token(&org)).await {
        Ok(token) => {
            let off = format!("{API}/v1/billing/mail-off/{token}");
            for one in to {
                accounts::notice(state, one, subject, body.to_owned(), &off);
            }
        }
        Err(e) => tracing::error!(org = org_id, "a mail without its unsubscribe address: {e}"),
    }
}

/// Tell each person who signed up and sent nothing how to send a first run.
pub(super) async fn help_starters(state: &AppState, b: &Billing) {
    b.save();
    let accounts = Arc::clone(&b.accounts);
    let by = now() - AFTER;
    let due = blocking(move || accounts.claim_starters(by - (TOO_LATE - AFTER), by)).await;
    match due {
        Ok(due) => {
            for d in due {
                let (subject, body) = start_mail(&screen(state, &d.org_id));
                send(state, b, &d.org_id, &[d.email], subject, &body).await;
            }
        }
        Err(e) => tracing::error!("who has sent nothing could not be read: {e}"),
    }
}

fn start_mail(link: &str) -> (&'static str, String) {
    let body = format!(
        "Your mcpd project is ready, and no run has arrived in it yet.\n\n\
         An agent that already sends OpenTelemetry needs three settings:\n\n\
         OTEL_EXPORTER_OTLP_ENDPOINT={API}\n\
         OTEL_EXPORTER_OTLP_PROTOCOL=http/json\n\
         OTEL_EXPORTER_OTLP_HEADERS=Authorization=Bearer <your key>\n\n\
         Make the key on the Account screen:\n{link}\n\n\
         For any other agent, the quickstart has the lines to add in TypeScript, Python, Rust, \
         Go, Kotlin and Elixir:\nhttps://mcpd.sh/docs/quickstart\n\n\
         If something is in the way, answer this mail.\n"
    );
    ("No run has arrived in your mcpd project", body)
}
