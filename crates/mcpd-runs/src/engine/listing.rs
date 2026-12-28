//! The run list: the filters a caller may combine, and the page they answer.

use super::*;
use crate::db::{Arg, ToArg};

/// The conditions of one read, written only when they are asked for. A
/// condition that may be absent at run time is one no index can answer.
struct Conditions<'a> {
    text: Vec<String>,
    args: Vec<Arg<'a>>,
}

impl<'a> Conditions<'a> {
    /// The placeholder `value` is bound to.
    fn bind(&mut self, value: &'a (impl ToArg + ?Sized)) -> String {
        self.args.push(value.to_arg());
        format!("?{}", self.args.len())
    }

    /// A condition on `value`, when there is one.
    fn on<T: ToArg>(&mut self, value: &'a Option<T>, write: impl FnOnce(&str) -> String) {
        if let Some(value) = value {
            let bound = self.bind(value);
            self.text.push(write(&bound));
        }
    }
}

/// Where a page starts: after the run the last one ended with.
struct After {
    updated_at: i64,
    run_id: String,
}

impl After {
    fn parse(cursor: &str) -> Result<Self> {
        let bad = || Error::Invalid(format!("cursor \"{cursor}\" is not one this store issued"));
        let (at, run_id) = cursor.split_once(':').ok_or_else(bad)?;
        Ok(Self { updated_at: at.parse().map_err(|_| bad())?, run_id: run_id.to_string() })
    }
}

pub(super) fn list(
    conn: &Connection,
    filter: &RunFilter,
    limit: usize,
    cursor: Option<&str>,
) -> Result<RunPage> {
    let after = cursor.map(After::parse).transpose()?;
    let limit = limit.max(1);
    let status = filter.status.map(RunStatus::as_str);
    let (from, to) = (filter.from.map(ns), filter.to.map(ns));
    let size = i64::try_from(limit).unwrap_or(i64::MAX).saturating_add(1);

    let mut sql = Conditions { text: vec!["project = ?1".into()], args: vec![] };
    sql.bind(&filter.project);
    sql.on(&status, |v| format!("status = {v}"));
    for (column, value) in [
        ("definition_id", &filter.definition_id),
        ("rerun_of", &filter.rerun_of),
        ("parent_run_id", &filter.parent_run_id),
        ("schedule_id", &filter.schedule_id),
    ] {
        sql.on(value, |v| format!("{column} = {v}"));
    }
    for (field, value) in [
        ("user_id", &filter.user_id),
        ("session_id", &filter.session_id),
        ("resource_id", &filter.resource_id),
    ] {
        let held = correlation_field(conn.dialect(), "correlation", field);
        sql.on(value, |v| format!("{held} = {v}"));
    }
    // A run never moves before it starts, so the second half refuses nothing.
    // It is where the walk of the index can stop.
    sql.on(&from, |v| format!("created_at >= {v} AND updated_at >= {v}"));
    sql.on(&to, |v| format!("created_at < {v}"));
    if let Some(After { updated_at, run_id }) = &after {
        let (at, id) = (sql.bind(updated_at), sql.bind(run_id));
        sql.text.push(format!("(updated_at < {at} OR (updated_at = {at} AND run_id < {id}))"));
    }
    let size = sql.bind(&size);

    let mut stmt = conn
        .prepare(&format!(
            "SELECT {RUN_COLUMNS} FROM runs WHERE {}
              ORDER BY updated_at DESC, run_id DESC LIMIT {size}",
            sql.text.join(" AND ")
        ))
        .map_err(be)?;
    let mut runs = stmt
        .query_map(&sql.args, row_to_run)
        .map_err(be)?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(be)?;
    let more = runs.len() > limit;
    runs.truncate(limit);
    let next_cursor =
        runs.last().filter(|_| more).map(|r| format!("{}:{}", ns(r.updated_at), r.run_id));
    Ok(RunPage { runs, next_cursor })
}
