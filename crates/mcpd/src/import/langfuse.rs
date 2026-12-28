//! Langfuse, read through its public API.
//!
//! A deployment has one of two sets of read endpoints. The newer one lists
//! observations with the trace's fields on each. An older self-hosted one
//! answers that path with 404 or 501, and there the traces are listed and read
//! one by one.

use super::http::{self, Refused};
use super::shape::{self, origin, Judgement, Page, Place, NO_TIME, UNREADABLE};
use super::{Source, Window};
use crate::api_cli::segment;
use anyhow::{Context, Result};
use mcpd_core::{
    Cost, InputTokenDetails, ModelParameters, OutputTokenDetails, ScoreSource, SpanError, SpanKind,
    SpanStatus, TokenUsage,
};
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use time::format_description::well_known::Rfc3339;

/// How to reach the project.
#[derive(Debug, clap::Args)]
pub(super) struct Account {
    /// The Langfuse deployment.
    #[arg(long, env = "LANGFUSE_BASE_URL", default_value = "https://cloud.langfuse.com")]
    url: String,
    /// The project's public key, pk-lf-...
    #[arg(long, env = "LANGFUSE_PUBLIC_KEY")]
    public_key: String,
    /// The project's secret key, sk-lf-...
    #[arg(long, env = "LANGFUSE_SECRET_KEY", hide_env_values = true)]
    secret_key: String,
}

const WHOM: &str = "Langfuse";
const OBSERVATIONS_PER_PAGE: &str = "250";
const SCORES_PER_PAGE: u32 = 100;
const TRACES_PER_PAGE: u32 = 25;
/// Langfuse cuts a longer metadata value to this many characters unless its
/// key is asked for by name.
const METADATA_CUT: usize = 200;
/// How many characters of metadata keys go into one URL.
const KEYS_PER_REQUEST: usize = 3000;

pub(super) struct Langfuse {
    client: reqwest::Client,
    url: String,
    public_key: String,
    secret_key: String,
    project: String,
}

/// Where a page starts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "at")]
pub(super) enum Position {
    Observations {
        cursor: Option<String>,
    },
    /// The traces of an older deployment, from page 1.
    Traces {
        page: u32,
    },
    Scores {
        cursor: Option<String>,
    },
    /// The scores of an older deployment. `path` is the one that answered.
    ScorePages {
        path: OldScores,
        page: u32,
    },
}

/// The two paths older deployments list scores at, newest first.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum OldScores {
    V2,
    V1,
}

impl OldScores {
    const fn path(self) -> &'static str {
        match self {
            Self::V2 => "/api/public/v2/scores",
            Self::V1 => "/api/public/scores",
        }
    }
}

/// Whether the deployment does not have this endpoint, as opposed to having
/// refused this request.
fn absent(e: &Refused) -> bool {
    matches!(
        e.status,
        Some(StatusCode::NOT_FOUND | StatusCode::NOT_IMPLEMENTED | StatusCode::METHOD_NOT_ALLOWED)
    )
}

impl Langfuse {
    pub(super) fn open(account: &Account, project: &str) -> Result<Self> {
        Ok(Self {
            client: http::client(),
            url: account.url.trim_end_matches('/').to_owned(),
            public_key: account.public_key.clone(),
            secret_key: account.secret_key.clone(),
            project: project.to_owned(),
        })
    }

    async fn get(&self, path: &str, query: &[(&str, &str)]) -> Result<Value, Refused> {
        let url = format!("{}{path}", self.url);
        http::json(WHOM, || {
            self.client.get(&url).basic_auth(&self.public_key, Some(&self.secret_key)).query(query)
        })
        .await
    }

    async fn observations(&self, window: Window, cursor: Option<&str>) -> Result<Page<Position>> {
        let (from, to) = (window.since.format(&Rfc3339)?, window.until.format(&Rfc3339)?);
        let mut query = vec![("fromStartTime", from.as_str()), ("toStartTime", to.as_str())];
        query.push(("limit", OBSERVATIONS_PER_PAGE));
        query.extend(cursor.map(|c| ("cursor", c)));

        let mut all = query.clone();
        all.push((
            "fields",
            "core,basic,time,io,metadata,model,usage,prompt,metrics,trace_context",
        ));
        let answer = match self.get("/api/public/v2/observations", &all).await {
            Err(e) if cursor.is_none() && absent(&e) => {
                return Ok(Page::ending(Some(Position::Traces { page: 1 })));
            }
            other => other?,
        };
        let listed: Listed = read(answer, "a list of observations")?;
        let next = Position::next(listed.meta.cursor.clone(), |cursor| Position::Observations {
            cursor: Some(cursor),
        });
        let mut rows = listed.data;
        self.uncut_metadata(&query, &mut rows).await?;

        let mut page = Page::ending(next.or(Some(Position::Scores { cursor: None })));
        for row in rows {
            match serde_json::from_value::<Observation>(row) {
                Ok(o) => page.push(o.into_span(&self.project, None)),
                Err(_) => page.skipped.push(UNREADABLE),
            }
        }
        Ok(page)
    }

    /// Ask again for the metadata values the list cut short, by their keys.
    async fn uncut_metadata(&self, query: &[(&str, &str)], rows: &mut [Value]) -> Result<()> {
        let mut keys = BTreeSet::new();
        for row in &*rows {
            let Some(metadata) = row.get("metadata").and_then(Value::as_object) else { continue };
            keys.extend(
                metadata
                    .iter()
                    .filter(|(k, v)| {
                        // The list of keys is joined by commas, so a key with
                        // one in it cannot be asked for.
                        !k.contains(',')
                            && v.as_str().is_some_and(|s| s.chars().count() >= METADATA_CUT)
                    })
                    .map(|(k, _)| k.clone()),
            );
        }
        let mut requests: Vec<String> = Vec::new();
        for key in keys {
            match requests.last_mut() {
                Some(joined) if joined.len() + key.len() < KEYS_PER_REQUEST => {
                    joined.push(',');
                    joined.push_str(&key);
                }
                _ => requests.push(key),
            }
        }
        for keys in requests {
            let mut query = query.to_vec();
            query.push(("fields", "core,metadata"));
            query.push(("expandMetadata", &keys));
            let whole: Listed =
                read(self.get("/api/public/v2/observations", &query).await?, "observations")?;
            let by_id: BTreeMap<&str, &Value> = whole
                .data
                .iter()
                .filter_map(|r| Some((r.get("id")?.as_str()?, r.get("metadata")?)))
                .collect();
            for row in &mut *rows {
                let id = row.get("id").and_then(Value::as_str).unwrap_or_default().to_owned();
                let Some(whole) = by_id.get(id.as_str()) else { continue };
                for key in keys.split(',') {
                    if let (Some(v), Some(Value::Object(into))) =
                        (whole.get(key), row.get_mut("metadata"))
                    {
                        into.insert(key.to_owned(), v.clone());
                    }
                }
            }
        }
        Ok(())
    }

    async fn traces(&self, window: Window, number: u32) -> Result<Page<Position>> {
        let (from, to) = (window.since.format(&Rfc3339)?, window.until.format(&Rfc3339)?);
        let (page, limit) = (number.to_string(), TRACES_PER_PAGE.to_string());
        let answer = self
            .get(
                "/api/public/traces",
                &[
                    ("page", &page),
                    ("limit", &limit),
                    ("fromTimestamp", &from),
                    ("toTimestamp", &to),
                    ("orderBy", "timestamp.asc"),
                    ("fields", "core"),
                ],
            )
            .await?;
        let listed: Listed = read(answer, "a list of traces")?;
        let next = listed.after(number).map(|page| Position::Traces { page });
        let mut page = Page::ending(next.or(Some(Position::Scores { cursor: None })));
        for row in listed.data {
            let Some(id) = row.get("id").and_then(Value::as_str) else {
                page.skipped.push(UNREADABLE);
                continue;
            };
            let id = segment(id);
            let whole = match self.get(&format!("/api/public/traces/{id}"), &[]).await {
                Err(e) if e.status == Some(StatusCode::NOT_FOUND) => {
                    page.skipped.push("a trace that was deleted during the import");
                    continue;
                }
                other => other?,
            };
            match serde_json::from_value::<Trace>(whole) {
                Ok(trace) => trace.into_page(&self.project, &mut page),
                Err(_) => page.skipped.push(UNREADABLE),
            }
        }
        Ok(page)
    }

    async fn scores(&self, window: Window, cursor: Option<&str>) -> Result<Page<Position>> {
        let (from, to) = (window.since.format(&Rfc3339)?, window.until.format(&Rfc3339)?);
        let limit = SCORES_PER_PAGE.to_string();
        let mut query = vec![
            ("fromTimestamp", from.as_str()),
            ("toTimestamp", to.as_str()),
            ("limit", limit.as_str()),
            ("fields", "details,subject,annotation"),
        ];
        query.extend(cursor.map(|c| ("cursor", c)));
        let answer = match self.get("/api/public/v3/scores", &query).await {
            Err(e) if cursor.is_none() && absent(&e) => {
                return Ok(Page::ending(Some(Position::ScorePages {
                    path: OldScores::V2,
                    page: 1,
                })));
            }
            other => other?,
        };
        let listed: Listed = read(answer, "a list of scores")?;
        let next = Position::next(listed.meta.cursor.clone(), |cursor| Position::Scores {
            cursor: Some(cursor),
        });
        Ok(self.judgements(listed.data, Page::ending(next)))
    }

    async fn score_pages(
        &self,
        window: Window,
        path: OldScores,
        number: u32,
    ) -> Result<Page<Position>> {
        let (from, to) = (window.since.format(&Rfc3339)?, window.until.format(&Rfc3339)?);
        let (page, limit) = (number.to_string(), SCORES_PER_PAGE.to_string());
        let query = [
            ("page", page.as_str()),
            ("limit", &limit),
            ("fromTimestamp", &from),
            ("toTimestamp", &to),
        ];
        let answer = match self.get(path.path(), &query).await {
            Err(e) if path == OldScores::V2 && absent(&e) => {
                return Ok(Page::ending(Some(Position::ScorePages {
                    path: OldScores::V1,
                    page: 1,
                })));
            }
            other => other?,
        };
        let listed: Listed = read(answer, "a list of scores")?;
        let next = listed.after(number).map(|page| Position::ScorePages { path, page });
        Ok(self.judgements(listed.data, Page::ending(next)))
    }

    fn judgements(&self, rows: Vec<Value>, mut page: Page<Position>) -> Page<Position> {
        for row in rows {
            match serde_json::from_value::<ScoreRow>(row) {
                Ok(score) => page.push(score.into_item(&self.project)),
                Err(_) => page.skipped.push(UNREADABLE),
            }
        }
        page
    }
}

impl Source for Langfuse {
    type Position = Position;
    const NAME: &'static str = "langfuse";

    fn describe(&self) -> String {
        format!("{} with key {}", self.url, self.public_key)
    }

    fn start(&self) -> Position {
        Position::Observations { cursor: None }
    }

    async fn page(&self, window: Window, at: &Position) -> Result<Page<Position>> {
        match at {
            Position::Observations { cursor } => self.observations(window, cursor.as_deref()).await,
            Position::Traces { page } => self.traces(window, *page).await,
            Position::Scores { cursor } => self.scores(window, cursor.as_deref()).await,
            Position::ScorePages { path, page } => self.score_pages(window, *path, *page).await,
        }
    }
}

impl Position {
    /// The position after a cursor, when the source gave one.
    fn next(cursor: Option<String>, at: impl Fn(String) -> Self) -> Option<Self> {
        cursor.filter(|c| !c.is_empty()).map(at)
    }
}

fn read<T: serde::de::DeserializeOwned>(v: Value, what: &str) -> Result<T> {
    serde_json::from_value(v).with_context(|| format!("Langfuse did not answer with {what}"))
}

/// A page of either kind of listing.
#[derive(Debug, Deserialize)]
struct Listed {
    data: Vec<Value>,
    #[serde(default)]
    meta: Meta,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Meta {
    cursor: Option<String>,
    total_pages: Option<u32>,
}

impl Listed {
    /// The page after this numbered one.
    fn after(&self, number: u32) -> Option<u32> {
        let more = self.meta.total_pages.map_or(!self.data.is_empty(), |total| number < total);
        more.then(|| number + 1)
    }
}

/// A trace of an older deployment. Its name, input and output are its own, not
/// those of an observation.
#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Trace {
    id: String,
    timestamp: String,
    name: Option<String>,
    input: Value,
    output: Value,
    metadata: Value,
    user_id: Option<String>,
    session_id: Option<String>,
    release: Option<String>,
    version: Option<String>,
    environment: Option<String>,
    tags: Option<Vec<String>>,
    observations: Vec<Value>,
}

impl Trace {
    fn into_page(mut self, project: &str, page: &mut Page<Position>) {
        let mut observations = Vec::new();
        for row in std::mem::take(&mut self.observations) {
            match serde_json::from_value::<Observation>(row) {
                Ok(o) => observations.push(o),
                Err(_) => page.skipped.push(UNREADABLE),
            }
        }
        // One observation with no parent is the run. With none or several, the
        // trace itself is made the root above them.
        let roots = observations.iter().filter(|o| o.parent().is_none()).count();
        let id = shape::trace_id(&self.id);
        let above = (roots != 1).then(|| shape::span_id(&id, &format!("trace/{}", self.id)));
        if let Some(root) = &above {
            page.push(self.root(&id, root, &observations, project));
        }
        for mut o in observations {
            o.trace_id = Some(self.id.clone());
            o.user_id = self.user_id.clone();
            o.session_id = self.session_id.clone();
            o.release = self.release.clone();
            o.tags = self.tags.clone();
            o.trace_name = self.name.clone();
            if o.environment.is_none() {
                o.environment = self.environment.clone();
            }
            if above.is_none() && o.parent().is_none() {
                if o.input.is_null() {
                    o.input = self.input.clone();
                }
                if o.output.is_null() {
                    o.output = self.output.clone();
                }
                o.trace_metadata = shape::unpack(self.metadata.clone());
            }
            page.push(o.into_span(project, above.as_deref()));
        }
    }

    fn root(
        &self,
        trace_id: &str,
        span_id: &str,
        observations: &[Observation],
        project: &str,
    ) -> Result<shape::Item, &'static str> {
        let start = shape::when(&self.timestamp).ok_or(NO_TIME)?;
        let starts = observations.iter().filter_map(|o| shape::when(&o.start_time));
        let ends = observations.iter().filter_map(|o| shape::when(o.end_time.as_deref()?));
        let place = Place {
            trace_id: trace_id.to_owned(),
            span_id: span_id.to_owned(),
            parent_span_id: None,
            start: starts.min().map_or(start, |first| first.min(start)),
            end: Some(ends.max().unwrap_or(start)),
        };
        let mut correlation = shape::correlation(project);
        correlation.environment = self.environment.clone();
        correlation.session_id = self.session_id.clone();
        correlation.thread_id = self.session_id.clone();
        correlation.user_id = self.user_id.clone();
        correlation.release = self.release.clone();
        let name = self.name.clone().unwrap_or_else(|| "trace".to_owned());
        let mut span = shape::span(place, name, SpanKind::WorkflowRun, correlation);
        span.status = if observations.iter().any(Observation::failed) {
            SpanStatus::Error
        } else {
            SpanStatus::Ok
        };
        span.input = shape::unpack(self.input.clone());
        span.output = shape::unpack(self.output.clone());
        span.tags = self.tags.clone().filter(|t| !t.is_empty());
        span.metadata = Some(shape::metadata(
            shape::unpack(self.metadata.clone()),
            origin("langfuse", [("trace_id", json!(self.id)), ("version", json!(self.version))]),
        ));
        Ok(shape::Item::Span(Box::new(span)))
    }
}

/// An observation, from either set of endpoints. Neither set has every field.
#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Observation {
    id: String,
    trace_id: Option<String>,
    parent_observation_id: Option<String>,
    is_root_observation: Option<bool>,
    #[serde(rename = "type")]
    kind: String,
    name: Option<String>,
    start_time: String,
    end_time: Option<String>,
    completion_start_time: Option<String>,
    level: Option<String>,
    status_message: Option<String>,
    version: Option<String>,
    environment: Option<String>,
    user_id: Option<String>,
    session_id: Option<String>,
    input: Value,
    output: Value,
    metadata: Value,
    model: Option<String>,
    model_parameters: Value,
    usage: Value,
    usage_details: Option<Map<String, Value>>,
    cost_details: Option<Map<String, Value>>,
    total_cost: Option<f64>,
    calculated_total_cost: Option<f64>,
    prompt_name: Option<String>,
    prompt_version: Option<i64>,
    tags: Option<Vec<String>>,
    release: Option<String>,
    trace_name: Option<String>,
    /// An older deployment's metadata on the trace this is the root of.
    #[serde(skip)]
    trace_metadata: Option<Value>,
}

impl Observation {
    fn parent(&self) -> Option<&str> {
        self.parent_observation_id.as_deref().filter(|p| !p.is_empty())
    }

    fn failed(&self) -> bool {
        self.level.as_deref() == Some("ERROR")
    }

    /// `above` is the root made for a trace whose observations have none.
    fn into_span(
        mut self,
        project: &str,
        above: Option<&str>,
    ) -> Result<shape::Item, &'static str> {
        let start = shape::when(&self.start_time).ok_or(NO_TIME)?;
        // An observation outside any trace is a run of its own.
        let raw_trace = self.trace_id.clone().unwrap_or_else(|| self.id.clone());
        let trace_id = shape::trace_id(&raw_trace);
        let parent = self.parent().map(|p| shape::span_id(&trace_id, p));
        // A root of the application whose parent is in another system.
        let foreign = self.is_root_observation == Some(true) && parent.is_some();
        let is_event = self.kind == "EVENT";
        let place = Place {
            span_id: shape::span_id(&trace_id, &self.id),
            trace_id,
            parent_span_id: if foreign {
                None
            } else {
                parent.clone().or_else(|| above.map(str::to_owned))
            },
            start,
            end: self.end_time.as_deref().and_then(shape::when).or(is_event.then_some(start)),
        };
        let is_root = place.parent_span_id.is_none();
        let kind = match self.kind.as_str() {
            "GENERATION" => SpanKind::ModelGeneration,
            "AGENT" => SpanKind::AgentRun,
            "TOOL" => SpanKind::ToolCall,
            "CHAIN" => shape::chain(is_root),
            "RETRIEVER" => SpanKind::Retrieval,
            "EMBEDDING" => SpanKind::RagEmbedding,
            "EVALUATOR" => SpanKind::ScorerRun,
            "GUARDRAIL" => SpanKind::Guardrail,
            _ => SpanKind::Generic,
        };
        let own_name = self.name.clone().filter(|n| !n.is_empty());
        let name = self
            .trace_name
            .clone()
            .filter(|n| is_root && !n.is_empty())
            .or_else(|| own_name.clone())
            .unwrap_or_else(|| self.kind.to_ascii_lowercase());

        let mut correlation = shape::correlation(project);
        correlation.environment = self.environment.take();
        correlation.session_id = self.session_id.clone();
        correlation.thread_id = self.session_id.take();
        correlation.user_id = self.user_id.take();
        correlation.release = self.release.take();

        let mut span = shape::span(place, name, kind, correlation);
        span.external_parent_span_id = parent.filter(|_| foreign);
        span.is_event = is_event;
        span.status = match (self.failed(), span.end_time) {
            (true, _) => SpanStatus::Error,
            (false, Some(_)) => SpanStatus::Ok,
            (false, None) => SpanStatus::Unset,
        };
        if self.failed() {
            span.error = Some(SpanError {
                message: self.status_message.clone().unwrap_or_else(|| "failed".to_owned()),
                kind: None,
                stack: None,
                domain: None,
                retryable: None,
                details: None,
            });
        }
        span.input = shape::unpack(std::mem::take(&mut self.input));
        span.output = shape::unpack(std::mem::take(&mut self.output));
        span.tags = self.tags.take().filter(|t| is_root && !t.is_empty());
        span.usage = self.usage();
        span.cost = self.cost();
        span.model_parameters = self.parameters();
        span.time_to_first_token_ms = self
            .completion_start_time
            .as_deref()
            .and_then(shape::when)
            .map(|first| (first - start).as_seconds_f64() * 1000.0)
            .filter(|ms| *ms >= 0.0);
        span.model = self.model.take().filter(|m| !m.is_empty());
        if let (Some(name), Some(version)) = (&self.prompt_name, self.prompt_version) {
            // The link a prompt's page finds its runs by.
            span.attributes = Some(json!({
                mcpd_store::PROMPT_NAME_ATTRIBUTE: name,
                mcpd_store::PROMPT_VERSION_ATTRIBUTE: version,
            }));
        }
        span.metadata = Some(shape::metadata(
            shape::unpack(std::mem::take(&mut self.metadata)),
            origin(
                "langfuse",
                [
                    ("trace_id", json!(raw_trace)),
                    ("observation_id", json!(self.id)),
                    ("name", json!(own_name)),
                    ("type", json!(self.kind)),
                    ("level", json!(self.level)),
                    ("status_message", json!(self.status_message)),
                    ("version", json!(self.version)),
                    ("trace_metadata", json!(self.trace_metadata)),
                ],
            ),
        ));
        Ok(shape::Item::Span(Box::new(span)))
    }

    /// Langfuse counts each kind of token under a name of the sender's choice.
    /// Every name with `input` in it is input, and likewise for output, which
    /// is how Langfuse adds them up as well.
    fn usage(&self) -> Option<TokenUsage> {
        let empty = Map::new();
        let named = self
            .usage_details
            .as_ref()
            .filter(|m| !m.is_empty())
            .or_else(|| self.usage.as_object())
            .unwrap_or(&empty);
        let counts: Vec<(String, u64)> = named
            .iter()
            .filter_map(|(k, v)| {
                let n = v.as_f64().filter(|n| *n >= 0.0)?;
                Some((k.to_ascii_lowercase(), n as u64))
            })
            .collect();
        let sum = |keep: &dyn Fn(&str) -> bool| {
            let mut found = counts.iter().filter(|(k, _)| keep(k)).map(|(_, n)| *n).peekable();
            found.peek()?;
            Some(found.sum::<u64>())
        };
        let written = |k: &str| k.contains("cache") && (k.contains("creat") || k.contains("write"));
        let input = sum(&|k| k.contains("input"));
        let output = sum(&|k| k.contains("output"));
        let total = counts.iter().find(|(k, _)| k == "total").map(|(_, n)| *n);
        if input.is_none() && output.is_none() && total.is_none() {
            return None;
        }
        let cache_read = sum(&|k| k.contains("input") && k.contains("cache") && !written(k));
        let cache_write = sum(&|k| k.contains("input") && written(k));
        let audio_in = sum(&|k| k.contains("input") && k.contains("audio"));
        let reasoning = sum(&|k| k.contains("output") && k.contains("reason"));
        let audio_out = sum(&|k| k.contains("output") && k.contains("audio"));
        Some(TokenUsage {
            input_tokens: input,
            output_tokens: output,
            total_tokens: total,
            input_details: (cache_read.or(cache_write).or(audio_in)).map(|_| InputTokenDetails {
                text: None,
                cache_read,
                cache_write,
                cache_write_5m: None,
                cache_write_1h: None,
                audio: audio_in,
                image: None,
            }),
            output_details: (reasoning.or(audio_out)).map(|_| OutputTokenDetails {
                text: None,
                reasoning,
                audio: audio_out,
                image: None,
            }),
        })
    }

    /// What Langfuse charged the call at, kept so an old month still adds up.
    /// A call it had no price for is left to the daemon's price book.
    fn cost(&self) -> Option<Cost> {
        let empty = Map::new();
        let named = self.cost_details.as_ref().unwrap_or(&empty);
        let sum = |word: &str| {
            let mut found = named
                .iter()
                .filter(|(k, _)| k.to_ascii_lowercase().contains(word))
                .filter_map(|(_, v)| v.as_f64())
                .peekable();
            found.peek()?;
            Some(found.sum::<f64>())
        };
        let total = named
            .get("total")
            .and_then(Value::as_f64)
            .or(self.total_cost)
            .or(self.calculated_total_cost)
            .filter(|total| *total > 0.0)?;
        Some(Cost {
            currency: "USD".to_owned(),
            input_cost: sum("input"),
            output_cost: sum("output"),
            total_cost: Some(total),
            price_book: None,
            is_estimated: false,
        })
    }

    fn parameters(&self) -> Option<ModelParameters> {
        let given = match &self.model_parameters {
            Value::String(s) => serde_json::from_str(s).unwrap_or(Value::Null),
            other => other.clone(),
        };
        let given = given.as_object().filter(|m| !m.is_empty())?;
        // Each value may be a number or the same number as text.
        let number = |keys: &[&str]| {
            keys.iter().find_map(|k| match given.get(*k)? {
                Value::String(s) => s.parse::<f64>().ok(),
                v => v.as_f64(),
            })
        };
        let whole = |keys: &[&str]| number(keys).filter(|n| *n >= 0.0).map(|n| n as u64);
        let parameters = ModelParameters {
            temperature: number(&["temperature"]),
            top_p: number(&["top_p", "topP"]),
            top_k: whole(&["top_k", "topK"]).and_then(|n| u32::try_from(n).ok()),
            max_tokens: whole(&["max_tokens", "maxTokens", "max_completion_tokens"]),
            seed: number(&["seed"]).map(|n| n as i64),
            stop_sequences: None,
            has_response_format: given.contains_key("response_format"),
        };
        let any = parameters.temperature.is_some()
            || parameters.top_p.is_some()
            || parameters.top_k.is_some()
            || parameters.max_tokens.is_some()
            || parameters.seed.is_some()
            || parameters.has_response_format;
        any.then_some(parameters)
    }
}

/// A score, from any of the three listings.
#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct ScoreRow {
    id: String,
    name: String,
    source: String,
    timestamp: String,
    environment: Option<String>,
    data_type: Option<String>,
    value: Value,
    string_value: Option<String>,
    comment: Option<String>,
    metadata: Value,
    author_user_id: Option<String>,
    subject: Option<Subject>,
    trace_id: Option<String>,
    observation_id: Option<String>,
    session_id: Option<String>,
}

/// What a score is about, in the newest listing.
#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Subject {
    kind: String,
    id: String,
    trace_id: Option<String>,
}

impl ScoreRow {
    fn into_item(mut self, project: &str) -> Result<shape::Item, &'static str> {
        let at = shape::when(&self.timestamp).ok_or(NO_TIME)?;
        if let Some(subject) = self.subject.take() {
            match subject.kind.to_ascii_lowercase().as_str() {
                "trace" => self.trace_id = Some(subject.id),
                "observation" => {
                    self.trace_id = subject.trace_id;
                    self.observation_id = Some(subject.id);
                }
                "session" => self.session_id = Some(subject.id),
                _ => {}
            }
        }
        if self.trace_id.is_none() && self.session_id.is_none() {
            return Err("a score that is on no trace and no session");
        }
        let trace_id = self.trace_id.as_deref().map(shape::trace_id);
        let span_id = trace_id
            .as_deref()
            .zip(self.observation_id.as_deref())
            .map(|(trace, id)| shape::span_id(trace, id));
        let mut correlation = shape::correlation(project);
        correlation.environment = self.environment;
        correlation.session_id = self.session_id.clone();
        correlation.thread_id = self.session_id;

        let words = self.string_value.or_else(|| self.value.as_str().map(str::to_owned));
        let data_type = self.data_type.unwrap_or_default().to_ascii_uppercase();
        let number = match &self.value {
            Value::Bool(yes) => Some(f64::from(u8::from(*yes))),
            // An older listing answers a category with 0 when the category has
            // no number, so the number says nothing.
            _ if matches!(data_type.as_str(), "CATEGORICAL" | "TEXT" | "CORRECTION") => None,
            v => v.as_f64(),
        };
        let (label, correction) = match data_type.as_str() {
            "CORRECTION" => (None, words),
            "BOOLEAN" => (number.map(|n| (n != 0.0).to_string()), None),
            _ => (words, None),
        };
        Judgement {
            id: shape::record_id("langfuse", project, &self.id),
            name: self.name,
            trace_id,
            span_id,
            number,
            label,
            correction,
            comment: self.comment.filter(|c| !c.is_empty()),
            source: match self.source.as_str() {
                "ANNOTATION" => ScoreSource::Manual,
                "EVAL" => ScoreSource::Offline,
                _ => ScoreSource::Live,
            },
            author: self.author_user_id,
            at,
            correlation,
            metadata: shape::metadata(
                shape::unpack(self.metadata),
                origin("langfuse", [("score_id", json!(self.id))]),
            ),
        }
        .into_item()
        .ok_or("a score with no value")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(row: Value) -> mcpd_core::Span {
        let row: Observation = serde_json::from_value(row).unwrap();
        match row.into_span("p", None).unwrap() {
            shape::Item::Span(s) => *s,
            other => panic!("not a span: {other:?}"),
        }
    }

    #[test]
    fn the_settings_of_a_call_are_read_from_numbers_or_text() {
        let row = |parameters: Value| {
            span(json!({"id": "a", "type": "GENERATION", "startTime": "2026-12-01T00:00:00Z",
                        "modelParameters": parameters}))
            .model_parameters
        };
        let read = row(json!("{\"temperature\":\"0.2\",\"max_tokens\":300}")).unwrap();
        assert_eq!((read.temperature, read.max_tokens), (Some(0.2), Some(300)));
        assert_eq!(row(json!({"topP": 0.9})).unwrap().top_p, Some(0.9));
        assert_eq!(row(json!({"tone": "kind"})), None);
        assert_eq!(row(Value::Null), None);
    }

    #[test]
    fn a_call_with_no_price_is_left_to_the_price_book() {
        let priced = |cost: Value| {
            span(json!({"id": "a", "type": "GENERATION", "startTime": "2026-12-01T00:00:00Z",
                        "usageDetails": {"input": 3}, "costDetails": cost}))
        };
        assert_eq!(priced(json!({})).cost, None);
        assert_eq!(priced(json!({"total": 0})).cost, None);
        assert_eq!(priced(json!({"total": 0.5})).cost.unwrap().total_cost, Some(0.5));
        assert_eq!(priced(json!({})).usage.unwrap().input_tokens, Some(3));
    }

    #[test]
    fn a_top_whose_parent_is_in_another_system_is_still_a_top() {
        let s = span(json!({"id": "b7ad6b7169203331", "parentObservationId": "00f067aa0ba902b7",
                            "isRootObservation": true, "type": "SPAN", "name": "handler",
                            "startTime": "2026-12-01T00:00:00Z"}));
        assert!(s.is_root);
        assert_eq!(s.parent_span_id, None);
        assert_eq!(s.external_parent_span_id.as_deref(), Some("00f067aa0ba902b7"));
        assert_eq!(s.status, SpanStatus::Unset, "it has not ended");
    }
}
