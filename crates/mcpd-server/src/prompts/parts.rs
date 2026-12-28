//! Prompt parts: `{{> name@label}}` puts the text of another prompt here.
//!
//! A house style or a safety rule that forty prompts share is stored once and
//! named by the forty. The daemon puts the text in when a prompt is read, so
//! moving a label on the part releases it to all of them, and every SDK gets
//! plain text without knowing that parts exist.

use super::{check_label, check_name, LATEST};
use crate::error::{ApiError, ApiResult};
use futures::future::BoxFuture;
use futures::FutureExt;
use mcpd_core::PromptPart;
use mcpd_store::{DocKind, Store};
use serde_json::Value;
use std::collections::HashMap;

/// How deep parts may name parts.
pub const MAX_DEPTH: usize = 5;
/// How many parts one prompt may take, each counted once however often it is
/// named.
pub const MAX_PARTS: usize = 50;
/// The most text a resolved prompt may hold, in bytes. Parts that name parts
/// multiply, and a prompt past this is not one a model takes.
pub const MAX_BYTES: usize = 512 * 1024;

/// A resolved body, and what was put into it.
pub(super) struct Resolved {
    /// The body with every part replaced by its text.
    pub body: Value,
    /// Each part once, in the order it was first met.
    pub parts: Vec<PromptPart>,
}

/// Put the parts into the body of `name`.
///
/// # Errors
/// [`ApiError::Conflict`] naming the part, when one does not exist, is not
/// text, names itself through the others, or is one too many.
pub(super) async fn resolve(
    store: &dyn Store,
    project: &str,
    name: &str,
    body: Value,
) -> ApiResult<Resolved> {
    let mut r = Resolver { store, project, held: HashMap::new(), parts: Vec::new(), bytes: 0 };
    let mut body = body;
    if let Some(Value::String(template)) = body.get_mut("template") {
        *template = r.expand(template, &[name]).await?;
    }
    for m in body.get_mut("messages").and_then(Value::as_array_mut).into_iter().flatten() {
        match m.get_mut("content") {
            Some(Value::String(text)) => *text = r.expand(text, &[name]).await?,
            // Parts of a message, the text ones among them.
            Some(Value::Array(blocks)) => {
                for b in blocks {
                    if let Some(Value::String(text)) = b.get_mut("text") {
                        *text = r.expand(text, &[name]).await?;
                    }
                }
            }
            _ => {}
        }
    }
    Ok(Resolved { body, parts: r.parts })
}

struct Resolver<'a> {
    store: &'a dyn Store,
    project: &'a str,
    /// The text of each part already read.
    held: HashMap<(String, String), String>,
    parts: Vec<PromptPart>,
    bytes: usize,
}

fn refuse(stack: &[&str], what: String) -> ApiError {
    ApiError::Conflict(format!("prompt {} cannot be put together: {what}", stack.join(" > ")))
}

impl Resolver<'_> {
    /// Replace every part in `text`. `stack` is the prompts it came through.
    fn expand<'b>(
        &'b mut self,
        text: &'b str,
        stack: &'b [&'b str],
    ) -> BoxFuture<'b, ApiResult<String>> {
        async move {
            let mut out = String::with_capacity(text.len());
            let mut rest = text;
            while let Some((before, reference, after)) = next_part(rest) {
                self.add(&mut out, before, stack)?;
                rest = after;
                let (name, label) = reference.split_once('@').unwrap_or((reference, LATEST));
                let (name, label) = (name.trim(), label.trim());
                if check_name(name).is_err() || check_label(label).is_err() {
                    let what = format!("{reference:?} is not a part; write {{{{> name@label}}}}");
                    return Err(refuse(stack, what));
                }
                if stack.contains(&name) {
                    return Err(refuse(stack, format!("{name} is part of itself")));
                }
                if stack.len() > MAX_DEPTH {
                    let what = format!("parts go more than {MAX_DEPTH} deep");
                    return Err(refuse(stack, what));
                }
                let part = self.text_of(name, label, stack).await?;
                let mut deeper = stack.to_vec();
                deeper.push(name);
                // Its bytes were counted as it was expanded.
                let inner = self.expand(&part, &deeper).await?;
                out.push_str(&inner);
            }
            self.add(&mut out, rest, stack)?;
            Ok(out)
        }
        .boxed()
    }

    fn add(&mut self, out: &mut String, text: &str, stack: &[&str]) -> ApiResult<()> {
        self.bytes += text.len();
        if self.bytes > MAX_BYTES {
            return Err(refuse(stack, format!("it would be longer than {MAX_BYTES} bytes")));
        }
        out.push_str(text);
        Ok(())
    }

    async fn text_of(&mut self, name: &str, label: &str, stack: &[&str]) -> ApiResult<String> {
        let key = (name.to_owned(), label.to_owned());
        if let Some(text) = self.held.get(&key) {
            return Ok(text.clone());
        }
        if self.parts.len() >= MAX_PARTS {
            return Err(refuse(stack, format!("it has more than {MAX_PARTS} parts")));
        }
        let version = if label == LATEST {
            None
        } else {
            let labels =
                self.store.list_document_labels(self.project, DocKind::Prompt, Some(name)).await?;
            let found = labels.iter().find(|l| l.label == label).map(|l| l.version);
            Some(found.ok_or_else(|| {
                refuse(stack, format!("no version of {name} carries the label {label:?}"))
            })?)
        };
        let doc = self
            .store
            .get_document(self.project, DocKind::Prompt, name, version)
            .await?
            .ok_or_else(|| refuse(stack, format!("there is no prompt called {name}")))?;
        let text = doc.body.get("template").and_then(Value::as_str).ok_or_else(|| {
            refuse(stack, format!("{name} is a chat prompt, and a part must be a text prompt"))
        })?;
        let part = PromptPart { name: name.into(), label: label.into(), version: doc.version };
        self.parts.push(part);
        self.held.insert(key, text.to_owned());
        Ok(text.to_owned())
    }
}

/// The next `{{> ... }}` in a text: what is before it, what it names, and what
/// is after it.
fn next_part(text: &str) -> Option<(&str, &str, &str)> {
    let mut from = 0;
    while let Some(open) = text[from..].find("{{").map(|i| i + from) {
        let inner = &text[open + 2..];
        let close = inner.find("}}")?;
        if let Some(reference) = inner[..close].trim().strip_prefix('>') {
            return Some((&text[..open], reference.trim(), &inner[close + 2..]));
        }
        from = open + 2 + close + 2;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_is_found_among_variables_and_left_over_braces() {
        assert_eq!(
            next_part("a {{ x }} b {{> tone@prod }}!"),
            Some(("a {{ x }} b ", "tone@prod", "!"))
        );
        assert_eq!(next_part("{{>tone}}"), Some(("", "tone", "")));
        for none in ["", "{{x}}", "{{> open", "{ {> x}}", "{{ a > b }}"] {
            assert_eq!(next_part(none), None, "{none}");
        }
    }
}
