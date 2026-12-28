//! The filter every query over stored signals is written in.
//!
//! One typed tree, built from JSON at the boundary and compiled by each storage
//! backend with bound parameters. A [`Filter`] that exists is valid: its fields
//! belong to the signal it filters, each operator suits its field, each value
//! has the field's type, and the whole of it is under the cost limit. Nothing
//! after [`Filter::parse`] has a reason to refuse one, and no caller text is
//! ever a column name, because a [`Field`] only comes out of the tables here.
//!
//! ```json
//! { "and": [
//!     { "field": "outcome", "value": "failed" },
//!     { "field": "metadata.tier", "op": "in", "value": ["gold", "platinum"] },
//!     { "some_span": { "field": "tool_version", "op": "ne", "value": "2.1.0" } }
//! ] }
//! ```
//!
//! # What a condition means on a value that is not there
//!
//! It is false. `not` then makes it true, so `ne` and `not_in`, which are
//! written as `not` over `eq` and `in`, match a row that has no value. Every
//! backend has its own idea of a missing value, and this rule is what makes
//! them give one answer.

use crate::{
    EntityKind, FeedbackKind, FilterOp, MetricKind, QuerySource, ScoreSource, SpanKind,
    SpanOutcome, SpanStatus,
};
use serde_json::Value;
use time::OffsetDateTime;

/// How deep `and`, `or`, `not`, `some_span` and `in_trace` may nest.
pub const MAX_DEPTH: usize = 8;
/// How many values one `in` or `not_in` may list.
pub const MAX_VALUES: usize = 100;
/// How long one text value may be, in bytes.
pub const MAX_TEXT: usize = 1024;
/// How long a metadata, attribute or label key may be, in bytes.
pub const MAX_KEY: usize = 128;
/// The most a filter may cost, by [`Filter::cost`].
pub const MAX_COST: u32 = 200;

/// Why a filter was refused, and where in it.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{path}: {message}")]
pub struct FilterError {
    /// The place, such as `filter.and[1].op`.
    pub path: String,
    /// What is wrong and what would be right.
    pub message: String,
}

fn refuse<T>(path: &str, message: impl Into<String>) -> Result<T, FilterError> {
    Err(FilterError { path: path.to_owned(), message: message.into() })
}

/// What a field holds, which decides the operators and values it takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    /// Any text.
    Text,
    /// An identifier of a person, stored as a digest. Only equality means
    /// anything on it.
    Hashed,
    /// One of a fixed list of words.
    Choice(&'static [&'static str]),
    /// A number.
    Number,
    /// An instant.
    Time,
    /// True or false.
    Flag,
    /// A list of labels. A condition asks whether the list holds a value.
    Tags,
    /// One key of a JSON object the producer filled. The value may be text, a
    /// number or a boolean, and the condition's own value says which is meant.
    Json,
    /// Full-text search over the names and payloads.
    Words,
}

macro_rules! names {
    ($name:ident, $enum:ty) => {
        const $name: &[&str] = &{
            let mut out = [""; <$enum>::ALL.len()];
            let mut i = 0;
            while i < out.len() {
                out[i] = <$enum>::ALL[i].as_str();
                i += 1;
            }
            out
        };
    };
}
names!(SPAN_KINDS, SpanKind);
names!(STATUSES, SpanStatus);
names!(OUTCOMES, SpanOutcome);
names!(ENTITY_KINDS, EntityKind);
names!(SCORE_SOURCES, ScoreSource);
names!(FEEDBACK_KINDS, FeedbackKind);
names!(METRIC_KINDS, MetricKind);

use FieldKind::{Choice, Flag, Hashed, Json, Number, Tags, Text, Time, Words};

/// What a run and a step both carry from their correlation.
const CORRELATION: &[(&str, FieldKind)] = &[
    ("project", Text),
    ("environment", Text),
    ("service_name", Text),
    ("service_version", Text),
    ("session_id", Text),
    ("thread_id", Text),
    ("user_id", Hashed),
    ("resource_id", Text),
    ("run_id", Text),
    ("request_id", Text),
    ("experiment_id", Text),
    ("release", Text),
];

const TRACES: &[(&str, FieldKind)] = &[
    ("trace_id", Text),
    ("name", Text),
    ("kind", Choice(SPAN_KINDS)),
    ("status", Choice(STATUSES)),
    ("outcome", Choice(OUTCOMES)),
    ("start_time", Time),
    ("duration_ms", Number),
    ("cost", Number),
    ("input_tokens", Number),
    ("output_tokens", Number),
    ("total_tokens", Number),
    ("span_count", Number),
    ("error_count", Number),
    ("blocked_count", Number),
    ("model_count", Number),
    ("tool_count", Number),
    ("min_score", Number),
    ("is_complete", Flag),
    ("tag", Tags),
    ("metadata", Json),
    ("text", Words),
];

const SPANS: &[(&str, FieldKind)] = &[
    ("trace_id", Text),
    ("span_id", Text),
    ("parent_span_id", Text),
    ("name", Text),
    ("kind", Choice(SPAN_KINDS)),
    ("status", Choice(STATUSES)),
    ("outcome", Choice(OUTCOMES)),
    ("finish_reason", Text),
    ("start_time", Time),
    ("duration_ms", Number),
    ("time_to_first_token_ms", Number),
    ("cost", Number),
    ("input_tokens", Number),
    ("output_tokens", Number),
    ("total_tokens", Number),
    ("entity_kind", Choice(ENTITY_KINDS)),
    ("entity_id", Text),
    ("entity_name", Text),
    ("tool_version", Text),
    ("mcp_server", Text),
    ("model", Text),
    ("provider", Text),
    ("is_root", Flag),
    ("is_event", Flag),
    ("tag", Tags),
    ("metadata", Json),
    ("attributes", Json),
    ("text", Words),
];

const SCORES: &[(&str, FieldKind)] = &[
    ("score_id", Text),
    ("trace_id", Text),
    ("span_id", Text),
    ("scorer_id", Text),
    ("scorer_version", Text),
    ("source", Choice(SCORE_SOURCES)),
    ("value", Number),
    ("label", Text),
    ("timestamp", Time),
    ("project", Text),
    ("environment", Text),
    ("experiment_id", Text),
    ("metadata", Json),
];

const FEEDBACK: &[(&str, FieldKind)] = &[
    ("feedback_id", Text),
    ("trace_id", Text),
    ("span_id", Text),
    ("kind", Choice(FEEDBACK_KINDS)),
    // What was given, as text: `up`, `true`, `4`.
    ("value", Text),
    // The same when it is a number, so it can be averaged.
    ("rating", Number),
    ("comment", Text),
    ("author_id", Hashed),
    ("author_kind", Text),
    ("timestamp", Time),
    ("project", Text),
    ("environment", Text),
    ("metadata", Json),
];

const METRICS: &[(&str, FieldKind)] = &[
    ("metric_id", Text),
    ("name", Text),
    ("kind", Choice(METRIC_KINDS)),
    ("unit", Text),
    ("value", Number),
    ("timestamp", Time),
    ("trace_id", Text),
    ("span_id", Text),
    ("project", Text),
    ("environment", Text),
    ("labels", Json),
];

/// The tables one signal's fields come from.
fn tables(source: QuerySource) -> [&'static [(&'static str, FieldKind)]; 2] {
    match source {
        QuerySource::Traces => [TRACES, CORRELATION],
        QuerySource::Spans => [SPANS, CORRELATION],
        QuerySource::Scores => [SCORES, &[]],
        QuerySource::Feedback => [FEEDBACK, &[]],
        QuerySource::Metrics => [METRICS, &[]],
    }
}

/// Every field a signal has, in the order a reader should meet them. A `Json`
/// one takes a key: `metadata.<key>`.
pub fn fields(source: QuerySource) -> impl Iterator<Item = (&'static str, FieldKind)> {
    tables(source).into_iter().flatten().copied()
}

/// The field a signal's window is measured on.
#[must_use]
pub const fn time_field(source: QuerySource) -> &'static str {
    match source {
        QuerySource::Traces | QuerySource::Spans => "start_time",
        QuerySource::Scores | QuerySource::Feedback | QuerySource::Metrics => "timestamp",
    }
}

/// One field of one signal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    source: QuerySource,
    name: &'static str,
    kind: FieldKind,
    key: Option<String>,
}

impl Field {
    /// Read a field from its wire name.
    ///
    /// # Errors
    /// When the signal has no such field, naming the ones it has, or when a
    /// `metadata.<key>` has no key or one that is not usable.
    pub fn parse(source: QuerySource, wire: &str, path: &str) -> Result<Self, FilterError> {
        let (head, key) = match wire.split_once('.') {
            Some((head, key)) => (head, Some(key)),
            None => (wire, None),
        };
        let found = fields(source).find(|(name, _)| *name == head);
        match (found, key) {
            (Some((name, Json)), Some(key)) => {
                // Quotes and backslashes cannot be written in every backend's
                // JSON path, and a control character is never a real key.
                if key.is_empty()
                    || key.len() > MAX_KEY
                    || key.chars().any(|c| c.is_control() || c == '"' || c == '\\')
                {
                    return refuse(
                        path,
                        format!(
                            "the key after \"{name}.\" must be 1 to {MAX_KEY} bytes with no quote, \
                             backslash or control character"
                        ),
                    );
                }
                Ok(Self { source, name, kind: Json, key: Some(key.to_owned()) })
            }
            (Some((name, Json)), None) => refuse(
                path,
                format!("{name:?} needs a key: \"{name}.tier\" filters on the key \"tier\""),
            ),
            (Some((name, kind)), None) => Ok(Self { source, name, kind, key: None }),
            _ => refuse(
                path,
                format!(
                    "{wire:?} is not a field of {source}. It has: {}",
                    fields(source)
                        .map(|(n, k)| if k == Json { format!("{n}.<key>") } else { n.to_owned() })
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ),
        }
    }

    /// The signal it belongs to.
    #[must_use]
    pub const fn source(&self) -> QuerySource {
        self.source
    }

    /// Its name, without the key.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// What it holds.
    #[must_use]
    pub const fn kind(&self) -> FieldKind {
        self.kind
    }

    /// The key, on a [`FieldKind::Json`] field and on no other.
    #[must_use]
    pub fn key(&self) -> Option<&str> {
        self.key.as_deref()
    }

    /// The name it is written with, key included.
    #[must_use]
    pub fn wire(&self) -> String {
        match &self.key {
            Some(k) => format!("{}.{k}", self.name),
            None => self.name.to_owned(),
        }
    }
}

/// How two ordered values compare.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cmp {
    /// Equal.
    Eq,
    /// Greater.
    Gt,
    /// Greater or equal.
    Gte,
    /// Less.
    Lt,
    /// Less or equal.
    Lte,
}

/// What a condition asks of its field. The value is already of the field's type.
#[derive(Debug, Clone, PartialEq)]
pub enum Test {
    /// The text is one of these. Never empty.
    Is(Vec<String>),
    /// The text holds this, case included.
    Contains(String),
    /// The text starts with this, case included.
    StartsWith(String),
    /// The number compares this way.
    Number(Cmp, f64),
    /// The number is one of these. Never empty.
    NumberIn(Vec<f64>),
    /// The instant compares this way.
    At(Cmp, OffsetDateTime),
    /// The flag has this value.
    Flag(bool),
    /// The label list holds one of these. Never empty.
    Tagged(Vec<String>),
    /// Every word is found.
    Words(String),
    /// There is a value.
    Present,
}

/// One field and what is asked of it.
#[derive(Debug, Clone, PartialEq)]
pub struct Condition {
    field: Field,
    test: Test,
}

impl Condition {
    /// The field.
    #[must_use]
    pub const fn field(&self) -> &Field {
        &self.field
    }

    /// What is asked of it.
    #[must_use]
    pub const fn test(&self) -> &Test {
        &self.test
    }
}

/// A node of the tree.
#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    /// All of these. Empty means everything.
    And(Vec<Node>),
    /// At least one of these. Never empty.
    Or(Vec<Node>),
    /// Not this.
    Not(Box<Node>),
    /// The run holds a step that matches this, a filter over spans.
    SomeSpan(Box<Node>),
    /// The run a step belongs to matches this, a filter over traces.
    InTrace(Box<Node>),
    /// One condition.
    Is(Condition),
}

/// A valid filter over one signal.
#[derive(Debug, Clone, PartialEq)]
pub struct Filter {
    source: QuerySource,
    root: Node,
}

impl Filter {
    /// The filter that matches everything, to add conditions to.
    #[must_use]
    pub const fn new(source: QuerySource) -> Self {
        Self { source, root: Node::And(Vec::new()) }
    }

    /// Read a filter from its JSON.
    ///
    /// `now` is what a relative time such as `-24h` counts from.
    ///
    /// # Errors
    /// At the first thing that is not valid, with its place in the document.
    pub fn parse(
        source: QuerySource,
        json: &Value,
        now: OffsetDateTime,
    ) -> Result<Self, FilterError> {
        let filter = Self { source, root: node(source, json, now, "filter", 0)? };
        filter.within_budget()
    }

    /// Add a condition that must hold as well.
    ///
    /// # Errors
    /// As [`Filter::parse`]. The path is the field's name.
    pub fn and(
        mut self,
        field: &str,
        op: FilterOp,
        value: &Value,
        now: OffsetDateTime,
    ) -> Result<Self, FilterError> {
        let added = condition(self.source, field, op, value, now, field)?;
        self.push(added);
        self.within_budget()
    }

    /// Require that the run holds a step matching `spans`.
    ///
    /// # Errors
    /// When this is not a filter over runs or `spans` is not one over steps.
    pub fn and_some_span(mut self, spans: Self) -> Result<Self, FilterError> {
        if self.source != QuerySource::Traces || spans.source != QuerySource::Spans {
            return refuse("some_span", "only a filter over traces can ask about their spans");
        }
        self.push(Node::SomeSpan(Box::new(spans.root)));
        self.within_budget()
    }

    /// Require both filters.
    ///
    /// # Errors
    /// When they are over different signals, or too much together.
    pub fn and_filter(mut self, other: Self) -> Result<Self, FilterError> {
        if self.source != other.source {
            return refuse("filter", format!("{} is not {}", other.source, self.source));
        }
        self.push(other.root);
        self.within_budget()
    }

    fn push(&mut self, added: Node) {
        match &mut self.root {
            Node::And(all) => all.push(added),
            root => {
                let held = std::mem::replace(root, Node::And(Vec::new()));
                *root = Node::And(vec![held, added]);
            }
        }
    }

    fn within_budget(self) -> Result<Self, FilterError> {
        let cost = self.cost();
        if cost > MAX_COST {
            return refuse(
                "filter",
                format!(
                    "this filter costs {cost} and the limit is {MAX_COST}. A plain field costs 1, \
                     a metadata key, a `contains` or a tag 4, a text search 20, and `some_span` or \
                     `in_trace` 10 and twice what is in it. Remove conditions, or use `in` for a list of values"
                ),
            );
        }
        Ok(self)
    }

    /// The signal it filters.
    #[must_use]
    pub const fn source(&self) -> QuerySource {
        self.source
    }

    /// The tree.
    #[must_use]
    pub const fn root(&self) -> &Node {
        &self.root
    }

    /// Whether it matches everything.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        matches!(&self.root, Node::And(all) if all.is_empty())
    }

    /// Roughly how much work a backend does per row to answer it.
    ///
    /// A bound on the shape of a query, not a prediction of its time: what it
    /// stops is one request that makes a shared daemon parse JSON fifty times
    /// for every row it holds.
    #[must_use]
    pub fn cost(&self) -> u32 {
        fn of(node: &Node) -> u32 {
            match node {
                Node::And(all) | Node::Or(all) => all.iter().map(of).sum(),
                Node::Not(inner) => of(inner),
                Node::SomeSpan(inner) | Node::InTrace(inner) => 10 + 2 * of(inner),
                Node::Is(c) => {
                    let parsed = matches!(c.field.kind, Json | Tags);
                    match &c.test {
                        Test::Words(_) => 20,
                        Test::Contains(_) => 4,
                        _ if parsed => 4,
                        _ => 1,
                    }
                }
            }
        }
        of(&self.root)
    }

    /// Replace every person's identifier with what is stored for it.
    ///
    /// Identifiers are hashed on the way in, so a filter value has to be hashed
    /// with the same key before it can match one.
    pub fn hash_identifiers(&mut self, hash: &dyn Fn(&str) -> String) {
        fn walk(node: &mut Node, hash: &dyn Fn(&str) -> String) {
            match node {
                Node::And(all) | Node::Or(all) => all.iter_mut().for_each(|n| walk(n, hash)),
                Node::Not(inner) | Node::SomeSpan(inner) | Node::InTrace(inner) => {
                    walk(inner, hash);
                }
                Node::Is(c) if c.field.kind == Hashed => {
                    if let Test::Is(values) = &mut c.test {
                        values.iter_mut().for_each(|v| *v = hash(v));
                    }
                }
                Node::Is(_) => {}
            }
        }
        walk(&mut self.root, hash);
    }
}

fn node(
    source: QuerySource,
    json: &Value,
    now: OffsetDateTime,
    path: &str,
    depth: usize,
) -> Result<Node, FilterError> {
    const SHAPES: &str = "a filter is one of {\"field\", \"op\", \"value\"}, {\"and\": [...]}, \
                          {\"or\": [...]}, {\"not\": {...}}, {\"some_span\": {...}} over runs \
                          and {\"in_trace\": {...}} over steps";
    if depth > MAX_DEPTH {
        return refuse(path, format!("a filter nests at most {MAX_DEPTH} deep"));
    }
    let Some(object) = json.as_object() else { return refuse(path, SHAPES) };
    let list = |name: &str| -> Result<Vec<Node>, FilterError> {
        let path = format!("{path}.{name}");
        let Some(items) = object[name].as_array().filter(|a| !a.is_empty()) else {
            return refuse(&path, "this takes a list with at least one filter in it");
        };
        items
            .iter()
            .enumerate()
            .map(|(i, v)| node(source, v, now, &format!("{path}[{i}]"), depth + 1))
            .collect()
    };
    let mut keys: Vec<&str> = object.keys().map(String::as_str).collect();
    keys.sort_unstable();
    match keys.as_slice() {
        ["and"] => Ok(Node::And(list("and")?)),
        ["or"] => Ok(Node::Or(list("or")?)),
        ["not"] => {
            let inner = node(source, &object["not"], now, &format!("{path}.not"), depth + 1)?;
            Ok(Node::Not(Box::new(inner)))
        }
        ["some_span"] if source == QuerySource::Traces => {
            let path = format!("{path}.some_span");
            let inner = node(QuerySource::Spans, &object["some_span"], now, &path, depth + 1)?;
            Ok(Node::SomeSpan(Box::new(inner)))
        }
        ["in_trace"] if source == QuerySource::Spans => {
            let path = format!("{path}.in_trace");
            let inner = node(QuerySource::Traces, &object["in_trace"], now, &path, depth + 1)?;
            Ok(Node::InTrace(Box::new(inner)))
        }
        ["some_span"] => refuse(path, format!("{source} have no spans of their own to ask about")),
        ["in_trace"] => refuse(path, "only a filter over spans can ask about the run they are in"),
        ["field"] | ["field", "op"] | ["field", "value"] | ["field", "op", "value"] => {
            let Some(field) = object["field"].as_str() else {
                return refuse(&format!("{path}.field"), "this takes the name of a field");
            };
            let op = match object.get("op") {
                None => FilterOp::Eq,
                Some(v) => match v.as_str().and_then(|s| s.parse().ok()) {
                    Some(op) => op,
                    None => {
                        let all: Vec<&str> = FilterOp::ALL.iter().map(|o| o.as_str()).collect();
                        return refuse(
                            &format!("{path}.op"),
                            format!("{v} is not an operator; use one of {}", all.join(", ")),
                        );
                    }
                },
            };
            let value = object.get("value").unwrap_or(&Value::Null);
            condition(source, field, op, value, now, path)
        }
        _ => refuse(path, SHAPES),
    }
}

/// Build one condition, as a node because `ne` and `not_in` are a `not`.
fn condition(
    source: QuerySource,
    field: &str,
    op: FilterOp,
    value: &Value,
    now: OffsetDateTime,
    path: &str,
) -> Result<Node, FilterError> {
    let field = Field::parse(source, field, path)?;
    let (op, negated) = match op {
        FilterOp::Ne => (FilterOp::Eq, true),
        FilterOp::NotIn => (FilterOp::In, true),
        op => (op, false),
    };
    let (test, flipped) = match (op, field.kind) {
        (FilterOp::Exists, Words) => return refuse(path, "text is searched with `eq`"),
        (FilterOp::Exists, _) => match value {
            Value::Null | Value::Bool(true) => (Test::Present, false),
            Value::Bool(false) => (Test::Present, true),
            _ => return refuse(path, "`exists` takes true or false"),
        },
        _ => (test(&field, op, value, now, path)?, false),
    };
    let is = Node::Is(Condition { field, test });
    Ok(if negated != flipped { Node::Not(Box::new(is)) } else { is })
}

fn test(
    field: &Field,
    op: FilterOp,
    value: &Value,
    now: OffsetDateTime,
    path: &str,
) -> Result<Test, FilterError> {
    let name = field.wire();
    let unsuited =
        |use_: &str| refuse(path, format!("`{op}` does not apply to {name}; use {use_}"));
    let text = |v: &Value| -> Result<String, FilterError> {
        let s = match v {
            Value::String(s) => s.clone(),
            Value::Number(n) => n.to_string(),
            Value::Bool(b) => b.to_string(),
            _ => return refuse(path, format!("{name} takes text")),
        };
        if s.is_empty() || s.len() > MAX_TEXT {
            return refuse(
                path,
                format!(
                    "the value for {name} must be 1 to {MAX_TEXT} bytes; to find rows with no \
                     value use \"op\": \"exists\", \"value\": false"
                ),
            );
        }
        // Postgres cannot hold it in a text parameter, and nothing stored has it.
        if s.contains('\0') {
            return refuse(path, format!("the value for {name} holds a NUL character"));
        }
        Ok(s)
    };
    let number = |v: &Value| -> Result<f64, FilterError> {
        v.as_f64()
            .or_else(|| v.as_str()?.trim().parse().ok())
            .filter(|n| n.is_finite())
            .map_or_else(|| refuse(path, format!("{name} takes a number")), Ok)
    };
    let many = |v: &Value| -> Result<Vec<Value>, FilterError> {
        match v.as_array() {
            Some(a) if (1..=MAX_VALUES).contains(&a.len()) => Ok(a.clone()),
            _ => refuse(path, format!("`in` takes a list of 1 to {MAX_VALUES} values")),
        }
    };
    let cmp = match op {
        FilterOp::Eq => Some(Cmp::Eq),
        FilterOp::Gt => Some(Cmp::Gt),
        FilterOp::Gte => Some(Cmp::Gte),
        FilterOp::Lt => Some(Cmp::Lt),
        FilterOp::Lte => Some(Cmp::Lte),
        _ => None,
    };
    Ok(match field.kind {
        Text => match op {
            FilterOp::Eq => Test::Is(vec![text(value)?]),
            FilterOp::In => Test::Is(many(value)?.iter().map(text).collect::<Result<_, _>>()?),
            FilterOp::Contains => Test::Contains(text(value)?),
            FilterOp::StartsWith => Test::StartsWith(text(value)?),
            _ => return unsuited("eq, ne, in, not_in, contains, starts_with or exists"),
        },
        Hashed => match op {
            FilterOp::Eq => Test::Is(vec![text(value)?]),
            FilterOp::In => Test::Is(many(value)?.iter().map(text).collect::<Result<_, _>>()?),
            _ => return unsuited("eq, ne, in, not_in or exists, because it is stored as a digest"),
        },
        Choice(allowed) => {
            let one = |v: &Value| -> Result<String, FilterError> {
                match v.as_str().filter(|s| allowed.contains(s)) {
                    Some(s) => Ok(s.to_owned()),
                    None => refuse(
                        path,
                        format!("{v} is not a {name}; it is one of {}", allowed.join(", ")),
                    ),
                }
            };
            match op {
                FilterOp::Eq => Test::Is(vec![one(value)?]),
                FilterOp::In => Test::Is(many(value)?.iter().map(one).collect::<Result<_, _>>()?),
                _ => return unsuited("eq, ne, in, not_in or exists"),
            }
        }
        Number => match (op, cmp) {
            (_, Some(c)) => Test::Number(c, number(value)?),
            (FilterOp::In, _) => {
                Test::NumberIn(many(value)?.iter().map(number).collect::<Result<_, _>>()?)
            }
            _ => return unsuited("eq, ne, in, not_in, gt, gte, lt, lte or exists"),
        },
        Time => match cmp {
            Some(c) if c != Cmp::Eq => Test::At(c, instant(value, now, path)?),
            _ => return unsuited("gt, gte, lt or lte"),
        },
        Flag => match (op, value) {
            (FilterOp::Eq, Value::Bool(b)) => Test::Flag(*b),
            (FilterOp::Eq, Value::String(s)) if s == "true" || s == "false" => {
                Test::Flag(s == "true")
            }
            (FilterOp::Eq, _) => return refuse(path, format!("{name} takes true or false")),
            _ => return unsuited("eq, ne or exists"),
        },
        Tags => match op {
            FilterOp::Eq => Test::Tagged(vec![text(value)?]),
            FilterOp::In => Test::Tagged(many(value)?.iter().map(text).collect::<Result<_, _>>()?),
            _ => return unsuited("eq, ne, in, not_in or exists"),
        },
        // The value says what is meant: a JSON number compares numbers, and
        // anything else compares the text form, which for a stored 3 is "3".
        Json => match (op, cmp) {
            (FilterOp::Eq, _) if !value.is_number() => Test::Is(vec![text(value)?]),
            (_, Some(c)) => Test::Number(c, number(value)?),
            (FilterOp::In, _) => Test::Is(many(value)?.iter().map(text).collect::<Result<_, _>>()?),
            (FilterOp::Contains, _) => Test::Contains(text(value)?),
            (FilterOp::StartsWith, _) => Test::StartsWith(text(value)?),
            _ => return unsuited("another operator"),
        },
        Words => match op {
            FilterOp::Eq | FilterOp::Contains => {
                let words = text(value)?;
                if !words.chars().any(char::is_alphanumeric) {
                    return refuse(path, "a text search needs at least one word");
                }
                Test::Words(words)
            }
            _ => return unsuited("eq"),
        },
    })
}

/// How far back a relative time may reach, in days: about a hundred years.
pub const RELATIVE_DAYS_MAX: i64 = 36_500;

/// Read an RFC 3339 timestamp, `now`, or a time relative to now such as `-24h`.
///
/// # Errors
/// When the value is none of these, or reaches back further than
/// [`RELATIVE_DAYS_MAX`].
pub fn instant(
    value: &Value,
    now: OffsetDateTime,
    path: &str,
) -> Result<OffsetDateTime, FilterError> {
    const SHAPES: &str = "a time is an RFC 3339 timestamp or relative to now, such as -15m, -24h \
                          or -7d";
    let Some(raw) = value.as_str() else { return refuse(path, SHAPES) };
    if raw == "now" {
        return Ok(now);
    }
    let Some(rest) = raw.strip_prefix('-') else {
        return OffsetDateTime::parse(raw, &time::format_description::well_known::Rfc3339)
            .or_else(|_| refuse(path, SHAPES));
    };
    let per_unit = match rest.chars().next_back() {
        Some('s') => 1,
        Some('m') => 60,
        Some('h') => 3_600,
        Some('d') => 86_400,
        _ => return refuse(path, SHAPES),
    };
    let seconds = rest[..rest.len() - 1]
        .parse::<i64>()
        .ok()
        .filter(|n| *n >= 0)
        .and_then(|n| n.checked_mul(per_unit))
        .filter(|s| *s <= RELATIVE_DAYS_MAX * 86_400);
    match seconds.and_then(|s| now.checked_sub(time::Duration::seconds(s))) {
        Some(t) => Ok(t),
        None => refuse(
            path,
            format!("a relative time is a whole number and goes back at most {RELATIVE_DAYS_MAX}d"),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn now() -> OffsetDateTime {
        OffsetDateTime::from_unix_timestamp(1_760_000_000).expect("a time")
    }

    fn traces(v: Value) -> Result<Filter, FilterError> {
        Filter::parse(QuerySource::Traces, &v, now())
    }

    /// The refusal of a filter over traces, as a reader gets it.
    fn refusal(v: Value) -> String {
        traces(v.clone()).map_or_else(|e| e.to_string(), |f| panic!("{v} was accepted: {f:?}"))
    }

    #[test]
    fn a_whole_filter_reads_into_a_typed_tree() {
        let f = traces(json!({ "and": [
            { "field": "outcome", "value": "failed" },
            { "or": [
                { "field": "metadata.tier", "op": "in", "value": ["gold", 3] },
                { "not": { "field": "duration_ms", "op": "gt", "value": 1500 } }
            ] },
            { "some_span": { "field": "tool_version", "op": "ne", "value": "2.1.0" } }
        ] }))
        .expect("a valid filter");
        let Node::And(all) = f.root() else { panic!("{f:?}") };
        assert_eq!(all.len(), 3);
        let Node::Or(any) = &all[1] else { panic!("{f:?}") };
        let Node::Is(tier) = &any[0] else { panic!("{f:?}") };
        assert_eq!(tier.field().wire(), "metadata.tier");
        assert_eq!(tier.test(), &Test::Is(vec!["gold".into(), "3".into()]));
        let Node::SomeSpan(span) = &all[2] else { panic!("{f:?}") };
        let Node::Not(version) = span.as_ref() else { panic!("`ne` is a `not`: {f:?}") };
        let Node::Is(version) = version.as_ref() else { panic!("{f:?}") };
        assert_eq!(version.field().source(), QuerySource::Spans);
    }

    #[test]
    fn a_refusal_names_the_place_and_the_way_out() {
        let r =
            refusal(json!({ "and": [{ "field": "name", "value": "a" }, { "field": "colour" }] }));
        assert!(r.starts_with("filter.and[1]: \"colour\" is not a field of traces"), "{r}");
        assert!(r.contains("metadata.<key>"), "{r}");
        for (v, says) in [
            (json!([]), "a filter is one of"),
            (json!({ "and": [], "or": [] }), "a filter is one of"),
            (json!({ "and": [] }), "at least one filter"),
            (json!({ "field": "name", "op": "like", "value": "a" }), "not an operator"),
            (json!({ "field": "name", "op": "gt", "value": "a" }), "does not apply to name"),
            (json!({ "field": "status", "value": "broken" }), "one of unset, ok, error"),
            (json!({ "field": "duration_ms", "op": "gt", "value": "slow" }), "takes a number"),
            (json!({ "field": "name", "value": "" }), "exists"),
            (json!({ "field": "name", "op": "in", "value": [] }), "list of 1 to 100"),
            (json!({ "field": "metadata", "value": "a" }), "needs a key"),
            (json!({ "field": "metadata.a\"b", "value": "a" }), "no quote"),
            (json!({ "field": "name.first", "value": "a" }), "not a field"),
            (json!({ "field": "start_time", "op": "gte", "value": "-99999999d" }), "36500d"),
            (json!({ "field": "start_time", "op": "gte", "value": "yesterday" }), "RFC 3339"),
            (json!({ "field": "user_id", "op": "contains", "value": "a" }), "digest"),
            (json!({ "field": "text", "value": "!!!" }), "at least one word"),
            (json!({ "field": "name", "value": "a\u{0}b" }), "NUL"),
        ] {
            let r = refusal(v.clone());
            assert!(r.contains(says), "{v}: {r}");
        }
        let spans = Filter::parse(
            QuerySource::Spans,
            &json!({ "some_span": { "field": "name", "value": "a" } }),
            now(),
        );
        assert!(spans.is_err(), "a span has no spans of its own");
        assert!(refusal(json!({ "in_trace": { "field": "name", "value": "a" } }))
            .contains("over spans"));
    }

    #[test]
    fn a_filter_has_a_depth_and_a_cost_it_may_not_pass() {
        let mut deep = json!({ "field": "name", "value": "a" });
        for _ in 0..=MAX_DEPTH {
            deep = json!({ "not": deep });
        }
        assert!(refusal(deep).contains("nests at most"));
        let keys = |n: usize| {
            let all: Vec<Value> = (0..n)
                .map(|i| json!({ "field": format!("metadata.k{i}"), "value": "a" }))
                .collect();
            json!({ "or": all })
        };
        assert!(traces(keys(50)).is_ok());
        assert!(refusal(keys(51)).contains("costs 204"));
        // A step's conditions weigh double, since each run asks them of every step.
        assert!(refusal(json!({ "some_span": keys(30) })).contains("costs 250"));
    }

    #[test]
    fn a_missing_value_is_asked_for_by_exists() {
        let present = traces(json!({ "field": "resource_id", "op": "exists" })).expect("valid");
        assert!(matches!(present.root(), Node::Is(c) if c.test() == &Test::Present));
        let absent = traces(json!({ "field": "resource_id", "op": "exists", "value": false }));
        assert!(matches!(absent.expect("valid").root(), Node::Not(_)));
    }

    #[test]
    fn a_metadata_value_is_compared_as_what_it_was_written_as() {
        let test = |v: Value| match traces(json!({ "field": "metadata.n", "value": v }))
            .expect("valid")
            .root()
        {
            Node::Is(c) => c.test().clone(),
            other => panic!("{other:?}"),
        };
        assert_eq!(test(json!(3)), Test::Number(Cmp::Eq, 3.0));
        assert_eq!(test(json!("3")), Test::Is(vec!["3".into()]));
        assert_eq!(test(json!(true)), Test::Is(vec!["true".into()]));
    }

    #[test]
    fn every_identifier_is_hashed_wherever_it_sits() {
        let mut f = traces(json!({ "or": [
            { "field": "user_id", "op": "not_in", "value": ["ann", "bob"] },
            { "some_span": { "field": "user_id", "value": "cy" } },
            { "field": "session_id", "value": "s" }
        ] }))
        .expect("valid");
        f.hash_identifiers(&|v| format!("#{v}"));
        let shown = format!("{f:?}");
        for hashed in ["#ann", "#bob", "#cy", "\"s\""] {
            assert!(shown.contains(hashed), "{shown}");
        }
    }

    #[test]
    fn conditions_added_in_code_join_the_ones_already_there() {
        let f = traces(json!({ "field": "name", "value": "a" }))
            .and_then(|f| f.and("status", FilterOp::Eq, &json!("ok"), now()))
            .and_then(|f| f.and_some_span(Filter::new(QuerySource::Spans)))
            .expect("valid");
        assert!(matches!(f.root(), Node::And(all) if all.len() == 3));
        assert!(Filter::new(QuerySource::Traces).is_empty());
        assert!(!f.is_empty());
        let wrong = Filter::new(QuerySource::Spans).and_some_span(Filter::new(QuerySource::Spans));
        assert!(wrong.is_err());
    }
}
