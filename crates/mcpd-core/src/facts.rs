//! What a span says about itself in its attributes, read once at ingest.
//!
//! Several things a reader filters and sorts by arrive as attributes: how long
//! the first token took, why the model stopped, which version of a tool ran.
//! Each has more than one spelling, because an SDK, an OpenTelemetry
//! instrumentation and a framework name it differently. Reading them here, in
//! [`Span::normalise`], means one rule serves every ingest door and every
//! storage backend, and a query compares one column instead of five attributes.
//!
//! The attributes themselves are kept as they were sent.

use crate::{Span, SpanKind, SpanOutcome, SpanStatus};
use serde_json::Value;

/// Every attribute name read here.
///
/// A migration uses it to find the stored rows worth reading again, so a name
/// added below without a line here is a name old rows are never read for.
pub const ATTRIBUTES: &[&str] = &[
    "mcpd.time_to_first_token_ms",
    "gen_ai.response.time_to_first_chunk",
    "gen_ai.server.time_to_first_token",
    "ai.response.msToFirstChunk",
    "gen_ai.response.time_to_first_token",
    "trace.metadata.openrouter.first_token_ms",
    "gen_ai.response.finish_reasons",
    "gen_ai.response.finish_reason",
    "finish_reason",
    "mcpd.tool.version",
    "gen_ai.tool.version",
    "mcpd.mcp.server",
    "mcp.server.name",
    "server.address",
    "mcpd.guardrail.tripped",
];

/// The longest value kept in one of the text columns.
///
/// They feed filters and breakdowns, and a producer that put a sentence in one
/// would otherwise open a group per request.
const MAX_TEXT: usize = 256;

/// The first token's delay, in milliseconds.
///
/// Each producer has a unit of its own, so the unit travels with the name.
fn time_to_first_token_ms(attributes: &Value) -> Option<f64> {
    [
        ("mcpd.time_to_first_token_ms", 1.0),
        ("gen_ai.response.time_to_first_chunk", 1000.0),
        ("gen_ai.server.time_to_first_token", 1000.0),
        ("ai.response.msToFirstChunk", 1.0),
        // Dify's name, in nanoseconds.
        ("gen_ai.response.time_to_first_token", 1e-6),
        ("trace.metadata.openrouter.first_token_ms", 1.0),
    ]
    .into_iter()
    .find_map(|(name, scale)| {
        // A collector may forward a double as text.
        let v = attributes.get(name)?;
        let n = v.as_f64().or_else(|| v.as_str()?.trim().parse().ok())? * scale;
        (n.is_finite() && n >= 0.0).then_some(n)
    })
}

/// The first non-empty text among these attributes.
///
/// A list gives its first entry: `gen_ai.response.finish_reasons` holds one
/// reason per choice, and nearly every call asks for one choice. A list that a
/// collector flattened to JSON text is read the same way.
fn text(attributes: &Value, names: &[&str]) -> Option<String> {
    fn first(v: &Value) -> Option<String> {
        match v {
            Value::String(s) if s.trim_start().starts_with('[') => {
                serde_json::from_str::<Value>(s).ok().as_ref().and_then(first)
            }
            Value::String(s) => Some(s.trim().to_owned()),
            Value::Number(n) => Some(n.to_string()),
            Value::Array(a) => a.iter().find_map(first),
            _ => None,
        }
        .filter(|s| !s.is_empty() && s.len() <= MAX_TEXT)
    }
    names.iter().find_map(|n| attributes.get(*n).and_then(first))
}

/// Whether a guardrail said it tripped.
fn tripped(attributes: Option<&Value>) -> bool {
    match attributes.and_then(|a| a.get("mcpd.guardrail.tripped")) {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => s.eq_ignore_ascii_case("true"),
        _ => false,
    }
}

/// How a step ended.
///
/// A guardrail that tripped is `blocked` even when it also raised: refusing is
/// what it is for, and counting it as a failure would put every refusal into
/// the error series.
#[must_use]
pub fn outcome(span: &Span) -> SpanOutcome {
    if span.kind == SpanKind::Guardrail && tripped(span.attributes.as_ref()) {
        return SpanOutcome::Blocked;
    }
    if span.error.is_some() {
        return SpanOutcome::Failed;
    }
    match span.status {
        SpanStatus::Error => SpanOutcome::Failed,
        SpanStatus::Cancelled => SpanOutcome::Cancelled,
        SpanStatus::Ok | SpanStatus::Unset if span.end_time.is_none() && !span.is_event => {
            SpanOutcome::Running
        }
        SpanStatus::Ok | SpanStatus::Unset => SpanOutcome::Succeeded,
    }
}

/// Fill in the derived fields of a span from its attributes.
///
/// A value the producer set in the field itself is kept, except the outcome,
/// which is always derived so that it cannot disagree with the status.
pub fn fill(span: &mut Span) {
    if let Some(a) = span.attributes.as_ref() {
        let ttft = span.time_to_first_token_ms.or_else(|| time_to_first_token_ms(a));
        let finish = text(
            a,
            &["gen_ai.response.finish_reasons", "gen_ai.response.finish_reason", "finish_reason"],
        );
        let version = text(a, &["mcpd.tool.version", "gen_ai.tool.version"]);
        let mut server = text(a, &["mcpd.mcp.server", "mcp.server.name"]);
        if server.is_none() && span.kind == SpanKind::McpToolCall {
            server = text(a, &["server.address"]);
        }
        span.time_to_first_token_ms = ttft;
        span.finish_reason = span.finish_reason.take().or(finish);
        span.tool_version = span.tool_version.take().or(version);
        span.mcp_server = span.mcp_server.take().or(server);
    }
    for field in [&mut span.finish_reason, &mut span.tool_version, &mut span.mcp_server] {
        if field.as_ref().is_some_and(|v| v.is_empty() || v.len() > MAX_TEXT) {
            *field = None;
        }
    }
    span.time_to_first_token_ms =
        span.time_to_first_token_ms.filter(|v| v.is_finite() && *v >= 0.0);
    span.outcome = Some(outcome(span));
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn span(kind: &str, attributes: Value) -> Span {
        let mut s: Span = serde_json::from_value(json!({
            "trace_id": "4bf92f3577b34da6a3ce929d0e0e4736", "span_id": "00f067aa0ba902b7",
            "name": "s", "kind": kind, "status": "ok",
            "start_time": "2026-01-01T00:00:00Z", "end_time": "2026-01-01T00:00:01Z",
            "is_root": true, "is_event": false, "attributes": attributes,
            "correlation": { "project": "p" }, "received_at": "2026-01-01T00:00:01Z"
        }))
        .expect("a span");
        s.normalise();
        s
    }

    #[test]
    fn the_first_token_is_read_in_the_unit_its_name_carries() {
        let ms = |a: Value| span("model_generation", a).time_to_first_token_ms;
        assert_eq!(ms(json!({ "mcpd.time_to_first_token_ms": 312.5 })), Some(312.5));
        assert_eq!(ms(json!({ "gen_ai.response.time_to_first_chunk": 0.5 })), Some(500.0));
        assert_eq!(ms(json!({ "gen_ai.server.time_to_first_token": "0.25" })), Some(250.0));
        assert_eq!(ms(json!({ "ai.response.msToFirstChunk": 40 })), Some(40.0));
        // Ours wins, because it is the one measured by the SDK that made the span.
        assert_eq!(
            ms(
                json!({ "gen_ai.response.time_to_first_chunk": 9, "mcpd.time_to_first_token_ms": 1 })
            ),
            Some(1.0)
        );
        for bad in [json!(-1), json!("soon"), json!(null), json!([])] {
            assert_eq!(ms(json!({ "mcpd.time_to_first_token_ms": bad })), None);
        }
    }

    #[test]
    fn a_finish_reason_is_the_first_choice() {
        let reason = |v: Value| {
            span("model_generation", json!({ "gen_ai.response.finish_reasons": v })).finish_reason
        };
        assert_eq!(reason(json!(["length", "stop"])).as_deref(), Some("length"));
        assert_eq!(reason(json!("stop")).as_deref(), Some("stop"));
        assert_eq!(reason(json!("[\"tool_calls\"]")).as_deref(), Some("tool_calls"));
        assert_eq!(reason(json!([])), None);
        assert_eq!(reason(json!("x".repeat(300))), None);
    }

    #[test]
    fn only_an_mcp_call_reads_its_server_from_the_address() {
        let a = json!({ "server.address": "files.internal" });
        assert_eq!(span("mcp_tool_call", a.clone()).mcp_server.as_deref(), Some("files.internal"));
        assert_eq!(span("model_generation", a).mcp_server, None);
    }

    #[test]
    fn an_outcome_is_derived_and_never_taken_from_the_producer() {
        let tripped = json!({ "mcpd.guardrail.tripped": true });
        assert_eq!(span("guardrail", tripped.clone()).outcome, Some(SpanOutcome::Blocked));
        assert_eq!(
            span("tool_call", tripped).outcome,
            Some(SpanOutcome::Succeeded),
            "only a guardrail blocks"
        );
        let mut s = span("tool_call", json!({}));
        s.outcome = Some(SpanOutcome::Blocked);
        s.status = SpanStatus::Error;
        s.normalise();
        assert_eq!(s.outcome, Some(SpanOutcome::Failed));
        s.status = SpanStatus::Cancelled;
        s.normalise();
        assert_eq!(s.outcome, Some(SpanOutcome::Cancelled));
        s.status = SpanStatus::Ok;
        s.end_time = None;
        s.normalise();
        assert_eq!(s.outcome, Some(SpanOutcome::Running));
        s.is_event = true;
        s.normalise();
        assert_eq!(s.outcome, Some(SpanOutcome::Succeeded), "an event has no end to wait for");
    }

    #[test]
    fn every_attribute_read_is_listed_for_the_migration() {
        let source = include_str!("facts.rs").split("#[cfg(test)]").next().unwrap_or_default();
        let body = source.split("const MAX_TEXT").nth(1).unwrap_or_default();
        for quoted in body.split('"').skip(1).step_by(2).filter(|s| s.contains('.')) {
            assert!(ATTRIBUTES.contains(&quoted), "{quoted} is read and not listed");
        }
    }
}
