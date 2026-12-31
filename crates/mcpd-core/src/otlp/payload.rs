//! The prompt, the answer, a tool's arguments and its result, from whichever
//! attributes the producer put them in.
//!
//! `gen_ai.*` has moved its message content several times: one attribute, then
//! one attribute per message field, then span events, then
//! `gen_ai.input.messages`. The Vercel AI SDK and `OpenLLMetry` have names of
//! their own, and an instrumentation of `LangChain` sends its objects as JSON. A
//! reader of a run should not have to know which one an instrumentation follows,
//! so all of them end up in `input` and `output`, as chat messages:
//! `{role, content, tool_calls}`.
//!
//! The attributes themselves are kept as they were sent.

use super::{attr, OtlpSpan};
use crate::chat;
use serde_json::{json, Map, Value};
use std::borrow::Cow;

/// How many messages, and how many parts of one, the indexed forms may name.
///
/// They put the index in the attribute name, so the bound is on the lookups
/// one span can cause and not on how much of an ordinary conversation is read.
const MAX_INDEXED: usize = 512;

/// The span's whole input in one attribute, tried in this order.
const INPUT: &[&str] = &["input.value", "gen_ai.prompt", "mcpd.input"];
/// The same for its output.
const OUTPUT: &[&str] = &["output.value", "gen_ai.completion", "mcpd.output"];

/// What went into the step this span records.
pub(super) fn input(o: &OtlpSpan) -> Option<Value> {
    sent_input(o).map(plain)
}

fn sent_input(o: &OtlpSpan) -> Option<Value> {
    whole(o, INPUT, "input.mime_type")
        .or_else(|| semconv_input(&o.attributes))
        .or_else(|| parsed(&o.attributes, "gen_ai.tool.call.arguments"))
        .or_else(|| parsed(&o.attributes, "gen_ai.retrieval.query.text"))
        .or_else(|| parsed(&o.attributes, "ai.prompt.messages"))
        .or_else(|| parsed(&o.attributes, "ai.prompt"))
        .or_else(|| parsed(&o.attributes, "ai.toolCall.args"))
        .or_else(|| indexed(&o.attributes, "gen_ai.prompt", ""))
        .or_else(|| indexed(&o.attributes, "llm.input_messages", "message."))
        .or_else(|| parsed(&o.attributes, "traceloop.entity.input"))
        .or_else(|| o.events.iter().find_map(|e| semconv_input(&e.attributes)))
        .or_else(|| o.events.iter().find_map(|e| parsed(&e.attributes, "gen_ai.prompt")))
        .or_else(|| message_events(o))
        .or_else(|| claude_code_input(o))
}

/// What the step gave back.
pub(super) fn output(o: &OtlpSpan) -> Option<Value> {
    sent_output(o).map(plain)
}

fn sent_output(o: &OtlpSpan) -> Option<Value> {
    whole(o, OUTPUT, "output.mime_type")
        .or_else(|| semconv_output(&o.attributes))
        .or_else(|| parsed(&o.attributes, "gen_ai.tool.call.result"))
        .or_else(|| parsed(&o.attributes, "gen_ai.retrieval.documents"))
        .or_else(|| ai_sdk_answer(&o.attributes))
        .or_else(|| parsed(&o.attributes, "ai.toolCall.result"))
        .or_else(|| indexed(&o.attributes, "gen_ai.completion", "").map(one_or_all))
        .or_else(|| indexed(&o.attributes, "llm.output_messages", "message.").map(one_or_all))
        .or_else(|| parsed(&o.attributes, "traceloop.entity.output"))
        .or_else(|| o.events.iter().find_map(|e| semconv_output(&e.attributes)))
        .or_else(|| o.events.iter().find_map(|e| parsed(&e.attributes, "gen_ai.completion")))
        .or_else(|| choice_events(o))
        .or_else(|| claude_code_output(o))
}

/// The messages that `LangChain` serialised, as chat messages.
fn plain(v: Value) -> Value {
    match chat::plain(&v) {
        Cow::Owned(read) => read,
        Cow::Borrowed(_) => v,
    }
}

/// A payload sent in one attribute.
///
/// It is stored as it came, because an answer that happens to be JSON is still
/// text that the model wrote. The two producers that say it is JSON are read as
/// such: `OpenInference` in a mime type beside it, and Dify, which always encodes.
fn whole(o: &OtlpSpan, names: &[&str], mime: &str) -> Option<Value> {
    let value = attr(o, names)?;
    let json = o.attributes.get(mime).and_then(Value::as_str) == Some("application/json")
        || o.attributes.contains_key("dify.span.kind");
    if !json {
        return Some(openrouter(value).unwrap_or_else(|| value.clone()));
    }
    let read = value.as_str().and_then(|text| serde_json::from_str::<Value>(text).ok());
    Some(match read {
        // A bare number or `null` is more likely the text than a structure.
        Some(v @ (Value::Object(_) | Value::Array(_) | Value::String(_))) => chat_messages(v),
        _ => value.clone(),
    })
}

/// What OpenRouter writes in the two attributes: `{messages}` for the prompt, and
/// `{completion, reasoning, toolCalls, rawRequest}` for the answer.
fn openrouter(value: &Value) -> Option<Value> {
    let text = value.as_str().filter(|t| {
        t.starts_with("{\"messages\":[")
            || (t.starts_with("{\"completion\":") && t.contains("\"rawRequest\":"))
    })?;
    let Value::Object(mut sent) = plain(serde_json::from_str(text).ok()?) else { return None };
    if let Some(messages) = sent.remove("messages") {
        return Some(chat_messages(messages));
    }
    let mut m = named(&[
        ("content", sent.get("completion")),
        ("reasoning", sent.get("reasoning").filter(|r| r.as_str() != Some(""))),
    ]);
    m["role"] = json!("assistant");
    if let Some(Value::Array(calls)) = sent.remove("toolCalls").filter(|c| c != &json!([])) {
        m["tool_calls"] = calls
            .iter()
            .map(|c| {
                let f = c.get("function");
                named(&[
                    ("id", c.get("id")),
                    ("name", f.and_then(|f| f.get("name"))),
                    ("arguments", f.and_then(|f| f.get("arguments"))),
                ])
            })
            .collect();
    }
    Some(m)
}

/// An attribute's value, with JSON that an exporter had to send as text read
/// back into its structure. Text that is not JSON, or was cut short, stays text.
pub(super) fn parsed(attributes: &Map<String, Value>, key: &str) -> Option<Value> {
    let value = attributes.get(key)?;
    if value.is_null() {
        return None;
    }
    Some(structured(value))
}

fn structured(value: &Value) -> Value {
    if let Value::String(s) = value {
        if s.trim_start().starts_with(['{', '[']) {
            if let Ok(v) = serde_json::from_str::<Value>(s) {
                return v;
            }
        }
    }
    value.clone()
}

/// A completion is one message far more often than several, and one message is
/// what the SDKs record.
fn one_or_all(messages: Value) -> Value {
    match messages {
        Value::Array(mut list) if list.len() == 1 => list.remove(0),
        other => other,
    }
}

// ------------------------------------------------- gen_ai.input.messages ---

fn semconv_input(attributes: &Map<String, Value>) -> Option<Value> {
    let system = parsed(attributes, "gen_ai.system_instructions");
    let messages = parsed(attributes, "gen_ai.input.messages").or_else(|| asked(attributes));
    if system.is_none() {
        return messages.map(chat_messages);
    }
    let mut list = match messages.map(chat_messages) {
        Some(Value::Array(list)) => list,
        Some(other) => vec![other],
        None => Vec::new(),
    };
    if let Some(parts) = system {
        list.insert(0, json!({ "role": "system", "content": content(&parts) }));
    }
    Some(Value::Array(list))
}

fn semconv_output(attributes: &Map<String, Value>) -> Option<Value> {
    parsed(attributes, "gen_ai.output.messages").map(chat_messages).map(one_or_all).or_else(|| {
        attributes.get("pydantic_ai.all_messages")?;
        parsed(attributes, "final_result")
    })
}

/// What a Pydantic AI run was asked: its record of the whole run, up to where
/// the agent first speaks.
fn asked(attributes: &Map<String, Value>) -> Option<Value> {
    let Value::Array(all) = parsed(attributes, "pydantic_ai.all_messages")? else { return None };
    let before = |m: &Value| m.get("role").and_then(Value::as_str) != Some("assistant");
    Some(Value::Array(all.into_iter().take_while(before).collect()))
}

/// The convention's `{role, parts}` messages as chat messages. Anything that
/// does not have that shape is returned as it is.
fn chat_messages(value: Value) -> Value {
    match value {
        Value::Array(list) => Value::Array(list.into_iter().flat_map(chat_message).collect()),
        other => other,
    }
}

/// One message, as the messages a chat API would hold for it.
///
/// The convention allows a whole turn in one message: the calls, their answers
/// and the text that follows. Each answer is a message of its own here, and what
/// comes after it starts a new one, so the order in which things happened stays.
fn chat_message(message: Value) -> Vec<Value> {
    let Some(parts) = message.get("parts").and_then(Value::as_array) else {
        return vec![dify_message(message)];
    };
    let role = message.get("role").cloned().unwrap_or_else(|| json!("user"));
    let mut out = Vec::new();
    let (mut said, mut calls) = (Vec::new(), Vec::new());
    let flush = |said: &mut Vec<Value>, calls: &mut Vec<Value>, out: &mut Vec<Value>| {
        if said.is_empty() && calls.is_empty() {
            return;
        }
        let mut m = json!({ "role": role });
        if let Some(name) = message.get("name").filter(|n| !n.is_null()) {
            m["name"] = name.clone();
        }
        let said = std::mem::take(said);
        m["content"] = if said.is_empty() { Value::Null } else { content(&Value::Array(said)) };
        if !calls.is_empty() {
            m["tool_calls"] = Value::Array(std::mem::take(calls));
        }
        out.push(m);
    };
    for part in parts {
        match part.get("type").and_then(Value::as_str) {
            Some("tool_call") => calls.push(named(&[
                ("id", part.get("id")),
                ("name", part.get("name")),
                ("arguments", part.get("arguments")),
            ])),
            Some("tool_call_response") => {
                flush(&mut said, &mut calls, &mut out);
                let answer = ["response", "result", "content"].iter().find_map(|k| part.get(*k));
                let mut m = named(&[("tool_call_id", part.get("id")), ("content", answer)]);
                m["role"] = json!("tool");
                out.push(m);
            }
            _ => said.push(part.clone()),
        }
    }
    flush(&mut said, &mut calls, &mut out);
    if out.is_empty() {
        out.push(json!({ "role": role, "content": null }));
    }
    out
}

/// Dify writes `text` where every chat API writes `content`, and an empty list
/// of files on each message.
fn dify_message(mut message: Value) -> Value {
    let Some(m) = message.as_object_mut() else { return message };
    if m.contains_key("role") && !m.contains_key("content") {
        if let Some(text) = m.remove("text") {
            m.insert("content".to_owned(), text);
            if m.get("files").and_then(Value::as_array).is_some_and(Vec::is_empty) {
                m.remove("files");
            }
        }
    }
    message
}

/// Message parts as chat content: plain text for a single text, and blocks for
/// anything more. A part that is not text keeps the shape it was sent in.
fn content(parts: &Value) -> Value {
    let Some(list) = parts.as_array() else { return parts.clone() };
    let text = |p: &Value| {
        let kind = p.get("type").and_then(Value::as_str);
        let body = p.get("content").or_else(|| p.get("text")).and_then(Value::as_str);
        body.filter(|_| matches!(kind, Some("text" | "reasoning") | None))
            .map(|b| (kind.unwrap_or("text").to_owned(), b.to_owned()))
    };
    if let [only] = list.as_slice() {
        if let Some((kind, body)) = text(only) {
            if kind == "text" {
                return Value::String(body);
            }
        }
    }
    Value::Array(
        list.iter()
            .map(|p| {
                text(p)
                    .map_or_else(|| p.clone(), |(kind, body)| json!({ "type": kind, "text": body }))
            })
            .collect(),
    )
}

/// An object of the fields that are there.
fn named(fields: &[(&str, Option<&Value>)]) -> Value {
    Value::Object(
        fields
            .iter()
            .filter_map(|(k, v)| v.filter(|v| !v.is_null()).map(|v| ((*k).to_owned(), v.clone())))
            .collect(),
    )
}

// ----------------------------------------------------------- Vercel AI SDK ---

/// The AI SDK writes the text, the tool calls and an object answer apart.
fn ai_sdk_answer(attributes: &Map<String, Value>) -> Option<Value> {
    let text = attributes.get("ai.response.text").filter(|v| !v.is_null());
    let calls = parsed(attributes, "ai.response.toolCalls");
    let Some(Value::Array(calls)) = calls.filter(|c| c.as_array().is_some_and(|a| !a.is_empty()))
    else {
        return text.cloned().or_else(|| parsed(attributes, "ai.response.object"));
    };
    let calls: Vec<Value> = calls
        .iter()
        .map(|c| {
            named(&[
                ("id", c.get("toolCallId")),
                ("name", c.get("toolName")),
                ("arguments", c.get("input").or_else(|| c.get("args"))),
            ])
        })
        .collect();
    Some(json!({ "role": "assistant", "content": text, "tool_calls": calls }))
}

// --------------------------------------- one attribute for each message field ---

/// Messages spelled out in attribute names: `gen_ai.prompt.0.content`, or
/// `llm.input_messages.0.message.content` with `infix` as `message.`.
fn indexed(attributes: &Map<String, Value>, prefix: &str, infix: &str) -> Option<Value> {
    let mut out = Vec::new();
    for i in 0..MAX_INDEXED {
        let base = format!("{prefix}.{i}.{infix}");
        let field = |name: &str| attributes.get(&format!("{base}{name}")).filter(|v| !v.is_null());
        let role = field("role");
        let said = field("content").cloned().or_else(|| blocks(attributes, &base));
        let calls = indexed_calls(attributes, &base);
        if role.is_none() && said.is_none() && calls.is_empty() {
            break;
        }
        let default = if prefix.contains("prompt") || prefix.contains("input") {
            "user"
        } else {
            "assistant"
        };
        let mut m = json!({
            "role": role.cloned().unwrap_or_else(|| json!(default)),
            "content": said,
        });
        if let Some(id) = field("tool_call_id") {
            m["tool_call_id"] = id.clone();
        }
        if !calls.is_empty() {
            m["tool_calls"] = Value::Array(calls);
        }
        out.push(m);
    }
    (!out.is_empty()).then_some(Value::Array(out))
}

/// `OpenInference`'s multi-part content: `…contents.0.message_content.text`.
fn blocks(attributes: &Map<String, Value>, base: &str) -> Option<Value> {
    let mut out = Vec::new();
    for i in 0..MAX_INDEXED {
        let part = format!("{base}contents.{i}.message_content.");
        let text = attributes.get(&format!("{part}text"));
        let image = attributes.get(&format!("{part}image.image.url"));
        match (text, image) {
            (Some(t), _) => out.push(json!({ "type": "text", "text": t })),
            (None, Some(url)) => {
                out.push(json!({ "type": "image_url", "image_url": { "url": url } }));
            }
            (None, None) => break,
        }
    }
    (!out.is_empty()).then_some(Value::Array(out))
}

fn indexed_calls(attributes: &Map<String, Value>, base: &str) -> Vec<Value> {
    let mut out = Vec::new();
    for i in 0..MAX_INDEXED {
        let get = |names: [String; 2]| names.iter().find_map(|n| attributes.get(n)).cloned();
        let call = format!("{base}tool_calls.{i}.");
        let name = get([format!("{call}name"), format!("{call}tool_call.function.name")]);
        let Some(name) = name else { break };
        let id = get([format!("{call}id"), format!("{call}tool_call.id")]);
        let arguments =
            get([format!("{call}arguments"), format!("{call}tool_call.function.arguments")]);
        out.push(named(&[
            ("id", id.as_ref()),
            ("name", Some(&name)),
            ("arguments", arguments.as_ref()),
        ]));
    }
    out
}

// ------------------------------------------------------ one event for each message ---

/// Claude Code's own names: the prompt on the span of a turn, and on the span of a
/// tool the one thing that tool works on.
fn claude_code_input(o: &OtlpSpan) -> Option<Value> {
    if let Some(prompt) = o.attributes.get("user_prompt") {
        return Some(prompt.clone());
    }
    if o.name != "claude_code.tool" {
        return None;
    }
    let names = ["full_command", "file_path", "skill_name", "subagent_type"];
    let given: Map<String, Value> = names
        .iter()
        .filter_map(|k| o.attributes.get(*k).map(|v| ((*k).to_owned(), v.clone())))
        .collect();
    (!given.is_empty()).then_some(Value::Object(given))
}

/// A tool's result is in an event: `output` of a command, `content` of a file that
/// was read or written, `diff` of an edit.
fn claude_code_output(o: &OtlpSpan) -> Option<Value> {
    let event = o.events.iter().find(|e| e.name == "tool.output")?;
    ["output", "diff", "content"].iter().find_map(|k| event.attributes.get(*k)).cloned()
}

/// The convention's older form: a span event for each message, named after its
/// role, with the text in `content`.
fn message_events(o: &OtlpSpan) -> Option<Value> {
    let list: Vec<Value> = o
        .events
        .iter()
        .filter_map(|e| {
            let role = match e.name.as_str() {
                "gen_ai.system.message" => "system",
                "gen_ai.user.message" => "user",
                "gen_ai.assistant.message" => "assistant",
                "gen_ai.tool.message" => "tool",
                _ => return None,
            };
            let said = parsed(&e.attributes, "content")?;
            let mut m = json!({ "role": role, "content": said });
            if let Some(calls) = parsed(&e.attributes, "tool_calls") {
                m["tool_calls"] = calls;
            }
            Some(m)
        })
        .collect();
    (!list.is_empty()).then_some(Value::Array(list))
}

fn choice_events(o: &OtlpSpan) -> Option<Value> {
    let list: Vec<Value> = o
        .events
        .iter()
        .filter(|e| e.name == "gen_ai.choice")
        .filter_map(|e| {
            let said =
                parsed(&e.attributes, "message").or_else(|| parsed(&e.attributes, "content"))?;
            Some(if said.get("role").is_some() {
                said
            } else {
                json!({ "role": "assistant", "content": said })
            })
        })
        .collect();
    (!list.is_empty()).then_some(Value::Array(list)).map(one_or_all)
}
