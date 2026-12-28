//! Requests that wait and try again, as a long import has to.

use reqwest::{RequestBuilder, StatusCode};
use serde_json::Value;
use std::time::Duration;

/// How often one request is sent before the import gives up on it.
const ATTEMPTS: u32 = 7;
/// The longest a `Retry-After` is obeyed. A longer one means the allowance is
/// spent for the day or the month, which is for a person to look at.
const LONGEST_WAIT: Duration = Duration::from_secs(300);

/// Why a request has no answer.
#[derive(Debug)]
pub(super) struct Refused {
    /// Absent when nothing answered at all.
    pub status: Option<StatusCode>,
    message: String,
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Refused {}

pub(super) fn client() -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(120))
        .user_agent("mcpd-import")
        .build()
        .unwrap_or_default()
}

/// Send a request and read its JSON, waiting out rate limits and short
/// outages. `whom` names the other side in the message.
pub(super) async fn json(
    whom: &str,
    request: impl Fn() -> RequestBuilder,
) -> Result<Value, Refused> {
    let mut attempt = 1;
    loop {
        let (refused, wait) = match once(whom, request()).await {
            Ok(v) => return Ok(v),
            Err(failed) => failed,
        };
        let passing = refused.status.is_none_or(|s| {
            s == StatusCode::TOO_MANY_REQUESTS
                || s == StatusCode::REQUEST_TIMEOUT
                || (s.is_server_error() && s != StatusCode::NOT_IMPLEMENTED)
        });
        let wait = wait.unwrap_or(Duration::from_millis(500) * 2u32.pow(attempt - 1));
        if !passing || attempt == ATTEMPTS || wait > LONGEST_WAIT {
            return Err(refused);
        }
        if wait >= Duration::from_secs(5) {
            eprintln!("{refused}; waiting {} seconds", wait.as_secs());
        }
        tokio::time::sleep(wait).await;
        attempt += 1;
    }
}

async fn once(whom: &str, request: RequestBuilder) -> Result<Value, (Refused, Option<Duration>)> {
    let lost = |e: reqwest::Error| {
        let message = format!("cannot reach {whom}: {}", mcpd_server::outbound_error(e));
        (Refused { status: None, message }, None)
    };
    let response = request.send().await.map_err(lost)?;
    let status = response.status();
    let wait = response
        .headers()
        .get(reqwest::header::RETRY_AFTER)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse().ok())
        .map(Duration::from_secs);
    let text = response.text().await.map_err(lost)?;
    if !status.is_success() {
        let message = format!("{whom} answered {status}: {}", reason(&text));
        return Err((Refused { status: Some(status), message }, wait));
    }
    serde_json::from_str(&text).map_err(|e| {
        // A login page or a proxy's error page, most often. Not worth a retry.
        let message = format!("{whom} did not answer with JSON: {e}");
        (Refused { status: Some(status), message }, None)
    })
}

/// The message in an error body, or the start of the body.
fn reason(text: &str) -> String {
    let named = serde_json::from_str::<Value>(text).ok().and_then(|v| {
        ["message", "detail", "error"]
            .iter()
            .find_map(|k| v.get(k).and_then(Value::as_str).map(str::to_owned))
    });
    named.unwrap_or_else(|| text.chars().take(300).collect())
}
