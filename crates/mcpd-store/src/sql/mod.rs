//! SQL the three backends share.
//!
//! A filter, an aggregate and a thread list are each one query with three
//! spellings. Written three times they drift, and a drift here is a wrong
//! number on one deployment and not on another. So the shape of the query is
//! written once in this module, and [`Flavour`] holds what differs: how a
//! parameter is written, how a key is read out of JSON, how a list of labels is
//! opened up. A backend runs the finished text through [`Runner`].
//!
//! Every value a caller supplied is a bound parameter, on ClickHouse too, whose
//! HTTP interface takes them as `param_p1=...` beside the statement. The only
//! names written into the text come from the tables in `mcpd_core::filter`.

use crate::Result;

pub(crate) mod aggregate;
pub(crate) mod filter;
pub(crate) mod threads;

/// Which spelling to write.
#[derive(Debug, Clone)]
pub(crate) enum Flavour {
    /// The embedded store.
    Sqlite,
    /// Postgres.
    Postgres,
    /// ClickHouse, with the database its tables are in.
    ClickHouse(String),
}

/// One bound value.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Bind {
    /// Text.
    Text(String),
    /// A whole number, which every timestamp here is.
    Int(i64),
    /// A decimal.
    Num(f64),
}

/// A statement being written: its flavour and the parameters bound so far.
#[derive(Debug)]
pub(crate) struct Sql {
    pub(crate) flavour: Flavour,
    first: usize,
    pub(crate) binds: Vec<Bind>,
}

impl Sql {
    /// Start a statement, or a clause of one that has `taken` parameters
    /// before it.
    pub(crate) const fn new(flavour: Flavour, taken: usize) -> Self {
        Self { flavour, first: taken, binds: Vec::new() }
    }

    fn bind(&mut self, v: Bind) -> String {
        let (pg, ch) = match v {
            Bind::Text(_) => ("text", "String"),
            Bind::Int(_) => ("bigint", "Int64"),
            Bind::Num(_) => ("double precision", "Float64"),
        };
        self.binds.push(v);
        let n = self.first + self.binds.len();
        match self.flavour {
            Flavour::Sqlite => format!("?{n}"),
            Flavour::Postgres => format!("${n}::{pg}"),
            Flavour::ClickHouse(_) => format!("{{p{n}:{ch}}}"),
        }
    }

    pub(crate) fn text(&mut self, v: impl Into<String>) -> String {
        self.bind(Bind::Text(v.into()))
    }

    pub(crate) fn int(&mut self, v: i64) -> String {
        self.bind(Bind::Int(v))
    }

    pub(crate) fn num(&mut self, v: f64) -> String {
        self.bind(Bind::Num(v))
    }

    /// `expr IN (...)`, or `=` for one value.
    pub(crate) fn one_of(&mut self, expr: &str, values: &[String]) -> String {
        let bound: Vec<String> = values.iter().map(|v| self.text(v)).collect();
        match bound.as_slice() {
            [] => "1 = 0".to_owned(),
            [one] => format!("{expr} = {one}"),
            many => format!("{expr} IN ({})", many.join(", ")),
        }
    }

    /// An instant, in the form the time columns are compared in.
    pub(crate) fn instant(&mut self, nanos: i64) -> String {
        let p = self.int(nanos);
        match self.flavour {
            Flavour::ClickHouse(_) => format!("fromUnixTimestamp64Nano({p}, 'UTC')"),
            _ => p,
        }
    }

    /// A table as a `FROM` item called `alias`. ClickHouse holds more than one
    /// row per key until it merges them, and `FINAL` reads the newest.
    pub(crate) fn from(&self, table: &str, alias: &str) -> String {
        match &self.flavour {
            Flavour::ClickHouse(db) => {
                let fold = if crate::is_replacing(table) { " FINAL" } else { "" };
                format!("{db}.{table} AS {alias}{fold}")
            }
            _ => format!("{table} AS {alias}"),
        }
    }

    /// `expr` as a double, which is the one type a measure comes back in.
    pub(crate) fn double(&self, expr: &str) -> String {
        match self.flavour {
            Flavour::Sqlite => format!("CAST({expr} AS REAL)"),
            Flavour::Postgres => format!("({expr})::double precision"),
            Flavour::ClickHouse(_) => format!("toFloat64({expr})"),
        }
    }
}

/// One value of a result row.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Cell {
    /// Nothing.
    Null,
    /// Text.
    Text(String),
    /// A whole number.
    Int(i64),
    /// A decimal.
    Num(f64),
}

impl Cell {
    /// The text, with the empty string and a null both read as absent.
    pub(crate) fn into_text(self) -> Option<String> {
        match self {
            Self::Text(s) if !s.is_empty() => Some(s),
            _ => None,
        }
    }

    pub(crate) fn int(&self) -> i64 {
        match self {
            Self::Int(n) => *n,
            Self::Num(n) => *n as i64,
            Self::Null | Self::Text(_) => 0,
        }
    }

    pub(crate) fn num(&self) -> Option<f64> {
        match self {
            Self::Int(n) => Some(*n as f64),
            Self::Num(n) if n.is_finite() => Some(*n),
            _ => None,
        }
    }
}

/// The type of one result column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Column {
    /// Text.
    Text,
    /// A whole number.
    Int,
    /// A decimal.
    Num,
}

/// How long one of these queries may run before the backend is told to stop.
///
/// The filter's cost limit bounds what is asked per row. This bounds the rest:
/// how many rows there are. A request is answered with a 400 that says to
/// narrow the window, and the daemon's other readers get their turn.
pub(crate) const DEADLINE: std::time::Duration = std::time::Duration::from_secs(20);

/// The refusal for a query that passed [`DEADLINE`].
pub(crate) fn too_slow() -> crate::Error {
    crate::Error::InvalidQuery(format!(
        "this query ran for {} seconds and was stopped; narrow its time window, or remove \
         conditions on metadata and text",
        DEADLINE.as_secs()
    ))
}

/// What runs a finished statement.
#[async_trait::async_trait]
pub(crate) trait Runner: Sync {
    /// Which spelling this backend reads.
    fn flavour(&self) -> Flavour;

    /// Run a `SELECT` whose columns have these types.
    async fn rows(
        &self,
        sql: String,
        binds: Vec<Bind>,
        columns: Vec<Column>,
    ) -> Result<Vec<Vec<Cell>>>;
}

/// Turn a user's search words into an FTS5 query.
///
/// User input goes nowhere near FTS5 syntax: a stray quote or `NEAR` would
/// otherwise be a syntax error rather than a search. Each word is quoted and
/// the terms are ANDed, which is what a person typing two words expects.
pub(crate) fn fts_query(raw: &str) -> Option<String> {
    let terms: Vec<String> = raw
        .split_whitespace()
        .map(|w| w.replace('"', ""))
        .filter(|w| !w.is_empty())
        .map(|w| format!("\"{w}\""))
        .collect();
    (!terms.is_empty()).then(|| terms.join(" AND "))
}

/// A JSON text column on Postgres, as a document whose keys can be read.
///
/// Model output holds an escaped NUL now and then, and Postgres refuses to read
/// any key out of a document with one in it, so a single row failed every query
/// that looked at the column. The escape is read as the replacement character
/// instead. The stored text is untouched.
pub(crate) fn pg_json(column: &str) -> String {
    format!(r"replace({column}, '\u0000', '\ufffd')::json")
}

/// The value of a correlation column that every span naming one agrees on.
///
/// A run takes its context from its root. A gateway or a workflow engine names
/// the session on the model call only, so its root has none, and the turns of
/// one conversation would not group. Steps that disagree say nothing about the
/// run as a whole, so it stays without one.
pub(crate) fn agreed(column: &str) -> String {
    format!("CASE WHEN MIN({column}) = MAX({column}) THEN MIN({column}) END AS {column}")
}
