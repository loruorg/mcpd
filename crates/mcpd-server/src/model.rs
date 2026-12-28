//! The model a project's judges and playground call.
//!
//! A project's admin can name an OpenAI-shaped endpoint, a model and a key,
//! and the project then pays for its own grading. A project that has not falls
//! back to the `judge` block of the daemon's configuration, when there is one.
//!
//! This is also the one place the daemon calls a model: [`complete`] sends the
//! request, retries a busy endpoint, bounds what it reads and says why it
//! failed, for the judge and for the playground alike.

pub mod api;

use crate::error::{ApiError, ApiResult};
use crate::judge::JudgeConfig;
use crate::sealed::Sealed;
use crate::state::AppState;
use mcpd_store::{project_documents, DocumentBody, ProjectDocumentKind};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::time::{Duration, Instant};

/// The most of a model's reply mcpd reads, in bytes.
///
/// A verdict is a few hundred bytes and a long completion a few tens of
/// thousand. The reply was read whole with no limit, so an endpoint that
/// streamed without end, or a proxy that answered with a large page, was held
/// in memory in full before anything looked at it.
pub const REPLY_BYTES_MAX: usize = 1024 * 1024;

/// The least time worth starting a call with. Less than this cannot carry a
/// connection and a reply, so the call would only be paid for and cut off.
const MIN_CALL: Duration = Duration::from_millis(100);

/// How many times one call is tried when the endpoint answers that it is busy
/// (429, 502, 503 or 504) or the connection fails before a reply. A call that
/// times out is not retried: it may already have been paid for.
pub const ATTEMPTS: u32 = 3;

/// The purpose a project's API key is sealed for.
const API_KEY: &str = "model-api-key";

/// The id of a project's one settings document.
const SETTINGS: &str = "default";

/// Whose endpoint it is, which decides what it may reach.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Whose {
    /// The operator's, from the configuration file.
    Daemon,
    /// A project's, so it is held to [`crate::outbound::Reach`].
    Project,
}

/// An OpenAI-shaped endpoint and the model to ask there.
#[derive(Clone, PartialEq, Eq)]
pub struct Model {
    /// The base URL. `/chat/completions` is added to it.
    pub endpoint: String,
    /// The model's name.
    pub name: String,
    /// Sent as a bearer token. Empty for a local model that wants none.
    api_key: String,
    /// The longest one call may take, in seconds.
    pub timeout_seconds: u64,
    /// Whose it is.
    pub whose: Whose,
}

impl std::fmt::Debug for Model {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Model")
            .field("name", &self.name)
            .field("whose", &self.whose)
            .finish_non_exhaustive()
    }
}

impl From<&JudgeConfig> for Model {
    fn from(c: &JudgeConfig) -> Self {
        Self {
            endpoint: c.endpoint.clone(),
            name: c.model.clone(),
            api_key: c.api_key.clone(),
            timeout_seconds: c.timeout_seconds,
            whose: Whose::Daemon,
        }
    }
}

/// A project's own settings, as stored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Settings {
    base_url: String,
    model: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    api_key: Option<Sealed>,
    timeout_seconds: u64,
}

impl DocumentBody for Settings {
    const KIND: ProjectDocumentKind = ProjectDocumentKind::ModelSettings;
}

/// The model `project` uses: its own, or the daemon's, or `None`.
///
/// # Errors
/// A storage error, or a conflict when the project's key was sealed under a
/// key the daemon no longer has. It does not fall back then: the daemon's
/// model would grade with another judge, and the scores would not compare.
pub async fn for_project(state: &AppState, project: &str) -> ApiResult<Option<Model>> {
    let saved =
        project_documents::get::<Settings, _>(state.store.as_ref(), project, SETTINGS).await?;
    let Some(saved) = saved else {
        return Ok(state.config.judge.as_ref().map(Model::from));
    };
    let s = saved.body;
    let sealer = &state.notifications.sealer;
    let api_key = match &s.api_key {
        None => String::new(),
        Some(k) => sealer
            .open(project, API_KEY, k)
            .map_err(|e| ApiError::Conflict(format!("the project's model API key: {e}")))?,
    };
    Ok(Some(Model {
        endpoint: s.base_url,
        name: s.model,
        api_key,
        timeout_seconds: s.timeout_seconds,
        whose: Whose::Project,
    }))
}

/// What one call returned.
#[derive(Debug, Clone)]
pub struct Reply {
    /// The assistant message's text. Empty when it answered with tool calls.
    pub content: String,
    /// The whole assistant message, tool calls included.
    pub message: Value,
    /// Why the model stopped.
    pub finish_reason: Option<String>,
    /// The token counts the endpoint reported, when it reported any.
    pub usage: Option<mcpd_core::TokenUsage>,
    /// How many attempts the call took.
    pub attempts: u32,
}

/// Why a call gave no reply.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CallError {
    /// The model could not be reached, or refused the request.
    Unreachable(String),
    /// It answered with something other than a chat completion.
    Unparsable(String),
    /// The reply was larger than [`REPLY_BYTES_MAX`], so it was not read.
    Oversized,
    /// The request deadline had too little time left to make the call.
    OutOfTime,
}

impl std::fmt::Display for CallError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unreachable(e) => write!(f, "the model could not be reached: {e}"),
            Self::Unparsable(e) => write!(f, "the endpoint did not answer a completion: {e}"),
            Self::Oversized => {
                write!(f, "the reply was larger than the {REPLY_BYTES_MAX} bytes mcpd reads")
            }
            Self::OutOfTime => write!(f, "the request deadline left no time to call the model"),
        }
    }
}

/// Ask for one chat completion, retrying a busy endpoint.
///
/// `body` is the request without its `model`, which is the settings' unless
/// the body names one. `latest` is when the call must have finished, so the
/// request it serves can still answer inside its deadline. Each attempt is
/// held to whichever comes first, that or the model's own timeout, and the
/// error names the one that cut it short.
///
/// # Errors
/// [`CallError`], with a reason a person can act on.
pub async fn complete(
    state: &AppState,
    model: &Model,
    body: &Map<String, Value>,
    latest: Instant,
) -> Result<Reply, CallError> {
    let mut body = body.clone();
    body.entry("model").or_insert_with(|| json!(model.name));
    let mut attempt = 0;
    loop {
        attempt += 1;
        match once(state, model, &body, latest).await {
            Ok(reply) => return Ok(Reply { attempts: attempt, ..reply }),
            Err((error, retryable)) => {
                let backoff = Duration::from_millis(250 * (1 << (attempt - 1)));
                let room = latest.saturating_duration_since(Instant::now());
                if !retryable || attempt >= ATTEMPTS || room < backoff + MIN_CALL {
                    return Err(error);
                }
                tokio::time::sleep(backoff).await;
            }
        }
    }
}

/// One attempt. The flag says whether a failure is worth another attempt.
async fn once(
    state: &AppState,
    model: &Model,
    body: &Map<String, Value>,
    latest: Instant,
) -> Result<Reply, (CallError, bool)> {
    let url = format!("{}/chat/completions", model.endpoint.trim_end_matches('/'));
    let client = match model.whose {
        Whose::Daemon => &state.outbound,
        Whose::Project => state
            .notifications
            .client
            .open(&url)
            .map_err(|why| (CallError::Unreachable(why), false))?,
    };
    let mut http = client.post(&url).json(body);
    if !model.api_key.is_empty() {
        http = http.bearer_auth(&model.api_key);
    }

    // Per request, so it beats the client's own ten seconds, which were chosen
    // for a collector, not a model.
    //
    // And never past `latest`. The run cap divides the deadline by this
    // timeout and leaves nothing over, so a judge that never answered used the
    // whole deadline and the client got a 503 instead of the declines.
    let configured = Duration::from_secs(model.timeout_seconds.max(1));
    let left = latest.saturating_duration_since(Instant::now());
    if left < MIN_CALL {
        return Err((CallError::OutOfTime, false));
    }
    let cut_by_deadline = left < configured;
    let wait = configured.min(left);
    let unreachable = |e: reqwest::Error| {
        CallError::Unreachable(if e.is_timeout() && cut_by_deadline {
            format!(
                "no answer within {:.1}s, which is all the request deadline left; send fewer \
                 runs per request, or raise --request-timeout-seconds",
                wait.as_secs_f64()
            )
        } else if e.is_timeout() {
            let setting = match model.whose {
                Whose::Daemon => "judge.timeout_seconds",
                Whose::Project => "the timeout in the project's model settings",
            };
            format!(
                "no answer within {}s; raise {setting} if the model needs longer",
                wait.as_secs()
            )
        } else {
            // Without the URL: an endpoint is where a key in a query string is
            // most likely to be, and this reason is handed back to the caller.
            crate::outbound_error(e)
        })
    };
    let res = match http.timeout(wait).send().await {
        Ok(r) => r,
        Err(e) => {
            let retry = e.is_connect();
            return Err((unreachable(e), retry));
        }
    };
    let status = res.status();
    if !status.is_success() {
        // The body is only there to be quoted, so a part of it is enough, and
        // a body too large to read is a refusal with nothing to quote.
        let body = read_capped(res, &unreachable).await.unwrap_or_default();
        let body = String::from_utf8_lossy(&body);
        let busy = matches!(status.as_u16(), 429 | 502 | 503 | 504);
        return Err((CallError::Unreachable(format!("{status}: {}", truncate(&body))), busy));
    }
    let body = read_capped(res, &unreachable).await.map_err(|e| (e, false))?;
    read_reply(&body).map_err(|e| (e, false))
}

fn read_reply(body: &[u8]) -> Result<Reply, CallError> {
    let raw: Value =
        serde_json::from_slice(body).map_err(|e| CallError::Unparsable(e.to_string()))?;
    let choice = raw
        .get("choices")
        .and_then(|c| c.get(0))
        .ok_or_else(|| CallError::Unparsable("it has no `choices`".to_owned()))?;
    let message = choice.get("message").cloned().unwrap_or(Value::Null);
    Ok(Reply {
        content: message.get("content").and_then(Value::as_str).unwrap_or_default().to_owned(),
        message,
        finish_reason: choice.get("finish_reason").and_then(Value::as_str).map(str::to_owned),
        usage: usage_of(&raw),
        attempts: 1,
    })
}

/// The token counts an OpenAI-shaped completion reports.
fn usage_of(body: &Value) -> Option<mcpd_core::TokenUsage> {
    let u = body.get("usage")?;
    let n = |k: &str| u.get(k).and_then(Value::as_u64);
    let cached =
        u.get("prompt_tokens_details").and_then(|d| d.get("cached_tokens")).and_then(Value::as_u64);
    let input = n("prompt_tokens");
    Some(mcpd_core::TokenUsage {
        input_tokens: input,
        output_tokens: n("completion_tokens"),
        total_tokens: n("total_tokens"),
        input_details: cached.map(|c| mcpd_core::InputTokenDetails {
            cache_read: Some(c),
            text: input.map(|i| i.saturating_sub(c)),
            ..Default::default()
        }),
        output_details: None,
    })
}

/// Read a reply, refusing it once it passes [`REPLY_BYTES_MAX`].
///
/// A declared length past the cap is refused before a byte is read, and an
/// undeclared one as the reading crosses it, so what is held is never more
/// than the cap and one chunk.
async fn read_capped(
    mut res: reqwest::Response,
    unreachable: &impl Fn(reqwest::Error) -> CallError,
) -> Result<Vec<u8>, CallError> {
    if res.content_length().is_some_and(|n| n > REPLY_BYTES_MAX as u64) {
        return Err(CallError::Oversized);
    }
    let mut out = Vec::new();
    while let Some(chunk) = res.chunk().await.map_err(unreachable)? {
        if out.len() + chunk.len() > REPLY_BYTES_MAX {
            return Err(CallError::Oversized);
        }
        out.extend_from_slice(&chunk);
    }
    Ok(out)
}

/// Keep a bad reply short enough to read in a response body.
pub(crate) fn truncate(s: &str) -> String {
    let s = s.trim();
    if s.chars().count() <= 200 {
        return s.to_owned();
    }
    s.chars().take(200).collect::<String>() + "..."
}
