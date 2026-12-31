//! Short plain-text previews of payloads, for list columns.

use crate::chat::{self, Side};
use serde_json::{json, Value};

/// How many characters a trace list preview holds.
pub const PREVIEW_CHARS: usize = 240;

/// A payload as one short line of plain text, for a list column.
///
/// `raw` is the stored JSON, possibly cut short by the store reading it, and
/// `end` is then the last part of the same payload. What a person recognises a
/// run by is chosen when the JSON parses: the text of a string, what this side
/// of a chat said, or the value under a key such as `input`, `question` or
/// `query`. The last words of a chat are at its end, so a long one is read from
/// there. Any other payload cut mid-way is read as text with the JSON
/// punctuation taken out. `None` for an empty payload.
#[must_use]
pub fn payload_preview(raw: &str, end: Option<&str>, side: Side) -> Option<String> {
    if let Ok(v) = serde_json::from_str::<Value>(raw) {
        return value_preview(&v, side);
    }
    let last = end.and_then(|end| shorten(&chat::said(&from_the_end(end)?, side)?));
    last.or_else(|| {
        let bare: String = raw
            .chars()
            .filter(|c| !matches!(c, '"' | '\\'))
            .map(|c| if matches!(c, '{' | '}' | '[' | ']') { ' ' } else { c })
            .collect();
        shorten(&bare)
    })
}

/// A payload already parsed, as one short line of plain text.
#[must_use]
pub fn value_preview(v: &Value, side: Side) -> Option<String> {
    shorten(&preview_text(v, side))
}

/// How deep in a payload its messages are: under `messages`, and there in a
/// list of prompts.
const MESSAGE_DEPTH: usize = 3;

/// The messages that a cut piece of JSON ends with, as a chat.
///
/// Walked backwards, because only the end says which quote opens a string and
/// which closes one. `None` when it ends with no message.
fn from_the_end(end: &str) -> Option<Value> {
    let bytes = end.as_bytes();
    let escaped =
        |at: usize| bytes[..at].iter().rev().take_while(|b| **b == b'\\').count() % 2 == 1;
    // Newest first, each with where it begins.
    let mut found: Vec<(usize, Value)> = Vec::new();
    let mut closing: Vec<usize> = Vec::new();
    let mut in_text = false;
    for (at, b) in bytes.iter().enumerate().rev() {
        match b {
            b'"' if !escaped(at) => in_text = !in_text,
            _ if in_text => {}
            b'}' | b']' => closing.push(at),
            b'{' | b'[' => {
                let until = closing.pop()?;
                if *b == b'[' || closing.len() > MESSAGE_DEPTH {
                    continue;
                }
                let read = serde_json::from_str(&end[at..=until]).ok();
                if let Some(message) = read.as_ref().and_then(chat::message) {
                    // What it holds is a part of it, and not a message before it.
                    found.retain(|(begins, _)| *begins > until);
                    found.push((at, message));
                }
            }
            _ => {}
        }
    }
    // The cut is inside a text, which is the message's own when a role follows.
    if let Some(until) = closing.last().filter(|_| in_text) {
        let rest = format!("{{\"content\":\"…{}", &end[..=*until]);
        let read = serde_json::from_str(&rest).ok();
        found.extend(read.as_ref().and_then(chat::message).map(|m| (0, m)));
    }
    let messages: Vec<Value> = found.into_iter().rev().map(|(_, m)| m).collect();
    (!messages.is_empty()).then(|| json!({ "messages": messages }))
}

/// Collapse whitespace and cut to [`PREVIEW_CHARS`], marking a cut.
fn shorten(text: &str) -> Option<String> {
    let mut out = String::with_capacity(PREVIEW_CHARS + 3);
    let mut count = 0usize;
    for word in text.split_whitespace() {
        if count > 0 {
            out.push(' ');
            count += 1;
        }
        for c in word.chars() {
            if count >= PREVIEW_CHARS {
                out.push('…');
                return Some(out);
            }
            out.push(c);
            count += 1;
        }
    }
    (!out.is_empty()).then_some(out)
}

fn preview_text(v: &Value, side: Side) -> String {
    const KEYS: [&str; 9] =
        ["input", "question", "query", "prompt", "message", "text", "content", "output", "answer"];
    if let Some(said) = chat::said(v, side) {
        return said;
    }
    let all = |values: &mut dyn Iterator<Item = &Value>| {
        let texts = values.map(|v| preview_text(v, side)).filter(|s| !s.is_empty());
        texts.collect::<Vec<_>>().join(" ")
    };
    match &*chat::plain(v) {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::Array(items) => all(&mut items.iter()),
        Value::Object(map) => {
            // A content part, `{"type": "text", "text": ...}`, is one of these.
            let found = map.get("messages").or_else(|| KEYS.iter().find_map(|k| map.get(*k)));
            found.map_or_else(|| all(&mut map.values()), |v| preview_text(v, side))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONG: usize = 6000;

    /// The preview of a payload of which a store read `n` characters at each end.
    fn cut(payload: &Value, n: usize, side: Side) -> String {
        let raw = payload.to_string();
        assert!(raw.chars().count() > n, "it is not cut");
        let head: String = raw.chars().take(n).collect();
        let end: String = raw.chars().skip(raw.chars().count() - n).collect();
        payload_preview(&head, Some(&end), side).unwrap_or_default()
    }

    #[test]
    fn a_langgraph_run_shows_its_question_and_its_answer() {
        let message = |kind: &str, content: &str| json!({ "type": kind, "data": { "content": content, "type": kind, "tool_calls": [] } });
        let input = json!({ "messages": [["user", "Do I pay duties?"]] });
        let output = json!({ "messages": [
            message("human", "Do I pay duties?"),
            message("ai", ""),
            message("tool", "Duties are included."),
            message("ai", "No, the price\nincludes them."),
        ] });
        let shown = |v: &Value, side| payload_preview(&v.to_string(), None, side);
        assert_eq!(shown(&input, Side::Question).as_deref(), Some("Do I pay duties?"));
        assert_eq!(shown(&output, Side::Answer).as_deref(), Some("No, the price includes them."));
        // Stored as text, as an exporter that names no media type sends it.
        let text = json!(output.to_string());
        assert_eq!(shown(&text, Side::Answer).as_deref(), Some("No, the price includes them."));
        assert_eq!(shown(&input, Side::Answer), None, "nobody answered");
    }

    #[test]
    fn a_long_chat_is_read_from_its_end() {
        let text = "a \"quoted\" [part] {of} C:\\ ".repeat(LONG / 25);
        for form in [
            |role: &str, content: &str| json!({ "role": role, "content": content }),
            |role: &str, content: &str| {
                let kind = if role == "user" { "human" } else { role };
                let kind = if kind == "assistant" { "ai" } else { kind };
                json!({ "type": kind, "data": { "content": content, "type": kind, "usage": { "n": [1] } } })
            },
        ] {
            let chat = json!({ "messages": [
                form("user", "Where is it?"),
                form("tool", &text),
                form("assistant", "On its \"way\" {now}."),
            ] });
            assert_eq!(cut(&chat, LONG, Side::Answer), "On its \"way\" {now}.");
            let asked = json!({ "messages": [form("system", &text), form("user", "And now?")] });
            assert_eq!(cut(&asked, LONG, Side::Question), "And now?");
            // The answer is longer than what is read: its last part is shown.
            let long = json!({ "messages": [form("user", "Tell me."), form("assistant", &text)] });
            let shown = cut(&long, LONG / 2, Side::Answer);
            assert!(shown.starts_with('…') && shown.contains("\"quoted\" [part]"), "{shown}");
        }
    }

    #[test]
    fn a_long_payload_that_is_no_chat_is_read_from_its_start() {
        let long = json!({ "answer": "It ships today.", "documents": ["word ".repeat(LONG)] });
        assert!(cut(&long, LONG, Side::Answer).starts_with("answer:It ships today.,"));
        assert_eq!(from_the_end("no JSON"), None);
        assert_eq!(from_the_end("[[[["), None);
    }
}
