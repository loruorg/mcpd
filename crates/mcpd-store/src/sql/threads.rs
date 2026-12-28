//! The threads of a project, each with the totals of its runs.
//!
//! A thread has no row of its own: it is the runs that name it. So the list is
//! an aggregate over the run projection, and a page of it is a keyset over the
//! aggregate, for the reason every list here pages that way. A second read
//! brings the newest run of each thread on the page, which is where the name, the
//! outcome and the person come from.

use super::{Cell, Column, Flavour, Runner, Sql};
use crate::{Error, Order, Paged, Projects, Result};
use mcpd_core::filter::Filter;
use mcpd_core::{SpanOutcome, ThreadSummary};
use std::collections::HashMap;
use std::str::FromStr;
use time::OffsetDateTime;

/// What to sort a thread list by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThreadSort {
    /// When its last run ended.
    #[default]
    LastActive,
    /// When its first run started.
    Started,
    /// How many runs it has.
    Runs,
    /// How many of them failed.
    Errors,
    /// What they cost together.
    Cost,
    /// How many tokens they used together.
    Tokens,
}

/// Which threads to list.
#[derive(Debug, Clone)]
pub struct ThreadQuery {
    /// The projects to read.
    pub projects: Projects,
    /// Which runs count. A thread is listed when it has at least one, and its
    /// totals are of those runs.
    pub filter: Filter,
    /// Only runs that started at or after this.
    pub from: Option<OffsetDateTime>,
    /// Only runs that started before this.
    pub to: Option<OffsetDateTime>,
    /// Only threads with at least this many of those runs.
    pub min_runs: Option<u32>,
    /// Sort key.
    pub sort: ThreadSort,
    /// Sort direction.
    pub order: Order,
    /// Page size.
    pub limit: u32,
    /// Opaque cursor from a previous page.
    pub cursor: Option<String>,
}

const ROW: &str = "r";

/// The totals, in the order [`run`] reads them back, and the type of each.
fn totals(flavour: &Flavour) -> [(String, Column); 9] {
    // An end time may be missing on a run still in flight, whose start is then
    // the last thing known about it.
    let nanos = |expr: &str| match flavour {
        Flavour::ClickHouse(_) => format!("toUnixTimestamp64Nano({expr})"),
        _ => expr.to_owned(),
    };
    let whole = |expr: &str| match flavour {
        Flavour::Sqlite => format!("COALESCE({expr}, 0)"),
        Flavour::Postgres => format!("COALESCE({expr}, 0)::bigint"),
        Flavour::ClickHouse(_) => format!("toInt64({expr})"),
    };
    // Rounded, because the order a sum of doubles is taken in changes its last
    // digit, and a page resumes from the exact value of the row before it.
    let cost = match flavour {
        Flavour::Postgres => {
            format!("ROUND(COALESCE(SUM({ROW}.total_cost), 0)::numeric, 9)::double precision")
        }
        _ => format!("ROUND(COALESCE(SUM({ROW}.total_cost), 0), 9)"),
    };
    let failed = format!("CASE WHEN {ROW}.status = 'error' THEN 1 ELSE 0 END");
    [
        (whole("COUNT(*)"), Column::Int),
        (whole(&format!("SUM({failed})")), Column::Int),
        (whole(&format!("SUM({ROW}.blocked_count)")), Column::Int),
        (nanos(&format!("MIN({ROW}.start_time)")), Column::Int),
        (nanos(&format!("MAX(COALESCE({ROW}.end_time, {ROW}.start_time))")), Column::Int),
        (whole(&format!("SUM({ROW}.input_tokens)")), Column::Int),
        (whole(&format!("SUM({ROW}.output_tokens)")), Column::Int),
        (cost, Column::Num),
        (whole(&format!("COUNT(DISTINCT NULLIF({ROW}.user_id, ''))")), Column::Int),
    ]
}

fn sort_expr(sort: ThreadSort, totals: &[(String, Column); 9]) -> String {
    match sort {
        ThreadSort::Runs => totals[0].0.clone(),
        ThreadSort::Errors => totals[1].0.clone(),
        ThreadSort::Started => totals[3].0.clone(),
        ThreadSort::LastActive => totals[4].0.clone(),
        ThreadSort::Tokens => format!("({} + {})", totals[5].0, totals[6].0),
        ThreadSort::Cost => totals[7].0.clone(),
    }
}

fn sort_value(sort: ThreadSort, row: &[Cell]) -> String {
    // `row` starts with the project and the thread.
    let int = |i: usize| row.get(i + 2).map_or(0, Cell::int);
    match sort {
        ThreadSort::Runs => int(0).to_string(),
        ThreadSort::Errors => int(1).to_string(),
        ThreadSort::Started => int(3).to_string(),
        ThreadSort::LastActive => int(4).to_string(),
        ThreadSort::Tokens => (int(5) + int(6)).to_string(),
        ThreadSort::Cost => row.get(9).and_then(Cell::num).unwrap_or(0.0).to_string(),
    }
}

/// Which runs a query is about, as a `WHERE` clause.
fn runs(sql: &mut Sql, q: &ThreadQuery) -> String {
    let mut all = vec![
        sql.scope(&q.projects, ROW),
        // Both, because the partial index is on the first and ClickHouse, which
        // has no null here, needs the second.
        format!("{ROW}.thread_id IS NOT NULL"),
        format!("{ROW}.thread_id <> ''"),
    ];
    if let Some(from) = q.from {
        let p = sql.instant(crate::nanos_of(from));
        all.push(format!("{ROW}.start_time >= {p}"));
    }
    if let Some(to) = q.to {
        let p = sql.instant(crate::nanos_of(to));
        all.push(format!("{ROW}.start_time < {p}"));
    }
    if !q.filter.is_empty() {
        all.push(sql.filter(&q.filter, &q.projects, ROW));
    }
    all.join(" AND ")
}

fn cursor_of(raw: &str) -> Result<(String, String, String)> {
    let bad = || Error::InvalidQuery("malformed cursor".to_owned());
    let text = hex::decode(raw).ok().and_then(|b| String::from_utf8(b).ok()).ok_or_else(bad)?;
    let mut parts = text.splitn(3, '|');
    match (parts.next(), parts.next(), parts.next()) {
        // The project comes before the thread, whose id is the caller's own text
        // and may hold the separator. A project name is escaped.
        (Some(v), Some(p), Some(t)) => Ok((v.to_owned(), p.replace("%7C", "|"), t.to_owned())),
        _ => Err(bad()),
    }
}

/// List threads on one backend.
pub(crate) async fn run(on: &dyn Runner, q: &ThreadQuery) -> Result<Paged<ThreadSummary>> {
    let limit = q.limit.clamp(1, 200);
    let mut sql = Sql::new(on.flavour(), 0);
    let totals = totals(&sql.flavour);
    let sort = sort_expr(q.sort, &totals);
    let from = sql.from("traces", ROW);
    let runs_where = runs(&mut sql, q);

    let mut having = Vec::new();
    if let Some(n) = q.min_runs {
        let p = sql.int(i64::from(n));
        having.push(format!("{} >= {p}", totals[0].0));
    }
    let (cmp, dir) = if q.order == Order::Asc { (">", "ASC") } else { ("<", "DESC") };
    if let Some(c) = &q.cursor {
        let bad = || Error::InvalidQuery("malformed cursor".to_owned());
        let (value, project, thread) = cursor_of(c)?;
        let value = if q.sort == ThreadSort::Cost {
            sql.num(value.parse().ok().filter(|v: &f64| v.is_finite()).ok_or_else(bad)?)
        } else {
            sql.int(value.parse().map_err(|_| bad())?)
        };
        let (project, thread) = (sql.text(project), sql.text(thread));
        // Written out, because the last two are group keys and the first is an
        // aggregate, which not every engine compares as one tuple.
        having.push(format!(
            "({sort} {cmp} {value} OR ({sort} = {value} AND ({ROW}.project {cmp} {project} OR \
             ({ROW}.project = {project} AND {ROW}.thread_id {cmp} {thread}))))"
        ));
    }
    let having =
        if having.is_empty() { String::new() } else { format!(" HAVING {}", having.join(" AND ")) };
    let select: Vec<&str> = totals.iter().map(|(e, _)| e.as_str()).collect();
    let text = format!(
        "SELECT {ROW}.project, {ROW}.thread_id, {} FROM {from} WHERE {runs_where} \
         GROUP BY {ROW}.project, {ROW}.thread_id{having} \
         ORDER BY {sort} {dir}, {ROW}.project {dir}, {ROW}.thread_id {dir} LIMIT {}",
        select.join(", "),
        limit + 1
    );
    let mut columns = vec![Column::Text, Column::Text];
    columns.extend(totals.iter().map(|(_, c)| *c));
    let mut rows = on.rows(text, sql.binds, columns).await?;

    let more = rows.len() > limit as usize;
    rows.truncate(limit as usize);
    let next_cursor = rows.last().filter(|_| more).map(|r| {
        let part = |i: usize| match r.get(i) {
            Some(Cell::Text(s)) => s.clone(),
            _ => String::new(),
        };
        let project = part(0).replace('|', "%7C");
        hex::encode(format!("{}|{project}|{}", sort_value(q.sort, r), part(1)))
    });

    let mut newest = newest_runs(on, q, &rows).await?;
    let items = rows
        .into_iter()
        .map(|r| {
            let int = |i: usize| r.get(i + 2).map_or(0, Cell::int);
            let whole = |i: usize| int(i).max(0) as u64;
            let small = |i: usize| u32::try_from(int(i).max(0)).unwrap_or(u32::MAX);
            let at = |i: usize| {
                OffsetDateTime::from_unix_timestamp_nanos(i128::from(int(i)))
                    .unwrap_or(OffsetDateTime::UNIX_EPOCH)
            };
            let cost = r.get(9).and_then(Cell::num).unwrap_or(0.0);
            let summary = ThreadSummary {
                project: String::new(),
                thread_id: String::new(),
                run_count: small(0),
                error_count: small(1),
                blocked_count: small(2),
                started_at: at(3),
                last_active_at: at(4),
                input_tokens: whole(5),
                output_tokens: whole(6),
                total_cost: (cost > 0.0).then_some(cost),
                user_count: small(8),
                last_trace_id: None,
                last_name: None,
                last_outcome: None,
                last_input_preview: None,
                user_id: None,
                resource_id: None,
            };
            let mut key = r.into_iter().map(|c| c.into_text().unwrap_or_default());
            let (project, thread_id) = (key.next(), key.next());
            let key = (project.unwrap_or_default(), thread_id.unwrap_or_default());
            let last = newest.remove(&key).unwrap_or_default();
            ThreadSummary {
                project: key.0,
                thread_id: key.1,
                last_trace_id: last.trace_id,
                last_name: last.name,
                last_outcome: last.outcome,
                user_id: last.user_id,
                resource_id: last.resource_id,
                ..summary
            }
        })
        .collect();
    Ok(Paged { items, next_cursor, total: None })
}

#[derive(Default)]
struct Newest {
    trace_id: Option<String>,
    name: Option<String>,
    outcome: Option<SpanOutcome>,
    user_id: Option<String>,
    resource_id: Option<String>,
}

/// The newest run of each thread on a page, among the runs the query is about.
async fn newest_runs(
    on: &dyn Runner,
    q: &ThreadQuery,
    page: &[Vec<Cell>],
) -> Result<HashMap<(String, String), Newest>> {
    let threads: Vec<String> = page
        .iter()
        .filter_map(|r| match r.get(1) {
            Some(Cell::Text(t)) => Some(t.clone()),
            _ => None,
        })
        .collect();
    if threads.is_empty() {
        return Ok(HashMap::new());
    }
    let mut sql = Sql::new(on.flavour(), 0);
    let from = sql.from("traces", ROW);
    let runs_where = runs(&mut sql, q);
    let these = sql.one_of(&format!("{ROW}.thread_id"), &threads);
    let text = format!(
        "SELECT project, thread_id, trace_id, name, outcome, user_id, resource_id FROM ( \
           SELECT {ROW}.project AS project, {ROW}.thread_id AS thread_id, \
                  {ROW}.trace_id AS trace_id, {ROW}.name AS name, {ROW}.outcome AS outcome, \
                  {ROW}.user_id AS user_id, {ROW}.resource_id AS resource_id, \
                  ROW_NUMBER() OVER (PARTITION BY {ROW}.project, {ROW}.thread_id \
                                     ORDER BY {ROW}.start_time DESC, {ROW}.trace_id DESC) AS n \
           FROM {from} WHERE {runs_where} AND {these}) AS newest WHERE n = 1"
    );
    let rows = on.rows(text, sql.binds, vec![Column::Text; 7]).await?;
    Ok(rows
        .into_iter()
        .map(|r| {
            let mut c = r.into_iter().map(Cell::into_text);
            let mut take = || c.next().flatten();
            let key = (take().unwrap_or_default(), take().unwrap_or_default());
            let newest = Newest {
                trace_id: take(),
                name: take(),
                outcome: take().and_then(|o| SpanOutcome::from_str(&o).ok()),
                user_id: take(),
                resource_id: take(),
            };
            (key, newest)
        })
        .collect())
}
