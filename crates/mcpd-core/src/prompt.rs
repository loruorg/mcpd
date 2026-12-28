//! The placeholder rule of a stored prompt, and how one is rendered.
//!
//! One rule for the daemon, which lists a prompt's variables and renders it in
//! the playground, and for the Rust SDK, which renders it in an agent. The
//! other SDKs follow it from the contract.

use crate::{Prompt, PromptKind};
use serde_json::Value;
use std::collections::HashMap;

/// A rendered prompt: a string for a `text` prompt, messages for a `chat` one.
#[derive(Debug, Clone, PartialEq)]
pub enum Rendered {
    /// The template with every variable substituted.
    Text(String),
    /// A copy of the messages with every string `content` rendered.
    Messages(Vec<Value>),
}

impl Rendered {
    /// The text, for a `text` prompt.
    #[must_use]
    pub fn text(&self) -> Option<&str> {
        match self {
            Self::Text(t) => Some(t),
            Self::Messages(_) => None,
        }
    }

    /// The messages, for a `chat` prompt.
    #[must_use]
    pub fn messages(&self) -> Option<&[Value]> {
        match self {
            Self::Text(_) => None,
            Self::Messages(m) => Some(m),
        }
    }
}

/// A prompt names variables the caller did not give. Sending it with a hole
/// in it would be worse than not sending it.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "the prompt needs variables that were not given: {}; pass a value for each",
    .missing.join(", ")
)]
pub struct PromptRenderError {
    /// Every missing variable, in order of first use.
    pub missing: Vec<String>,
}

/// Render a prompt with variables.
///
/// A placeholder is `{{name}}`, with whitespace allowed inside the braces. A
/// placeholder that is not a name, and a `{{` that is never closed, stay in
/// the output as written. Substitution is one pass, so a value containing
/// `{{x}}` is not rendered again. Extra variables are ignored.
///
/// ```
/// use mcpd_core::prompt::{render_prompt, Rendered};
/// # let prompt: mcpd_core::Prompt = serde_json::from_value(serde_json::json!({
/// #     "project": "p", "name": "greet", "version": 1, "kind": "text",
/// #     "template": "Hello {{ name }}", "variables": ["name"], "labels": [],
/// #     "created_at": "2026-01-01T00:00:00Z",
/// # })).unwrap();
/// let rendered = render_prompt(&prompt, [("name", "Ada")]).unwrap();
/// assert_eq!(rendered, Rendered::Text("Hello Ada".into()));
/// ```
///
/// # Errors
/// [`PromptRenderError`] naming every variable the prompt uses and
/// `variables` lacks.
pub fn render_prompt<I, K, V>(prompt: &Prompt, variables: I) -> Result<Rendered, PromptRenderError>
where
    I: IntoIterator<Item = (K, V)>,
    K: Into<String>,
    V: Into<String>,
{
    let vars: HashMap<String, String> =
        variables.into_iter().map(|(k, v)| (k.into(), v.into())).collect();
    let mut missing = Vec::new();
    let rendered = match prompt.kind {
        PromptKind::Text => Rendered::Text(substitute(
            prompt.template.as_deref().unwrap_or(""),
            &vars,
            &mut missing,
        )),
        PromptKind::Chat => {
            let messages = match &prompt.messages {
                Some(Value::Array(m)) => m.as_slice(),
                _ => &[],
            };
            Rendered::Messages(
                messages
                    .iter()
                    .map(|m| {
                        let mut m = m.clone();
                        if let Some(Value::String(content)) = m.get_mut("content") {
                            *content = substitute(content, &vars, &mut missing);
                        }
                        m
                    })
                    .collect(),
            )
        }
    };
    if missing.is_empty() {
        Ok(rendered)
    } else {
        Err(PromptRenderError { missing })
    }
}

/// Whether the text between a pair of braces is a variable name.
fn is_name(name: &str) -> bool {
    name.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
}

/// One pass over a template. Walks placeholders the way [`variables_in`] does,
/// so a brace pair that names no variable there is left as written here.
fn substitute(template: &str, vars: &HashMap<String, String>, missing: &mut Vec<String>) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find("{{") {
        let after = &rest[open + 2..];
        let Some(close) = after.find("}}") else { break };
        let name = after[..close].trim();
        out.push_str(&rest[..open]);
        if is_name(name) {
            match vars.get(name) {
                Some(value) => out.push_str(value),
                None => {
                    if !missing.iter().any(|m| m == name) {
                        missing.push(name.to_owned());
                    }
                }
            }
        } else {
            out.push_str(&rest[open..open + 2 + close + 2]);
        }
        rest = &after[close + 2..];
    }
    out.push_str(rest);
    out
}

/// Every `{{variable}}` a template names, in order of first use.
///
/// Whitespace inside the braces is allowed, so `{{ name }}` is `name`. A pair
/// of braces around anything that is not a name is left alone and names
/// nothing, so a JSON example inside a prompt does not invent variables.
pub fn variables_in(template: &str, out: &mut Vec<String>) {
    let mut rest = template;
    while let Some(open) = rest.find("{{") {
        let after = &rest[open + 2..];
        let Some(close) = after.find("}}") else { break };
        let name = after[..close].trim();
        if is_name(name) && !out.iter().any(|v| v == name) {
            out.push(name.to_owned());
        }
        rest = &after[close + 2..];
    }
}

/// [`variables_in`], for every string in a value: the messages of a chat prompt.
pub fn variables_in_value(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::String(s) => variables_in(s, out),
        Value::Array(a) => a.iter().for_each(|x| variables_in_value(x, out)),
        Value::Object(o) => o.values().for_each(|x| variables_in_value(x, out)),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variables_are_named_once_in_order_of_first_use() {
        let mut v = Vec::new();
        variables_in("Hi {{ name }}, about {{topic}}. Bye {{name}}. {\"a\": {{1}}}", &mut v);
        assert_eq!(v, ["name", "topic"]);
    }

    #[test]
    fn a_value_is_not_rendered_again_and_a_brace_pair_that_is_no_name_stays() {
        let vars = HashMap::from([("a".to_owned(), "{{b}}".to_owned())]);
        let mut missing = Vec::new();
        assert_eq!(
            substitute("{{a}} {{> part}} {{1}} {{b}}", &vars, &mut missing),
            "{{b}} {{> part}} {{1}} "
        );
        assert_eq!(missing, ["b"]);
    }
}
