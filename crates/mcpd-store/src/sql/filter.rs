//! A [`Filter`] as a `WHERE` clause.

use super::{fts_query, pg_json, Flavour, Sql};
use crate::Projects;
use mcpd_core::filter::{Cmp, Condition, Field, FieldKind, Filter, Node, Test};
use mcpd_core::QuerySource;

/// The table a signal is stored in.
pub(crate) const fn table(source: QuerySource) -> &'static str {
    match source {
        QuerySource::Traces => "traces",
        QuerySource::Spans => "spans",
        QuerySource::Scores => "scores",
        QuerySource::Feedback => "feedback",
        QuerySource::Metrics => "metrics",
    }
}

/// The stored name of a field that is not stored under its own.
fn column(field: &Field) -> &'static str {
    match field.name() {
        "duration_ms" => "duration_ns",
        "time_to_first_token_ms" => "ttft_ms",
        "cost" => "total_cost",
        "tag" => "tags",
        name => name,
    }
}

impl Sql {
    /// `project` is one of the projects the caller may read. Every query
    /// starts here.
    pub(crate) fn scope(&mut self, projects: &Projects, alias: &str) -> String {
        self.one_of(&format!("{alias}.project"), projects.names())
    }

    /// The whole filter, over a table called `alias`. True for an empty one.
    pub(crate) fn filter(&mut self, filter: &Filter, projects: &Projects, alias: &str) -> String {
        self.node(filter.root(), projects, alias)
    }

    fn node(&mut self, node: &Node, projects: &Projects, alias: &str) -> String {
        let mut join = |all: &[Node], with: &str| {
            let parts: Vec<String> = all.iter().map(|n| self.node(n, projects, alias)).collect();
            format!("({})", parts.join(with))
        };
        match node {
            Node::And(all) if all.is_empty() => "1 = 1".to_owned(),
            Node::And(all) => join(all, " AND "),
            Node::Or(any) => join(any, " OR "),
            // A condition on a missing value is false, so its opposite is true.
            // In SQL both are unknown, which `COALESCE` settles.
            Node::Not(inner) => {
                format!("NOT COALESCE({}, FALSE)", self.node(inner, projects, alias))
            }
            Node::SomeSpan(inner) => {
                self.some_span(alias, projects, |sql| sql.node(inner, projects, "s"))
            }
            Node::InTrace(inner) => self.same_trace("traces", "run", alias, projects, |sql| {
                sql.node(inner, projects, "run")
            }),
            Node::Is(c) => self.condition(c, projects, alias),
        }
    }

    /// The run `alias` holds a step that satisfies `inner`, over spans called
    /// `s`.
    fn some_span(
        &mut self,
        alias: &str,
        projects: &Projects,
        inner: impl FnOnce(&mut Self) -> String,
    ) -> String {
        self.same_trace("spans", "s", alias, projects, inner)
    }

    /// `table`, called `other`, holds a row of the trace `alias` is in that
    /// satisfies `inner`.
    ///
    /// ClickHouse has no correlated subquery, so there the matching traces are
    /// listed and the row is looked up among them.
    fn same_trace(
        &mut self,
        table: &str,
        other: &str,
        alias: &str,
        projects: &Projects,
        inner: impl FnOnce(&mut Self) -> String,
    ) -> String {
        let from = self.from(table, other);
        if matches!(self.flavour, Flavour::ClickHouse(_)) {
            let scope = self.scope(projects, other);
            let inner = inner(self);
            format!(
                "({alias}.project, {alias}.trace_id) IN \
                 (SELECT {other}.project, {other}.trace_id FROM {from} WHERE {scope} AND {inner})"
            )
        } else {
            let inner = inner(self);
            format!(
                "EXISTS (SELECT 1 FROM {from} WHERE {other}.project = {alias}.project \
                 AND {other}.trace_id = {alias}.trace_id AND {inner})"
            )
        }
    }

    fn condition(&mut self, c: &Condition, projects: &Projects, alias: &str) -> String {
        let field = c.field();
        match c.test() {
            Test::Is(values) => {
                let expr = self.text_of(field, alias);
                self.one_of(&expr, values)
            }
            Test::Contains(v) => {
                let (expr, p) = (self.text_of(field, alias), self.text(v));
                match self.flavour {
                    Flavour::Sqlite => format!("instr({expr}, {p}) > 0"),
                    Flavour::Postgres => format!("strpos({expr}, {p}) > 0"),
                    Flavour::ClickHouse(_) => format!("position({expr}, {p}) > 0"),
                }
            }
            Test::StartsWith(v) => {
                let (expr, p) = (self.text_of(field, alias), self.text(v));
                match self.flavour {
                    Flavour::Sqlite => format!("substr({expr}, 1, length({p})) = {p}"),
                    Flavour::Postgres => format!("starts_with({expr}, {p})"),
                    Flavour::ClickHouse(_) => format!("startsWith({expr}, {p})"),
                }
            }
            Test::Number(cmp, v) => {
                let (expr, scale) = self.stored_number(field, alias);
                let p = self.num(v * scale);
                format!("{expr} {} {p}", operator(*cmp))
            }
            Test::NumberIn(values) => {
                let (expr, scale) = self.stored_number(field, alias);
                let bound: Vec<String> = values.iter().map(|v| self.num(v * scale)).collect();
                format!("{expr} IN ({})", bound.join(", "))
            }
            Test::At(cmp, at) => {
                let p = self.instant(crate::nanos_of(*at));
                format!("{alias}.{} {} {p}", column(field), operator(*cmp))
            }
            Test::Flag(on) => {
                let value = match (&self.flavour, on) {
                    (Flavour::Postgres, true) => "TRUE",
                    (Flavour::Postgres, false) => "FALSE",
                    (_, true) => "1",
                    (_, false) => "0",
                };
                format!("{alias}.{} = {value}", column(field))
            }
            Test::Tagged(values) => match self.flavour {
                Flavour::Sqlite => {
                    let is = self.one_of("je.value", values);
                    format!("EXISTS (SELECT 1 FROM json_each({alias}.tags) AS je WHERE {is})")
                }
                Flavour::Postgres => {
                    let is = self.one_of("je.value", values);
                    format!(
                        "EXISTS (SELECT 1 FROM json_array_elements_text({}) AS je(value) \
                         WHERE {is})",
                        pg_json(&format!("{alias}.tags"))
                    )
                }
                Flavour::ClickHouse(_) => {
                    let bound: Vec<String> = values.iter().map(|v| self.text(v)).collect();
                    format!("hasAny({alias}.tags, [{}])", bound.join(", "))
                }
            },
            Test::Words(words) => self.words(field.source(), words, projects, alias),
            Test::Present => self.present(field, alias),
        }
    }

    fn words(
        &mut self,
        source: QuerySource,
        words: &str,
        projects: &Projects,
        alias: &str,
    ) -> String {
        match self.flavour {
            Flavour::Sqlite => {
                // `Test::Words` holds at least one letter or digit, so there is
                // always a term to search for.
                let p = self.text(fts_query(words).unwrap_or_default());
                let scope = self.one_of("project", projects.names());
                let key = |a: &str| match source {
                    QuerySource::Spans => format!("{a}project, {a}trace_id, {a}span_id"),
                    _ => format!("{a}project, {a}trace_id"),
                };
                format!(
                    "({}) IN (SELECT {} FROM spans_fts WHERE spans_fts MATCH {p} AND {scope})",
                    key(&format!("{alias}.")),
                    key("")
                )
            }
            Flavour::Postgres => {
                let search = |sql: &mut Self, a: &str| {
                    format!("{a}.search @@ plainto_tsquery('simple', {})", sql.text(words))
                };
                match source {
                    QuerySource::Spans => search(self, alias),
                    _ => self.some_span(alias, projects, |sql| search(sql, "s")),
                }
            }
            Flavour::ClickHouse(_) => {
                let search = |sql: &mut Self, a: &str| {
                    let terms: Vec<String> =
                        words.split_whitespace().map(|w| sql.word(w, a)).collect();
                    format!("({})", terms.join(" AND "))
                };
                match source {
                    QuerySource::Spans => search(self, alias),
                    _ => self.some_span(alias, projects, |sql| search(sql, "s")),
                }
            }
        }
    }

    /// One search term against the name and the payloads, on ClickHouse. The
    /// rule is `text_match` in that backend, which explains it.
    fn word(&mut self, term: &str, alias: &str) -> String {
        let p = self.text(term);
        let one = |column: &str| {
            if term.chars().all(char::is_alphanumeric) {
                format!("hasToken(lowerUTF8({alias}.{column}), lowerUTF8({p}))")
            } else {
                format!("positionCaseInsensitiveUTF8({alias}.{column}, {p}) > 0")
            }
        };
        format!("({} OR {} OR {})", one("input"), one("output"), one("name"))
    }

    /// Whether the field has a value.
    fn present(&mut self, field: &Field, alias: &str) -> String {
        let col = format!("{alias}.{}", column(field));
        match (field.kind(), &self.flavour) {
            (FieldKind::Json, _) => {
                let kind = self.json_kind(field, alias);
                match self.flavour {
                    Flavour::ClickHouse(_) => format!("{kind} != 'Null'"),
                    _ => format!("{kind} <> 'null'"),
                }
            }
            (FieldKind::Tags, Flavour::ClickHouse(_)) => format!("notEmpty({col})"),
            (FieldKind::Tags, _) => format!("{col} IS NOT NULL"),
            (FieldKind::Number, _) => format!("{} IS NOT NULL", self.stored_number(field, alias).0),
            (FieldKind::Time | FieldKind::Flag | FieldKind::Words, _) => "1 = 1".to_owned(),
            // An empty text is no value, on every backend, because ClickHouse
            // writes an absent one that way.
            (FieldKind::Text | FieldKind::Hashed | FieldKind::Choice(_), _) => {
                format!("{} <> ''", self.text_of(field, alias))
            }
        }
    }

    /// The field as text. Null, or on ClickHouse empty, when it has no value.
    pub(crate) fn text_of(&mut self, field: &Field, alias: &str) -> String {
        let col = format!("{alias}.{}", column(field));
        match field.kind() {
            FieldKind::Json => self.json_text(field, alias),
            FieldKind::Flag => match self.flavour {
                Flavour::Postgres => format!("({col})::text"),
                _ => format!("CASE WHEN {col} = 1 THEN 'true' ELSE 'false' END"),
            },
            // Feedback stores what was given as JSON, so `"up"` is unquoted
            // here and `4` and `true` are read as they are written.
            _ if field.source() == QuerySource::Feedback && field.name() == "value" => {
                match self.flavour {
                    Flavour::Sqlite => format!(
                        "CASE json_type({col}) WHEN 'true' THEN 'true' WHEN 'false' THEN 'false' \
                         ELSE CAST(json_extract({col}, '$') AS TEXT) END"
                    ),
                    Flavour::Postgres => format!("({} #>> '{{}}')", pg_json(&col)),
                    Flavour::ClickHouse(_) => {
                        format!("if(JSONType({col}) = 'String', JSONExtractString({col}), {col})")
                    }
                }
            }
            _ => col,
        }
    }

    /// The field as a number in the unit it is stored in, and how many of
    /// those make one of the unit it is asked in.
    fn stored_number(&mut self, field: &Field, alias: &str) -> (String, f64) {
        let col = format!("{alias}.{}", column(field));
        let expr = match (field.source(), field.name()) {
            (_, "duration_ms") => return (col, 1_000_000.0),
            (QuerySource::Traces, "total_tokens") => {
                format!("({alias}.input_tokens + {alias}.output_tokens)")
            }
            // A step that reported neither has no total, rather than a zero.
            (QuerySource::Spans, "total_tokens") => format!(
                "CASE WHEN {alias}.input_tokens IS NULL AND {alias}.output_tokens IS NULL \
                 THEN NULL ELSE COALESCE({alias}.input_tokens, 0) + \
                 COALESCE({alias}.output_tokens, 0) END"
            ),
            (QuerySource::Feedback, "rating") => {
                let col = format!("{alias}.value");
                match self.flavour {
                    Flavour::Sqlite => format!(
                        "CASE WHEN json_type({col}) IN ('integer','real') \
                         THEN json_extract({col}, '$') END"
                    ),
                    Flavour::Postgres => format!(
                        "CASE WHEN json_typeof({}) = 'number' THEN ({col})::double precision END",
                        pg_json(&col)
                    ),
                    Flavour::ClickHouse(_) => format!("toFloat64OrNull({col})"),
                }
            }
            _ if field.kind() == FieldKind::Json => self.json_number(field, alias),
            _ => col,
        };
        (format!("({expr})"), 1.0)
    }

    /// The field as a number in the unit it is asked in.
    pub(crate) fn number_of(&mut self, field: &Field, alias: &str) -> String {
        match self.stored_number(field, alias) {
            (expr, scale) if (scale - 1.0).abs() < f64::EPSILON => expr,
            (expr, scale) => format!("({} / {scale:.1})", self.double(&expr)),
        }
    }

    /// The key of a JSON field as a parameter, in the form its reader takes.
    fn json_key(&mut self, field: &Field) -> String {
        let key = field.key().unwrap_or_default();
        match self.flavour {
            Flavour::Sqlite => self.text(format!("$.\"{key}\"")),
            _ => self.text(key),
        }
    }

    /// What kind of JSON value the key holds.
    fn json_kind(&mut self, field: &Field, alias: &str) -> String {
        let (col, key) = (format!("{alias}.{}", column(field)), self.json_key(field));
        match self.flavour {
            Flavour::Sqlite => format!("json_type({col}, {key})"),
            Flavour::Postgres => format!("json_typeof({} -> {key})", pg_json(&col)),
            Flavour::ClickHouse(_) => format!("toString(JSONType({col}, {key}))"),
        }
    }

    /// The key's value as text: a string without its quotes, and a number or a
    /// boolean as it is written.
    fn json_text(&mut self, field: &Field, alias: &str) -> String {
        let col = format!("{alias}.{}", column(field));
        let key = self.json_key(field);
        match self.flavour {
            // SQLite reads JSON booleans as 1 and 0.
            Flavour::Sqlite => format!(
                "CASE json_type({col}, {key}) WHEN 'true' THEN 'true' WHEN 'false' THEN 'false' \
                 ELSE CAST(json_extract({col}, {key}) AS TEXT) END"
            ),
            Flavour::Postgres => format!("({} ->> {key})", pg_json(&col)),
            Flavour::ClickHouse(_) => format!(
                "multiIf(JSONType({col}, {key}) = 'String', JSONExtractString({col}, {key}), \
                 JSONType({col}, {key}) = 'Null', '', JSONExtractRaw({col}, {key}))"
            ),
        }
    }

    /// The key's value when it is a number, and null when it is anything else.
    fn json_number(&mut self, field: &Field, alias: &str) -> String {
        let col = format!("{alias}.{}", column(field));
        let key = self.json_key(field);
        match self.flavour {
            Flavour::Sqlite => format!(
                "CASE WHEN json_type({col}, {key}) IN ('integer','real') \
                 THEN json_extract({col}, {key}) END"
            ),
            Flavour::Postgres => format!(
                "CASE WHEN json_typeof({doc} -> {key}) = 'number' \
                 THEN ({doc} ->> {key})::double precision END",
                doc = pg_json(&col)
            ),
            Flavour::ClickHouse(_) => format!(
                "if(JSONType({col}, {key}) IN ('Int64','UInt64','Double'), \
                 toNullable(JSONExtractFloat({col}, {key})), NULL)"
            ),
        }
    }
}

const fn operator(cmp: Cmp) -> &'static str {
    match cmp {
        Cmp::Eq => "=",
        Cmp::Gt => ">",
        Cmp::Gte => ">=",
        Cmp::Lt => "<",
        Cmp::Lte => "<=",
    }
}
