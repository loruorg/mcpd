//! What every source is turned into, and the rules both sources share.

use anyhow::Result;
use mcpd_core::{
    Correlation, Feedback, FeedbackKind, Score, ScoreSource, Span, SpanKind, SpanStatus,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

/// One signal on its way to the daemon.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Item {
    Span(Box<Span>),
    Score(Box<Score>),
    Feedback(Box<Feedback>),
}

impl Item {
    pub(super) fn json(&self) -> Result<Vec<u8>> {
        Ok(match self {
            Self::Span(s) => serde_json::to_vec(s)?,
            Self::Score(s) => serde_json::to_vec(s)?,
            Self::Feedback(f) => serde_json::to_vec(f)?,
        })
    }

    pub(super) fn bytes(&self) -> Result<usize> {
        Ok(self.json()?.len())
    }
}

/// One page of a source, converted.
#[derive(Debug)]
pub(super) struct Page<P> {
    pub items: Vec<Item>,
    /// What this page held that mcpd has no place for, by reason.
    pub skipped: Vec<&'static str>,
    /// Where to read next. Absent at the end.
    pub next: Option<P>,
}

pub(super) const UNREADABLE: &str = "a record this build cannot read";
pub(super) const NO_TIME: &str = "a record without a time";

impl<P> Page<P> {
    /// An empty page with `next` after it.
    pub(super) const fn ending(next: Option<P>) -> Self {
        Self { items: Vec::new(), skipped: Vec::new(), next }
    }

    pub(super) fn push(&mut self, item: Result<Item, &'static str>) {
        match item {
            Ok(item) => self.items.push(item),
            Err(why) => self.skipped.push(why),
        }
    }
}

/// What an import has done.
#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
pub(super) struct Tally {
    pub spans: u64,
    pub scores: u64,
    pub feedback: u64,
    pub stored: u64,
    pub already: u64,
    pub skipped: BTreeMap<String, u64>,
}

impl Tally {
    pub(super) fn read<P>(&mut self, page: &Page<P>) {
        for item in &page.items {
            match item {
                Item::Span(_) => self.spans += 1,
                Item::Score(_) => self.scores += 1,
                Item::Feedback(_) => self.feedback += 1,
            }
        }
        for why in &page.skipped {
            self.skip(why);
        }
    }

    pub(super) fn skip(&mut self, why: &str) {
        *self.skipped.entry(why.to_owned()).or_default() += 1;
    }

    pub(super) fn so_far(&self) -> String {
        format!("read {} spans, {} scores, {} feedback", self.spans, self.scores, self.feedback)
    }

    pub(super) fn report(&self, dry_run: bool) -> String {
        let mut out = format!("{}\n", self.so_far());
        if dry_run {
            out.push_str("stored nothing: this was a dry run\n");
        } else {
            out.push_str(&format!("stored {}, already there {}\n", self.stored, self.already));
        }
        for (why, n) in &self.skipped {
            out.push_str(&format!("skipped {n}: {why}\n"));
        }
        out.trim_end().to_owned()
    }
}

/// The first `bytes` bytes of a SHA-256, in hex.
pub(super) fn digest(content: &[u8], bytes: usize) -> String {
    Sha256::digest(content).iter().take(bytes).map(|b| format!("{b:02x}")).collect()
}

fn hex_id(raw: &str, digits: usize) -> Option<String> {
    let id: String = raw.chars().filter(|c| *c != '-').collect::<String>().to_ascii_lowercase();
    let hex = id.len() == digits && id.bytes().all(|b| b.is_ascii_hexdigit());
    (hex && id.bytes().any(|b| b != b'0')).then_some(id)
}

/// The source's trace id when it is one mcpd can hold, as a UUID is without
/// its dashes. Anything else becomes a digest of itself.
pub(super) fn trace_id(raw: &str) -> String {
    hex_id(raw, 32).unwrap_or_else(|| digest(raw.as_bytes(), 16))
}

/// As [`trace_id`]. A span id is half as long as a UUID, so a UUID is always
/// digested, together with its trace.
pub(super) fn span_id(trace: &str, raw: &str) -> String {
    hex_id(raw, 16).unwrap_or_else(|| digest(format!("{trace}/{raw}").as_bytes(), 8))
}

/// The id of a score or a piece of feedback. The project is in it because the
/// daemon holds these ids across projects.
pub(super) fn record_id(source: &str, project: &str, raw: &str) -> String {
    format!("{source}-{}", digest(format!("{project}/{raw}").as_bytes(), 16))
}

/// Read a time. One written without an offset is UTC.
pub(super) fn when(raw: &str) -> Option<OffsetDateTime> {
    OffsetDateTime::parse(raw, &Rfc3339)
        .or_else(|_| OffsetDateTime::parse(&format!("{raw}Z"), &Rfc3339))
        .ok()
}

/// Text that is a JSON object or array, as what it holds. Any other text as it
/// is: `"12"` was a string to whoever recorded it.
pub(super) fn unpack(v: Value) -> Option<Value> {
    match v {
        Value::Null => None,
        Value::String(s) if s.trim_start().starts_with(['{', '[']) => {
            Some(serde_json::from_str(&s).unwrap_or(Value::String(s)))
        }
        other => Some(other),
    }
}

/// The metadata of an imported span: the source's own, and where it came from.
pub(super) fn metadata(own: Option<Value>, origin: Value) -> Value {
    let mut out = match own {
        None => Map::new(),
        Some(Value::Object(map)) => map,
        Some(other) => Map::from_iter([("metadata".to_owned(), other)]),
    };
    out.insert("imported_from".to_owned(), origin);
    Value::Object(out)
}

/// Where a record came from, without the fields the source left empty.
pub(super) fn origin<const N: usize>(source: &str, fields: [(&str, Value); N]) -> Value {
    let mut out = Map::from_iter([("source".to_owned(), json!(source))]);
    out.extend(fields.into_iter().filter(|(_, v)| !v.is_null()).map(|(k, v)| (k.to_owned(), v)));
    Value::Object(out)
}

/// A step a source calls a chain: the run itself at the top, a step below it.
pub(super) const fn chain(is_root: bool) -> SpanKind {
    if is_root {
        SpanKind::WorkflowRun
    } else {
        SpanKind::WorkflowStep
    }
}

pub(super) fn correlation(project: &str) -> Correlation {
    Correlation {
        project: project.to_owned(),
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
    }
}

/// Where a span sits and when it ran, which is all a source always knows.
pub(super) struct Place {
    pub trace_id: String,
    pub span_id: String,
    pub parent_span_id: Option<String>,
    pub start: OffsetDateTime,
    pub end: Option<OffsetDateTime>,
}

/// A span with its place and nothing else, for a source to fill in.
pub(super) fn span(place: Place, name: String, kind: SpanKind, correlation: Correlation) -> Span {
    // A clock that ran backwards gives an end before the start. The span is
    // kept as one that took no time.
    let end = place.end.map(|end| end.max(place.start));
    Span {
        is_root: place.parent_span_id.is_none(),
        trace_id: place.trace_id,
        span_id: place.span_id,
        parent_span_id: place.parent_span_id,
        external_parent_span_id: None,
        name,
        kind,
        status: SpanStatus::Unset,
        start_time: place.start,
        end_time: end,
        duration_ns: end
            .and_then(|end| u64::try_from((end - place.start).whole_nanoseconds()).ok()),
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
        correlation,
        model: None,
        provider: None,
        received_at: place.start,
        ingest_key: None,
    }
}

/// A judgement as a source recorded it.
pub(super) struct Judgement {
    pub id: String,
    pub name: String,
    pub trace_id: Option<String>,
    pub span_id: Option<String>,
    pub number: Option<f64>,
    /// The verdict in words, when there is one.
    pub label: Option<String>,
    pub correction: Option<String>,
    pub comment: Option<String>,
    pub source: ScoreSource,
    pub author: Option<String>,
    pub at: OffsetDateTime,
    pub correlation: Correlation,
    pub metadata: Value,
}

impl Judgement {
    /// A number is a score. Words with no number are feedback, because a score
    /// without a value cannot be charted or compared.
    pub(super) fn into_item(self) -> Option<Item> {
        if let Some(value) = self.number.filter(|n| n.is_finite()) {
            return Some(Item::Score(Box::new(Score {
                score_id: self.id,
                trace_id: self.trace_id,
                span_id: self.span_id,
                scorer_id: self.name,
                scorer_version: None,
                source: self.source,
                value,
                // The source does not say what the scale is, and a guess would
                // draw a rating of 4 out of 5 as four times the maximum.
                min: None,
                max: None,
                label: self.label,
                reason: self.comment,
                score_trace_id: None,
                cost: None,
                metadata: Some(self.metadata),
                timestamp: self.at,
                correlation: self.correlation,
            })));
        }
        let (kind, value) = match (self.correction, self.label, &self.comment) {
            (Some(right), _, _) => (FeedbackKind::Correction, right),
            (None, Some(label), _) => (FeedbackKind::Tag, label),
            (None, None, Some(comment)) => (FeedbackKind::Comment, comment.clone()),
            (None, None, None) => return None,
        };
        let mut metadata = self.metadata;
        metadata["name"] = json!(self.name);
        Some(Item::Feedback(Box::new(Feedback {
            feedback_id: self.id,
            trace_id: self.trace_id,
            span_id: self.span_id,
            kind,
            value: json!(value),
            comment: self.comment.filter(|_| kind != FeedbackKind::Comment),
            author_id: self.author,
            author_kind: (self.source == ScoreSource::Manual).then(|| "reviewer".to_owned()),
            timestamp: self.at,
            metadata: Some(metadata),
            correlation: self.correlation,
        })))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_id_mcpd_can_hold_is_kept_and_any_other_is_the_same_digest_each_time() {
        assert_eq!(
            trace_id("0AF7651916CD43DD8448EB211C80319C"),
            "0af7651916cd43dd8448eb211c80319c"
        );
        assert_eq!(
            trace_id("0af76519-16cd-43dd-8448-eb211c80319c"),
            "0af7651916cd43dd8448eb211c80319c"
        );
        for raw in ["order-7", "", "00000000000000000000000000000000", "ünï"] {
            let id = trace_id(raw);
            assert_eq!(id, trace_id(raw));
            mcpd_core::ids::validate_trace_id(&id).unwrap();
            mcpd_core::ids::validate_span_id(&span_id("t", raw)).unwrap();
        }
        assert_eq!(span_id("t", "b7ad6b7169203331"), "b7ad6b7169203331");
        assert_ne!(span_id("t", "root"), span_id("u", "root"));
    }

    #[test]
    fn only_text_that_holds_a_document_is_unpacked() {
        assert_eq!(unpack(json!("{\"a\":1}")), Some(json!({"a": 1})));
        assert_eq!(unpack(json!("[not json")), Some(json!("[not json")));
        assert_eq!(unpack(json!("12")), Some(json!("12")));
        assert_eq!(unpack(json!(null)), None);
    }

    #[test]
    fn a_time_without_an_offset_is_utc() {
        assert_eq!(when("2026-11-01T08:00:00.5"), when("2026-11-01T08:00:00.5Z"));
        assert!(when("2026-11-01T08:00:00.5").is_some());
        assert_eq!(when("soon"), None);
    }
}
