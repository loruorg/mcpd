//! OpenTelemetry ingest.
//!
//! This module is the reason mcpd works with code it has never heard of. Point
//! any OpenTelemetry SDK at `/v1/traces` and its spans become mcpd spans, with
//! the two semantic conventions the AI ecosystem actually uses — OpenTelemetry's
//! `gen_ai.*` and Arize's OpenInference `llm.*` — mapped onto the native model.
//!
//! Both encodings are decoded here: JSON in this file, protobuf in
//! [`protobuf`]. Both lower into the same [`OtlpSpan`], so the mapping below is
//! the single place semantic conventions are interpreted and the two encodings
//! cannot drift apart.
//!
//! One structural decision is worth knowing before you read: OpenTelemetry
//! records a point in time inside a span as a span *event*, and mcpd models a
//! point in time as a span of its own with `is_event` set. [`to_spans`] is
//! where an OTLP request becomes mcpd spans, and it is the function the ingest
//! door calls; [`to_span`] maps a single span and cannot answer either of the
//! questions that need the whole request.

use crate::{
    ids, Correlation, Cost, InputTokenDetails, OutputTokenDetails, Span, SpanError, SpanKind,
    SpanStatus, TokenUsage,
};
use serde_json::{Map, Value};
use time::OffsetDateTime;

mod payload;
pub mod protobuf;

/// W3C trace-flags bit 0, carried in the low byte of OTLP's `flags`: the
/// upstream sampled this trace.
const TRACE_FLAG_SAMPLED: u32 = 0x0000_0001;

/// OTLP's `SPAN_FLAGS_CONTEXT_HAS_IS_REMOTE_MASK`. When this bit is clear the
/// producer said nothing about the parent, which is not the same as saying the
/// parent is local.
const SPAN_FLAG_HAS_IS_REMOTE: u32 = 0x0000_0100;

/// OTLP's `SPAN_FLAGS_CONTEXT_IS_REMOTE_MASK`: the parent context arrived from
/// another process, rather than being a span the same tracer created.
const SPAN_FLAG_IS_REMOTE: u32 = 0x0000_0200;

/// How many links or events mcpd reads from a single span.
///
/// An event becomes a stored span, so an unbounded list is a fan-out rather
/// than a large field: a thousand spans carrying a thousand events each is a
/// million rows out of one request. 128 is what the OpenTelemetry SDKs cap
/// their own per-span link and event counts at by default, so a conforming
/// producer is never truncated by this.
pub(crate) const MAX_PER_SPAN: usize = 128;

/// Who served a model call. `gen_ai.system` is the name OpenTelemetry used
/// before `gen_ai.provider.name`, and most instrumentations still send it.
const PROVIDER: &[&str] =
    &["gen_ai.provider.name", "gen_ai.system", "llm.provider", "mcpd.provider"];

/// OpenClaw's record of what a whole turn used.
const OPENCLAW_SUM: &str = "openclaw.model.usage";

/// OTLP's `SPAN_KIND_CLIENT`.
const SPAN_KIND_CLIENT: i32 = 3;

/// The attribute `to_span` records OTLP's `flags` under.
///
/// The mcpd span model has no column for it, and two decisions need it after
/// the door has closed: the sampler must honour an upstream `sampled` bit
/// ([`upstream_sampled`]), and [`to_spans`] reads the "parent is remote" bits.
/// This is the only attribute mcpd adds to a producer's own, and keeping it is
/// also what lets a reader explain either decision afterwards.
pub const FLAGS_ATTRIBUTE: &str = "mcpd.otlp.flags";

/// A decoded OTLP span, independent of whether it arrived as JSON or protobuf.
#[derive(Debug, Clone, Default)]
pub struct OtlpSpan {
    /// Hex trace id.
    pub trace_id: String,
    /// Hex span id.
    pub span_id: String,
    /// Hex parent span id, when not a root.
    pub parent_span_id: Option<String>,
    /// Span name.
    pub name: String,
    /// OTLP's `SpanKind`: 1 internal, 2 server, 3 client, 4 producer, 5
    /// consumer. Zero means the producer stated nothing.
    pub otlp_kind: i32,
    /// Start time, nanoseconds since the Unix epoch.
    pub start_unix_nano: u128,
    /// End time, nanoseconds since the Unix epoch. Zero means still running.
    pub end_unix_nano: u128,
    /// Flattened span attributes.
    pub attributes: Map<String, Value>,
    /// Flattened resource attributes, which carry service identity.
    pub resource: Map<String, Value>,
    /// Status code: 0 unset, 1 ok, 2 error.
    pub status_code: i32,
    /// Status message, usually an error string.
    pub status_message: Option<String>,
    /// OTLP's `flags`. Bits 0 to 7 are the W3C trace flags, so bit 0 is the
    /// sampled bit; bits 8 and 9 say whether the parent context is remote.
    ///
    /// Zero means the producer stated nothing, not "not sampled". OTLP says a
    /// reader must not assume any bit is zero when the whole value is zero,
    /// because a field left at its proto3 default is absent from the wire.
    pub flags: u32,
    /// Causal references this span declared to other spans or traces.
    pub links: Vec<OtlpLink>,
    /// Point-in-time records inside this span.
    pub events: Vec<OtlpEvent>,
}

impl OtlpSpan {
    /// Whether the flags state that this span's parent context is remote.
    ///
    /// `None` when the producer never set the "has is remote" bit, which is
    /// the ordinary case for an SDK older than OTLP 1.1 and is different from
    /// stating that the parent is local.
    #[must_use]
    pub const fn parent_is_remote(&self) -> Option<bool> {
        if self.flags & SPAN_FLAG_HAS_IS_REMOTE == 0 {
            None
        } else {
            Some(self.flags & SPAN_FLAG_IS_REMOTE != 0)
        }
    }
}

/// A link decoded from an OTLP span, before it becomes a [`crate::SpanLink`].
#[derive(Debug, Clone, Default)]
pub struct OtlpLink {
    /// Hex trace id of whatever this link points at.
    pub trace_id: String,
    /// Hex span id, when the link names one span rather than a whole trace.
    pub span_id: Option<String>,
    /// The link's own attributes.
    pub attributes: Map<String, Value>,
}

/// A point-in-time record inside an OTLP span.
///
/// OpenTelemetry calls these span events. `span.recordException(e)` produces
/// one named `exception`, and it is the only place a stack trace appears in a
/// stock OpenTelemetry SDK.
#[derive(Debug, Clone, Default)]
pub struct OtlpEvent {
    /// When it happened, nanoseconds since the Unix epoch. Zero when the
    /// producer did not say.
    pub time_unix_nano: u128,
    /// The event name. `exception` is the one OpenTelemetry gives a meaning.
    pub name: String,
    /// The event's own attributes.
    pub attributes: Map<String, Value>,
}

/// Read an OTLP/JSON `ExportTraceServiceRequest` into flat spans.
///
/// Malformed spans are skipped rather than failing the whole batch: a
/// collector that rejects ten thousand good spans because one was bad is a
/// collector people turn off.
///
/// # Errors
/// Returns [`crate::Error::Otlp`] only when the top-level document is not the
/// expected shape.
pub fn decode_json(body: &Value) -> crate::Result<Vec<OtlpSpan>> {
    let resource_spans = body
        .get("resourceSpans")
        .or_else(|| body.get("resource_spans"))
        .and_then(Value::as_array)
        .ok_or_else(|| crate::Error::Otlp("missing resourceSpans".into()))?;

    let mut out = Vec::new();
    for rs in resource_spans {
        let resource = rs
            .get("resource")
            .and_then(|r| r.get("attributes"))
            .map(flatten_attributes)
            .unwrap_or_default();

        let scope_spans = rs
            .get("scopeSpans")
            .or_else(|| rs.get("scope_spans"))
            .and_then(Value::as_array)
            .map_or(&[][..], |v| v.as_slice());

        for ss in scope_spans {
            let spans = ss.get("spans").and_then(Value::as_array).map_or(&[][..], |v| v.as_slice());
            for s in spans {
                if let Some(span) = decode_one(s, &resource) {
                    out.push(span);
                }
            }
        }
    }
    Ok(out)
}

fn decode_one(s: &Value, resource: &Map<String, Value>) -> Option<OtlpSpan> {
    let trace_id = read_id(s, "traceId", "trace_id", 16)?;
    let span_id = read_id(s, "spanId", "span_id", 8)?;
    let parent_span_id = read_id(s, "parentSpanId", "parent_span_id", 8);

    Some(OtlpSpan {
        trace_id,
        span_id,
        parent_span_id,
        name: s.get("name").and_then(Value::as_str).unwrap_or("span").to_owned(),
        otlp_kind: read_kind(s),
        start_unix_nano: read_nano(s, "startTimeUnixNano", "start_time_unix_nano"),
        end_unix_nano: read_nano(s, "endTimeUnixNano", "end_time_unix_nano"),
        attributes: s.get("attributes").map(flatten_attributes).unwrap_or_default(),
        resource: resource.clone(),
        status_code: s
            .get("status")
            .and_then(|st| st.get("code"))
            .and_then(Value::as_i64)
            .unwrap_or(0) as i32,
        status_message: s
            .get("status")
            .and_then(|st| st.get("message"))
            .and_then(Value::as_str)
            .map(str::to_owned),
        flags: read_flags(s),
        links: read_links(s),
        events: read_events(s),
    })
}

/// OTLP's `flags`, declared as a `uint32`.
///
/// OTLP/JSON sends a 32-bit integer as a number, but an exporter that renders
/// every integer the way it must render the 64-bit ones sends a string, so both
/// are read. Anything else, including a value too large to be a `uint32`, is
/// read as "the producer said nothing", which is the same as absent.
fn read_flags(v: &Value) -> u32 {
    match v.get("flags") {
        Some(Value::Number(n)) => n.as_u64().and_then(|n| u32::try_from(n).ok()).unwrap_or(0),
        Some(Value::String(s)) => s.parse().unwrap_or(0),
        _ => 0,
    }
}

/// OTLP/JSON sends an enum as its number, and some exporters send its name.
fn read_kind(s: &Value) -> i32 {
    match s.get("kind") {
        Some(Value::Number(n)) => n.as_i64().and_then(|n| i32::try_from(n).ok()).unwrap_or(0),
        Some(Value::String(k)) => kind_number(Some(k)),
        _ => 0,
    }
}

/// The number of a span kind given by name, which is how Zipkin, Jaeger and some
/// JSON exporters write it. Client is the only one mcpd acts on.
pub(crate) fn kind_number(name: Option<&str>) -> i32 {
    match name {
        Some(k) if k.eq_ignore_ascii_case("client") || k == "SPAN_KIND_CLIENT" => SPAN_KIND_CLIENT,
        _ => 0,
    }
}

fn read_links(s: &Value) -> Vec<OtlpLink> {
    let Some(list) = s.get("links").and_then(Value::as_array) else { return Vec::new() };
    list.iter()
        .take(MAX_PER_SPAN)
        .filter_map(|l| {
            // A link whose trace id will not validate points at nothing that
            // can ever be looked up, so it is dropped rather than stored as a
            // reference a reader will follow to an empty page. The span id is
            // optional in mcpd's model, so a link that names only a trace is a
            // link to the whole trace rather than a malformed one.
            Some(OtlpLink {
                trace_id: read_id(l, "traceId", "trace_id", 16)?,
                span_id: read_id(l, "spanId", "span_id", 8),
                attributes: l.get("attributes").map(flatten_attributes).unwrap_or_default(),
            })
        })
        .collect()
}

fn read_events(s: &Value) -> Vec<OtlpEvent> {
    let Some(list) = s.get("events").and_then(Value::as_array) else { return Vec::new() };
    list.iter()
        .take(MAX_PER_SPAN)
        // An entry that is not an object describes no event. It is dropped
        // rather than read as an empty one, which is what the protobuf reader
        // does with a frame it cannot walk: a record nobody can read must not
        // become a nameless span at the epoch.
        .filter(|e| e.is_object())
        .map(|e| OtlpEvent {
            time_unix_nano: read_nano(e, "timeUnixNano", "time_unix_nano"),
            name: match e.get("name").and_then(Value::as_str) {
                Some(n) if !n.is_empty() => n.to_owned(),
                // The same fallback the protobuf reader applies, so a nameless
                // event does not become a nameless span on one path only.
                _ => "event".to_owned(),
            },
            attributes: e.get("attributes").map(flatten_attributes).unwrap_or_default(),
        })
        .collect()
}

/// OTLP/JSON specifies hex for id fields, but several SDKs emit base64.
/// Accept both rather than silently dropping half the ecosystem's traffic.
fn read_id(v: &Value, camel: &str, snake: &str, bytes: usize) -> Option<String> {
    let raw = v.get(camel).or_else(|| v.get(snake))?.as_str()?;
    if raw.is_empty() {
        return None;
    }
    let hex_len = bytes * 2;
    if raw.len() == hex_len && raw.bytes().all(|b| b.is_ascii_hexdigit()) {
        let lower = raw.to_ascii_lowercase();
        return (!lower.bytes().all(|b| b == b'0')).then_some(lower);
    }
    let decoded = base64_decode(raw)?;
    if decoded.len() != bytes || decoded.iter().all(|b| *b == 0) {
        return None;
    }
    Some(hex::encode(decoded))
}

fn base64_decode(s: &str) -> Option<Vec<u8>> {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut rev = [255u8; 256];
    for (i, c) in T.iter().enumerate() {
        rev[*c as usize] = i as u8;
    }
    rev[b'-' as usize] = 62;
    rev[b'_' as usize] = 63;

    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let mut acc: u32 = 0;
    let mut bits = 0u32;
    for b in s.bytes() {
        if b == b'=' || b == b'\n' || b == b'\r' {
            continue;
        }
        let v = rev[b as usize];
        if v == 255 {
            return None;
        }
        acc = (acc << 6) | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    Some(out)
}

fn read_nano(v: &Value, camel: &str, snake: &str) -> u128 {
    // Nanosecond timestamps exceed 2^53, so OTLP/JSON sends them as strings.
    // Reading them as f64 silently loses precision, which shows up as spans
    // that appear to start microseconds apart when they did not.
    let raw = v.get(camel).or_else(|| v.get(snake));
    match raw {
        Some(Value::String(s)) => s.parse().unwrap_or(0),
        Some(Value::Number(n)) => n.as_u64().map_or(0, u128::from),
        _ => 0,
    }
}

/// Flatten OTLP's `[{key, value:{stringValue}}]` list into a plain map.
pub fn flatten_attributes(v: &Value) -> Map<String, Value> {
    let mut out = Map::new();
    if let Some(list) = v.as_array() {
        for kv in list {
            let Some(k) = kv.get("key").and_then(Value::as_str) else { continue };
            // Same rule as the protobuf reader in `protobuf.rs`: an attribute
            // with no key is dropped, and a key with no value is kept as null.
            // The two decoders used to keep the opposite halves of a degenerate
            // KeyValue, so one batch re-exported over the other protocol came
            // back with a different attribute map. The module header says the
            // two paths produce the same span, and that has to be true of the
            // malformed cases as well or it is not a guarantee.
            if k.is_empty() {
                continue;
            }
            out.insert(k.to_owned(), kv.get("value").map_or(Value::Null, any_value));
        }
    }
    out
}

fn any_value(v: &Value) -> Value {
    for key in ["stringValue", "string_value"] {
        if let Some(s) = v.get(key) {
            return s.clone();
        }
    }
    for key in ["boolValue", "bool_value", "doubleValue", "double_value"] {
        if let Some(s) = v.get(key) {
            return s.clone();
        }
    }
    for key in ["intValue", "int_value"] {
        if let Some(s) = v.get(key) {
            // Sent as a string to survive JSON's 53-bit integer limit.
            if let Some(txt) = s.as_str() {
                if let Ok(n) = txt.parse::<i64>() {
                    return Value::from(n);
                }
            }
            return s.clone();
        }
    }
    for key in ["arrayValue", "array_value"] {
        if let Some(a) = v.get(key).and_then(|a| a.get("values")).and_then(Value::as_array) {
            return Value::Array(a.iter().map(any_value).collect());
        }
    }
    for key in ["kvlistValue", "kvlist_value"] {
        if let Some(a) = v.get(key).and_then(|a| a.get("values")) {
            return Value::Object(flatten_attributes(a));
        }
    }
    if let Some(b) = v.get("bytesValue").or_else(|| v.get("bytes_value")) {
        return b.clone();
    }
    Value::Null
}

fn attr<'a>(s: &'a OtlpSpan, keys: &[&str]) -> Option<&'a Value> {
    keys.iter().find_map(|k| s.attributes.get(*k))
}

fn attr_str<'a>(s: &'a OtlpSpan, keys: &[&str]) -> Option<&'a str> {
    attr(s, keys).and_then(Value::as_str)
}

/// The first of these attributes that names something. A producer with no user
/// or session to report often sends the attribute empty, and an empty id would
/// group every such run together.
fn named_id(s: &OtlpSpan, keys: &[&str]) -> Option<String> {
    keys.iter()
        .filter_map(|k| s.attributes.get(*k).and_then(Value::as_str))
        .find(|v| !v.trim().is_empty())
        .map(str::to_owned)
}

fn attr_u64(s: &OtlpSpan, keys: &[&str]) -> Option<u64> {
    attr(s, keys).and_then(|v| match v {
        Value::Number(n) => n.as_u64(),
        Value::String(t) => t.parse().ok(),
        _ => None,
    })
}

fn attr_f64(s: &OtlpSpan, keys: &[&str]) -> Option<f64> {
    attr(s, keys).and_then(|v| v.as_f64().or_else(|| v.as_str()?.trim().parse().ok()))
}

/// Infer an mcpd [`SpanKind`] from whichever convention the producer used.
///
/// Checked in order of specificity: mcpd's own attribute, OpenInference's
/// span kind, GenAI's operation name, then a name-shaped guess. Falling back to
/// [`SpanKind::Generic`] is always safe — mislabelling a span is worse than
/// declining to label it.
#[must_use]
pub fn infer_kind(s: &OtlpSpan) -> SpanKind {
    use std::str::FromStr;

    if let Some(k) = attr_str(s, &["mcpd.span.kind"]) {
        if let Ok(k) = SpanKind::from_str(k) {
            return k;
        }
    }
    if s.name == OPENCLAW_SUM {
        return SpanKind::Generic;
    }
    // A value this build does not recognise is no answer, so the search carries
    // on. Returning Generic from inside these arms stopped it: a span from a
    // newer OpenInference or OpenTelemetry release was filed as Generic even
    // when two other attributes said plainly what it was, which drops it out of
    // the model views and stops its tokens being billed. These conventions gain
    // values over time, so an unknown one is the expected case rather than a
    // malformed span.
    if let Some(k) = attr_str(s, &["openinference.span.kind"]) {
        let kind = match k.to_ascii_uppercase().as_str() {
            "LLM" => Some(SpanKind::ModelGeneration),
            "CHAIN" => Some(SpanKind::WorkflowRun),
            "TOOL" => Some(SpanKind::ToolCall),
            "AGENT" => Some(SpanKind::AgentRun),
            "RETRIEVER" => Some(SpanKind::Retrieval),
            "EMBEDDING" => Some(SpanKind::RagEmbedding),
            "RERANKER" => Some(SpanKind::RagAction),
            "GUARDRAIL" => Some(SpanKind::Guardrail),
            "EVALUATOR" => Some(SpanKind::ScorerRun),
            _ => None,
        };
        if let Some(kind) = kind {
            return kind;
        }
    }
    if let Some(k) = attr_str(s, &["dify.span.kind"]) {
        let kind = match k {
            "llm" => Some(SpanKind::ModelGeneration),
            // One word for the turn of a chat, a workflow and each of its nodes.
            "chain" => Some(match s.name.as_str() {
                "message" => SpanKind::AgentRun,
                "workflow" => SpanKind::WorkflowRun,
                _ => SpanKind::WorkflowStep,
            }),
            "tool" => Some(SpanKind::ToolCall),
            "agent" => Some(SpanKind::AgentRun),
            "retriever" => Some(SpanKind::Retrieval),
            _ => None,
        };
        if let Some(kind) = kind {
            return kind;
        }
    }
    if let Some(op) = attr_str(s, &["gen_ai.operation.name"]) {
        let kind = match op {
            "chat" | "text_completion" | "generate_content" => Some(SpanKind::ModelGeneration),
            "embeddings" => Some(SpanKind::RagEmbedding),
            "execute_tool" => Some(SpanKind::ToolCall),
            "invoke_agent" | "create_agent" => Some(SpanKind::AgentRun),
            "invoke_workflow" => Some(SpanKind::WorkflowRun),
            "retrieval" => Some(SpanKind::Retrieval),
            _ => None,
        };
        if let Some(kind) = kind {
            return kind;
        }
    }
    // A span that names a provider and no model is about a call and is not one:
    // OpenRouter sends such a span for each provider it tried.
    let names_a_call = attr(s, &["gen_ai.provider.name"]).is_some()
        && attr(s, &["gen_ai.request.model", "gen_ai.response.model"]).is_some();
    if names_a_call || attr(s, &["gen_ai.system", "llm.model_name", "llm.provider"]).is_some() {
        return SpanKind::ModelGeneration;
    }
    if let Some(op) = attr_str(s, &["ai.operationId"]) {
        // The model calls inside carry `gen_ai.system` and were found above.
        match op {
            "ai.toolCall" => return SpanKind::ToolCall,
            "ai.generateText" | "ai.streamText" | "ai.generateObject" | "ai.streamObject" => {
                return SpanKind::AgentRun;
            }
            _ => {}
        }
    }
    if attr(s, &["n8n.workflow.id", "n8n.workflow.name"]).is_some() && s.name == "workflow.execute"
    {
        return SpanKind::WorkflowRun;
    }
    if attr(s, &["n8n.node.name"]).is_some() {
        return SpanKind::WorkflowStep;
    }
    if attr(s, &["mcp.tool.name"]).is_some() {
        return SpanKind::McpToolCall;
    }
    if attr(s, &["http.request.method", "http.method"]).is_some() {
        return SpanKind::HttpRequest;
    }
    SpanKind::Generic
}

fn extract_usage(s: &OtlpSpan) -> Option<TokenUsage> {
    let input = attr_u64(
        s,
        &[
            "gen_ai.usage.input_tokens",
            "gen_ai.usage.prompt_tokens",
            "llm.token_count.prompt",
            "mcpd.usage.input_tokens",
        ],
    );
    let output = attr_u64(
        s,
        &[
            "gen_ai.usage.output_tokens",
            "gen_ai.usage.completion_tokens",
            "llm.token_count.completion",
            "mcpd.usage.output_tokens",
        ],
    );
    // gen_ai first, like every field around it. These two lists were the other
    // way round, so a span carrying both conventions took its input and output
    // from gen_ai and its total from llm. An OpenInference library running under
    // an OpenTelemetry SDK is an ordinary setup, and it produced a total with no
    // relation to the counts stored beside it. Span::total_tokens prefers the
    // stored total, so every token and cost aggregate over that span was wrong,
    // and nothing about the span looked malformed.
    let total = attr_u64(s, &["gen_ai.usage.total_tokens", "llm.token_count.total"]);

    let cache_read = attr_u64(
        s,
        &[
            "gen_ai.usage.cache_read_input_tokens",
            "gen_ai.usage.cache_read.input_tokens",
            "gen_ai.usage.input_tokens.cached",
            "llm.token_count.prompt_details.cache_read",
            "ai.usage.cachedInputTokens",
            "mcpd.usage.cache_read_tokens",
        ],
    );
    let cache_write = attr_u64(
        s,
        &[
            "gen_ai.usage.cache_creation_input_tokens",
            "gen_ai.usage.cache_write.input_tokens",
            "gen_ai.usage.cache_creation.input_tokens",
            "gen_ai.usage.input_tokens.cache_write",
            "llm.token_count.prompt_details.cache_write",
            "mcpd.usage.cache_write_tokens",
        ],
    );
    let reasoning = attr_u64(
        s,
        &[
            "gen_ai.usage.reasoning_tokens",
            "gen_ai.usage.reasoning.output_tokens",
            "gen_ai.usage.output_tokens.reasoning",
            "llm.token_count.completion_details.reasoning",
            "ai.usage.reasoningTokens",
        ],
    );
    let audio_in =
        attr_u64(s, &["gen_ai.usage.audio.input_tokens", "llm.token_count.prompt_details.audio"]);
    let audio_out = attr_u64(
        s,
        &["gen_ai.usage.audio.output_tokens", "llm.token_count.completion_details.audio"],
    );

    if input.is_none() && output.is_none() && total.is_none() {
        return None;
    }

    // Which convention the input count follows.
    //
    // `cache_read_input_tokens` and `cache_creation_input_tokens` are
    // Anthropic's own field names, and Anthropic reports `input_tokens` net of
    // both. Recording the uncached share here is what stops `cost::compute`
    // reading the total as gross and billing that share as nothing: measured at
    // a 50% under-bill on a span carrying 100 input tokens and 1000 read from
    // cache. OTLP is where most of mcpd's spans come from, so the provider that
    // needs the field is the one whose spans arrived without it.
    //
    // The attribute name alone does not settle it, and keying on the name alone
    // over-bills far worse than the underflow it fixes. `gen_ai.*` is a
    // vendor-neutral namespace, so an instrumentation mapping OpenAI's
    // `prompt_tokens_details.cached_tokens` onto `cache_read_input_tokens` is
    // ordinary, and OpenAI's `prompt_tokens` is GROSS of it. Reading that total
    // as net bills the cached share twice, once at the plain rate and once at
    // the cache rate: measured through a running daemon at 0.003625 for a
    // gpt-4o span carrying 1000 input and 900 cache_read, against the 0.001375
    // the same daemon charges for the same counts arriving from an SDK. A 164%
    // over-bill is not a better failure than a 50% under-bill.
    //
    // So the guess only fires where nothing on the span contradicts it. The
    // span already states who served the call and which model, in the same
    // attributes `to_span` reads below for `provider` and `model`, and the
    // convention belongs to the model vendor rather than to the transport: an
    // Anthropic model is net whether it was served by Anthropic, Bedrock or
    // Vertex, and nothing else is. A span that names neither keeps the
    // name-only reading, because then the attribute name is all there is.
    //
    // The dotted names, such as `cache_read.input_tokens`, are OpenTelemetry's
    // own, and the convention defines `input_tokens` as gross of them. They
    // never make a count net.
    //
    // This is still a heuristic, and it is wrong in both directions. It
    // under-bills a producer that uses Anthropic's field names for a model
    // whose id says neither "anthropic" nor "claude". It over-bills a gateway
    // that keeps a Claude model id while normalising the usage block to the
    // OpenAI shape, where the input total is gross again. The durable answer is
    // a producer that states its convention, and none does today.
    let net_input = attr(
        s,
        &["gen_ai.usage.cache_read_input_tokens", "gen_ai.usage.cache_creation_input_tokens"],
    )
    .is_some()
        && !contradicts_anthropic(s);

    let input_details = (cache_read.is_some() || cache_write.is_some() || audio_in.is_some())
        .then_some(InputTokenDetails {
            text: input.filter(|_| net_input),
            cache_read,
            cache_write,
            cache_write_5m: None,
            cache_write_1h: None,
            audio: audio_in,
            image: None,
        });
    let output_details = (reasoning.is_some() || audio_out.is_some())
        .then_some(OutputTokenDetails { text: None, reasoning, audio: audio_out, image: None });

    Some(TokenUsage {
        input_tokens: input,
        output_tokens: output,
        total_tokens: total,
        input_details,
        output_details,
    })
}

/// Whether anything this span states about itself rules out Anthropic's
/// net-of-cache input convention.
///
/// The convention belongs to the model vendor, not to the transport, so a
/// Claude call is net whether Anthropic, Bedrock or Vertex served it. A span
/// that names neither a provider nor a model states nothing to rule it out and
/// is not treated as a contradiction. Reads the same attributes, in the same
/// order, that `to_span` reads for `provider` and `model`, so this can never
/// disagree with the provider and model the span is stored under.
fn contradicts_anthropic(s: &OtlpSpan) -> bool {
    let mut named = false;
    for keys in [
        PROVIDER,
        &["gen_ai.request.model", "gen_ai.response.model", "llm.model_name", "mcpd.model"][..],
    ] {
        if let Some(v) = attr_str(s, keys) {
            named = true;
            let lower = v.to_ascii_lowercase();
            if lower.contains("anthropic") || lower.contains("claude") {
                return false;
            }
        }
    }
    named
}

/// Whether this span's token counts are the sum of the model calls under it.
///
/// The convention lets an agent or a workflow span carry the usage of its whole
/// run, and its model calls carry their own. mcpd adds a run up from its steps,
/// so reading both bills every token twice. The exception is an agent that runs
/// somewhere else, which the convention marks as a client span: its model calls
/// are not in this trace, and the sum is all there is.
///
/// OpenClaw sends its sum as a span of its own, after the calls it adds up.
fn repeats_its_steps(s: &OtlpSpan) -> bool {
    if s.name == OPENCLAW_SUM {
        return true;
    }
    matches!(attr_str(s, &["gen_ai.operation.name"]), Some("invoke_agent" | "invoke_workflow"))
        && s.otlp_kind != SPAN_KIND_CLIENT
}

/// What the producer says the call cost, in US dollars.
///
/// A gateway knows the negotiated price and the cached share, so its figure
/// beats one worked out from a price book. A stated zero is how a producer that
/// does not know the model reports it, so it counts as nothing stated.
fn stated_cost(s: &OtlpSpan) -> Option<Cost> {
    if infer_kind(s) != SpanKind::ModelGeneration {
        return None;
    }
    let total = attr_f64(
        s,
        &[
            "gen_ai.cost.total_cost",
            "gen_ai.usage.total_cost",
            "gen_ai.usage.cost",
            "litellm.cost.total",
            "cost_usd",
            "llm.cost.total",
            "operation.cost",
        ],
    )
    .filter(|c| c.is_finite() && *c > 0.0)?;
    Some(Cost {
        currency: "USD".to_owned(),
        input_cost: attr_f64(
            s,
            &[
                "gen_ai.cost.input_cost",
                "gen_ai.usage.input_cost",
                "litellm.cost.input",
                "llm.cost.prompt",
            ],
        ),
        output_cost: attr_f64(
            s,
            &[
                "gen_ai.cost.output_cost",
                "gen_ai.usage.output_cost",
                "litellm.cost.output",
                "llm.cost.completion",
            ],
        ),
        total_cost: Some(total),
        price_book: None,
        is_estimated: false,
    })
}

fn nanos_to_time(n: u128) -> OffsetDateTime {
    OffsetDateTime::from_unix_timestamp_nanos(n as i128).unwrap_or(OffsetDateTime::UNIX_EPOCH)
}

/// Convert a decoded OTLP span into an mcpd [`Span`].
///
/// `default_project` is used when the producer did not name one, so a plain
/// OpenTelemetry SDK with no mcpd-specific configuration still lands somewhere
/// sensible instead of being rejected.
///
/// This maps one span in isolation. Two parts of the mapping need the whole
/// request in hand and are done by [`to_spans`] instead: an OTLP span event
/// becomes a span of its own, and `external_parent_span_id` is only knowable
/// once every span in the request has been seen. A door that calls this
/// directly gets neither.
#[must_use]
pub fn to_span(o: &OtlpSpan, default_project: &str, received_at: OffsetDateTime) -> Span {
    let kind = infer_kind(o);

    let res_str = |k: &str| o.resource.get(k).and_then(Value::as_str).map(str::to_owned);

    // On the spans of a sub-agent, Claude Code gives the sub-agent's own id as the
    // conversation, and the session that a person sees as `session.id`.
    let session = if o.name.starts_with("claude_code.") { &["session.id"][..] } else { &[] };

    let correlation = Correlation {
        project: attr_str(o, &["mcpd.project"])
            .map(str::to_owned)
            .or_else(|| res_str("mcpd.project"))
            .unwrap_or_else(|| default_project.to_owned()),
        environment: attr_str(o, &["mcpd.environment"])
            .map(str::to_owned)
            .or_else(|| res_str("deployment.environment.name"))
            .or_else(|| res_str("deployment.environment")),
        service_name: res_str("service.name"),
        service_version: res_str("service.version"),
        session_id: named_id(o, session).or_else(|| {
            named_id(
                o,
                &[
                    "gen_ai.conversation.id",
                    "session.id",
                    "mcpd.session_id",
                    "gen_ai.session.id",
                    "ai.telemetry.metadata.sessionId",
                    "ai.telemetry.metadata.session_id",
                ],
            )
        }),
        thread_id: named_id(
            o,
            &[
                "mcpd.thread_id",
                "thread.id",
                "ai.telemetry.metadata.threadId",
                "ai.telemetry.metadata.thread_id",
            ],
        ),
        user_id: named_id(
            o,
            &[
                "user.id",
                "enduser.id",
                "mcpd.user_id",
                "gen_ai.user.id",
                "llm.user",
                "ai.telemetry.metadata.userId",
                "ai.telemetry.metadata.user_id",
            ],
        ),
        resource_id: attr_str(o, &["mcpd.resource_id"]).map(str::to_owned),
        run_id: attr_str(o, &["mcpd.run_id"]).map(str::to_owned),
        request_id: attr_str(o, &["mcpd.request_id", "http.request.id"]).map(str::to_owned),
        experiment_id: attr_str(o, &["mcpd.experiment_id"]).map(str::to_owned),
        release: attr_str(o, &["mcpd.release"])
            .map(str::to_owned)
            .or_else(|| res_str("service.version")),
    };

    let status = match o.status_code {
        1 => SpanStatus::Ok,
        2 => SpanStatus::Error,
        _ if o.end_unix_nano > 0 => SpanStatus::Ok,
        _ => SpanStatus::Unset,
    };

    // OpenTelemetry's exception convention puts the type, the message and the
    // stack on a span *event* named `exception`, not on the span's attributes,
    // so `span.recordException(e)` from a stock SDK carries the stack somewhere
    // the attribute lookups below never looked, and the stack was lost. Each
    // field falls back to the event: an attribute set on the span itself is a
    // deliberate statement about the span, while the event is a record of one
    // throw among possibly several, so the attribute keeps precedence.
    //
    // The event never changes the status. OpenTelemetry is explicit that
    // recording an exception does not fail a span, and an instrumentation that
    // catches and recovers records one on a span that succeeded; deriving an
    // error status from it would turn every handled exception into a failed
    // run. The stack of a handled exception stays on the event span that
    // `to_spans` builds, which is where it happened.
    let thrown = o.events.iter().find(|e| e.name == "exception");
    let from_event = |key: &str| {
        thrown.and_then(|e| e.attributes.get(key)).and_then(Value::as_str).map(str::to_owned)
    };

    let error = (status == SpanStatus::Error).then(|| SpanError {
        message: o
            .status_message
            .clone()
            .or_else(|| attr_str(o, &["exception.message"]).map(str::to_owned))
            .or_else(|| from_event("exception.message"))
            .or_else(|| attr_str(o, &["error.message", "error"]).map(str::to_owned))
            .unwrap_or_else(|| "unspecified error".to_owned()),
        kind: attr_str(o, &["exception.type"])
            .map(str::to_owned)
            .or_else(|| from_event("exception.type"))
            .or_else(|| attr_str(o, &["error_class", "error.type"]).map(str::to_owned)),
        stack: attr_str(o, &["exception.stacktrace"])
            .map(str::to_owned)
            .or_else(|| from_event("exception.stacktrace")),
        domain: None,
        retryable: None,
        details: None,
    });

    // Claude Code gives a failed command back to the model, which reads it and
    // goes on. The step keeps its error, so it counts as failed, and the turn
    // does not.
    let status = match status {
        SpanStatus::Error if o.name.starts_with("claude_code.tool") => SpanStatus::Ok,
        said => said,
    };

    let mut attributes = o.attributes.clone();
    // Dify packs a record of the run, the person's id in it, into one text. The
    // redactor finds that id by its name, which it cannot do inside a text.
    if let Some(record) = payload::parsed(&attributes, "dify.metadata") {
        attributes.insert("dify.metadata".to_owned(), record);
    }
    if o.flags != 0 {
        attributes.insert(FLAGS_ATTRIBUTE.to_owned(), Value::from(o.flags));
    }

    let mut span = Span {
        trace_id: o.trace_id.clone(),
        span_id: o.span_id.clone(),
        parent_span_id: o.parent_span_id.clone(),
        external_parent_span_id: None,
        name: display_name(o),
        kind,
        status,
        start_time: nanos_to_time(o.start_unix_nano),
        end_time: (o.end_unix_nano > 0).then(|| nanos_to_time(o.end_unix_nano)),
        duration_ns: None,
        is_root: o.parent_span_id.is_none(),
        is_event: false,
        entity_kind: None,
        entity_id: None,
        entity_name: attr_str(o, &["gen_ai.agent.name", "mcpd.entity.name"]).map(str::to_owned),
        input: payload::input(o),
        output: payload::output(o),
        attributes: Some(Value::Object(attributes)),
        metadata: None,
        usage: if repeats_its_steps(o) { None } else { extract_usage(o) },
        cost: stated_cost(o),
        // The `gen_ai.request.*` attributes carry these, and reading them is
        // the model-parameter track's work, not the OTLP decoder's default.
        model_parameters: None,
        time_to_first_token_ms: None,
        finish_reason: None,
        outcome: None,
        tool_version: None,
        mcp_server: None,
        error,
        links: (!o.links.is_empty()).then(|| o.links.iter().map(to_link).collect()),
        tags: attr(o, &["mcpd.tags"]).and_then(|v| {
            v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_owned)).collect())
        }),
        correlation,
        model: attr_str(
            o,
            &["gen_ai.request.model", "gen_ai.response.model", "llm.model_name", "mcpd.model"],
        )
        .map(str::to_owned),
        provider: attr_str(o, PROVIDER).map(provider_name),
        received_at,
        ingest_key: None,
    };
    span.normalise();
    // Ids that survived decoding are already validated; assert cheaply so a
    // future refactor cannot reintroduce an unvalidated path.
    debug_assert!(ids::validate_trace_id(&span.trace_id).is_ok());
    span
}

/// The provider's own name.
///
/// Dify writes `organisation/plugin/provider`, and only the last part is the
/// name every other producer, and the price book, knows it by.
fn provider_name(raw: &str) -> String {
    match raw.split('/').collect::<Vec<_>>().as_slice() {
        [_, _, name] if !name.is_empty() => (*name).to_owned(),
        _ => raw.to_owned(),
    }
}

/// The name a reader looks for.
///
/// n8n and Dify give every run one fixed span name and put the name its author
/// chose in an attribute. A list in which each run is called `workflow.execute`
/// cannot be read.
fn display_name(s: &OtlpSpan) -> String {
    let chosen = match s.name.as_str() {
        "workflow.execute" => named_id(s, &["n8n.workflow.name"]),
        "node.execute" => named_id(s, &["n8n.node.name"]),
        "claude_code.tool" => named_id(s, &["gen_ai.tool.name", "tool_name"]),
        // The name a caller gives with `trace.trace_name`, when there is one.
        "LLM Generation" => {
            named_id(s, &["trace.name"]).filter(|name| name != "OpenRouter Request")
        }
        // `ai.generateText support-agent`, when the call has a `functionId`.
        "ai.generateText" | "ai.streamText" | "ai.generateObject" | "ai.streamObject" => {
            named_id(s, &["operation.name"])
        }
        "message" | "workflow" if s.attributes.contains_key("dify.span.kind") => {
            payload::parsed(&s.attributes, "dify.metadata")
                .and_then(|m| m.get("app_name")?.as_str().map(str::to_owned))
                .filter(|name| !name.is_empty())
        }
        _ => None,
    };
    chosen.unwrap_or_else(|| s.name.clone())
}

fn to_link(l: &OtlpLink) -> crate::SpanLink {
    crate::SpanLink {
        trace_id: l.trace_id.clone(),
        span_id: l.span_id.clone(),
        // OTLP has no field for why a link exists, and mcpd's model does. Two
        // conventions put the reason in the link's attributes: mcpd's own, and
        // the one OpenTelemetry's OpenTracing shim writes when it converts a
        // FOLLOWS_FROM reference. Anything else leaves the reason absent
        // rather than guessed, because a wrong reason on a link is worse than
        // none: it is the only thing that says what the link means.
        kind: ["mcpd.link.kind", "opentracing.ref_type"]
            .iter()
            .find_map(|k| l.attributes.get(*k))
            .and_then(Value::as_str)
            .map(str::to_owned),
        attributes: (!l.attributes.is_empty()).then(|| Value::Object(l.attributes.clone())),
    }
}

/// Map a whole decoded request, which is the unit an OTLP door actually holds.
///
/// [`to_span`] maps one span. Two things cannot be decided from one span alone,
/// and both are done here:
///
/// **Span events become spans.** OpenTelemetry records a point in time inside a
/// span as an event on it, and mcpd already models a point in time as a span
/// with `is_event` set and no end. So each event becomes a zero-duration span
/// parented to the span that carried it, which puts it in the waterfall at the
/// instant it happened, keeps it in the same trace, and needs no new column.
/// The alternative, a blob of events hanging off the parent, would be invisible
/// to every query mcpd already has.
///
/// **`external_parent_span_id`** records a parent mcpd never received. The rule
/// is two conditions and is documented on `external_parent` below, along with
/// the two cases it gets wrong.
#[must_use]
pub fn to_spans(
    decoded: &[OtlpSpan],
    default_project: &str,
    received_at: OffsetDateTime,
) -> Vec<Span> {
    let present: std::collections::HashSet<&str> =
        decoded.iter().map(|o| o.span_id.as_str()).collect();

    let mut out = Vec::with_capacity(decoded.len());
    for o in decoded {
        let mut span = to_span(o, default_project, received_at);
        span.external_parent_span_id = external_parent(o, &present);
        for (index, event) in o.events.iter().enumerate() {
            out.push(event_span(o, &span, index, event, default_project, received_at));
        }
        out.push(span);
    }
    out
}

/// Whether this span's parent came from a tracing system mcpd is not receiving,
/// and so belongs in `external_parent_span_id` as well as `parent_span_id`.
///
/// Two conditions, and both are needed.
///
/// The first is the one the field describes: the parent is not among the spans
/// in this request, so mcpd does not hold it. On its own that is wrong far more
/// often than it is right. A span ends after its children, so an OpenTelemetry
/// batch processor exports the children first and the parent in a later batch;
/// keying on absence alone would label almost every child in an ordinary
/// deployment as having a foreign parent, minutes before that parent arrived.
///
/// The second is what makes the first safe: OTLP's flags say the parent context
/// is remote, so the parent was created in another process and this producer
/// will never export it in any batch. Together they mean "another process made
/// this parent, and it did not come through this door either".
///
/// Two things this gets wrong, in the safe direction and the unsafe one:
///
/// - A producer that never sets the remote bits, which is any SDK older than
///   OTLP 1.1, never populates the field at all. It stays absent, which is what
///   it already was, rather than becoming wrong.
/// - A remote parent belonging to a service that also exports to mcpd, in a
///   different request, is labelled external although mcpd does hold it. The
///   field is carried for correlation and is never used to build mcpd's tree,
///   and `parent_span_id` is left in place, so the trace still assembles
///   correctly and the mislabel costs a reader nothing but the label.
fn external_parent(o: &OtlpSpan, present: &std::collections::HashSet<&str>) -> Option<String> {
    let parent = o.parent_span_id.as_ref()?;
    if present.contains(parent.as_str()) || o.parent_is_remote() != Some(true) {
        return None;
    }
    Some(parent.clone())
}

/// One OTLP span event, as an mcpd event span under the span that carried it.
fn event_span(
    carrier: &OtlpSpan,
    mapped: &Span,
    index: usize,
    event: &OtlpEvent,
    default_project: &str,
    received_at: OffsetDateTime,
) -> Span {
    let synthetic = OtlpSpan {
        trace_id: carrier.trace_id.clone(),
        span_id: event_span_id(carrier, index, event),
        parent_span_id: Some(carrier.span_id.clone()),
        name: event.name.clone(),
        otlp_kind: 0,
        // `timeUnixNano` is optional, and an event without one belongs at the
        // start of the span that carried it rather than at the Unix epoch,
        // where it would sort a run to 1970 and stretch every waterfall drawn
        // over it.
        start_unix_nano: if event.time_unix_nano == 0 {
            carrier.start_unix_nano
        } else {
            event.time_unix_nano
        },
        // Left at zero deliberately: an event is a point in time, and a
        // non-zero end is what would make `to_span` read it as a span that
        // finished and give it a status of ok.
        end_unix_nano: 0,
        attributes: event.attributes.clone(),
        resource: carrier.resource.clone(),
        status_code: 0,
        status_message: None,
        flags: carrier.flags,
        links: Vec::new(),
        events: Vec::new(),
    };

    let mut span = to_span(&synthetic, default_project, received_at);
    // Correlation is inherited whole rather than re-derived from the event's
    // own attributes. An event carries whatever the producer attached to that
    // one moment, which is almost never the project or the session, so
    // re-deriving it would file the event under the default project while the
    // span that carried it went somewhere else, and nobody reading the run
    // would ever see it.
    span.correlation = mapped.correlation.clone();
    span.is_event = true;
    span.normalise();
    span
}

/// A stable span id for a span event.
///
/// Derived, not random. An OTLP exporter retries, the retry carries the same
/// events, and all three stores key a span on its id: a random id here would
/// store another copy of every event on every retry, which is exactly the
/// defect the logs and metrics doors were fixed for. The index is in the
/// digest so that two identical events recorded at the same instant on the same
/// span stay two rows rather than collapsing into one.
fn event_span_id(carrier: &OtlpSpan, index: usize, event: &OtlpEvent) -> String {
    use sha2::{Digest, Sha256};

    let mut h = Sha256::new();
    h.update(b"mcpd otlp span event v1\0");
    h.update(carrier.trace_id.as_bytes());
    h.update([0]);
    h.update(carrier.span_id.as_bytes());
    h.update([0]);
    h.update((index as u64).to_be_bytes());
    h.update(event.name.as_bytes());
    h.update([0]);
    h.update(event.time_unix_nano.to_be_bytes());
    let digest = h.finalize();

    let mut bytes = [0u8; 8];
    bytes.copy_from_slice(&digest[..8]);
    if bytes.iter().all(|b| *b == 0) {
        // The all-zero span id is reserved, and every store refuses it. Eight
        // leading zero bytes out of SHA-256 is not something anyone will see,
        // but an id that cannot be stored must not be constructible here at
        // all, or the guard is an assumption rather than a guarantee.
        bytes.copy_from_slice(&digest[8..16]);
        bytes[0] |= 1;
    }
    hex::encode(bytes)
}

/// The upstream sampling decision a mapped OTLP span carries, if any.
///
/// Pass it to [`crate::sampling::Policy::decide`], which honours an upstream
/// decision over its own: a distributed trace that some collectors keep and
/// others drop is not a trace.
///
/// Only ever `Some(true)` or `None`, and the asymmetry is deliberate. A set
/// sampled bit is a positive decision by whoever started the trace, and it must
/// beat a local ratio sampler that would otherwise cut this service's half out
/// of it. A clear bit is not the opposite decision, for two reasons: OTLP's
/// `flags` is absent from the wire when it is zero, so "not sampled" and "the
/// producer never said" are the same bytes; and the span is here, which means
/// the producer chose to export it. Reading a clear bit as `Some(false)` would
/// throw away every span from every SDK that does not populate the field. So it
/// falls through to whatever policy this server was configured with.
#[must_use]
pub fn upstream_sampled(span: &Span) -> Option<bool> {
    let flags = span.attributes.as_ref()?.get(FLAGS_ATTRIBUTE)?.as_u64()?;
    (u32::try_from(flags).ok()? & TRACE_FLAG_SAMPLED != 0).then_some(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn otlp_body() -> Value {
        json!({
          "resourceSpans": [{
            "resource": { "attributes": [
              { "key": "service.name", "value": { "stringValue": "checkout-agent" } },
              { "key": "service.version", "value": { "stringValue": "2.1.0" } }
            ]},
            "scopeSpans": [{
              "scope": { "name": "my-instrumentation" },
              "spans": [{
                "traceId": "4bf92f3577b34da6a3ce929d0e0e4736",
                "spanId": "00f067aa0ba902b7",
                "name": "chat gpt-4o",
                "startTimeUnixNano": "1700000000000000000",
                "endTimeUnixNano":   "1700000001500000000",
                "status": { "code": 1 },
                "attributes": [
                  { "key": "gen_ai.system", "value": { "stringValue": "openai" } },
                  { "key": "gen_ai.request.model", "value": { "stringValue": "gpt-4o" } },
                  { "key": "gen_ai.operation.name", "value": { "stringValue": "chat" } },
                  { "key": "gen_ai.usage.input_tokens", "value": { "intValue": "1200" } },
                  { "key": "gen_ai.usage.output_tokens", "value": { "intValue": "350" } }
                ]
              }]
            }]
          }]
        })
    }

    #[test]
    fn decodes_a_realistic_genai_payload() {
        let spans = decode_json(&otlp_body()).unwrap();
        assert_eq!(spans.len(), 1);
        let s = to_span(&spans[0], "default", OffsetDateTime::UNIX_EPOCH);
        assert_eq!(s.trace_id, "4bf92f3577b34da6a3ce929d0e0e4736");
        assert_eq!(s.kind, SpanKind::ModelGeneration);
        assert_eq!(s.model.as_deref(), Some("gpt-4o"));
        assert_eq!(s.provider.as_deref(), Some("openai"));
        assert_eq!(s.correlation.service_name.as_deref(), Some("checkout-agent"));
        assert_eq!(s.status, SpanStatus::Ok);
        assert_eq!(s.usage.as_ref().unwrap().input_tokens, Some(1200));
        assert_eq!(s.duration_ns, Some(1_500_000_000));
        assert!(s.is_root);
    }

    #[test]
    fn nanosecond_timestamps_keep_full_precision() {
        // Read as f64 this would round; the assertion below would then fail.
        let spans = decode_json(&otlp_body()).unwrap();
        assert_eq!(spans[0].start_unix_nano, 1_700_000_000_000_000_000);
    }

    #[test]
    fn accepts_base64_ids_as_well_as_hex() {
        let body = json!({ "resourceSpans": [{ "scopeSpans": [{ "spans": [{
            "traceId": "S/kvNXezTaajzpKdDg5HNg==",
            "spanId": "APBnqgupArc=",
            "name": "x",
            "startTimeUnixNano": "1"
        }]}]}]});
        let spans = decode_json(&body).unwrap();
        assert_eq!(spans.len(), 1, "base64 ids must be accepted");
        assert_eq!(spans[0].trace_id.len(), 32);
    }

    #[test]
    fn skips_bad_spans_without_failing_the_batch() {
        let body = json!({ "resourceSpans": [{ "scopeSpans": [{ "spans": [
            { "traceId": "00000000000000000000000000000000", "spanId": "00f067aa0ba902b7", "name": "zero-trace" },
            { "name": "no-ids" },
            { "traceId": "4bf92f3577b34da6a3ce929d0e0e4736", "spanId": "00f067aa0ba902b7", "name": "good", "startTimeUnixNano": "1" }
        ]}]}]});
        let spans = decode_json(&body).unwrap();
        assert_eq!(spans.len(), 1, "only the valid span should survive");
        assert_eq!(spans[0].name, "good");
    }

    #[test]
    fn maps_openinference_span_kinds() {
        for (oi, expect) in [
            ("LLM", SpanKind::ModelGeneration),
            ("TOOL", SpanKind::ToolCall),
            ("AGENT", SpanKind::AgentRun),
            ("RETRIEVER", SpanKind::Retrieval),
            ("EMBEDDING", SpanKind::RagEmbedding),
            ("GUARDRAIL", SpanKind::Guardrail),
        ] {
            let mut s = OtlpSpan::default();
            s.attributes.insert("openinference.span.kind".into(), json!(oi));
            assert_eq!(infer_kind(&s), expect, "OpenInference {oi} mapped wrong");
        }
    }

    #[test]
    fn reads_openinference_token_counts_and_cache_detail() {
        let mut s = OtlpSpan::default();
        s.attributes.insert("llm.token_count.prompt".into(), json!(100));
        s.attributes.insert("llm.token_count.completion".into(), json!(20));
        s.attributes.insert("llm.token_count.prompt_details.cache_read".into(), json!(80));
        let u = extract_usage(&s).unwrap();
        assert_eq!(u.input_tokens, Some(100));
        assert_eq!(u.output_tokens, Some(20));
        assert_eq!(u.input_details.unwrap().cache_read, Some(80));
    }

    #[test]
    fn error_status_produces_a_populated_error() {
        let mut o = OtlpSpan { status_code: 2, ..OtlpSpan::default() };
        o.trace_id = "4bf92f3577b34da6a3ce929d0e0e4736".into();
        o.span_id = "00f067aa0ba902b7".into();
        o.attributes.insert("exception.type".into(), json!("RateLimitError"));
        o.status_message = Some("429 from provider".into());
        let s = to_span(&o, "p", OffsetDateTime::UNIX_EPOCH);
        assert_eq!(s.status, SpanStatus::Error);
        let e = s.error.unwrap();
        assert_eq!(e.message, "429 from provider");
        assert_eq!(e.kind.as_deref(), Some("RateLimitError"));
    }

    #[test]
    fn an_error_span_always_has_a_message() {
        let o = OtlpSpan {
            status_code: 2,
            trace_id: "4bf92f3577b34da6a3ce929d0e0e4736".into(),
            span_id: "00f067aa0ba902b7".into(),
            ..OtlpSpan::default()
        };
        let s = to_span(&o, "p", OffsetDateTime::UNIX_EPOCH);
        assert!(!s.error.unwrap().message.is_empty());
    }

    #[test]
    fn flattens_nested_attribute_values() {
        let v = json!([
            { "key": "a", "value": { "stringValue": "x" } },
            { "key": "b", "value": { "intValue": "9007199254740993" } },
            { "key": "c", "value": { "boolValue": true } },
            { "key": "d", "value": { "arrayValue": { "values": [ { "stringValue": "p" } ] } } },
            { "key": "e", "value": { "kvlistValue": { "values": [ { "key": "k", "value": { "stringValue": "v" } } ] } } }
        ]);
        let m = flatten_attributes(&v);
        assert_eq!(m["a"], json!("x"));
        assert_eq!(m["b"], json!(9_007_199_254_740_993i64), "large ints must not lose precision");
        assert_eq!(m["c"], json!(true));
        assert_eq!(m["d"], json!(["p"]));
        assert_eq!(m["e"]["k"], json!("v"));
    }

    #[test]
    fn missing_resource_spans_is_an_error_but_empty_is_fine() {
        assert!(decode_json(&json!({})).is_err());
        assert!(decode_json(&json!({ "resourceSpans": [] })).unwrap().is_empty());
    }

    #[test]
    fn unfinished_span_has_no_end_time() {
        let body = json!({ "resourceSpans": [{ "scopeSpans": [{ "spans": [{
            "traceId": "4bf92f3577b34da6a3ce929d0e0e4736",
            "spanId": "00f067aa0ba902b7", "name": "running",
            "startTimeUnixNano": "1700000000000000000", "endTimeUnixNano": "0"
        }]}]}]});
        let spans = decode_json(&body).unwrap();
        let s = to_span(&spans[0], "p", OffsetDateTime::UNIX_EPOCH);
        assert!(s.end_time.is_none());
        assert_eq!(s.status, SpanStatus::Unset);
    }

    /// One span with these attributes, mapped.
    fn mapped(attributes: Value) -> Span {
        let o = OtlpSpan {
            trace_id: "5b8efff798038103d269b633813fc60c".into(),
            span_id: "eee19b7ec3c1b174".into(),
            name: "chat".into(),
            start_unix_nano: 1,
            end_unix_nano: 2,
            attributes: attributes.as_object().cloned().unwrap(),
            ..OtlpSpan::default()
        };
        to_span(&o, "p", OffsetDateTime::UNIX_EPOCH)
    }

    #[test]
    fn convention_messages_become_chat_messages() {
        let s = mapped(json!({
            "gen_ai.operation.name": "chat",
            "gen_ai.provider.name": "openai",
            "gen_ai.request.model": "gpt-4o",
            "gen_ai.system_instructions": "[{\"type\":\"text\",\"content\":\"Be brief.\"}]",
            // One exporter sends the structure, another the same as JSON text.
            "gen_ai.input.messages": [
                { "role": "user", "parts": [{ "type": "text", "content": "Where is my order?" }] },
                { "role": "assistant", "parts": [
                    { "type": "tool_call", "id": "c1", "name": "lookup", "arguments": { "id": "A-1" } },
                    { "type": "tool_call", "id": "c2", "name": "lookup", "arguments": { "id": "A-2" } }
                ] },
                { "role": "tool", "parts": [
                    { "type": "tool_call_response", "id": "c1", "response": "sent" },
                    { "type": "tool_call_response", "id": "c2", "response": { "state": "lost" } }
                ] }
            ],
            "gen_ai.output.messages":
                "[{\"role\":\"assistant\",\"parts\":[{\"type\":\"text\",\"content\":\"Sent.\"}],\"finish_reason\":\"stop\"}]",
        }));
        assert_eq!(s.provider.as_deref(), Some("openai"));
        assert_eq!(
            s.input,
            Some(json!([
                { "role": "system", "content": "Be brief." },
                { "role": "user", "content": "Where is my order?" },
                { "role": "assistant", "content": null, "tool_calls": [
                    { "id": "c1", "name": "lookup", "arguments": { "id": "A-1" } },
                    { "id": "c2", "name": "lookup", "arguments": { "id": "A-2" } }
                ] },
                { "role": "tool", "tool_call_id": "c1", "content": "sent" },
                { "role": "tool", "tool_call_id": "c2", "content": { "state": "lost" } }
            ]))
        );
        assert_eq!(s.output, Some(json!({ "role": "assistant", "content": "Sent." })));
    }

    #[test]
    fn a_payload_that_is_not_the_convention_is_kept_as_it_came() {
        // Cut short by an attribute limit, so it is no longer JSON.
        let cut = "[{\"role\":\"user\",\"parts\":[{\"ty";
        assert_eq!(mapped(json!({ "gen_ai.input.messages": cut })).input, Some(json!(cut)));
        // Chat messages under the convention's name.
        let chat = json!([{ "role": "user", "content": "hi" }]);
        assert_eq!(mapped(json!({ "gen_ai.input.messages": chat })).input, Some(chat));
        // A part this build has never heard of.
        let image = json!({ "type": "blob", "mime_type": "image/png", "content": "aGk=" });
        let s = mapped(json!({ "gen_ai.input.messages": [{ "role": "user", "parts": [
            { "type": "text", "content": "what is this" }, image
        ] }] }));
        assert_eq!(
            s.input,
            Some(
                json!([{ "role": "user", "content": [{ "type": "text", "text": "what is this" }, image] }])
            )
        );
    }

    #[test]
    fn a_whole_payload_attribute_wins_over_the_messages() {
        let s = mapped(json!({ "input.value": "plain", "gen_ai.input.messages": "[]" }));
        assert_eq!(s.input, Some(json!("plain")));
    }

    #[test]
    fn tool_arguments_and_results_are_the_tool_steps_payload() {
        let s = mapped(json!({
            "gen_ai.operation.name": "execute_tool",
            "gen_ai.tool.call.arguments": "{\"id\":\"A-1\"}",
            "gen_ai.tool.call.result": "not json",
        }));
        assert_eq!(s.kind, SpanKind::ToolCall);
        assert_eq!(s.input, Some(json!({ "id": "A-1" })));
        assert_eq!(s.output, Some(json!("not json")));
    }

    #[test]
    fn a_retrieval_shows_its_query_and_its_documents() {
        let s = mapped(json!({
            "gen_ai.operation.name": "retrieval",
            "gen_ai.retrieval.query.text": "return policy",
            "gen_ai.retrieval.documents": "[{\"id\":\"d1\",\"score\":0.9}]",
        }));
        assert_eq!(s.kind, SpanKind::Retrieval);
        assert_eq!(s.input, Some(json!("return policy")));
        assert_eq!(s.output, Some(json!([{ "id": "d1", "score": 0.9 }])));
    }

    #[test]
    fn an_n8n_run_and_its_steps_carry_the_names_their_author_gave() {
        let named = |name: &str, attributes: Value| {
            let o = OtlpSpan {
                trace_id: "5b8efff798038103d269b633813fc60c".into(),
                span_id: "eee19b7ec3c1b174".into(),
                name: name.into(),
                attributes: attributes.as_object().cloned().unwrap(),
                ..OtlpSpan::default()
            };
            let s = to_span(&o, "p", OffsetDateTime::UNIX_EPOCH);
            (s.name, s.kind)
        };
        assert_eq!(
            named("workflow.execute", json!({ "n8n.workflow.name": "Order status" })),
            ("Order status".into(), SpanKind::WorkflowRun)
        );
        assert_eq!(
            named("node.execute", json!({ "n8n.node.name": "Look up order" })),
            ("Look up order".into(), SpanKind::WorkflowStep)
        );
        // Another product's span of the same name is left alone.
        assert_eq!(
            named("workflow.execute", json!({})),
            ("workflow.execute".into(), SpanKind::Generic)
        );
    }

    #[test]
    fn a_dify_run_reads_like_any_other() {
        let dify = |name: &str, attributes: Value| {
            let o = OtlpSpan {
                trace_id: "5b8efff798038103d269b633813fc60c".into(),
                span_id: "eee19b7ec3c1b174".into(),
                name: name.into(),
                attributes: attributes.as_object().cloned().unwrap(),
                ..OtlpSpan::default()
            };
            to_span(&o, "p", OffsetDateTime::UNIX_EPOCH)
        };
        let s = dify(
            "message",
            json!({
                "dify.span.kind": "chain",
                "dify.metadata": "{\"app_name\": \"\", \"user_id\": \"u-1\"}",
                "gen_ai.session.id": "c-1",
                "gen_ai.user.id": "ann",
                "input.value": "[{\"role\": \"user\", \"text\": \"Where is order 1042?\", \"files\": []}]",
                "output.value": "\"It arrives on Thursday.\"",
            }),
        );
        assert_eq!((s.name.as_str(), s.kind), ("message", SpanKind::AgentRun));
        assert_eq!(s.input, Some(json!([{ "role": "user", "content": "Where is order 1042?" }])));
        assert_eq!(s.output, Some(json!("It arrives on Thursday.")));
        assert_eq!(s.correlation.session_id.as_deref(), Some("c-1"));
        // Read back into its structure, so that the redactor meets the id by name.
        assert_eq!(s.attributes.unwrap()["dify.metadata"]["user_id"], "u-1");

        let s = dify(
            "workflow",
            json!({
                "dify.span.kind": "chain", "dify.metadata": "{\"app_name\": \"Order desk\"}",
            }),
        );
        assert_eq!((s.name.as_str(), s.kind), ("Order desk", SpanKind::WorkflowRun));
        let s = dify("Classify", json!({ "dify.span.kind": "chain" }));
        assert_eq!((s.name.as_str(), s.kind), ("Classify", SpanKind::WorkflowStep));

        let s = dify(
            "llm",
            json!({
                "dify.span.kind": "llm", "gen_ai.provider.name": "langgenius/openai/openai",
            }),
        );
        assert_eq!(s.provider.as_deref(), Some("openai"));
    }

    #[test]
    fn an_openrouter_generation_is_read_and_its_attempts_are_not_calls() {
        let send = |name: &str, attributes: Value| {
            let o = OtlpSpan {
                trace_id: "5b8efff798038103d269b633813fc60c".into(),
                span_id: "eee19b7ec3c1b174".into(),
                name: name.into(),
                attributes: attributes.as_object().cloned().unwrap(),
                ..OtlpSpan::default()
            };
            to_span(&o, "p", OffsetDateTime::UNIX_EPOCH)
        };
        let s = send(
            "LLM Generation",
            json!({
                "gen_ai.operation.name": "chat",
                "gen_ai.prompt": "{\"messages\":[{\"role\":\"user\",\"content\":\"hi\"}]}",
                "gen_ai.completion": "{\"completion\":\"\",\"reasoning\":\"look it up\",\"toolCalls\":[{\"id\":\"c1\",\"type\":\"function\",\"function\":{\"name\":\"lookup\",\"arguments\":\"{}\"}}],\"rawRequest\":{}}",
                "gen_ai.usage.total_cost": 0.002,
                "trace.name": "support_agent",
                "trace.metadata.openrouter.first_token_ms": 604,
            }),
        );
        assert_eq!((s.name.as_str(), s.time_to_first_token_ms), ("support_agent", Some(604.0)));
        assert_eq!(s.cost.unwrap().total_cost, Some(0.002));
        assert_eq!(s.input, Some(json!([{ "role": "user", "content": "hi" }])));
        assert_eq!(
            s.output,
            Some(json!({
                "role": "assistant", "content": "", "reasoning": "look it up",
                "tool_calls": [{ "id": "c1", "name": "lookup", "arguments": "{}" }]
            }))
        );
        assert_eq!(
            send("LLM Generation", json!({ "trace.name": "OpenRouter Request" })).name,
            "LLM Generation"
        );
        let attempt =
            send("provider attempt 1: Nvidia", json!({ "gen_ai.provider.name": "nvidia" }));
        assert_eq!(attempt.kind, SpanKind::Generic);
        // An answer that is JSON of its own is the model's text.
        let own = mapped(json!({ "gen_ai.completion": "{\"completion\":1}" }));
        assert_eq!(own.output, Some(json!("{\"completion\":1}")));
    }

    #[test]
    fn a_payload_the_producer_calls_json_is_read_as_json() {
        let text = "{\"a\":1}";
        let s = mapped(json!({ "input.value": text, "input.mime_type": "application/json" }));
        assert_eq!(s.input, Some(json!({ "a": 1 })));
        // Nothing says so here, and a model may well answer in JSON.
        assert_eq!(mapped(json!({ "output.value": text })).output, Some(json!(text)));
    }

    #[test]
    fn a_langgraph_run_is_stored_as_chat_messages() {
        let json_text = |input: Value, output: Value| {
            mapped(json!({
                "openinference.span.kind": "CHAIN",
                "input.value": input.to_string(), "input.mime_type": "application/json",
                "output.value": output.to_string(), "output.mime_type": "application/json",
            }))
        };
        let ai = |content: &str, calls: Value| {
            json!({ "type": "ai", "data": {
                "content": content, "type": "ai", "name": "returns_agent", "tool_calls": calls,
                "additional_kwargs": { "refusal": null }, "invalid_tool_calls": [],
                "response_metadata": { "finish_reason": "stop", "token_usage": { "total_tokens": 9 } },
            } })
        };
        let call = json!([{ "name": "search", "args": { "q": "duties" }, "id": "c1", "type": "tool_call" }]);
        let run = json_text(
            json!({ "messages": [["user", "Do I pay duties?"]] }),
            json!({ "messages": [
                { "type": "human", "data": { "content": "Do I pay duties?", "type": "human", "name": null } },
                ai("", call),
                { "type": "tool", "data": {
                    "content": "Duties are included.", "name": "search", "tool_call_id": "c1",
                    "status": "success", "artifact": null, "type": "tool",
                } },
                ai("No, the price includes them.", json!([])),
            ] }),
        );
        let asked = json!({ "role": "user", "content": "Do I pay duties?" });
        assert_eq!(run.input, Some(json!({ "messages": [asked] })));
        assert_eq!(
            run.output,
            Some(json!({ "messages": [
                asked,
                { "role": "assistant", "name": "returns_agent", "content": "", "tool_calls": [
                    { "id": "c1", "name": "search", "arguments": { "q": "duties" } }
                ] },
                { "role": "tool", "name": "search", "tool_call_id": "c1", "content": "Duties are included." },
                { "role": "assistant", "name": "returns_agent", "content": "No, the price includes them." },
            ] }))
        );
        let sent = run.attributes.unwrap();
        assert!(sent["output.value"].as_str().unwrap().contains("token_usage"), "kept as sent");

        // The model call inside it writes the same messages as constructors.
        let lc = |class: &str, content: &str| {
            json!({
                "lc": 1, "type": "constructor", "id": ["langchain", "schema", "messages", class],
                "kwargs": { "content": content, "type": "any" },
            })
        };
        let model = json_text(
            json!({ "messages": [[lc("SystemMessage", "Be brief."), lc("HumanMessage", "hi")]] }),
            json!({
                "generations": [[{ "text": "hello", "message": lc("AIMessage", "hello") }]],
                "llm_output": { "model_name": "m" }, "run": null, "type": "LLMResult",
            }),
        );
        assert_eq!(
            model.input,
            Some(json!({ "messages": [
                { "role": "system", "content": "Be brief." }, { "role": "user", "content": "hi" }
            ] }))
        );
        assert_eq!(model.output, Some(json!({ "role": "assistant", "content": "hello" })));
    }

    #[test]
    fn an_empty_id_is_passed_over() {
        let s = mapped(json!({ "user.id": "", "llm.user": "u-1", "session.id": " " }));
        assert_eq!(s.correlation.user_id.as_deref(), Some("u-1"));
        assert_eq!(s.correlation.session_id, None);
    }

    #[test]
    fn the_vercel_ai_sdk_names_are_read() {
        let s = mapped(json!({
            "gen_ai.system": "openai.chat",
            "gen_ai.usage.input_tokens": 100,
            "ai.usage.cachedInputTokens": 80,
            "ai.prompt.messages": "[{\"role\":\"user\",\"content\":[{\"type\":\"text\",\"text\":\"hi\"}]}]",
            "ai.response.text": "",
            "ai.response.toolCalls": "[{\"toolCallId\":\"c1\",\"toolName\":\"lookup\",\"input\":{\"id\":1}}]",
        }));
        assert_eq!(
            s.input,
            Some(json!([{ "role": "user", "content": [{ "type": "text", "text": "hi" }] }]))
        );
        assert_eq!(
            s.output,
            Some(json!({ "role": "assistant", "content": "", "tool_calls": [
                { "id": "c1", "name": "lookup", "arguments": { "id": 1 } }
            ] }))
        );
        assert_eq!(s.usage.unwrap().input_details.unwrap().cache_read, Some(80));
        let s = mapped(json!({ "ai.response.text": "hello", "ai.toolCall.args": "{\"a\":1}" }));
        assert_eq!(s.output, Some(json!("hello")));
        assert_eq!(s.input, Some(json!({ "a": 1 })));
    }

    #[test]
    fn a_vercel_ai_sdk_run_and_its_tools_are_told_apart() {
        let send = |name: &str, attributes: Value| {
            let o = OtlpSpan {
                trace_id: "5b8efff798038103d269b633813fc60c".into(),
                span_id: "eee19b7ec3c1b174".into(),
                name: name.into(),
                attributes: attributes.as_object().cloned().unwrap(),
                ..OtlpSpan::default()
            };
            let s = to_span(&o, "p", OffsetDateTime::UNIX_EPOCH);
            (s.name, s.kind)
        };
        assert_eq!(
            send(
                "ai.generateText",
                json!({
                    "ai.operationId": "ai.generateText", "operation.name": "ai.generateText support-agent",
                })
            ),
            ("ai.generateText support-agent".into(), SpanKind::AgentRun)
        );
        assert_eq!(
            send("ai.toolCall", json!({ "ai.operationId": "ai.toolCall" })),
            ("ai.toolCall".into(), SpanKind::ToolCall)
        );
    }

    #[test]
    fn claude_codes_own_export_shows_the_prompt_and_what_a_tool_did() {
        let span = |name: &str, status_code: i32, attributes: Value, output: Value| {
            let object = |v: Value| v.as_object().cloned().unwrap_or_default();
            let o = OtlpSpan {
                trace_id: "5b8efff798038103d269b633813fc60c".into(),
                span_id: "eee19b7ec3c1b174".into(),
                name: name.into(),
                status_code,
                attributes: object(attributes),
                events: vec![OtlpEvent {
                    time_unix_nano: 1,
                    name: "tool.output".into(),
                    attributes: object(output),
                }],
                ..OtlpSpan::default()
            };
            to_span(&o, "p", OffsetDateTime::UNIX_EPOCH)
        };
        let turn = json!({ "gen_ai.operation.name": "invoke_agent", "user_prompt": "Fix it." });
        let turn = span("claude_code.interaction", 0, turn, json!({}));
        assert_eq!((turn.kind, turn.input), (SpanKind::AgentRun, Some(json!("Fix it."))));

        let call = json!({
            "gen_ai.operation.name": "chat", "gen_ai.request.model": "claude-sonnet-5-5",
            "cost_usd": 0.004874,
        });
        let call = span("claude_code.llm_request", 0, call, json!({}));
        assert_eq!(call.cost.unwrap().total_cost, Some(0.004874));

        // A sub-agent's call: its own id is the conversation, the session is the person's.
        let bash = json!({
            "gen_ai.operation.name": "execute_tool", "gen_ai.tool.name": "Bash",
            "full_command": "cat README.md",
            "gen_ai.conversation.id": "agent-1", "session.id": "session-1",
        });
        let said = json!({ "bash_command": "cat README.md", "output": "# Pedal Hire" });
        let bash = span("claude_code.tool", 0, bash, said);
        assert_eq!((bash.name.as_str(), bash.kind), ("Bash", SpanKind::ToolCall));
        assert_eq!(bash.input, Some(json!({ "full_command": "cat README.md" })));
        assert_eq!(bash.output, Some(json!("# Pedal Hire")));
        assert_eq!(bash.correlation.session_id.as_deref(), Some("session-1"));

        // A file that was read is the result, never what the tool was given.
        let read = json!({
            "gen_ai.operation.name": "execute_tool", "gen_ai.tool.name": "Read",
            "file_path": "README.md",
        });
        let read = span("claude_code.tool", 0, read, json!({ "content": "# Pedal Hire" }));
        assert_eq!(read.input, Some(json!({ "file_path": "README.md" })));
        assert_eq!(read.output, Some(json!("# Pedal Hire")));

        let failed = json!({ "error": "Shell command failed", "error_class": "ShellError" });
        let failed = span("claude_code.tool.execution", 2, failed, json!({}));
        assert_eq!(failed.status, SpanStatus::Ok, "the model reads the failure and goes on");
        assert_eq!(crate::facts::outcome(&failed), crate::SpanOutcome::Failed);
        let failed = failed.error.unwrap();
        assert_eq!(failed.message, "Shell command failed");
        assert_eq!(failed.kind.as_deref(), Some("ShellError"));

        // Waiting for the person is not a model call, although it names a provider.
        let wait = json!({ "gen_ai.provider.name": "anthropic" });
        let wait = span("claude_code.tool.blocked_on_user", 0, wait, json!({}));
        assert_eq!(wait.kind, SpanKind::Generic);
    }

    #[test]
    fn a_turn_in_one_message_keeps_its_order() {
        let s = mapped(json!({ "gen_ai.output.messages": [{ "role": "assistant", "parts": [
            { "type": "tool_call", "id": "c1", "name": "lookup", "arguments": {} },
            { "type": "tool_call_response", "id": "c1", "response": "sent" },
            { "type": "text", "content": "It was sent." }
        ] }] }));
        assert_eq!(
            s.output,
            Some(json!([
                { "role": "assistant", "content": null, "tool_calls": [
                    { "id": "c1", "name": "lookup", "arguments": {} }
                ] },
                { "role": "tool", "tool_call_id": "c1", "content": "sent" },
                { "role": "assistant", "content": "It was sent." }
            ]))
        );
    }

    #[test]
    fn a_pydantic_ai_run_shows_the_question_and_the_final_answer() {
        let s = mapped(json!({
            "gen_ai.operation.name": "invoke_agent",
            "gen_ai.system_instructions": "[{\"type\":\"text\",\"content\":\"Be brief.\"}]",
            "pydantic_ai.all_messages": "[{\"role\":\"user\",\"parts\":[{\"type\":\"text\",\"content\":\"hi\"}]},{\"role\":\"assistant\",\"parts\":[{\"type\":\"text\",\"content\":\"hello\"}]}]",
            "final_result": "hello",
        }));
        assert_eq!(
            s.input,
            Some(json!([
                { "role": "system", "content": "Be brief." },
                { "role": "user", "content": "hi" }
            ]))
        );
        assert_eq!(s.output, Some(json!("hello")));
    }

    #[test]
    fn messages_spelled_out_in_attribute_names_are_read() {
        let s = mapped(json!({
            "gen_ai.prompt.0.role": "system",
            "gen_ai.prompt.0.content": "Be brief.",
            "gen_ai.prompt.1.role": "user",
            "gen_ai.prompt.1.content": "hi",
            "gen_ai.completion.0.role": "assistant",
            "gen_ai.completion.0.tool_calls.0.id": "c1",
            "gen_ai.completion.0.tool_calls.0.name": "lookup",
            "gen_ai.completion.0.tool_calls.0.arguments": "{}",
        }));
        assert_eq!(
            s.input,
            Some(json!([
                { "role": "system", "content": "Be brief." },
                { "role": "user", "content": "hi" }
            ]))
        );
        assert_eq!(
            s.output,
            Some(json!({ "role": "assistant", "content": null, "tool_calls": [
                { "id": "c1", "name": "lookup", "arguments": "{}" }
            ] }))
        );
        let s = mapped(json!({
            "llm.input_messages.0.message.role": "user",
            "llm.input_messages.0.message.contents.0.message_content.text": "what is this",
            "llm.output_messages.0.message.content": "a cat",
        }));
        assert_eq!(
            s.input,
            Some(
                json!([{ "role": "user", "content": [{ "type": "text", "text": "what is this" }] }])
            )
        );
        assert_eq!(s.output, Some(json!({ "role": "assistant", "content": "a cat" })));
    }

    #[test]
    fn messages_in_span_events_are_read() {
        let event = |name: &str, attributes: Value| OtlpEvent {
            time_unix_nano: 1,
            name: name.into(),
            attributes: attributes.as_object().cloned().unwrap(),
        };
        let mut o = OtlpSpan {
            events: vec![
                event("gen_ai.user.message", json!({ "content": "hi" })),
                event("gen_ai.choice", json!({ "message": "hello", "finish_reason": "stop" })),
            ],
            ..OtlpSpan::default()
        };
        assert_eq!(payload::input(&o), Some(json!([{ "role": "user", "content": "hi" }])));
        assert_eq!(payload::output(&o), Some(json!({ "role": "assistant", "content": "hello" })));
        o.events = vec![event(
            "gen_ai.client.inference.operation.details",
            json!({ "gen_ai.input.messages": [{ "role": "user", "content": "hi" }] }),
        )];
        assert_eq!(payload::input(&o), Some(json!([{ "role": "user", "content": "hi" }])));
        assert_eq!(payload::output(&o), None);
    }

    #[test]
    fn the_dotted_cache_names_leave_the_input_count_gross() {
        // The convention defines `input_tokens` as including the cached ones,
        // for every provider, Anthropic too.
        let s = mapped(json!({
            "gen_ai.provider.name": "anthropic",
            "gen_ai.request.model": "claude-sonnet-4-5",
            "gen_ai.usage.input_tokens": 1000,
            "gen_ai.usage.cache_read.input_tokens": 900,
            "gen_ai.usage.cache_write.input_tokens": 50,
            "gen_ai.usage.reasoning.output_tokens": 7,
        }));
        let u = s.usage.unwrap();
        let d = u.input_details.unwrap();
        assert_eq!((d.cache_read, d.cache_write, d.text), (Some(900), Some(50), None));
        assert_eq!(u.output_details.unwrap().reasoning, Some(7));
    }

    #[test]
    fn an_agent_span_does_not_bill_its_steps_again() {
        let attributes = json!({
            "gen_ai.operation.name": "invoke_agent",
            "gen_ai.usage.input_tokens": 100,
        });
        assert_eq!(mapped(attributes.clone()).usage, None);
        let sum = OtlpSpan {
            trace_id: "5b8efff798038103d269b633813fc60c".into(),
            span_id: "eee19b7ec3c1b174".into(),
            name: "openclaw.model.usage".into(),
            attributes: json!({
                "gen_ai.operation.name": "chat",
                "gen_ai.request.model": "gpt-4o",
                "gen_ai.usage.input_tokens": 100,
            })
            .as_object()
            .cloned()
            .unwrap(),
            ..OtlpSpan::default()
        };
        let sum = to_span(&sum, "p", OffsetDateTime::UNIX_EPOCH);
        assert_eq!((sum.kind, sum.usage), (SpanKind::Generic, None));
        // An agent somewhere else: its model calls never reach this trace.
        let remote = OtlpSpan {
            trace_id: "5b8efff798038103d269b633813fc60c".into(),
            span_id: "eee19b7ec3c1b174".into(),
            otlp_kind: SPAN_KIND_CLIENT,
            attributes: attributes.as_object().cloned().unwrap(),
            ..OtlpSpan::default()
        };
        let u = to_span(&remote, "p", OffsetDateTime::UNIX_EPOCH).usage;
        assert_eq!(u.unwrap().input_tokens, Some(100));
    }

    #[test]
    fn a_cost_the_producer_states_is_kept() {
        let cost = |v: Value| mapped(v).cost;
        let c = cost(json!({ "gen_ai.system": "openai", "gen_ai.cost.total_cost": 0.25 })).unwrap();
        assert_eq!((c.total_cost, c.is_estimated), (Some(0.25), false));
        // Zero is how a gateway reports a model it has no price for.
        assert_eq!(cost(json!({ "gen_ai.system": "openai", "gen_ai.cost.total_cost": 0.0 })), None);
        // On a span that is not a model call it is a sum of others.
        assert_eq!(cost(json!({ "gen_ai.cost.total_cost": 0.25 })), None);
    }
}
