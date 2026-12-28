//! Try a stored prompt on the project's model.
//!
//! For a person comparing two versions at a screen, not for an agent: an agent
//! calls its model itself. The call goes to the model the project set for its
//! judges, and is recorded as a run like any other, so what it cost and what it
//! said can be found again.

use super::{put_together, select};
use crate::auth::{authorize, authorize_project, Grant, Scope};
use crate::error::{ApiError, ApiResult};
use crate::model::{complete, for_project, Model, Whose};
use crate::query::{audited, Peer};
use crate::runs::select_project;
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::Json;
use mcpd_core::prompt::{render_prompt, Rendered};
use mcpd_core::{
    Correlation, Cost, Prompt, PromptRun, RunPromptRequest, Span, SpanError, SpanKind, SpanStatus,
    TokenUsage,
};
use mcpd_store::{Batch, PROMPT_NAME_ATTRIBUTE, PROMPT_VERSION_ATTRIBUTE};
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::{Duration, Instant};
use time::OffsetDateTime;

/// The tag every playground run carries, so a chart can leave them out.
pub const TAG: &str = "playground";

/// Settings a prompt may hold that this call does not send: it wants one whole
/// answer, and writes the messages itself.
const NOT_SENT: [&str; 4] = ["messages", "stream", "stream_options", "n"];

/// `POST /v1/api/prompts/{name}/run`
pub async fn run_prompt(
    State(state): State<Arc<AppState>>,
    peer: Peer,
    headers: HeaderMap,
    Path(name): Path<String>,
    Query(q): Query<super::ProjectOnly>,
    Json(req): Json<RunPromptRequest>,
) -> ApiResult<Json<PromptRun>> {
    let started = Instant::now();
    let grant = authorize(&state, &headers, Scope::Write)?;
    let project = select_project(&state, &grant, q.project.as_deref())?;
    // Recorded because what the prompt and the case hold leaves the daemon.
    let decision = authorize_project(&state, &headers, Scope::Write, &project);
    audited(&state, &headers, peer.0, decision, "run_prompt", &project, Some(&name)).await?;

    let (doc, labels) = select(&state, &project, &name, req.label.as_deref(), req.version).await?;
    let prompt = put_together(&state, doc, &labels).await?;
    let variables = variables(&state, &project, &req).await?;
    let messages = messages(&prompt, &variables)?;
    let model = model_of(&state, &project).await?;
    let body = body_of(&prompt, req.config.as_ref(), &messages)?;
    let asked = body.get("model").and_then(Value::as_str).unwrap_or(&model.name).to_owned();

    // A second less than the request has, so the answer can still be stored
    // and sent back.
    let deadline = Duration::from_secs(state.config.request_timeout_seconds.max(2) - 1);
    let at = OffsetDateTime::now_utc();
    let called = Instant::now();
    let answer = complete(&state, &model, &body, started + deadline).await;
    let took = called.elapsed();
    let (reply, error) = match answer {
        Ok(r) => (Some(r), None),
        Err(e) => (None, Some(e.to_string())),
    };
    let usage = reply.as_ref().and_then(|r| r.usage.clone());
    let cost = usage.as_ref().and_then(|u| mcpd_core::cost::compute(&state.price_book, &asked, u));
    let output = reply.as_ref().map(|r| r.message.clone());
    let trace_id = record(
        &state,
        &project,
        &prompt,
        Call {
            at,
            took,
            model: &asked,
            body: &body,
            output: output.as_ref(),
            finish_reason: reply.as_ref().and_then(|r| r.finish_reason.clone()),
            usage: usage.as_ref(),
            cost: cost.as_ref(),
            error: error.as_deref(),
        },
    )
    .await?;
    Ok(Json(PromptRun {
        name: prompt.name,
        version: prompt.version,
        model: asked,
        messages,
        output: reply.as_ref().map(|r| r.content.clone()).filter(|c| !c.is_empty()),
        message: output,
        finish_reason: reply.and_then(|r| r.finish_reason),
        usage,
        cost,
        latency_ms: u64::try_from(took.as_millis()).unwrap_or(u64::MAX),
        error,
        trace_id,
    }))
}

/// The model to ask.
///
/// The project's own. The daemon's stands in only where there are no accounts:
/// everywhere else the person at the screen is a customer, and the daemon's
/// model is one the operator pays for.
async fn model_of(state: &AppState, project: &str) -> ApiResult<Model> {
    for_project(state, project)
        .await?
        .filter(|m| m.whose == Whose::Project || !state.config.accounts_enabled())
        .ok_or_else(|| {
            ApiError::Conflict(
                "this project has no model to try a prompt on; an admin sets one under Judge \
                 model on the Evaluations screen, or with PUT /v1/api/model-settings"
                    .to_owned(),
            )
        })
}

fn bad(field: &str, message: impl Into<String>) -> ApiError {
    ApiError::BadParam { field: field.to_owned(), message: message.into() }
}

/// A variable's value as the text put into the prompt.
fn as_text(v: &Value) -> String {
    v.as_str().map_or_else(|| v.to_string(), str::to_owned)
}

/// The case's fields, with what the request gives over them.
async fn variables(
    state: &AppState,
    project: &str,
    req: &RunPromptRequest,
) -> ApiResult<Vec<(String, String)>> {
    let mut out = Map::new();
    match (&req.dataset_id, &req.item_id) {
        (None, None) => {}
        (Some(dataset), Some(item)) => {
            // The same answer for a dataset of another project as for none.
            let owner = state.store.dataset_project(dataset).await?;
            let found = if owner.as_deref() == Some(project) {
                state.store.get_dataset_item(dataset, item).await?
            } else {
                None
            };
            let case = found.ok_or_else(|| {
                ApiError::NotFound(format!("no case {item:?} in a dataset {dataset:?} here"))
            })?;
            match case.input {
                Value::Object(fields) => out = fields,
                whole => {
                    out.insert("input".to_owned(), whole);
                }
            }
        }
        (Some(_), None) => return Err(bad("item_id", "name the case to run on")),
        (None, Some(_)) => return Err(bad("dataset_id", "name the dataset the case is in")),
    }
    match &req.variables {
        None | Some(Value::Null) => {}
        Some(Value::Object(given)) => out.extend(given.clone()),
        Some(_) => return Err(bad("variables", "give an object with a value for each variable")),
    }
    Ok(out.iter().map(|(k, v)| (k.clone(), as_text(v))).collect())
}

/// The messages to send. A text prompt is one message from the user.
fn messages(prompt: &Prompt, variables: &[(String, String)]) -> ApiResult<Value> {
    let rendered = render_prompt(prompt, variables.iter().cloned())
        .map_err(|e| bad("variables", e.to_string()))?;
    Ok(match rendered {
        Rendered::Text(text) => json!([{ "role": "user", "content": text }]),
        Rendered::Messages(all) => Value::Array(all),
    })
}

/// The request body: the prompt's settings, the call's own over them, and the
/// messages.
fn body_of(
    prompt: &Prompt,
    over: Option<&Value>,
    messages: &Value,
) -> ApiResult<Map<String, Value>> {
    let mut body = prompt.config.as_ref().and_then(Value::as_object).cloned().unwrap_or_default();
    match over {
        None | Some(Value::Null) => {}
        Some(Value::Object(over)) => body.extend(over.clone()),
        Some(_) => return Err(bad("config", "give an object of model settings")),
    }
    for k in NOT_SENT {
        body.remove(k);
    }
    // An empty model is no model, and `complete` fills in the project's.
    if body.get("model").is_some_and(|m| m.as_str().is_none_or(|m| m.trim().is_empty())) {
        body.remove("model");
    }
    body.insert("messages".to_owned(), messages.clone());
    Ok(body)
}

/// What happened, for the span that records it.
struct Call<'a> {
    at: OffsetDateTime,
    took: Duration,
    model: &'a str,
    body: &'a Map<String, Value>,
    output: Option<&'a Value>,
    finish_reason: Option<String>,
    usage: Option<&'a TokenUsage>,
    cost: Option<&'a Cost>,
    error: Option<&'a str>,
}

fn correlation(project: &str) -> Correlation {
    Correlation {
        project: project.to_owned(),
        environment: None,
        service_name: None,
        service_version: None,
        session_id: None,
        thread_id: None,
        user_id: None,
        resource_id: None,
        run_id: None,
        request_id: None,
        experiment_id: None,
        release: None,
    }
}

/// Store the call as a run of one step, through the same intake as any other:
/// redacted, priced, sampled and counted. `None` when it was not kept.
async fn record(
    state: &Arc<AppState>,
    project: &str,
    prompt: &Prompt,
    c: Call<'_>,
) -> ApiResult<Option<String>> {
    let trace_id = mcpd_core::ids::new_trace_id();
    let mut settings = c.body.clone();
    let messages = settings.remove("messages");
    settings.remove("model");
    let mut attributes = json!({ "gen_ai.request.settings": settings });
    attributes[PROMPT_NAME_ATTRIBUTE] = json!(prompt.name);
    attributes[PROMPT_VERSION_ATTRIBUTE] = json!(prompt.version);
    if let Some(reason) = &c.finish_reason {
        attributes["gen_ai.response.finish_reasons"] = json!([reason]);
    }
    let span = Span {
        trace_id: trace_id.clone(),
        span_id: mcpd_core::ids::new_span_id(),
        parent_span_id: None,
        external_parent_span_id: None,
        name: format!("playground {}", prompt.name),
        kind: SpanKind::ModelGeneration,
        status: if c.error.is_some() { SpanStatus::Error } else { SpanStatus::Ok },
        start_time: c.at,
        end_time: Some(c.at + c.took),
        duration_ns: u64::try_from(c.took.as_nanos()).ok(),
        is_root: true,
        is_event: false,
        entity_kind: None,
        entity_id: None,
        entity_name: None,
        input: messages.map(|m| json!({ "messages": m })),
        output: c.output.cloned(),
        attributes: Some(attributes),
        metadata: None,
        usage: c.usage.cloned(),
        cost: c.cost.cloned(),
        model_parameters: None,
        time_to_first_token_ms: None,
        finish_reason: c.finish_reason,
        outcome: None,
        tool_version: None,
        mcp_server: None,
        error: c.error.map(|message| SpanError {
            message: message.to_owned(),
            kind: Some("ModelError".to_owned()),
            stack: None,
            domain: None,
            retryable: None,
            details: None,
        }),
        links: None,
        tags: Some(vec![TAG.to_owned()]),
        correlation: correlation(project),
        model: Some(c.model.to_owned()),
        provider: None,
        received_at: OffsetDateTime::now_utc(),
        ingest_key: None,
    };
    let grant = Grant::Only(BTreeSet::from([project.to_owned()]));
    let batch = Batch::default();
    let stored = crate::ingest::finish_pinned(state, vec![span], batch, &grant, None).await?;
    Ok((stored.accepted > 0).then_some(trace_id))
}
