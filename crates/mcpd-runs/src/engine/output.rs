//! Live output in the database.

use super::*;
use crate::output::{Appended, DeltaPage, OutputStore, StepDelta, MAX_BYTES};

/// The next number of a run's output. It has a row of its own, which outlives
/// the output it counts: a number given twice would hide the second one from a
/// reader that has seen the first.
fn next_number(tx: &Connection, run_id: &str) -> Result<i64> {
    tx.execute(
        "INSERT INTO step_output_heads (run_id, last) VALUES (?1, 1)
           ON CONFLICT (run_id) DO UPDATE SET last = step_output_heads.last + 1",
        params![run_id],
    )
    .map_err(be)?;
    tx.query_row("SELECT last FROM step_output_heads WHERE run_id = ?1", params![run_id], |r| {
        r.get(0)
    })
    .map_err(be)
}

fn append(
    tx: &Connection,
    lease_id: &str,
    index: i64,
    items: &[Value],
    now: OffsetDateTime,
) -> Result<Appended> {
    let (a, _) = owner_of_record(tx, lease_id)?;
    let kept: Option<(i64, i64)> = tx
        .query_row(
            "SELECT first_index + item_count, total_bytes FROM step_output
              WHERE run_id = ?1 AND step_key = ?2 AND attempt = ?3
              ORDER BY first_index DESC LIMIT 1",
            params![a.run_id, a.step_key, a.attempt],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(be)?;
    let (next, bytes) = kept.unwrap_or((0, 0));
    // What a lost reply made the worker send again.
    let again = usize::try_from(next.saturating_sub(index)).unwrap_or(0).min(items.len());
    let fresh = &items[again..];
    let after = index.saturating_add(items.len() as i64).max(next);
    if fresh.is_empty() {
        return Ok(Appended { next: after, full: bytes >= MAX_BYTES });
    }
    let text = serde_json::to_string(fresh).map_err(be)?;
    let total = bytes.saturating_add(text.len() as i64);
    if total > MAX_BYTES {
        return Ok(Appended { next: after, full: true });
    }
    let n = next_number(tx, &a.run_id)?;
    tx.execute(
        "INSERT INTO step_output (run_id, n, step_key, attempt, first_index, item_count, items,
                                  total_bytes, at)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
        params![
            a.run_id,
            n,
            a.step_key,
            a.attempt,
            index + again as i64,
            fresh.len() as i64,
            text,
            total,
            ns(now)
        ],
    )
    .map_err(be)?;
    Ok(Appended { next: after, full: false })
}

fn read(
    conn: &Connection,
    run_id: &str,
    after: i64,
    step_key: Option<&str>,
    limit: usize,
) -> Result<DeltaPage> {
    // The run first: one that ends between the two reads is seen as going, and
    // the next read finds both its last output and its end.
    let ended = load_run(conn, run_id)?.status.is_terminal();
    let mut stmt = conn
        .prepare(
            "SELECT n, step_key, attempt, first_index, items, at FROM step_output
              WHERE run_id = ?1 AND n > ?2 AND (CAST(?3 AS TEXT) IS NULL OR step_key = ?3)
              ORDER BY n LIMIT ?4",
        )
        .map_err(be)?;
    let deltas = stmt
        .query_map(params![run_id, after, step_key, limit.max(1) as i64], |r| {
            let items: String = r.get(4)?;
            Ok(StepDelta {
                n: r.get(0)?,
                step_key: r.get(1)?,
                attempt: r.get(2)?,
                index: r.get(3)?,
                items: serde_json::from_str(&items)
                    .map_err(|e| bad_column(4, format!("unreadable output: {e}")))?,
                at: at(r.get(5)?),
            })
        })
        .map_err(be)?
        .collect::<DbResult<Vec<_>>>()
        .map_err(be)?;
    Ok(DeltaPage { ended: ended && deltas.len() < limit.max(1), deltas })
}

#[async_trait]
impl<B: Backend> OutputStore for Engine<B> {
    fn written(&self) -> Arc<Notify> {
        Arc::clone(&self.output)
    }

    async fn append(
        &self,
        lease_id: &str,
        index: i64,
        items: Vec<Value>,
        now: OffsetDateTime,
    ) -> Result<Appended> {
        let lease_id = lease_id.to_string();
        // Its own signal: this is written many times a second, and neither an
        // idle worker nor the span drain has anything to do because of it.
        let appended = self
            .with_write_waking(Wake::Nobody, move |conn| {
                in_tx(conn, |tx| append(tx, &lease_id, index, &items, now))
            })
            .await?;
        self.output.notify_waiters();
        Ok(appended)
    }

    async fn read(
        &self,
        run_id: &str,
        after: i64,
        step_key: Option<&str>,
        limit: usize,
    ) -> Result<DeltaPage> {
        let (run_id, step_key) = (run_id.to_string(), step_key.map(str::to_string));
        self.with_write(move |conn| read(conn, &run_id, after, step_key.as_deref(), limit)).await
    }

    async fn trim(&self, cutoff: OffsetDateTime) -> Result<usize> {
        self.with_write(move |conn| {
            in_tx(conn, |tx| {
                tx.execute("DELETE FROM step_output WHERE at < ?1", params![ns(cutoff)]).map_err(be)
            })
        })
        .await
    }
}
