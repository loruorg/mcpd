//! How the tools' answers read.
//!
//! Plain text laid out for a model: aligned tables, a waterfall drawn in
//! characters, and payloads as the conversation they were.

use mcpd_core::{
    chat, AnalyticsSummary, Span, SpanKind, SpanOutcome, TraceDetail, TraceListResponse,
};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use time::OffsetDateTime;

/// How wide a waterfall bar is, in characters.
const BAR_WIDTH: usize = 40;

/// Characters of payload text a whole run may contribute.
///
/// A per-step cap alone does not bound anything: a run with sixty steps still
/// returns sixty payloads. This is the number that keeps one call from eating
/// an agent's context.
const RUN_PAYLOAD_BUDGET: usize = 20_000;

/// How many log lines one run renders before the rest are counted instead.
const MAX_LOG_LINES: usize = 50;

/// How many waterfall rows one run renders before the rest are counted instead.
const MAX_WATERFALL_ROWS: usize = 200;

/// A page of runs, one line each. `filters` is how the search reads.
pub(super) fn render_run_list(page: &TraceListResponse, project: &str, filters: &str) -> String {
    let now = OffsetDateTime::now_utc();
    let mut out = Out::default();

    if page.traces.is_empty() {
        out.line(format!("No runs in project {project:?} matched {filters}."));
        out.blank();
        out.line("Widen the window with since (-7d), drop a filter, or name another project.");
        return out.finish();
    }

    let total = page.page.total.map_or_else(String::new, |t| format!(" of {}", fmt_count(t)));
    out.line(format!(
        "{} run{}{total} in project {project:?}, matching {filters}.",
        page.traces.len(),
        if page.traces.len() == 1 { "" } else { "s" },
    ));
    out.line(format!("Ages are relative to {}.", fmt_time(now)));
    out.blank();

    let mut table = Table::new(
        &["trace_id", "age", "status", "duration", "cost", "steps", "failed", "name"],
        &[false, true, false, true, true, true, true, false],
    );
    for trace in &page.traces {
        table.row(vec![
            trace.trace_id.clone(),
            fmt_age(trace.start_time, now),
            trace.status.as_str().to_owned(),
            trace.duration_ns.map_or_else(|| "running".to_owned(), fmt_ns),
            trace
                .cost
                .as_ref()
                .and_then(|c| c.total_cost)
                .map_or_else(|| "-".to_owned(), fmt_money),
            fmt_count(u64::from(trace.span_count)),
            fmt_count(u64::from(trace.error_count)),
            trace.name.clone(),
        ]);
    }
    for line in table.render("") {
        out.line(line);
    }

    out.more(page.page.next_cursor.as_deref());
    out.line("Pass a trace_id to get_run for the waterfall, the failing step and the prompts.");
    out.finish()
}

// ---------------------------------------------------------------- the run --

/// One span and how deep it sits in the tree.
struct Step<'a> {
    span: &'a Span,
    depth: usize,
}

/// Put the spans in the order a waterfall reads: parents before children,
/// siblings by start time.
///
/// The API already returns them start-then-depth ordered, but that ordering
/// cannot say which parent a row belongs under, and indentation is the only
/// thing that makes a forty-step run legible. Walked with an explicit stack and
/// a visited set: a trace is producer-supplied data, so a cycle or a
/// ten-thousand-deep chain has to be survivable, not a stack overflow.
fn order_spans(spans: &[Span]) -> Vec<Step<'_>> {
    let index: HashMap<&str, usize> =
        spans.iter().enumerate().map(|(i, s)| (s.span_id.as_str(), i)).collect();

    let mut children: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut roots: Vec<usize> = Vec::new();
    for (i, span) in spans.iter().enumerate() {
        match span.parent_span_id.as_deref().and_then(|p| index.get(p)) {
            // A span cannot be its own parent, and treating one as a root is
            // better than dropping it.
            Some(&parent) if parent != i => children.entry(parent).or_default().push(i),
            _ => roots.push(i),
        }
    }

    let by_start = |group: &mut Vec<usize>| {
        group.sort_by(|&a, &b| {
            spans[a]
                .start_time
                .cmp(&spans[b].start_time)
                .then_with(|| spans[a].name.cmp(&spans[b].name))
        });
    };
    by_start(&mut roots);
    for group in children.values_mut() {
        by_start(group);
    }

    let mut ordered = Vec::with_capacity(spans.len());
    let mut seen: HashSet<usize> = HashSet::new();
    let mut stack: Vec<(usize, usize)> = roots.iter().rev().map(|&i| (i, 0_usize)).collect();

    while let Some((i, depth)) = stack.pop() {
        if !seen.insert(i) {
            continue;
        }
        ordered.push(Step { span: &spans[i], depth });
        if let Some(kids) = children.get(&i) {
            for &kid in kids.iter().rev() {
                stack.push((kid, depth + 1));
            }
        }
    }

    // Only reachable when the parent links form a cycle. Showing those spans
    // flat is right: losing a step from a trace you are debugging is worse than
    // showing it without its place in the tree.
    for (i, span) in spans.iter().enumerate() {
        if !seen.contains(&i) {
            ordered.push(Step { span, depth: 0 });
        }
    }
    ordered
}

fn is_model(kind: SpanKind) -> bool {
    matches!(
        kind,
        SpanKind::ModelGeneration
            | SpanKind::ModelStep
            | SpanKind::ModelInference
            | SpanKind::ModelChunk
    )
}

#[allow(clippy::too_many_lines)]
pub(super) fn render_run(
    detail: &TraceDetail,
    project: &str,
    payloads: &str,
    per_payload: usize,
) -> String {
    let now = OffsetDateTime::now_utc();
    let trace = &detail.trace;
    let steps = order_spans(&detail.spans);
    let mut out = Out::default();

    out.line(format!("run {}", trace.trace_id));

    let mut head: Vec<(&str, String)> = vec![
        ("project", project.to_owned()),
        ("name", format!("{} ({})", trace.name, trace.kind)),
        (
            "status",
            if trace.is_complete {
                trace.status.as_str().to_owned()
            } else {
                format!("{}, still running", trace.status)
            },
        ),
        ("started", fmt_when(trace.start_time, now)),
        ("duration", trace.duration_ns.map_or_else(|| "still running".to_owned(), fmt_ns)),
    ];

    let mut counts = vec![format!("{} steps", fmt_count(u64::from(trace.span_count)))];
    if trace.error_count > 0 {
        counts.push(format!("{} failed", fmt_count(u64::from(trace.error_count))));
    }
    counts.push(plural(u64::from(trace.model_count), "model call"));
    counts.push(plural(u64::from(trace.tool_count), "tool call"));
    head.push(("steps", counts.join(", ")));

    if let Some(usage) = &trace.usage {
        head.push((
            "tokens",
            format!(
                "{} in / {} out",
                fmt_count(usage.input_tokens.unwrap_or(0)),
                fmt_count(usage.output_tokens.unwrap_or(0))
            ),
        ));
    }
    if let Some(cost) = &trace.cost {
        if let Some(total) = cost.total_cost {
            head.push((
                "cost",
                format!(
                    "{} {}{}",
                    fmt_money(total),
                    cost.currency,
                    if cost.is_estimated { ", estimated from a price book" } else { "" }
                ),
            ));
        }
    }

    let c = &trace.correlation;
    let mut context = Vec::new();
    for (label, value) in [
        ("environment", &c.environment),
        ("service", &c.service_name),
        ("release", &c.release),
        ("session", &c.session_id),
        ("thread", &c.thread_id),
        ("user", &c.user_id),
        ("experiment", &c.experiment_id),
    ] {
        if let Some(v) = value {
            context.push(format!("{label}={v}"));
        }
    }
    if !context.is_empty() {
        head.push(("context", context.join(" ")));
    }
    if let Some(tags) = &trace.tags {
        if !tags.is_empty() {
            head.push(("tags", tags.join(", ")));
        }
    }

    let width = head.iter().map(|(k, _)| k.len()).max().unwrap_or(0);
    for (label, value) in &head {
        out.line(format!("{label:width$}  {value}"));
    }

    // The answer first. Everything below is the evidence for it.
    let failures: Vec<(usize, &Step<'_>)> =
        steps.iter().enumerate().filter(|(_, s)| failed(s.span)).map(|(i, s)| (i + 1, s)).collect();
    if !failures.is_empty() {
        out.blank();
        out.line(format!("{} failed:", plural(failures.len() as u64, "step")));
        for (number, step) in failures.iter().take(20) {
            let message =
                step.span.error.as_ref().map_or("no message recorded", |e| e.message.as_str());
            out.line(format!(
                "  step {number}  {} ({}): {}",
                step.span.name,
                step.span.kind,
                one_line(message, 200)
            ));
        }
        if failures.len() > 20 {
            out.line(format!("  ... and {} more", failures.len() - 20));
        }
    }

    if steps.is_empty() {
        out.blank();
        out.line("No steps have arrived for this run yet.");
        return out.finish();
    }

    out.blank();
    for line in waterfall(&steps) {
        out.line(line);
    }

    let mut spent = 0_usize;
    let mut budget_noted = false;
    let mut detail_lines = Out::default();
    for (i, step) in steps.iter().enumerate() {
        render_step(
            &mut detail_lines,
            i + 1,
            step.span,
            payloads,
            per_payload,
            &mut spent,
            &mut budget_noted,
        );
    }
    let detail_lines = detail_lines.finish();
    if !detail_lines.is_empty() {
        out.blank();
        out.line("step detail");
        out.blank();
        out.line(detail_lines);
    }

    let numbers: HashMap<&str, usize> =
        steps.iter().enumerate().map(|(i, s)| (s.span.span_id.as_str(), i + 1)).collect();

    if let Some(logs) = &detail.logs {
        if !logs.is_empty() {
            out.blank();
            out.line(format!(
                "logs ({}{})",
                fmt_count(logs.len() as u64),
                if logs.len() > MAX_LOG_LINES {
                    format!(", showing the first {MAX_LOG_LINES}")
                } else {
                    String::new()
                }
            ));
            let mut table = Table::new(&["time", "level", "step", "message"], &[false; 4]);
            for log in logs.iter().take(MAX_LOG_LINES) {
                let step = log
                    .span_id
                    .as_deref()
                    .and_then(|id| numbers.get(id))
                    .map_or_else(|| "-".to_owned(), |n| n.to_string());
                table.row(vec![
                    fmt_clock(log.timestamp),
                    log.level.to_string(),
                    step,
                    one_line(&log.message, 220),
                ]);
            }
            for line in table.render("  ") {
                out.line(line);
            }
        }
    }

    if let Some(scores) = &detail.scores {
        if !scores.is_empty() {
            out.blank();
            out.line(format!("scores ({})", scores.len()));
            for score in scores {
                let scale = match (score.min, score.max) {
                    (Some(lo), Some(hi)) => format!(" of {lo} to {hi}"),
                    _ => String::new(),
                };
                let label = score.label.as_ref().map_or_else(String::new, |l| format!(" [{l}]"));
                out.line(format!(
                    "  {} = {}{scale}{label}, {}",
                    score.scorer_id, score.value, score.source
                ));
                if let Some(reason) = &score.reason {
                    out.line(format!("    reason: {}", one_line(reason, 400)));
                }
            }
        }
    }

    if let Some(feedback) = &detail.feedback {
        if !feedback.is_empty() {
            out.blank();
            out.line(format!("feedback ({})", feedback.len()));
            for item in feedback {
                let value = match &item.value {
                    Value::String(s) => s.clone(),
                    other => other.to_string(),
                };
                out.line(format!("  {}: {value}", item.kind));
                if let Some(comment) = &item.comment {
                    out.line(format!("    {}", one_line(comment, 400)));
                }
            }
        }
    }

    out.finish()
}

/// The waterfall: one row per step, indented by depth, with a bar drawn to
/// scale against the whole run.
fn waterfall(steps: &[Step<'_>]) -> Vec<String> {
    let base =
        steps.iter().map(|s| s.span.start_time).min().unwrap_or_else(OffsetDateTime::now_utc);
    let last =
        steps.iter().map(|s| s.span.end_time.unwrap_or(s.span.start_time)).max().unwrap_or(base);
    let total = (last - base).whole_nanoseconds().max(0);

    let mut lines =
        vec![format!("waterfall, {} across the bar", fmt_ns(u64::try_from(total).unwrap_or(0)))];

    let mut table = Table::new(
        &["#", "step", "kind", "status", "start", "duration", "timeline"],
        &[true, false, false, false, true, true, false],
    );
    for (i, step) in steps.iter().take(MAX_WATERFALL_ROWS).enumerate() {
        let span = step.span;
        let offset = (span.start_time - base).whole_nanoseconds().max(0);
        let duration = i128::from(span.duration_ns.unwrap_or(0));
        table.row(vec![
            (i + 1).to_string(),
            format!("{}{}", "  ".repeat(step.depth), span.name),
            span.kind.to_string(),
            span.status.as_str().to_owned(),
            fmt_offset(offset),
            if span.is_event {
                "event".to_owned()
            } else {
                span.duration_ns.map_or_else(|| "running".to_owned(), fmt_ns)
            },
            bar(offset, duration, total),
        ]);
    }
    lines.extend(table.render(""));
    if steps.len() > MAX_WATERFALL_ROWS {
        lines.push(format!("... and {} more steps", steps.len() - MAX_WATERFALL_ROWS));
    }
    lines
}

/// Draw one bar, positioned by offset and sized by duration.
///
/// A step always gets at least one character. A zero-width bar would say the
/// step never happened, and the fast steps are often the interesting ones.
fn bar(offset_ns: i128, duration_ns: i128, total_ns: i128) -> String {
    if total_ns <= 0 {
        return "#".to_owned();
    }
    let scale = |v: i128| (v as f64) / (total_ns as f64) * (BAR_WIDTH as f64);
    let lead = (scale(offset_ns).floor().max(0.0) as usize).min(BAR_WIDTH - 1);
    let len = (scale(duration_ns).round().max(1.0) as usize).min(BAR_WIDTH - lead);
    format!("{}{}", " ".repeat(lead), "#".repeat(len))
}

/// Whether a step failed, also when its caller handled it and the run went on.
fn failed(span: &Span) -> bool {
    mcpd_core::facts::outcome(span) == SpanOutcome::Failed
}

/// One step's detail block, or nothing when it has none worth printing.
fn render_step(
    out: &mut Out,
    number: usize,
    span: &Span,
    payloads: &str,
    per_payload: usize,
    spent: &mut usize,
    budget_noted: &mut bool,
) {
    let failed = failed(span);
    let show_payloads = match payloads {
        "all" => true,
        "errors" => failed,
        _ => false,
    };
    let has_payload = span.input.is_some() || span.output.is_some();

    let mut body = Out::default();

    if let Some(error) = &span.error {
        body.line(format!("  error: {}", one_line(&error.message, 600)));
        let mut about = Vec::new();
        if let Some(kind) = &error.kind {
            about.push(format!("kind={kind}"));
        }
        if let Some(domain) = &error.domain {
            about.push(format!("domain={domain}"));
        }
        if let Some(retryable) = error.retryable {
            about.push(format!("retryable={retryable}"));
        }
        if !about.is_empty() {
            body.line(format!("  {}", about.join(" ")));
        }
        if let Some(stack) = &error.stack {
            body.line("  stack:");
            for line in clip(stack, 1200).lines() {
                body.line(format!("    {line}"));
            }
        }
    }

    if is_model(span.kind) {
        let mut about = Vec::new();
        if let Some(model) = &span.model {
            about.push(match &span.provider {
                Some(provider) => format!("model={model} ({provider})"),
                None => format!("model={model}"),
            });
        }
        if let Some(usage) = &span.usage {
            about.push(format!(
                "tokens={} in / {} out",
                fmt_count(usage.input_tokens.unwrap_or(0)),
                fmt_count(usage.output_tokens.unwrap_or(0))
            ));
        }
        if let Some(total) = span.cost.as_ref().and_then(|c| c.total_cost) {
            about.push(format!("cost={}", fmt_money(total)));
        }
        if !about.is_empty() {
            body.line(format!("  {}", about.join("  ")));
        }
    }

    if show_payloads && has_payload {
        let model_call = is_model(span.kind);
        for (label, value) in [
            (if model_call { "prompt" } else { "input" }, &span.input),
            (if model_call { "completion" } else { "output" }, &span.output),
        ] {
            let Some(value) = value else { continue };
            if *spent >= RUN_PAYLOAD_BUDGET {
                if !*budget_noted {
                    *budget_noted = true;
                    body.line(
                        "  payloads below this point are omitted: this run's payload budget \
                         is spent. Call get_run again with payloads=\"errors\", or read one \
                         step at a time.",
                    );
                }
                break;
            }
            let allowance = per_payload.min(RUN_PAYLOAD_BUDGET - *spent);
            let text = clip(&payload_text(&chat::plain(value)), allowance);
            *spent += text.len();
            body.line(format!("  {label}:"));
            for line in text.lines() {
                body.line(format!("    {line}"));
            }
        }
    }

    let body = body.finish();
    if body.is_empty() {
        return;
    }
    out.line(format!("step {number}  {}  {}  {}", span.name, span.kind, span.status.as_str()));
    out.line(body);
    out.blank();
}

/// Render a stored payload as prose rather than as JSON.
///
/// A prompt arrives as `{"messages": [{"role": ..., "content": ...}]}` more
/// often than as anything else, and printing that verbatim spends several
/// hundred tokens of the agent's context on braces to say what four lines of
/// `role: text` say. Anything unrecognised falls back to pretty JSON, which is
/// still better than one long line.
pub(super) fn payload_text(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Array(items) if items.iter().all(is_message) => {
            items.iter().map(message_line).collect::<Vec<_>>().join("\n")
        }
        Value::Object(map) => match map.get("messages") {
            Some(messages @ Value::Array(items)) if items.iter().all(is_message) => {
                payload_text(messages)
            }
            // A completion is usually one message on its own, and when the model
            // called a tool it is the tool call that says what the run did next.
            _ if is_message(value) => message_line(value),
            _ => serde_json::to_string_pretty(value).unwrap_or_else(|_| value.to_string()),
        },
        other => serde_json::to_string_pretty(other).unwrap_or_else(|_| other.to_string()),
    }
}

fn is_message(value: &Value) -> bool {
    value.get("role").and_then(Value::as_str).is_some()
        && (value.get("content").is_some() || value.get("tool_calls").is_some())
}

fn message_line(value: &Value) -> String {
    let role = value.get("role").and_then(Value::as_str).unwrap_or("?");
    let mut parts = Vec::new();

    let text = content_text(value.get("content"));
    if !text.is_empty() {
        parts.push(text);
    }
    // The step an agent took next. A looping agent shows up as the same call
    // three times, which is exactly the thing worth seeing at a glance.
    for call in value.get("tool_calls").and_then(Value::as_array).into_iter().flatten() {
        parts.push(format!("-> {}", tool_call_text(call)));
    }

    if parts.is_empty() {
        format!("{role}:")
    } else {
        format!("{role}: {}", parts.join("\n"))
    }
}

fn content_text(content: Option<&Value>) -> String {
    match content {
        Some(Value::String(s)) => s.clone(),
        // The block form every current provider uses for multimodal turns.
        Some(Value::Array(blocks)) => blocks
            .iter()
            .map(|b| match b.get("text").and_then(Value::as_str) {
                Some(t) => t.to_owned(),
                None => format!("[{}]", b.get("type").and_then(Value::as_str).unwrap_or("block")),
            })
            .collect::<Vec<_>>()
            .join("\n"),
        Some(Value::Null) | None => String::new(),
        Some(other) => other.to_string(),
    }
}

/// One tool call, in both shapes the providers use: flat, and nested under
/// `function` with the arguments as a JSON string.
fn tool_call_text(call: &Value) -> String {
    let function = call.get("function");
    let name = call
        .get("name")
        .and_then(Value::as_str)
        .or_else(|| function.and_then(|f| f.get("name")).and_then(Value::as_str))
        .unwrap_or("tool");
    let arguments = call.get("arguments").or_else(|| function.and_then(|f| f.get("arguments")));
    let arguments = match arguments {
        Some(Value::String(s)) => s.clone(),
        Some(v) => v.to_string(),
        None => String::new(),
    };
    format!("{name}({arguments})")
}

// --------------------------------------------------------------- the window --

/// What one row of a grouped breakdown counts.
///
/// The store groups the model, provider and entity dimensions over spans and
/// every other dimension over traces. A single "runs" header would therefore be
/// wrong half the time, and a wrong column header is worse than none: an agent
/// reads "3 runs" and reports a number that was never runs.
const fn group_unit(dimension: &str) -> &'static str {
    match dimension.as_bytes() {
        b"model" | b"provider" | b"entity_name" => "steps",
        _ => "runs",
    }
}

pub(super) fn render_stats(
    summary: &AnalyticsSummary,
    project: &str,
    group_by: Option<&str>,
    limit: usize,
) -> String {
    let mut out = Out::default();
    out.line(format!(
        "project {project:?}, {} to {}",
        fmt_time(summary.from),
        fmt_time(summary.to)
    ));
    out.blank();

    if summary.trace_count == 0 {
        out.line("No runs in that window.");
        out.blank();
        out.line("Widen it with since (-7d), or name another project.");
        return out.finish();
    }

    let mut rows: Vec<(&str, String)> = vec![
        ("runs", fmt_count(summary.trace_count)),
        (
            "failed",
            format!(
                "{} ({:.1}% of runs)",
                fmt_count(summary.error_count),
                summary.error_rate * 100.0
            ),
        ),
        ("steps", fmt_count(summary.span_count)),
    ];

    let l = &summary.latency;
    let mut latency = Vec::new();
    for (label, value) in
        [("p50", l.p50), ("p90", l.p90), ("p95", l.p95), ("p99", l.p99), ("max", l.max)]
    {
        if let Some(v) = value {
            latency.push(format!("{label} {}", fmt_millis(v)));
        }
    }
    if !latency.is_empty() {
        rows.push(("latency", latency.join("  ")));
    }
    rows.push((
        "tokens",
        format!(
            "{} in / {} out",
            fmt_count(summary.input_tokens),
            fmt_count(summary.output_tokens)
        ),
    ));
    rows.push(("cost", format!("{} {}", fmt_money(summary.total_cost), summary.currency)));

    let width = rows.iter().map(|(k, _)| k.len()).max().unwrap_or(0);
    for (label, value) in &rows {
        out.line(format!("{label:width$}  {value}"));
    }

    match (group_by, &summary.groups) {
        (Some(dimension), Some(groups)) if !groups.is_empty() => {
            out.blank();
            let unit = group_unit(dimension);
            out.line(format!(
                "by {dimension}, {} of {}, most {unit} first",
                groups.len().min(limit),
                groups.len()
            ));
            let mut table = Table::new(
                &[dimension, unit, "failed", "cost", "tokens in", "tokens out", "slowest"],
                &[false, true, true, true, true, true, true],
            );
            for group in groups.iter().take(limit) {
                table.row(vec![
                    if group.key.is_empty() { "(none)".to_owned() } else { group.key.clone() },
                    fmt_count(group.count),
                    fmt_count(group.error_count),
                    group.total_cost.map_or_else(|| "-".to_owned(), fmt_money),
                    group.input_tokens.map_or_else(|| "-".to_owned(), fmt_count),
                    group.output_tokens.map_or_else(|| "-".to_owned(), fmt_count),
                    // The store fills `mean` and `max` for a group and leaves the
                    // quantiles empty, so a p95 column here would be a row of
                    // dashes pretending to be a measurement.
                    group
                        .latency
                        .as_ref()
                        .and_then(|l| l.max)
                        .map_or_else(|| "-".to_owned(), fmt_millis),
                ]);
            }
            for line in table.render("") {
                out.line(line);
            }
        }
        (Some(dimension), _) => {
            out.blank();
            out.line(format!("No {dimension} breakdown: nothing in the window carries one."));
        }
        (None, _) => {
            out.blank();
            out.line(
                "Pass group_by=\"model\" or \"name\" to see where the cost and the failures \
                 are concentrated.",
            );
        }
    }

    out.finish()
}

// ------------------------------------------------------------------ text --

/// A growing block of output.
///
/// `writeln!` into a `String` cannot fail, so using it here would scatter a
/// hundred discarded results through the rendering code for no gain.
#[derive(Default)]
pub(super) struct Out(String);

impl Out {
    pub(super) fn line(&mut self, text: impl AsRef<str>) {
        self.0.push_str(text.as_ref());
        self.0.push('\n');
    }

    pub(super) fn lines(&mut self, lines: Vec<String>) {
        for l in lines {
            self.line(l);
        }
    }

    /// How to read on, when there is more than this page.
    pub(super) fn more(&mut self, cursor: Option<&str>) {
        self.blank();
        if let Some(cursor) = cursor {
            self.line(format!("More match. Pass cursor={cursor:?} to read the next page."));
        }
    }

    pub(super) fn blank(&mut self) {
        self.0.push('\n');
    }

    pub(super) fn finish(self) -> String {
        self.0.trim_end().to_owned()
    }
}

/// A fixed-width text table.
///
/// Columns are sized to their contents so a model reads down a column instead
/// of counting commas. The last column is never padded, so nothing carries
/// trailing whitespace that a transport might trim.
pub(super) struct Table {
    head: Vec<String>,
    right: Vec<bool>,
    rows: Vec<Vec<String>>,
}

impl Table {
    pub(super) fn new(head: &[&str], right: &[bool]) -> Self {
        Self {
            head: head.iter().map(|s| (*s).to_owned()).collect(),
            right: right.to_vec(),
            rows: Vec::new(),
        }
    }

    pub(super) fn row(&mut self, cells: Vec<String>) {
        self.rows.push(cells);
    }

    pub(super) fn render(&self, indent: &str) -> Vec<String> {
        let count = self.head.len();
        let mut widths: Vec<usize> = self.head.iter().map(|h| h.chars().count()).collect();
        for row in &self.rows {
            for (i, cell) in row.iter().enumerate().take(count) {
                widths[i] = widths[i].max(cell.chars().count());
            }
        }

        let render_row = |cells: &[String]| {
            let mut line = String::from(indent);
            for (i, cell) in cells.iter().enumerate().take(count) {
                let pad = widths[i].saturating_sub(cell.chars().count());
                let last = i + 1 == count;
                if self.right.get(i).copied().unwrap_or(false) {
                    line.push_str(&" ".repeat(pad));
                    line.push_str(cell);
                } else {
                    line.push_str(cell);
                    if !last {
                        line.push_str(&" ".repeat(pad));
                    }
                }
                if !last {
                    line.push_str("  ");
                }
            }
            line.trim_end().to_owned()
        };

        let mut lines = vec![render_row(&self.head)];
        lines.extend(self.rows.iter().map(|r| render_row(r)));
        lines
    }
}

/// Cut text to a character budget and say how much was cut.
///
/// Cutting silently is the failure that matters: an agent that cannot see the
/// cut treats a truncated prompt as the whole prompt.
pub(super) fn clip(text: &str, budget: usize) -> String {
    let total = text.chars().count();
    if total <= budget {
        return text.to_owned();
    }
    let kept: String = text.chars().take(budget).collect();
    format!("{kept}\n... cut here, {} more characters", fmt_count((total - budget) as u64))
}

/// Flatten to one line, for a table cell or a summary.
pub(super) fn one_line(text: &str, budget: usize) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= budget {
        return flat;
    }
    format!("{}...", flat.chars().take(budget).collect::<String>())
}

pub(super) fn plural(n: u64, noun: &str) -> String {
    format!("{} {noun}{}", fmt_count(n), if n == 1 { "" } else { "s" })
}

/// Group digits, because `1204` and `12040` are hard to tell apart in a column.
pub(super) fn fmt_count(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// A duration in the largest unit that keeps it readable.
pub(super) fn fmt_ns(ns: u64) -> String {
    let f = ns as f64;
    if ns < 10_000 {
        format!("{ns}ns")
    } else if ns < 1_000_000 {
        format!("{:.2}ms", f / 1e6)
    } else if ns < 1_000_000_000 {
        format!("{:.0}ms", f / 1e6)
    } else if ns < 60_000_000_000 {
        format!("{:.2}s", f / 1e9)
    } else {
        format!("{}m{:02}s", ns / 60_000_000_000, (ns / 1_000_000_000) % 60)
    }
}

/// A latency in milliseconds, as the analytics endpoint reports it.
fn fmt_millis(ms: f64) -> String {
    if ms.is_sign_negative() || !ms.is_finite() {
        return "-".to_owned();
    }
    fmt_ns((ms * 1e6) as u64)
}

fn fmt_offset(ns: i128) -> String {
    format!("+{:.3}s", (ns as f64) / 1e9)
}

pub(super) fn fmt_money(v: f64) -> String {
    if v == 0.0 {
        "$0".to_owned()
    } else if v.abs() < 0.01 {
        format!("${v:.6}")
    } else if v.abs() < 1.0 {
        format!("${v:.4}")
    } else {
        format!("${v:.2}")
    }
}

pub(super) fn fmt_time(t: OffsetDateTime) -> String {
    let t = t.to_offset(time::UtcOffset::UTC);
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}Z",
        t.year(),
        u8::from(t.month()),
        t.day(),
        t.hour(),
        t.minute(),
        t.second()
    )
}

fn fmt_clock(t: OffsetDateTime) -> String {
    let t = t.to_offset(time::UtcOffset::UTC);
    format!("{:02}:{:02}:{:02}.{:03}Z", t.hour(), t.minute(), t.second(), t.millisecond())
}

/// How long ago, in one unit. An agent should not have to subtract timestamps.
pub(super) fn fmt_age(t: OffsetDateTime, now: OffsetDateTime) -> String {
    let seconds = (now - t).whole_seconds();
    if seconds < 0 {
        return "ahead".to_owned();
    }
    if seconds < 60 {
        format!("{seconds}s")
    } else if seconds < 3600 {
        format!("{}m", seconds / 60)
    } else if seconds < 86_400 {
        format!("{}h", seconds / 3600)
    } else {
        format!("{}d", seconds / 86_400)
    }
}

fn fmt_when(t: OffsetDateTime, now: OffsetDateTime) -> String {
    let age = fmt_age(t, now);
    if age == "ahead" {
        format!("{} (ahead of this clock)", fmt_time(t))
    } else {
        format!("{} ({age} ago)", fmt_time(t))
    }
}

// ------------------------------------------------------------------ tests --

#[cfg(test)]
mod tests {
    use super::*;
    use mcpd_core::{Correlation, SpanStatus};
    use serde_json::json;
    use time::Duration;

    fn span(id: &str, parent: Option<&str>, name: &str, offset_s: i64) -> Span {
        let base = OffsetDateTime::UNIX_EPOCH + Duration::days(20_000);
        Span {
            trace_id: "t".repeat(32),
            span_id: id.to_owned(),
            parent_span_id: parent.map(str::to_owned),
            external_parent_span_id: None,
            name: name.to_owned(),
            kind: SpanKind::ToolCall,
            status: SpanStatus::Ok,
            start_time: base + Duration::seconds(offset_s),
            end_time: Some(base + Duration::seconds(offset_s + 1)),
            duration_ns: Some(1_000_000_000),
            is_root: parent.is_none(),
            is_event: false,
            entity_kind: None,
            entity_id: None,
            entity_name: None,
            input: None,
            output: None,
            attributes: None,
            metadata: None,
            usage: None,
            cost: None,
            model_parameters: None,
            time_to_first_token_ms: None,
            finish_reason: None,
            outcome: None,
            tool_version: None,
            mcp_server: None,
            error: None,
            links: None,
            tags: None,
            correlation: Correlation {
                project: "p".to_owned(),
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
            },
            model: None,
            provider: None,
            received_at: base,
            ingest_key: None,
        }
    }

    #[test]
    fn the_tree_is_parents_then_children_then_siblings_by_time() {
        let spans = vec![
            span("bbbbbbbbbbbbbbbb", Some("aaaaaaaaaaaaaaaa"), "second", 2),
            span("cccccccccccccccc", Some("aaaaaaaaaaaaaaaa"), "first", 1),
            span("aaaaaaaaaaaaaaaa", None, "root", 0),
        ];
        let ordered = order_spans(&spans);
        let names: Vec<&str> = ordered.iter().map(|s| s.span.name.as_str()).collect();
        assert_eq!(names, ["root", "first", "second"]);
        assert_eq!(ordered.iter().map(|s| s.depth).collect::<Vec<_>>(), [0, 1, 1]);
    }

    #[test]
    fn a_parent_cycle_does_not_hang_and_loses_no_step() {
        // Producer-supplied ids. A cycle must not cost the reader a step, and
        // must not cost the process its stack.
        let spans = vec![
            span("aaaaaaaaaaaaaaaa", Some("bbbbbbbbbbbbbbbb"), "one", 0),
            span("bbbbbbbbbbbbbbbb", Some("aaaaaaaaaaaaaaaa"), "two", 1),
        ];
        assert_eq!(order_spans(&spans).len(), 2);
    }

    #[test]
    fn a_span_that_parents_itself_is_a_root() {
        let spans = vec![span("aaaaaaaaaaaaaaaa", Some("aaaaaaaaaaaaaaaa"), "self", 0)];
        let ordered = order_spans(&spans);
        assert_eq!(ordered.len(), 1);
        assert_eq!(ordered[0].depth, 0);
    }

    #[test]
    fn an_orphan_still_appears() {
        let spans = vec![span("aaaaaaaaaaaaaaaa", Some("dddddddddddddddd"), "orphan", 0)];
        assert_eq!(order_spans(&spans).len(), 1);
    }

    #[test]
    fn a_bar_is_positioned_and_never_empty() {
        // A step at the very end of a run, one nanosecond long: it still has to
        // be visible, and it has to sit at the right-hand end.
        let b = bar(99, 1, 100);
        assert!(b.starts_with(&" ".repeat(BAR_WIDTH - 1)));
        assert_eq!(b.trim_start(), "#");
        assert_eq!(b.chars().count(), BAR_WIDTH);

        assert_eq!(bar(0, 100, 100).chars().count(), BAR_WIDTH);
        assert_eq!(bar(0, 0, 0), "#");
    }

    #[test]
    fn a_bar_never_runs_past_its_track() {
        // A child that outlives its parent, which storage permits, used to
        // produce a bar wider than the column and broke every row's alignment.
        assert_eq!(bar(90, 1000, 100).chars().count(), BAR_WIDTH);
    }

    #[test]
    fn chat_payloads_read_as_prose() {
        let value = json!({
            "messages": [
                { "role": "system", "content": "You are terse." },
                { "role": "user", "content": [{ "type": "text", "text": "where is order 41?" }] },
            ]
        });
        assert_eq!(payload_text(&value), "system: You are terse.\nuser: where is order 41?");
    }

    #[test]
    fn a_completion_shows_the_tool_the_model_called() {
        // The flat shape, and the nested one with the arguments as a string.
        let flat = json!({
            "role": "assistant",
            "tool_calls": [{ "name": "returns_policy", "arguments": { "sku": "AB" } }]
        });
        assert_eq!(payload_text(&flat), "assistant: -> returns_policy({\"sku\":\"AB\"})");

        let nested = json!({
            "role": "assistant",
            "content": "checking",
            "tool_calls": [{ "function": { "name": "lookup", "arguments": "{}" } }]
        });
        assert_eq!(payload_text(&nested), "assistant: checking\n-> lookup({})");
    }

    #[test]
    fn a_payload_that_is_not_a_conversation_stays_json() {
        let value = json!({ "order_id": 41 });
        assert!(payload_text(&value).contains("\"order_id\""));
        assert_eq!(payload_text(&json!("plain text")), "plain text");
    }

    #[test]
    fn a_cut_payload_says_it_was_cut() {
        let long = "x".repeat(50);
        let cut = clip(&long, 10);
        assert!(cut.starts_with(&"x".repeat(10)));
        assert!(cut.contains("40 more characters"));
        assert_eq!(clip("short", 10), "short");
    }

    #[test]
    fn table_columns_line_up() {
        let mut t = Table::new(&["a", "count"], &[false, true]);
        t.row(vec!["one".to_owned(), "1".to_owned()]);
        t.row(vec!["twenty".to_owned(), "20".to_owned()]);
        let lines = t.render("");
        assert_eq!(lines[0], "a       count");
        assert_eq!(lines[1], "one         1");
        assert_eq!(lines[2], "twenty     20");
        // Nothing may carry trailing whitespace: a transport that trims it would
        // silently change the alignment of every row.
        assert!(lines.iter().all(|l| l.trim_end() == *l));
    }

    #[test]
    fn durations_and_counts_read_at_a_glance() {
        assert_eq!(fmt_ns(500), "500ns");
        assert_eq!(fmt_ns(500_000), "0.50ms");
        assert_eq!(fmt_ns(120_000_000), "120ms");
        assert_eq!(fmt_ns(4_210_000_000), "4.21s");
        assert_eq!(fmt_ns(64_000_000_000), "1m04s");
        assert_eq!(fmt_count(1_204), "1,204");
        assert_eq!(fmt_count(0), "0");
        assert_eq!(fmt_money(0.0121), "$0.0121");
        assert_eq!(fmt_money(18.4), "$18.40");
        assert_eq!(fmt_money(0.0), "$0");
    }

    #[test]
    fn a_grouped_row_is_labelled_with_what_it_actually_counts() {
        assert_eq!(group_unit("model"), "steps");
        assert_eq!(group_unit("provider"), "steps");
        assert_eq!(group_unit("name"), "runs");
        assert_eq!(group_unit("environment"), "runs");
    }

    #[test]
    fn ages_are_reported_in_one_unit() {
        let now = OffsetDateTime::UNIX_EPOCH + Duration::days(20_000);
        assert_eq!(fmt_age(now - Duration::seconds(30), now), "30s");
        assert_eq!(fmt_age(now - Duration::minutes(5), now), "5m");
        assert_eq!(fmt_age(now - Duration::hours(4), now), "4h");
        assert_eq!(fmt_age(now - Duration::days(3), now), "3d");
        // A producer clock ahead of this one must not print a negative age.
        assert_eq!(fmt_age(now + Duration::hours(1), now), "ahead");
    }
}
