//! Search over the documentation compiled into the binary.
//!
//! The interface the daemon serves includes the documentation pages, so the
//! text to answer a question about mcpd is already here, at the version that
//! is running, on a machine with no way out to the internet.
//!
//! The pages are read once, cut into sections at their headings, and ranked
//! by BM25: a section that uses a rare word of the question often, in few
//! words of its own, comes first.

use std::collections::HashMap;
use std::sync::OnceLock;

/// Characters of one section an answer shows.
const EXCERPT_CHARS: usize = 1500;

/// One section of a page.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Section {
    page: String,
    path: String,
    heading: String,
    text: String,
}

/// Every section and how often each word is in it.
struct Index {
    sections: Vec<(Section, HashMap<String, u32>, u32)>,
    /// How many sections hold each word.
    spread: HashMap<String, u32>,
    mean_length: f64,
}

/// A section that answers a search.
#[derive(Debug)]
pub struct Hit {
    /// The page's title.
    pub page: String,
    /// Its path on the site, with the section's anchor.
    pub path: String,
    /// The section's heading.
    pub heading: String,
    /// The start of its text.
    pub excerpt: String,
}

/// The sections that answer `query` best, or `None` when this binary was
/// built without the interface and so holds no pages.
#[must_use]
pub fn search(query: &str, limit: usize) -> Option<Vec<Hit>> {
    static INDEX: OnceLock<Option<Index>> = OnceLock::new();
    let index = INDEX.get_or_init(|| Index::of(crate::ui::documentation())).as_ref()?;
    Some(index.search(query, limit))
}

fn words(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|w| !w.is_empty())
        .map(|w| stem(&w.to_lowercase()))
}

/// Plural and verb endings off, so "alerts" finds "alert". English only, as
/// the pages are.
fn stem(w: &str) -> String {
    for end in ["ing", "ed", "es", "s"] {
        if let Some(base) = w.strip_suffix(end) {
            if base.len() >= 4 {
                return base.to_owned();
            }
        }
    }
    w.to_owned()
}

impl Index {
    fn of(pages: Vec<(String, &'static str)>) -> Option<Self> {
        let sections: Vec<Section> =
            pages.iter().flat_map(|(path, html)| sections(path, html)).collect();
        if sections.is_empty() {
            return None;
        }
        let mut spread: HashMap<String, u32> = HashMap::new();
        let sections: Vec<_> = sections
            .into_iter()
            .map(|s| {
                let mut counts: HashMap<String, u32> = HashMap::new();
                // A heading says what a section is about, so its words count
                // as if they were written four times.
                for w in words(&s.heading).chain(words(&s.page)) {
                    *counts.entry(w).or_default() += 4;
                }
                for w in words(&s.text) {
                    *counts.entry(w).or_default() += 1;
                }
                for w in counts.keys() {
                    *spread.entry(w.clone()).or_default() += 1;
                }
                let length = counts.values().sum();
                (s, counts, length)
            })
            .collect();
        let total: f64 = sections.iter().map(|(_, _, n)| f64::from(*n)).sum();
        let mean_length = (total / sections.len() as f64).max(1.0);
        Some(Self { sections, spread, mean_length })
    }

    fn search(&self, query: &str, limit: usize) -> Vec<Hit> {
        const K: f64 = 1.2;
        const B: f64 = 0.75;
        let mut asked: Vec<String> = words(query).collect();
        asked.sort();
        asked.dedup();
        let all = self.sections.len() as f64;
        let mut ranked: Vec<(f64, &Section)> = self
            .sections
            .iter()
            .filter_map(|(s, counts, length)| {
                let score: f64 = asked
                    .iter()
                    .filter_map(|w| {
                        let n = f64::from(*counts.get(w)?);
                        let held = f64::from(self.spread.get(w).copied().unwrap_or(0));
                        let rare = ((all - held + 0.5) / (held + 0.5) + 1.0).ln();
                        let long = 1.0 - B + B * f64::from(*length) / self.mean_length;
                        Some(rare * n * (K + 1.0) / (n + K * long))
                    })
                    .sum();
                (score > 0.0).then_some((score, s))
            })
            .collect();
        ranked.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.path.cmp(&b.1.path)));
        ranked
            .into_iter()
            .take(limit)
            .map(|(_, s)| {
                let mut excerpt: String = s.text.chars().take(EXCERPT_CHARS).collect();
                if excerpt.len() < s.text.len() {
                    excerpt.push_str(" ...");
                }
                Hit {
                    page: s.page.clone(),
                    path: s.path.clone(),
                    heading: s.heading.clone(),
                    excerpt,
                }
            })
            .collect()
    }
}

/// Elements whose content is not something a reader reads.
///
/// Not `header`: inside the article it holds the page's title and its first
/// sentence.
const SKIPPED: [&str; 7] = ["script", "style", "svg", "nav", "footer", "button", "template"];

/// Elements that end a line.
const BLOCKS: [&str; 14] =
    ["p", "li", "tr", "h1", "h2", "h3", "h4", "pre", "div", "dt", "dd", "table", "ul", "br"];

/// Cut a page's article into sections at its `h2` and `h3` headings.
///
/// A small reader for the pages this repository builds, not for HTML at
/// large: the input is compiled in, and a page it reads badly is a page that
/// ranks badly.
fn sections(path: &str, html: &str) -> Vec<Section> {
    let Some(start) = html.find("<article") else { return Vec::new() };
    let body = &html[start..];
    let body = &body[..body.find("</article>").unwrap_or(body.len())];

    let mut out: Vec<Section> = Vec::new();
    let mut page = String::new();
    let mut current = Section {
        page: String::new(),
        path: path.to_owned(),
        heading: String::new(),
        text: String::new(),
    };
    let mut skipping: Option<(String, u32)> = None;
    let mut in_heading: Option<String> = None;
    let mut rest = body;
    while let Some(open) = rest.find('<') {
        let text = &rest[..open];
        let Some(close) = rest[open..].find('>') else { break };
        let tag = &rest[open + 1..open + close];
        rest = &rest[open + close + 1..];
        let closing = tag.starts_with('/');
        let name: String = tag
            .trim_start_matches('/')
            .chars()
            .take_while(char::is_ascii_alphanumeric)
            .collect::<String>()
            .to_ascii_lowercase();
        if let Some((skipped, depth)) = &mut skipping {
            if *skipped == name && !tag.ends_with('/') {
                if closing {
                    *depth -= 1;
                } else {
                    *depth += 1;
                }
                if *depth == 0 {
                    skipping = None;
                }
            }
            continue;
        }
        // Code keeps its lines and its indentation, so it is written between
        // fences that `tidy` leaves alone.
        if name == "pre" {
            push(&mut current.text, text);
            current.text.push_str("\n```\n");
            continue;
        }
        if !closing
            && name == "span"
            && attribute(tag, "class").is_some_and(|c| c.contains("mcpd-line"))
        {
            push(&mut current.text, text);
            current.text.push('\n');
            continue;
        }
        match &in_heading {
            Some(h) if h == "h1" => push(&mut page, text),
            Some(_) => push(&mut current.heading, text),
            None => push(&mut current.text, text),
        }
        if closing {
            if in_heading.as_deref() == Some(name.as_str()) {
                in_heading = None;
            }
        } else if SKIPPED.contains(&name.as_str()) && !tag.ends_with('/') {
            skipping = Some((name.clone(), 1));
        } else if matches!(name.as_str(), "h1" | "h2" | "h3") {
            if name != "h1" {
                let anchor = attribute(tag, "id").map_or_else(String::new, |id| format!("#{id}"));
                let next = Section {
                    page: String::new(),
                    path: format!("{path}{anchor}"),
                    heading: String::new(),
                    text: String::new(),
                };
                out.push(std::mem::replace(&mut current, next));
            }
            in_heading = Some(name.clone());
        }
        if closing && matches!(name.as_str(), "td" | "th") {
            current.text.push_str(" | ");
        }
        if BLOCKS.contains(&name.as_str()) && !current.text.ends_with('\n') {
            current.text.push('\n');
        }
    }
    out.push(current);
    let page = page.trim().to_owned();
    out.retain(|s| !s.text.trim().is_empty());
    for s in &mut out {
        s.page.clone_from(&page);
        s.text = tidy(&s.text);
        s.heading = tidy(&s.heading);
        if s.heading.is_empty() {
            s.heading.clone_from(&page);
        }
    }
    out
}

fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let at = tag.find(&format!("{name}=\""))? + name.len() + 2;
    tag[at..].split('"').next()
}

fn push(to: &mut String, text: &str) {
    if !text.contains('&') {
        to.push_str(text);
        return;
    }
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        to.push_str(&rest[..at]);
        rest = &rest[at..];
        let end = rest.find(';').filter(|e| *e <= 10);
        let Some(end) = end else {
            to.push('&');
            rest = &rest[1..];
            continue;
        };
        let entity = &rest[1..end];
        let number = entity.strip_prefix('#').and_then(|n| {
            n.strip_prefix('x').map_or_else(|| n.parse().ok(), |h| u32::from_str_radix(h, 16).ok())
        });
        match (entity, number.and_then(char::from_u32)) {
            (_, Some(c)) => to.push(c),
            ("amp", _) => to.push('&'),
            ("lt", _) => to.push('<'),
            ("gt", _) => to.push('>'),
            ("quot", _) => to.push('"'),
            ("apos", _) => to.push('\''),
            ("nbsp", _) => to.push(' '),
            _ => to.push_str(&rest[..=end]),
        }
        rest = &rest[end + 1..];
    }
    to.push_str(rest);
}

/// One space where there was any, and no empty line, outside of code.
fn tidy(text: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut code = false;
    for line in text.lines() {
        if line == "```" {
            while code && out.last().is_some_and(String::is_empty) {
                out.pop();
            }
            code = !code;
            out.push(line.to_owned());
        } else if code {
            out.push(line.trim_end().to_owned());
        } else {
            let line = line.split_whitespace().collect::<Vec<_>>().join(" ");
            let line = line.trim_end_matches(" |").to_owned();
            if !line.is_empty() {
                out.push(line);
            }
        }
    }
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r##"<html><nav>Menu</nav><article class="x"><header><h1>Alerting</h1>
      <p>Know when a number moves.</p></header><script>let monitors = 1</script>
      <h2 id="slack">Slack &amp; friends</h2><p>Paste the webhook URL. <code>a &lt; b</code></p>
      <div><svg><title>chart</title></svg></div>
      <h2 id="email">Email</h2><ul><li>Members only.</li></ul></article><p>after</p></html>"##;

    #[test]
    fn a_page_is_cut_at_its_headings_and_holds_only_what_is_read() {
        let s = sections("/docs/alerting", PAGE);
        let heads: Vec<_> = s.iter().map(|s| (s.heading.as_str(), s.path.as_str())).collect();
        assert_eq!(
            heads,
            [
                ("Alerting", "/docs/alerting"),
                ("Slack & friends", "/docs/alerting#slack"),
                ("Email", "/docs/alerting#email"),
            ]
        );
        assert_eq!(s[1].text, "Paste the webhook URL. a < b");
        let all: String = s.iter().map(|s| s.text.clone()).collect();
        for hidden in ["Menu", "let monitors", "chart", "after"] {
            assert!(!all.contains(hidden), "{hidden} is not part of the article");
        }
    }

    #[test]
    fn code_keeps_its_lines_and_a_table_its_cells() {
        let page = r##"<article><p>Send it.</p>
          <pre class="code"><code><span class="line">if on:</span>
<span class="line">    send("a &lt; b")</span>
</code></pre><table><tr><th>Key</th><th>What</th></tr><tr><td>a</td><td>b</td></tr></table>
          <div><span class="mcpd-line">$ mcpd check</span><span class="mcpd-line">ok</span></div>
          </article>"##;
        assert_eq!(
            sections("/docs/x", page)[0].text,
            "Send it.\n```\nif on:\n    send(\"a < b\")\n```\nKey | What\na | b\n$ mcpd check\nok"
        );
    }

    #[test]
    fn the_section_about_the_question_comes_first() {
        let index = Index::of(vec![("/docs/alerting".to_owned(), PAGE)]).unwrap();
        assert_eq!(index.search("slack webhooks", 5)[0].path, "/docs/alerting#slack");
        assert_eq!(index.search("who are the members", 5)[0].path, "/docs/alerting#email");
        assert!(index.search("kubernetes", 5).is_empty());
        assert!(index.search("", 5).is_empty());
    }

    #[test]
    fn a_page_that_is_cut_short_does_not_stop_the_index() {
        for html in ["", "<article", "<article><h2", "<article><script>", "<article>&#xZZ; &"] {
            let _ = sections("/docs/x", html);
        }
    }
}
