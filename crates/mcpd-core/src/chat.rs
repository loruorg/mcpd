//! The messages of a chat, and what each side of it said.
//!
//! Most producers write a message as `{role, content}`. `LangChain` and
//! `LangGraph` write the same message as a `[role, content]` pair, as
//! `{type, data}`, as `{type, content}` or as a serialised constructor, often
//! several of them in one run, and a completion as `{generations}`. [`plain`]
//! gives all of these one form, so that nothing after it has to know them.

use serde_json::{json, Map, Value};
use std::borrow::Cow;

/// One side of a payload that holds a chat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// What was asked.
    Question,
    /// What was answered.
    Answer,
}

impl Side {
    /// The keys that name this side beside a list of messages. An agent whose
    /// state has one of them wrote there what it means.
    const fn keys(self) -> &'static [&'static str] {
        match self {
            Self::Question => &["question", "query", "input", "prompt"],
            Self::Answer => &["answer", "output", "text", "content"],
        }
    }
}

/// A payload with every message in it as `{role, content}`, with `name`,
/// `tool_call_id` and `tool_calls` where the message has them.
///
/// A payload that has that form already, or holds no chat, is given back as it
/// is.
#[must_use]
pub fn plain(v: &Value) -> Cow<'_, Value> {
    rewritten(v).map_or(Cow::Borrowed(v), Cow::Owned)
}

/// One message in the form [`plain`] gives, or `None` when this is not one.
pub(crate) fn message(v: &Value) -> Option<Value> {
    if role(v).is_some() {
        return Some(v.clone());
    }
    langchain(v)
}

/// What one side of a chat said: the last message of the user, or the last
/// answer to it. `None` when the payload holds no chat, and empty when that
/// side of it said nothing.
#[must_use]
pub fn said(v: &Value, side: Side) -> Option<String> {
    let sent_as_text = match v {
        Value::String(s) if s.trim_start().starts_with("{\"messages\"") => {
            serde_json::from_str::<Value>(s).ok()
        }
        _ => None,
    };
    let v = plain(sent_as_text.as_ref().unwrap_or(v));
    let messages = messages(&v)?;
    let named = v.as_object().and_then(|state| {
        let text = |k: &&str| state.get(*k)?.as_str().filter(|t| !t.trim().is_empty());
        side.keys().iter().find_map(text)
    });
    Some(named.map_or_else(|| last(messages, side), str::to_owned))
}

/// The messages of a payload in the form [`plain`] gives, on their own or under
/// `messages`. `None` when it holds no chat.
#[must_use]
pub fn messages(v: &Value) -> Option<&[Value]> {
    let list = v.as_array().or_else(|| v.get("messages")?.as_array())?;
    (!list.is_empty() && list.iter().all(|m| role(m).is_some())).then_some(list)
}

/// The words of one message in the form [`plain`] gives. Its tool calls,
/// images and reasoning are not words.
#[must_use]
pub fn words(message: &Value) -> String {
    match message.get("content") {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(blocks)) => {
            let text = |b: &Value| match b {
                Value::String(s) => Some(s.clone()),
                _ => match b.get("type").and_then(Value::as_str) {
                    None | Some("text" | "input_text" | "output_text") => {
                        Some(b.get("text")?.as_str()?.to_owned())
                    }
                    _ => None,
                },
            };
            blocks.iter().filter_map(text).collect::<Vec<_>>().join("\n")
        }
        Some(other) => crate::scoring::text_of(other).unwrap_or_default(),
        None => String::new(),
    }
}

/// Whether a role is the person's.
#[must_use]
pub fn is_user(role: &str) -> bool {
    matches!(role, "user" | "human")
}

fn is_tool(role: &str) -> bool {
    matches!(role, "tool" | "function")
}

fn role(message: &Value) -> Option<&str> {
    message.get("role")?.as_str()
}

fn last(messages: &[Value], side: Side) -> String {
    let spoken = |m: &&Value| !words(m).trim().is_empty();
    let from = |m: &Value, is: fn(&str) -> bool| role(m).is_some_and(is);
    let mut back = messages.iter().rev();
    let found = match side {
        // Instructions alone are what an unattended run was asked.
        Side::Question => {
            back.clone().filter(|m| from(m, is_user)).find(spoken).or_else(|| back.find(spoken))
        }
        // Only what follows the question answers it: a run that stopped before
        // it spoke has the earlier turns of its conversation in the list too.
        Side::Answer => back
            .clone()
            .take_while(|m| !(from(m, is_user) && spoken(m)))
            .filter(|m| !from(m, |r| is_tool(r) || matches!(r, "system" | "developer")))
            .find(spoken)
            // A tool may be set to answer in place of the model.
            .or_else(|| back.next().filter(|m| from(m, is_tool))),
    };
    found.map(words).unwrap_or_default()
}

// ---------------------------------------------------------- one form for all ---

/// The payload with its messages rewritten, or `None` when none needs it.
fn rewritten(v: &Value) -> Option<Value> {
    let Value::Object(map) = v else {
        return chat(v.as_array()?, false).map(Value::Array);
    };
    if let Some(generations) = map.get("generations") {
        return completion(generations);
    }
    if let Some(held) = map.get("messages") {
        let list = held.as_array()?;
        let list = match pair(held) {
            Some(only) => vec![only],
            None => chat(list, true)?,
        };
        let mut state = map.clone();
        state.insert("messages".to_owned(), Value::Array(list));
        return Some(Value::Object(state));
    }
    // `{type: "tool", content}` on its own may be anything. `LangChain` puts
    // `additional_kwargs` in each message it writes that way.
    (map.get("content").is_none() || map.contains_key("additional_kwargs"))
        .then(|| langchain(v))
        .flatten()
}

/// A list of messages in one form, or `None` when it has that form already or
/// is not a list of messages. `pairs` says whether `[role, content]` is one.
fn chat(list: &[Value], pairs: bool) -> Option<Vec<Value>> {
    // A model call holds a list for each of its prompts, and there is one.
    if let [only @ Value::Array(prompt)] = list {
        if pair(only).is_none() {
            let as_sent = || prompt.iter().all(|m| role(m).is_some()).then(|| prompt.clone());
            return chat(prompt, pairs).or_else(as_sent).filter(|p| !p.is_empty());
        }
    }
    let mut changed = false;
    let mut out = Vec::with_capacity(list.len());
    for m in list {
        changed |= role(m).is_none();
        out.push(message(m).or_else(|| pair(m).filter(|_| pairs))?);
    }
    changed.then_some(out)
}

/// `["user", "Where is my order?"]`. Read only under `messages`: in any other
/// list it may be a row of a table.
fn pair(v: &Value) -> Option<Value> {
    let [Value::String(role), content @ (Value::String(_) | Value::Array(_))] =
        v.as_array()?.as_slice()
    else {
        return None;
    };
    let role = match role.as_str() {
        "user" | "assistant" | "developer" => role,
        other => role_of(other)?,
    };
    Some(json!({ "role": role, "content": content }))
}

/// One message that `LangChain` serialised, in any of its three forms.
fn langchain(v: &Value) -> Option<Value> {
    let kind = v.get("type")?.as_str()?;
    let (kind, fields) = match kind {
        // `{lc, type: "constructor", id: [.., "HumanMessage"], kwargs}`
        "constructor" => {
            let class = v.get("id")?.as_array()?.last()?.as_str()?;
            let class = class.strip_suffix("Chunk").unwrap_or(class);
            (class.strip_suffix("Message")?, v.get("kwargs")?)
        }
        _ => (kind, v.get("data").filter(|d| d.is_object()).unwrap_or(v)),
    };
    let content = fields.get("content")?;
    let kind = kind.strip_suffix("MessageChunk").unwrap_or(kind).to_ascii_lowercase();
    let role = match kind.as_str() {
        // The one class whose role the caller chooses.
        "chat" => fields.get("role")?.as_str()?,
        other => role_of(other)?,
    };
    let mut m = Map::new();
    m.insert("role".to_owned(), json!(role));
    m.insert("content".to_owned(), content.clone());
    for key in ["name", "tool_call_id"] {
        if let Some(v) = fields.get(key).filter(|v| !v.is_null()) {
            m.insert(key.to_owned(), v.clone());
        }
    }
    let calls = fields.get("tool_calls").and_then(Value::as_array);
    if let Some(calls) = calls.filter(|c| !c.is_empty()) {
        let call = |c: &Value| match c.get("args") {
            Some(args) => json!({ "id": c["id"], "name": c["name"], "arguments": args }),
            None => c.clone(),
        };
        m.insert("tool_calls".to_owned(), calls.iter().map(call).collect());
    }
    Some(Value::Object(m))
}

/// What a model call gave back, `{generations: [[{message, text}]]}`: one
/// message, or a list when the call asked for more than one answer.
fn completion(generations: &Value) -> Option<Value> {
    let [Value::Array(candidates)] = generations.as_array()?.as_slice() else { return None };
    let answer = |g: &Value| match g.get("message") {
        Some(m) => message(m),
        None => Some(json!({ "role": "assistant", "content": g.get("text")?.as_str()? })),
    };
    let mut answers = candidates.iter().map(answer).collect::<Option<Vec<_>>>()?;
    match answers.len() {
        0 => None,
        1 => answers.pop(),
        _ => Some(Value::Array(answers)),
    }
}

/// The role a chat API gives to a type of message in `LangChain`.
fn role_of(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "human" => "user",
        "ai" => "assistant",
        "system" => "system",
        "tool" => "tool",
        "function" => "function",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lc(class: &str, kwargs: Value) -> Value {
        json!({
            "lc": 1, "type": "constructor",
            "id": ["langchain", "schema", "messages", class], "kwargs": kwargs,
        })
    }

    fn state(messages: Value) -> Value {
        json!({ "messages": messages })
    }

    #[test]
    fn every_form_of_a_message_becomes_one() {
        let hi = json!([{ "role": "user", "content": "hi" }]);
        for form in [
            json!([["user", "hi"]]),
            json!([["human", "hi"]]),
            json!(["user", "hi"]),
            json!([{ "type": "human", "data": { "content": "hi", "type": "human", "name": null } }]),
            json!([{ "type": "human", "content": "hi", "id": "m-1" }]),
            json!([lc("HumanMessage", json!({ "content": "hi", "type": "human" }))]),
            json!([[lc("HumanMessage", json!({ "content": "hi" }))]]),
            json!([[{ "role": "user", "content": "hi" }]]),
        ] {
            assert_eq!(*plain(&state(form.clone())), state(hi.clone()), "{form}");
        }
        // Two forms in one list, and a key of the state beside it.
        let mixed =
            json!({ "messages": [["user", "hi"], { "role": "ai", "content": "yes" }], "n": 1 });
        assert_eq!(
            *plain(&mixed),
            json!({ "messages": [{ "role": "user", "content": "hi" }, { "role": "ai", "content": "yes" }], "n": 1 })
        );
        let chosen = json!({ "type": "chat", "data": { "content": "ok", "role": "critic" } });
        assert_eq!(*plain(&chosen), json!({ "role": "critic", "content": "ok" }));
        let part = json!({ "type": "AIMessageChunk", "content": "ok", "additional_kwargs": {} });
        assert_eq!(*plain(&part), json!({ "role": "assistant", "content": "ok" }));
    }

    #[test]
    fn a_tool_call_and_its_result_keep_their_ids() {
        let asks = lc(
            "AIMessage",
            json!({
                "content": "", "tool_calls": [
                    { "name": "search", "args": { "q": "duties" }, "id": "c1", "type": "tool_call" }
                ],
            }),
        );
        let result = json!({ "type": "tool", "data": {
            "content": "None in the EU.", "name": "search", "tool_call_id": "c1", "status": "success"
        } });
        assert_eq!(
            *plain(&json!([asks, result])),
            json!([
                { "role": "assistant", "content": "", "tool_calls": [
                    { "id": "c1", "name": "search", "arguments": { "q": "duties" } }
                ] },
                { "role": "tool", "content": "None in the EU.", "name": "search", "tool_call_id": "c1" },
            ])
        );
    }

    #[test]
    fn a_completion_is_the_message_in_it() {
        let g = |v: Value| json!({ "generations": [[v]], "llm_output": {}, "type": "LLMResult" });
        let yes = json!({ "role": "assistant", "content": "yes" });
        let chat =
            json!({ "text": "yes", "message": lc("AIMessage", json!({ "content": "yes" })) });
        assert_eq!(*plain(&g(chat)), yes);
        assert_eq!(*plain(&g(json!({ "text": "yes" }))), yes);
    }

    #[test]
    fn what_is_not_a_message_stays_as_it_was_sent() {
        for v in [
            json!("plain text"),
            json!({ "messages": "hi" }),
            json!({ "messages": [] }),
            json!({ "messages": ["a memory", "another", "a third"] }),
            json!({ "messages": [{ "role": "user", "content": "hi", "extra": 1 }] }),
            json!([{ "type": "tool_call", "name": "search", "args": {} }]),
            json!([{ "type": "text", "text": "a content block" }]),
            json!([{ "type": "Document", "page_content": "duties" }]),
            json!([["user", "alice"], ["system", "root"]]),
            json!({ "type": "tool", "content": "a record of some other kind" }),
            json!(["user", "hi"]),
            json!({ "generations": [] }),
            json!({ "type": "human" }),
        ] {
            assert!(matches!(plain(&v), Cow::Borrowed(_)), "{v}");
        }
    }

    #[test]
    fn each_side_of_a_langgraph_run_is_read() {
        let message =
            |kind: &str, content: Value| json!({ "type": kind, "data": { "content": content } });
        let run = state(json!([
            message("human", json!("Do I pay duties?")),
            message("ai", json!("")),
            message("tool", json!("Duties are included.")),
            message("ai", json!("No, the price includes them.")),
        ]));
        let answer = Some("No, the price includes them.");
        assert_eq!(said(&run, Side::Question).as_deref(), Some("Do I pay duties?"));
        assert_eq!(said(&run, Side::Answer).as_deref(), answer);
        assert_eq!(said(&json!(run.to_string()), Side::Answer).as_deref(), answer, "as text");
        let asked = state(json!([["user", "Do I pay duties?"]]));
        assert_eq!(said(&asked, Side::Question).as_deref(), Some("Do I pay duties?"));
        assert_eq!(said(&asked, Side::Answer).as_deref(), Some(""), "nobody answered");
        assert_eq!(said(&json!({ "text": "hi" }), Side::Answer), None, "no chat");
    }

    #[test]
    fn only_what_follows_the_question_answers_it() {
        let turn = |role: &str, content: &str| json!({ "role": role, "content": content });
        let before = [turn("user", "one"), turn("assistant", "first"), turn("user", "two")];
        let with = |after: &[Value]| {
            said(&json!([before.as_slice(), after].concat()), Side::Answer).unwrap()
        };
        assert_eq!(with(&[]), "");
        assert_eq!(with(&[turn("assistant", ""), turn("tool", "42"), turn("assistant", "")]), "");
        assert_eq!(with(&[turn("assistant", ""), turn("tool", "42")]), "42", "the tool answered");
        assert_eq!(with(&[turn("assistant", "second"), turn("tool", "ok")]), "second");
    }

    #[test]
    fn a_state_that_names_its_answer_is_believed() {
        let v = json!({
            "messages": [["user", "long"], ["ai", "draft"]], "query": "short", "answer": "final"
        });
        assert_eq!(said(&v, Side::Question).as_deref(), Some("short"));
        assert_eq!(said(&v, Side::Answer).as_deref(), Some("final"));
        let v = json!({ "messages": [["user", "long"], ["ai", "draft"]], "query": "short" });
        assert_eq!(said(&v, Side::Answer).as_deref(), Some("draft"), "never the question");
    }

    #[test]
    fn a_message_in_blocks_is_its_text() {
        let m = json!({ "role": "assistant", "content": [
            { "type": "thinking", "thinking": "hm" },
            { "type": "text", "text": "One." },
            { "type": "tool_use", "name": "search", "input": { "query": "duties" } },
            { "type": "text", "text": "Two." },
        ] });
        assert_eq!(words(&m), "One.\nTwo.");
    }
}
