//! LangSmith, read through its public API: the runs of one tracing project,
//! then the feedback on them.

use super::http;
use super::shape::{self, origin, Judgement, Page, Place, NO_TIME, UNREADABLE};
use super::{Source, Window};
use anyhow::{bail, Context, Result};
use mcpd_core::{
    Cost, InputTokenDetails, ModelParameters, OutputTokenDetails, ScoreSource, SpanError, SpanKind,
    SpanStatus, TokenUsage,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use time::format_description::well_known::Rfc3339;

/// How to reach the tracing project.
#[derive(Debug, clap::Args)]
pub(super) struct Account {
    /// The LangSmith deployment.
    #[arg(long, env = "LANGSMITH_ENDPOINT", default_value = "https://api.smith.langchain.com")]
    url: String,
    /// An API key that can read the workspace.
    #[arg(long, env = "LANGSMITH_API_KEY", hide_env_values = true)]
    key: String,
    /// The tracing project to import, by its name.
    #[arg(long, env = "LANGSMITH_PROJECT")]
    tracing_project: String,
}

const WHOM: &str = "LangSmith";
/// The most either listing gives at once.
const PER_PAGE: usize = 100;
/// The fields a span is made from. The default list has more, and the largest
/// of them, the serialised code object, is not wanted.
const FIELDS: [&str; 26] = [
    "id",
    "name",
    "run_type",
    "start_time",
    "end_time",
    "status",
    "error",
    "extra",
    "inputs",
    "outputs",
    "parent_run_id",
    "trace_id",
    "session_id",
    "tags",
    "total_tokens",
    "prompt_tokens",
    "prompt_token_details",
    "completion_tokens",
    "completion_token_details",
    "total_cost",
    "prompt_cost",
    "completion_cost",
    "first_token_time",
    "thread_id",
    "reference_example_id",
    "dotted_order",
];

pub(super) struct Langsmith {
    client: reqwest::Client,
    url: String,
    key: String,
    tracing_project: String,
    /// What the API calls the tracing project.
    session: String,
    project: String,
}

/// Where a page starts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "at")]
pub(super) enum Position {
    Runs { cursor: Option<String> },
    Feedback { offset: usize },
}

impl Langsmith {
    /// Finds the tracing project, so a name that does not exist is refused
    /// before anything is read.
    pub(super) async fn open(account: &Account, project: &str) -> Result<Self> {
        let client = http::client();
        let url = account.url.trim_end_matches('/').to_owned();
        let name = &account.tracing_project;
        let found = http::json(WHOM, || {
            client
                .get(format!("{url}/api/v1/sessions"))
                .header("x-api-key", &account.key)
                .query(&[("name", name.as_str()), ("limit", "1")])
        })
        .await?;
        let session = found
            .get(0)
            .filter(|s| s.get("name").and_then(Value::as_str) == Some(name.as_str()))
            .and_then(|s| s.get("id"))
            .and_then(Value::as_str);
        let Some(session) = session else {
            bail!("LangSmith has no tracing project {name:?} that this key can read");
        };
        Ok(Self {
            session: session.to_owned(),
            client,
            url,
            key: account.key.clone(),
            tracing_project: name.clone(),
            project: project.to_owned(),
        })
    }

    async fn runs(&self, window: Window, cursor: Option<&str>) -> Result<Page<Position>> {
        let mut query = json!({
            "session": [self.session],
            "start_time": window.since.format(&Rfc3339)?,
            "filter": format!("lt(start_time, \"{}\")", window.until.format(&Rfc3339)?),
            "order": "asc",
            "limit": PER_PAGE,
            "select": FIELDS,
        });
        if let Some(cursor) = cursor {
            query["cursor"] = json!(cursor);
        }
        let answer = http::json(WHOM, || {
            self.client
                .post(format!("{}/api/v1/runs/query", self.url))
                .header("x-api-key", &self.key)
                .json(&query)
        })
        .await?;
        let listed: Listed = serde_json::from_value(answer)
            .context("LangSmith did not answer with a list of runs")?;
        let next = listed
            .cursors
            .get("next")
            .and_then(Value::as_str)
            .filter(|c| !c.is_empty())
            .map_or(Position::Feedback { offset: 0 }, |c| Position::Runs {
                cursor: Some(c.to_owned()),
            });
        let mut page = Page::ending(Some(next));
        for row in listed.runs {
            page.push(
                serde_json::from_value::<Run>(row)
                    .map_err(|_| UNREADABLE)
                    .and_then(|run| run.into_span(&self.project)),
            );
        }
        Ok(page)
    }

    async fn feedback(&self, window: Window, offset: usize) -> Result<Page<Position>> {
        let (from, to) = (window.since.format(&Rfc3339)?, window.until.format(&Rfc3339)?);
        let (limit, skip) = (PER_PAGE.to_string(), offset.to_string());
        let answer = http::json(WHOM, || {
            self.client
                .get(format!("{}/api/v1/feedback", self.url))
                .header("x-api-key", &self.key)
                .query(&[
                    ("session", self.session.as_str()),
                    ("min_created_at", &from),
                    ("max_created_at", &to),
                    ("limit", &limit),
                    ("offset", &skip),
                ])
        })
        .await?;
        let rows: Vec<Value> = serde_json::from_value(answer)
            .context("LangSmith did not answer with a list of feedback")?;
        let next =
            (rows.len() == PER_PAGE).then(|| Position::Feedback { offset: offset + PER_PAGE });
        let mut page = Page::ending(next);
        for row in rows {
            page.push(
                serde_json::from_value::<FeedbackRow>(row)
                    .map_err(|_| UNREADABLE)
                    .and_then(|f| f.into_item(&self.project)),
            );
        }
        Ok(page)
    }
}

impl Source for Langsmith {
    type Position = Position;
    const NAME: &'static str = "langsmith";

    fn describe(&self) -> String {
        format!("tracing project {} at {}", self.tracing_project, self.url)
    }

    fn start(&self) -> Position {
        Position::Runs { cursor: None }
    }

    async fn page(&self, window: Window, at: &Position) -> Result<Page<Position>> {
        match at {
            Position::Runs { cursor } => self.runs(window, cursor.as_deref()).await,
            Position::Feedback { offset } => self.feedback(window, *offset).await,
        }
    }
}

#[derive(Debug, Deserialize)]
struct Listed {
    runs: Vec<Value>,
    #[serde(default)]
    cursors: Value,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Run {
    id: String,
    trace_id: Option<String>,
    parent_run_id: Option<String>,
    name: String,
    run_type: String,
    start_time: String,
    end_time: Option<String>,
    status: Option<String>,
    error: Option<String>,
    extra: Value,
    inputs: Value,
    outputs: Value,
    tags: Option<Vec<String>>,
    total_tokens: Option<u64>,
    prompt_tokens: Option<u64>,
    prompt_token_details: Value,
    completion_tokens: Option<u64>,
    completion_token_details: Value,
    total_cost: Value,
    prompt_cost: Value,
    completion_cost: Value,
    first_token_time: Option<String>,
    thread_id: Option<String>,
    reference_example_id: Option<String>,
}

/// An amount, which the API writes as text so no digit is lost.
fn amount(v: &Value) -> Option<f64> {
    match v {
        Value::String(s) => s.parse().ok(),
        other => other.as_f64(),
    }
    .filter(|n: &f64| n.is_finite())
}

impl Run {
    fn into_span(mut self, project: &str) -> Result<shape::Item, &'static str> {
        let start = shape::when(&self.start_time).ok_or(NO_TIME)?;
        let raw_trace = self.trace_id.clone().unwrap_or_else(|| self.id.clone());
        let trace_id = shape::trace_id(&raw_trace);
        let place = Place {
            span_id: shape::span_id(&trace_id, &self.id),
            parent_span_id: self.parent_run_id.as_deref().map(|p| shape::span_id(&trace_id, p)),
            trace_id,
            start,
            end: self.end_time.as_deref().and_then(shape::when),
        };
        let is_root = place.parent_span_id.is_none();
        let kind = match self.run_type.as_str() {
            "llm" => SpanKind::ModelGeneration,
            "tool" => SpanKind::ToolCall,
            "retriever" => SpanKind::Retrieval,
            "embedding" => SpanKind::RagEmbedding,
            "chain" => shape::chain(is_root),
            "prompt" | "parser" => SpanKind::ProcessorRun,
            _ => SpanKind::Generic,
        };
        let own = self.extra.get_mut("metadata").map(Value::take);
        let metadata = own.as_ref().and_then(Value::as_object).cloned().unwrap_or_default();
        let called = self.extra.get("invocation_params").cloned().unwrap_or(Value::Null);
        let word = |keys: &[&str]| {
            keys.iter()
                .find_map(|k| metadata.get(*k)?.as_str())
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
        };

        let mut correlation = shape::correlation(project);
        correlation.thread_id = self
            .thread_id
            .take()
            .filter(|t| !t.is_empty())
            // The three names LangSmith itself groups a conversation by.
            .or_else(|| word(&["thread_id", "session_id", "conversation_id"]));
        correlation.session_id = correlation.thread_id.clone();
        correlation.user_id = word(&["user_id"]);
        correlation.release = word(&["revision_id"]);
        correlation.environment = word(&["environment"]);

        let name = if self.name.is_empty() { self.run_type.clone() } else { self.name.clone() };
        let mut span = shape::span(place, name, kind, correlation);
        let failed = self.error.is_some() || self.status.as_deref() == Some("error");
        span.status = match (failed, span.end_time) {
            (true, _) => SpanStatus::Error,
            (false, Some(_)) => SpanStatus::Ok,
            (false, None) => SpanStatus::Unset,
        };
        if failed {
            let whole = self.error.take().unwrap_or_else(|| "failed".to_owned());
            // The API gives the message and the traceback as one text.
            let first = whole.lines().next().unwrap_or_default().to_owned();
            span.error = Some(SpanError {
                stack: (whole.lines().count() > 1).then_some(whole),
                message: first,
                kind: None,
                domain: None,
                retryable: None,
                details: None,
            });
        }
        span.input = present(std::mem::take(&mut self.inputs));
        span.output = present(std::mem::take(&mut self.outputs));
        span.tags = self.tags.take().filter(|t| is_root && !t.is_empty());
        if matches!(kind, SpanKind::ModelGeneration | SpanKind::RagEmbedding) {
            // A step above a model call carries the sum of what is below it.
            // Kept there as well, every total would count each call twice.
            span.usage = self.usage();
            span.cost = self.cost();
            span.model = word(&["ls_model_name"]).or_else(|| {
                ["model", "model_name"]
                    .iter()
                    .find_map(|k| called.get(*k)?.as_str())
                    .map(str::to_owned)
            });
            span.provider = word(&["ls_provider"]);
            span.model_parameters = parameters(&metadata, &called);
            span.time_to_first_token_ms = self
                .first_token_time
                .as_deref()
                .and_then(shape::when)
                .map(|first| (first - start).as_seconds_f64() * 1000.0)
                .filter(|ms| *ms >= 0.0);
        }
        span.metadata = Some(shape::metadata(
            present(Value::Object(metadata)),
            origin(
                "langsmith",
                [
                    ("trace_id", json!(raw_trace)),
                    ("run_id", json!(self.id)),
                    ("run_type", json!(self.run_type)),
                    ("reference_example_id", json!(self.reference_example_id)),
                ],
            ),
        ));
        Ok(shape::Item::Span(Box::new(span)))
    }

    fn usage(&self) -> Option<TokenUsage> {
        let count = |n: Option<u64>| n.filter(|n| *n > 0);
        let (input, output) = (count(self.prompt_tokens), count(self.completion_tokens));
        let total = count(self.total_tokens);
        if input.is_none() && output.is_none() && total.is_none() {
            return None;
        }
        let of = |details: &Value, key: &str| details.get(key).and_then(Value::as_u64);
        let read = of(&self.prompt_token_details, "cache_read");
        let written = of(&self.prompt_token_details, "cache_creation");
        let audio_in = of(&self.prompt_token_details, "audio");
        let reasoning = of(&self.completion_token_details, "reasoning");
        let audio_out = of(&self.completion_token_details, "audio");
        Some(TokenUsage {
            input_tokens: input,
            output_tokens: output,
            total_tokens: total,
            input_details: read.or(written).or(audio_in).map(|_| InputTokenDetails {
                text: None,
                cache_read: read,
                cache_write: written,
                cache_write_5m: None,
                cache_write_1h: None,
                audio: audio_in,
                image: None,
            }),
            output_details: reasoning.or(audio_out).map(|_| OutputTokenDetails {
                text: None,
                reasoning,
                audio: audio_out,
                image: None,
            }),
        })
    }

    /// What LangSmith charged the call at. A call it had no price for is left
    /// to the daemon's price book.
    fn cost(&self) -> Option<Cost> {
        let total = amount(&self.total_cost).filter(|total| *total > 0.0)?;
        Some(Cost {
            currency: "USD".to_owned(),
            input_cost: amount(&self.prompt_cost),
            output_cost: amount(&self.completion_cost),
            total_cost: Some(total),
            price_book: None,
            is_estimated: false,
        })
    }
}

/// `None` for an empty document, which is what an absent one is written as.
fn present(v: Value) -> Option<Value> {
    match v {
        Value::Null => None,
        Value::Object(map) if map.is_empty() => None,
        other => Some(other),
    }
}

fn parameters(metadata: &Map<String, Value>, called: &Value) -> Option<ModelParameters> {
    let given = |keys: [&str; 2]| {
        [metadata.get(keys[0]), called.get(keys[1])].into_iter().flatten().find(|v| !v.is_null())
    };
    let parameters = ModelParameters {
        temperature: given(["ls_temperature", "temperature"]).and_then(Value::as_f64),
        top_p: called.get("top_p").and_then(Value::as_f64),
        top_k: called.get("top_k").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok()),
        max_tokens: given(["ls_max_tokens", "max_tokens"]).and_then(Value::as_u64),
        seed: called.get("seed").and_then(Value::as_i64),
        stop_sequences: given(["ls_stop", "stop"])
            .and_then(|v| serde_json::from_value::<Vec<String>>(v.clone()).ok())
            .filter(|stops| !stops.is_empty()),
        has_response_format: called.get("response_format").is_some_and(|v| !v.is_null()),
    };
    let any = parameters.temperature.is_some()
        || parameters.top_p.is_some()
        || parameters.top_k.is_some()
        || parameters.max_tokens.is_some()
        || parameters.seed.is_some()
        || parameters.stop_sequences.is_some()
        || parameters.has_response_format;
    any.then_some(parameters)
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct FeedbackRow {
    id: String,
    key: String,
    run_id: Option<String>,
    trace_id: Option<String>,
    created_at: String,
    score: Value,
    value: Value,
    comment: Option<String>,
    correction: Value,
    feedback_source: Option<Origin>,
    extra: Value,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Origin {
    #[serde(rename = "type")]
    kind: Option<String>,
    user_id: Option<String>,
}

impl FeedbackRow {
    fn into_item(self, project: &str) -> Result<shape::Item, &'static str> {
        let at = shape::when(&self.created_at).ok_or(NO_TIME)?;
        let Some(raw_trace) = &self.trace_id else {
            return Err("feedback that is on no run");
        };
        let trace_id = shape::trace_id(raw_trace);
        // Feedback on the root run is about the whole trace.
        let span_id = self
            .run_id
            .as_ref()
            .filter(|run| *run != raw_trace)
            .map(|run| shape::span_id(&trace_id, run));
        let words = |v: &Value| match v {
            Value::Null => None,
            Value::String(s) => Some(s.clone()).filter(|s| !s.is_empty()),
            other => Some(other.to_string()),
        };
        let from = self.feedback_source.unwrap_or_default();
        Judgement {
            id: shape::record_id("langsmith", project, &self.id),
            name: self.key,
            trace_id: Some(trace_id),
            span_id,
            number: match &self.score {
                Value::Bool(yes) => Some(f64::from(u8::from(*yes))),
                other => other.as_f64(),
            },
            label: words(&self.value),
            correction: words(&self.correction),
            comment: self.comment.filter(|c| !c.is_empty()),
            source: match from.kind.as_deref() {
                Some("app") => ScoreSource::Manual,
                Some("model" | "auto_eval") => ScoreSource::Offline,
                _ => ScoreSource::Live,
            },
            author: from.user_id,
            at,
            correlation: shape::correlation(project),
            metadata: shape::metadata(
                present(self.extra),
                origin("langsmith", [("feedback_id", json!(self.id))]),
            ),
        }
        .into_item()
        .ok_or("feedback with no value")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_settings_of_a_call_come_from_its_metadata_then_from_how_it_was_called() {
        let row: Run = serde_json::from_value(json!({
            "id": "a", "run_type": "llm", "start_time": "2026-12-01T00:00:00",
            "extra": {"metadata": {"ls_temperature": 0.7, "ls_max_tokens": null},
                      "invocation_params": {"model": "gpt-4o", "temperature": 1, "max_tokens": 9,
                                            "stop": ["END"]}}
        }))
        .unwrap();
        let shape::Item::Span(span) = row.into_span("p").unwrap() else { panic!("not a span") };
        assert_eq!(span.model.as_deref(), Some("gpt-4o"));
        let read = span.model_parameters.unwrap();
        assert_eq!(read.temperature, Some(0.7));
        assert_eq!(read.max_tokens, Some(9));
        assert_eq!(read.stop_sequences, Some(vec!["END".to_owned()]));
    }
}
