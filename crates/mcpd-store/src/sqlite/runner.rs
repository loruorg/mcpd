//! How the shared queries in `crate::sql` run on the embedded store.

use super::{be, SqliteStore};
use crate::sql::{Bind, Cell, Column, Flavour, Runner, DEADLINE};
use crate::Result;
use rusqlite::functions::{Aggregate, Context, FunctionFlags};
use rusqlite::types::ValueRef;
use rusqlite::{params_from_iter, Connection, ToSql};
use std::time::Instant;

/// A bound value as the driver takes it.
pub(super) fn bound(v: Bind) -> Box<dyn ToSql + Send> {
    match v {
        Bind::Text(s) => Box::new(s),
        Bind::Int(n) => Box::new(n),
        Bind::Num(n) => Box::new(n),
    }
}

/// `mcpd_quantile(value, p)`: the value `p` of the others are at or under,
/// interpolated between the two either side.
///
/// SQLite has no percentile. This is the definition the other two backends'
/// own functions use, so the three answer alike.
struct Quantile;

impl Aggregate<(Vec<f64>, f64), Option<f64>> for Quantile {
    fn init(&self, _: &mut Context<'_>) -> rusqlite::Result<(Vec<f64>, f64)> {
        Ok((Vec::new(), 0.0))
    }

    fn step(&self, ctx: &mut Context<'_>, state: &mut (Vec<f64>, f64)) -> rusqlite::Result<()> {
        if let Some(v) = ctx.get::<Option<f64>>(0)? {
            state.0.push(v);
        }
        state.1 = ctx.get(1)?;
        Ok(())
    }

    fn finalize(
        &self,
        _: &mut Context<'_>,
        state: Option<(Vec<f64>, f64)>,
    ) -> rusqlite::Result<Option<f64>> {
        let Some((mut values, p)) = state else { return Ok(None) };
        if values.is_empty() {
            return Ok(None);
        }
        let at = p.clamp(0.0, 1.0) * (values.len() - 1) as f64;
        let below = at.floor() as usize;
        // Two selections rather than a sort: a group can hold every row there is.
        let (_, low, above) = values.select_nth_unstable_by(below, f64::total_cmp);
        let low = *low;
        let high = above.iter().copied().fold(f64::INFINITY, f64::min);
        let part = at - below as f64;
        Ok(Some(if part > 0.0 && high.is_finite() { low + (high - low) * part } else { low }))
    }
}

/// Add what the shared queries need to a reader connection.
pub(super) fn teach(conn: &Connection) -> Result<()> {
    conn.create_aggregate_function(
        "mcpd_quantile",
        2,
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC,
        Quantile,
    )
    .map_err(be)
}

/// Run `f`, and stop SQLite when it passes [`DEADLINE`]. The error that comes
/// back is the one `be` turns into a refusal to narrow the query.
///
/// A request that times out does not stop the statement it started, so without
/// this one wide query would hold a reader long after its caller had gone.
pub(super) fn within_deadline<T>(
    conn: &mut Connection,
    f: impl FnOnce(&Connection) -> Result<T>,
) -> Result<T> {
    let end = Instant::now() + DEADLINE;
    // Asked every few thousand steps of the virtual machine, which is well
    // under a millisecond.
    conn.progress_handler(4_000, Some(move || Instant::now() >= end)).map_err(be)?;
    let out = f(conn);
    conn.progress_handler(0, None::<fn() -> bool>).map_err(be)?;
    out
}

#[async_trait::async_trait]
impl Runner for SqliteStore {
    fn flavour(&self) -> Flavour {
        Flavour::Sqlite
    }

    async fn rows(
        &self,
        sql: String,
        binds: Vec<Bind>,
        columns: Vec<Column>,
    ) -> Result<Vec<Vec<Cell>>> {
        self.with_bounded_read(move |conn| {
            let binds: Vec<Box<dyn ToSql + Send>> = binds.into_iter().map(bound).collect();
            let mut stmt = conn.prepare_cached(&sql).map_err(be)?;
            let rows = stmt
                .query_map(params_from_iter(binds.iter()), |r| {
                    (0..columns.len()).map(|i| r.get_ref(i).map(cell)).collect()
                })
                .map_err(be)?;
            rows.collect::<rusqlite::Result<_>>().map_err(be)
        })
        .await
    }
}

/// SQLite types each value and not each column, so the value says what it is.
fn cell(v: ValueRef<'_>) -> Cell {
    match v {
        ValueRef::Null => Cell::Null,
        ValueRef::Integer(n) => Cell::Int(n),
        ValueRef::Real(n) => Cell::Num(n),
        ValueRef::Text(s) | ValueRef::Blob(s) => {
            Cell::Text(String::from_utf8_lossy(s).into_owned())
        }
    }
}
