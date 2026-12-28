//! Numbers over a window: totals, breakdowns and series, of any signal.

use super::filter::table;
use super::{pg_json, Cell, Column, Flavour, Runner, Sql};
use crate::{Error, Order, Projects, Result};
use mcpd_core::filter::{time_field, Field, FieldKind, Filter};
use mcpd_core::QuerySource;
use std::collections::HashMap;
use time::{Duration, OffsetDateTime};

/// How to fold the numbers a group holds into one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Fold {
    /// Add them up. Nothing adds up to zero.
    Sum,
    /// Arithmetic mean.
    Mean,
    /// Smallest.
    Min,
    /// Largest.
    Max,
    /// The value this fraction of them are at or under, between 0 and 1. The
    /// two values either side are interpolated, on every backend.
    Quantile(f64),
}

/// What one measure counts or folds.
#[derive(Debug, Clone, PartialEq)]
pub enum Counted {
    /// How many rows.
    Rows,
    /// What fraction of the rows this filter matches, 0 to 1.
    Share(Filter),
    /// How many different values this field takes.
    Distinct(Field),
    /// A number field, folded.
    Number(Fold, Field),
}

/// One number to report for each group and each bucket.
#[derive(Debug, Clone, PartialEq)]
pub struct Measure {
    /// What the answer calls it. Unique within a query.
    pub name: String,
    /// What it counts.
    pub of: Counted,
    /// Count only the rows this matches. The group and the window stay as they
    /// are, so one query answers "calls" and "failed calls" side by side.
    pub only: Option<Filter>,
}

/// A question about a window of one signal.
#[derive(Debug, Clone, PartialEq)]
pub struct AggregateQuery {
    /// The projects to read.
    pub projects: Projects,
    /// Which signal.
    pub source: QuerySource,
    /// Only the rows this matches.
    pub filter: Option<Filter>,
    /// Window start, inclusive.
    pub from: OffsetDateTime,
    /// Window end, exclusive.
    pub to: OffsetDateTime,
    /// What to report. Never empty.
    pub measures: Vec<Measure>,
    /// Split the numbers by these. A run with two tags counts in both groups.
    pub group_by: Vec<Field>,
    /// Report a series as well, one point per this many seconds.
    pub bucket_seconds: Option<u32>,
    /// The measure to rank groups by, and the direction.
    pub rank: (usize, Order),
    /// How many groups to return.
    pub limit: u32,
    /// Report the same numbers for the window of the same length before this
    /// one.
    pub compare: bool,
}

/// One group's numbers, or one group's numbers in one bucket.
#[derive(Debug, Clone, PartialEq)]
pub struct AggregateRow {
    /// The bucket's start, on a point of a series.
    pub timestamp: Option<OffsetDateTime>,
    /// The group's values, in the order asked. `None` is "no value".
    pub group: Vec<Option<String>>,
    /// One number per measure. `None` when there was nothing to fold.
    pub values: Vec<Option<f64>>,
    /// The same numbers one window earlier, when asked for.
    pub previous: Option<Vec<Option<f64>>>,
}

/// The answer to an [`AggregateQuery`].
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Aggregates {
    /// One row per group, ranked. One row in all when nothing is grouped.
    pub groups: Vec<AggregateRow>,
    /// The series of those groups, oldest first, when a bucket was asked for. A
    /// bucket that holds nothing has no row.
    pub series: Vec<AggregateRow>,
    /// Whether there were more groups than the limit.
    pub truncated: bool,
}

/// The separator between the parts of a group's key. A unit separator, which is
/// not something a name or a label holds.
const SEPARATOR: &str = "\u{1f}";

/// The aliases the main table and the opened-up tag list go by.
const ROW: &str = "r";
const TAG: &str = "tg";

/// Answer `q` on one backend.
pub(crate) async fn run(on: &dyn Runner, q: &AggregateQuery) -> Result<Aggregates> {
    if q.measures.is_empty() || q.rank.0 >= q.measures.len() {
        return Err(Error::InvalidQuery("an aggregate needs a measure to report".to_owned()));
    }
    let span = q.to - q.from;
    if span <= Duration::ZERO {
        return Err(Error::InvalidQuery(
            "the end of the window must be after its start".to_owned(),
        ));
    }
    let limit = q.limit.max(1);
    let mut found = totals(on, q, (q.from, q.to), None, limit + 1).await?;
    let truncated = found.len() > limit as usize;
    found.truncate(limit as usize);

    // Every later read is of the groups just ranked, and names them.
    let keys: Option<Vec<String>> =
        (!q.group_by.is_empty()).then(|| found.iter().map(|r| key_of(&r.group)).collect());
    let nothing = keys.as_ref().is_some_and(Vec::is_empty);

    if q.compare && !nothing {
        let earlier = totals(on, q, (q.from - span, q.from), keys.as_deref(), limit).await?;
        let by: HashMap<String, Vec<Option<f64>>> =
            earlier.into_iter().map(|r| (key_of(&r.group), r.values)).collect();
        for row in &mut found {
            row.previous = Some(by.get(&key_of(&row.group)).cloned().unwrap_or_else(|| nil(q)));
        }
    }

    let mut series = Vec::new();
    if let Some(width) = q.bucket_seconds.filter(|b| *b > 0 && !nothing) {
        series = points(on, q, (q.from, q.to), keys.as_deref(), width).await?;
        if q.compare {
            // Shifted by whole buckets, so each earlier point has the same
            // place in its window as the point it is drawn under.
            let earlier = points(on, q, (q.from - span, q.from), keys.as_deref(), width).await?;
            let mut by: HashMap<(i64, String), Vec<Option<f64>>> =
                earlier.into_iter().map(|(i, r)| ((i, key_of(&r.group)), r.values)).collect();
            for (i, row) in &mut series {
                let held = by.remove(&(*i, key_of(&row.group)));
                row.previous = Some(held.unwrap_or_else(|| nil(q)));
            }
            // A bucket that is empty now and was not then is still a point.
            for ((i, key), values) in by {
                let group = if q.group_by.is_empty() {
                    Vec::new()
                } else {
                    key.split(SEPARATOR).map(some).collect()
                };
                let timestamp = Some(start_of(q.from, width, i));
                series.push((
                    i,
                    AggregateRow { timestamp, group, values: nil(q), previous: Some(values) },
                ));
            }
            series.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.group.cmp(&b.1.group)));
        }
    }
    Ok(Aggregates {
        groups: found,
        series: series.into_iter().map(|(_, r)| r).collect(),
        truncated,
    })
}

/// What each measure reports over no rows: a count is zero, a mean is nothing.
fn nil(q: &AggregateQuery) -> Vec<Option<f64>> {
    q.measures
        .iter()
        .map(|m| match m.of {
            Counted::Rows | Counted::Distinct(_) | Counted::Number(Fold::Sum, _) => Some(0.0),
            Counted::Share(_) | Counted::Number(..) => None,
        })
        .collect()
}

fn some(part: &str) -> Option<String> {
    (!part.is_empty()).then(|| part.to_owned())
}

fn key_of(group: &[Option<String>]) -> String {
    group.iter().map(|p| p.as_deref().unwrap_or_default()).collect::<Vec<_>>().join(SEPARATOR)
}

/// Where the bucket holding `at` starts, counted from the epoch, so an hour's
/// bucket starts on the hour whatever the window starts on.
fn floor_to(at: OffsetDateTime, width: u32) -> i64 {
    let width = i64::from(width) * 1_000_000_000;
    crate::nanos_of(at).div_euclid(width) * width
}

/// When the `i`th bucket of a window from `from` starts.
fn start_of(from: OffsetDateTime, width: u32, i: i64) -> OffsetDateTime {
    let nanos = floor_to(from, width).saturating_add(i * i64::from(width) * 1_000_000_000);
    OffsetDateTime::from_unix_timestamp_nanos(i128::from(nanos))
        .unwrap_or(OffsetDateTime::UNIX_EPOCH)
}

/// The parts of a statement every read here shares.
struct Shape {
    sql: Sql,
    keys: Vec<String>,
    measures: Vec<String>,
    from: String,
    conditions: String,
}

fn shape(
    flavour: Flavour,
    q: &AggregateQuery,
    window: (OffsetDateTime, OffsetDateTime),
    only: Option<&[String]>,
) -> Shape {
    let mut sql = Sql::new(flavour, 0);
    let keys: Vec<String> = q.group_by.iter().map(|f| key_expr(&mut sql, f)).collect();
    let measures = q.measures.iter().map(|m| measure(&mut sql, m, &q.projects)).collect();

    let mut from = sql.from(table(q.source), ROW);
    if q.group_by.iter().any(|f| f.kind() == FieldKind::Tags) {
        from.push_str(&match sql.flavour {
            Flavour::Sqlite => format!(" LEFT JOIN json_each({ROW}.tags) AS {TAG}"),
            Flavour::Postgres => format!(
                " LEFT JOIN LATERAL json_array_elements_text({}) AS {TAG}(value) ON TRUE",
                pg_json(&format!("{ROW}.tags"))
            ),
            Flavour::ClickHouse(_) => format!(" LEFT ARRAY JOIN {ROW}.tags AS {TAG}"),
        });
    }

    let at = time_field(q.source);
    let mut all = vec![sql.scope(&q.projects, ROW)];
    let start = sql.instant(crate::nanos_of(window.0));
    all.push(format!("{ROW}.{at} >= {start}"));
    let end = sql.instant(crate::nanos_of(window.1));
    all.push(format!("{ROW}.{at} < {end}"));
    if let Some(f) = q.filter.as_ref().filter(|f| !f.is_empty()) {
        all.push(sql.filter(f, &q.projects, ROW));
    }
    if let Some(only) = only {
        let separator = match sql.flavour {
            Flavour::Postgres => " || chr(31) || ",
            _ => " || char(31) || ",
        };
        all.push(sql.one_of(&format!("({})", keys.join(separator)), only));
    }
    Shape { sql, keys, measures, from, conditions: all.join(" AND ") }
}

/// A group's part as text that is never null, with the empty string for none.
fn key_expr(sql: &mut Sql, field: &Field) -> String {
    let expr = match (field.kind(), &sql.flavour) {
        (FieldKind::Tags, Flavour::ClickHouse(_)) => TAG.to_owned(),
        (FieldKind::Tags, _) => format!("{TAG}.value"),
        _ => sql.text_of(field, ROW),
    };
    match sql.flavour {
        // A LowCardinality column joined to a plain one is refused in places a
        // plain one is not.
        Flavour::ClickHouse(_) => format!("toString({expr})"),
        _ => format!("COALESCE({expr}, '')"),
    }
}

fn measure(sql: &mut Sql, m: &Measure, projects: &Projects) -> String {
    let only = m.only.as_ref().filter(|f| !f.is_empty()).map(|f| sql.filter(f, projects, ROW));
    // A row the condition leaves out contributes a null, which every aggregate
    // here passes over.
    let kept = |expr: String| match &only {
        Some(c) => format!("CASE WHEN {c} THEN {expr} END"),
        None => expr,
    };
    let expr = match &m.of {
        Counted::Rows => match &only {
            Some(c) => format!("COALESCE(SUM(CASE WHEN {c} THEN 1 ELSE 0 END), 0)"),
            None => "COUNT(*)".to_owned(),
        },
        Counted::Share(filter) => {
            let part = sql.filter(filter, projects, ROW);
            let part = kept(format!("(CASE WHEN {part} THEN 1.0 ELSE 0.0 END)"));
            format!("AVG({})", nullable(sql, &part))
        }
        Counted::Distinct(field) => {
            let text = match field.kind() {
                FieldKind::Number => sql.number_of(field, ROW),
                _ => format!("NULLIF({}, '')", sql.text_of(field, ROW)),
            };
            format!("COUNT(DISTINCT {})", kept(text))
        }
        Counted::Number(fold, field) => {
            let number = sql.number_of(field, ROW);
            let number = kept(sql.double(&number));
            let number = nullable(sql, &number);
            match fold {
                Fold::Sum => format!("COALESCE(SUM({number}), 0)"),
                Fold::Mean => format!("AVG({number})"),
                Fold::Min => format!("MIN({number})"),
                Fold::Max => format!("MAX({number})"),
                Fold::Quantile(p) => match sql.flavour {
                    Flavour::Sqlite => format!("mcpd_quantile({number}, {p:?})"),
                    Flavour::Postgres => {
                        format!("percentile_cont({p:?}) WITHIN GROUP (ORDER BY {number})")
                    }
                    Flavour::ClickHouse(_) => format!("quantileExactInclusive({p:?})({number})"),
                },
            }
        }
    };
    sql.double(&expr)
}

/// On ClickHouse an aggregate over no rows of a plain column answers the type's
/// zero, or not a number. Over a nullable one it answers null, as the other two
/// do.
fn nullable(sql: &Sql, expr: &str) -> String {
    match sql.flavour {
        Flavour::ClickHouse(_) => format!("toNullable({expr})"),
        _ => expr.to_owned(),
    }
}

async fn totals(
    on: &dyn Runner,
    q: &AggregateQuery,
    window: (OffsetDateTime, OffsetDateTime),
    only: Option<&[String]>,
    limit: u32,
) -> Result<Vec<AggregateRow>> {
    let s = shape(on.flavour(), q, window, only);
    let n = s.keys.len();
    let select: Vec<String> = s.keys.iter().chain(&s.measures).cloned().collect();
    let mut text = format!("SELECT {} FROM {} WHERE {}", select.join(", "), s.from, s.conditions);
    if n > 0 {
        let positions: Vec<String> = (1..=n).map(|i| i.to_string()).collect();
        let dir = if q.rank.1 == Order::Asc { "ASC" } else { "DESC" };
        text.push_str(&format!(
            " GROUP BY {positions} ORDER BY {} {dir} NULLS LAST, {positions} LIMIT {limit}",
            n + 1 + q.rank.0,
            positions = positions.join(", "),
        ));
    }
    let mut columns = vec![Column::Text; n];
    columns.resize(n + s.measures.len(), Column::Num);
    Ok(on
        .rows(text, s.sql.binds, columns)
        .await?
        .into_iter()
        .map(|row| read(row.into_iter(), n, None))
        .collect())
}

/// The most points one series returns. The boundary keeps the buckets times the
/// groups under it, and this is the store's own bound.
const MAX_POINTS: u32 = 20_000;

/// The points of the groups in `only`, each with its bucket's place in the
/// window.
async fn points(
    on: &dyn Runner,
    q: &AggregateQuery,
    window: (OffsetDateTime, OffsetDateTime),
    only: Option<&[String]>,
    width: u32,
) -> Result<Vec<(i64, AggregateRow)>> {
    let s = shape(on.flavour(), q, window, only);
    let n = s.keys.len();
    // The earlier window is cut from the same origin less the window's length,
    // which need not be a whole number of buckets.
    let origin = floor_to(q.from, width) - (crate::nanos_of(q.from) - crate::nanos_of(window.0));
    let nanos = i64::from(width) * 1_000_000_000;
    let at = format!("{ROW}.{}", time_field(q.source));
    let bucket = match s.sql.flavour {
        Flavour::ClickHouse(_) => {
            format!("intDiv(toUnixTimestamp64Nano({at}) - ({origin}), {nanos})")
        }
        _ => format!("({at} - ({origin})) / {nanos}"),
    };
    let select: Vec<String> =
        std::iter::once(bucket).chain(s.keys.iter().cloned()).chain(s.measures.clone()).collect();
    let positions: Vec<String> = (1..=n + 1).map(|i| i.to_string()).collect();
    let text = format!(
        "SELECT {} FROM {} WHERE {} GROUP BY {p} ORDER BY {p} LIMIT {MAX_POINTS}",
        select.join(", "),
        s.from,
        s.conditions,
        p = positions.join(", "),
    );
    let mut columns = vec![Column::Int];
    columns.resize(1 + n, Column::Text);
    columns.resize(1 + n + s.measures.len(), Column::Num);
    Ok(on
        .rows(text, s.sql.binds, columns)
        .await?
        .into_iter()
        .map(|row| {
            let mut cells = row.into_iter();
            let i = cells.next().map_or(0, |c| c.int());
            (i, read(cells, n, Some(start_of(q.from, width, i))))
        })
        .collect())
}

fn read(
    mut cells: impl Iterator<Item = Cell>,
    keys: usize,
    timestamp: Option<OffsetDateTime>,
) -> AggregateRow {
    let group = cells.by_ref().take(keys).map(Cell::into_text).collect();
    AggregateRow { timestamp, group, values: cells.map(|c| c.num()).collect(), previous: None }
}
