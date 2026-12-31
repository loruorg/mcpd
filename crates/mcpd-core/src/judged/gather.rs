//! What a rubric reads out of a run, at the preprocess step.

use super::{cut, Said, MAX_CHUNKS, MAX_TEXT};
use crate::chat;
use crate::scoring::{chunks_of, text_of, Target};
use crate::trajectory::is_tool;
use crate::{Span, SpanKind, SpanStatus};
use serde_json::Value;

/// The most steps put in front of a judge. A run with more shows its first and
/// its last, and says how many were left out.
const MAX_STEPS: usize = 40;
/// The longest input or output shown for one step.
const MAX_STEP_TEXT: usize = 500;
/// The longest thing one side said in one turn.
const MAX_TURN_TEXT: usize = 2000;

/// The retrieved passages a run recorded: every chunk of the output of each
/// `retrieval` or `rag_vector_operation` span, in start order.
pub(super) fn context(target: &Target<'_>) -> Vec<String> {
    target
        .spans
        .iter()
        .filter(|s| matches!(s.kind, SpanKind::Retrieval | SpanKind::RagVectorOperation))
        .filter_map(|s| s.output.as_ref())
        .flat_map(chunks_of)
        .filter(|c| !c.trim().is_empty())
        .take(MAX_CHUNKS)
        .map(|c| cut(&c, MAX_TEXT))
        .collect()
}

/// The messages of a model call's input. An entry that is not a message, such
/// as a tool call in a list of its own, has no role.
fn messages(input: &Value) -> &[Value] {
    input
        .as_array()
        .or_else(|| input.get("messages").and_then(Value::as_array))
        .map_or(&[], Vec::as_slice)
}

/// Every system prompt the run's model calls were given, each once.
pub(super) fn instructions(target: &Target<'_>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let inputs = target
        .spans
        .iter()
        .filter(|s| matches!(s.kind, SpanKind::ModelGeneration | SpanKind::ModelInference))
        .filter_map(|s| s.input.as_ref());
    for input in inputs {
        let plain = chat::plain(input);
        let named = messages(&plain)
            .iter()
            .filter(|m| {
                matches!(m.get("role").and_then(Value::as_str), Some("system" | "developer"))
            })
            .map(chat::words);
        // Some providers take the system prompt beside the messages.
        let beside = ["system", "instructions"].into_iter().filter_map(|k| input.get(k));
        for text in named.chain(beside.filter_map(text_of)) {
            let text = cut(text.trim(), MAX_TEXT);
            if !text.is_empty() && !out.contains(&text) {
                out.push(text);
            }
        }
    }
    out
}

fn shown(v: Option<&Value>) -> String {
    match v.map(chat::plain).as_deref() {
        None | Some(Value::Null) => "nothing".to_owned(),
        Some(Value::String(s)) => cut(s, MAX_STEP_TEXT),
        Some(other) => cut(&other.to_string(), MAX_STEP_TEXT),
    }
}

/// One line for one step.
fn line(s: &Span) -> String {
    let what = if is_tool(s.kind) { "tool" } else { s.kind.as_str() };
    let failed = match (&s.error, s.status) {
        (Some(e), _) => format!(", failed: {}", cut(&e.message, MAX_STEP_TEXT)),
        (None, SpanStatus::Error) => ", failed".to_owned(),
        _ => String::new(),
    };
    // A model call's input is the whole prompt, and the judge has the request.
    let input = if is_tool(s.kind) || s.kind == SpanKind::Handoff {
        format!(" with {}", shown(s.input.as_ref()))
    } else {
        String::new()
    };
    format!("{what} {}{input}, gave {}{failed}", s.name, shown(s.output.as_ref()))
}

fn lines(target: &Target<'_>, keep: impl Fn(&Span) -> bool) -> Vec<String> {
    let mut picked: Vec<&Span> =
        target.spans.iter().filter(|s| !s.is_event && !s.is_root && keep(s)).collect();
    picked.sort_by(|a, b| a.start_time.cmp(&b.start_time).then(a.span_id.cmp(&b.span_id)));
    if picked.len() <= MAX_STEPS {
        return picked.into_iter().map(line).collect();
    }
    let half = MAX_STEPS / 2;
    let left_out = picked.len() - MAX_STEPS;
    let mut out: Vec<String> = picked[..half].iter().map(|s| line(s)).collect();
    out.push(format!("({left_out} more steps, not shown; judge them \"unsure\")"));
    out.extend(picked[picked.len() - half..].iter().map(|s| line(s)));
    out
}

/// Every tool call, in start order.
pub(super) fn tool_calls(target: &Target<'_>) -> Vec<String> {
    lines(target, |s| is_tool(s.kind))
}

/// Every action the agent took, in start order: tool calls, model calls and
/// handoffs, as a trajectory counts them.
pub(super) fn steps(target: &Target<'_>) -> Vec<String> {
    let generated = target.spans.iter().any(|s| s.kind == SpanKind::ModelGeneration);
    let model = if generated { SpanKind::ModelGeneration } else { SpanKind::ModelInference };
    lines(target, |s| is_tool(s.kind) || s.kind == model || s.kind == SpanKind::Handoff)
}

/// The conversation: each run of the thread as one turn, oldest first.
///
/// A run whose input is a message list is a chat that carries its own history.
/// When it is the only run there is, that history is the conversation.
pub(super) fn transcript(target: &Target<'_>) -> Vec<Said> {
    if target.earlier.is_empty() {
        let own = history(target);
        if own.len() > 1 {
            return own;
        }
    }
    target
        .earlier
        .iter()
        .map(|spans| Target::of(spans))
        .chain(std::iter::once(Target::of(target.spans)))
        .map(|t| Said {
            user: cut(&t.input_text().unwrap_or_default(), MAX_TURN_TEXT),
            assistant: cut(&t.output_text().unwrap_or_default(), MAX_TURN_TEXT),
        })
        .filter(|s| !s.user.trim().is_empty() || !s.assistant.trim().is_empty())
        .collect()
}

/// The turns a run's own message list holds, with its answer as the last one.
fn history(target: &Target<'_>) -> Vec<Said> {
    let Some(input) = target.root().and_then(|r| r.input.as_ref()) else { return Vec::new() };
    let input = chat::plain(input);
    let mut out: Vec<Said> = Vec::new();
    for m in messages(&input) {
        let text = chat::words(m);
        if text.trim().is_empty() {
            continue;
        }
        let text = cut(&text, MAX_TURN_TEXT);
        match (m.get("role").and_then(Value::as_str), out.last_mut()) {
            (Some("user"), _) => out.push(Said { user: text, assistant: String::new() }),
            (Some("assistant"), Some(turn)) => turn.assistant = text,
            _ => {}
        }
    }
    if let (Some(turn), Some(answer)) = (out.last_mut(), target.output_text()) {
        turn.assistant = cut(&answer, MAX_TURN_TEXT);
    }
    out
}
