//! The outbox on SQLite.

use super::convert::{from_nanos, to_nanos};
use super::{be, SqliteStore};
use crate::{Deliveries, Delivery, DeliveryQuery, DeliveryState, Result};
use rusqlite::{params, OptionalExtension, Row};
use time::OffsetDateTime;

const COLUMNS: &str = "project, id, destination_id, address, event, state, attempts, \
                       next_attempt_at, last_error, created_at, updated_at";

fn read(r: &Row<'_>) -> rusqlite::Result<Delivery> {
    let json = |s: String| serde_json::from_str(&s).unwrap_or(serde_json::Value::Null);
    let state: String = r.get(5)?;
    Ok(Delivery {
        project: r.get(0)?,
        id: r.get(1)?,
        destination_id: r.get(2)?,
        address: json(r.get(3)?),
        event: json(r.get(4)?),
        state: DeliveryState::parse(&state).unwrap_or(DeliveryState::Dead),
        attempts: r.get(6)?,
        next_attempt_at: from_nanos(r.get(7)?),
        last_error: r.get(8)?,
        created_at: from_nanos(r.get(9)?),
        updated_at: from_nanos(r.get(10)?),
    })
}

#[async_trait::async_trait]
impl Deliveries for SqliteStore {
    async fn enqueue_delivery(&self, delivery: &Delivery) -> Result<bool> {
        let d = delivery.clone();
        self.with_write(move |conn| {
            conn.execute(
                &format!(
                    "INSERT INTO deliveries ({COLUMNS})
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
                     ON CONFLICT (project, id) DO NOTHING"
                ),
                params![
                    d.project,
                    d.id,
                    d.destination_id,
                    d.address.to_string(),
                    d.event.to_string(),
                    d.state.as_str(),
                    d.attempts,
                    to_nanos(d.next_attempt_at),
                    d.last_error,
                    to_nanos(d.created_at),
                    to_nanos(d.updated_at)
                ],
            )
            .map(|n| n > 0)
            .map_err(be)
        })
        .await
    }

    async fn due_deliveries(&self, now: OffsetDateTime, limit: u32) -> Result<Vec<Delivery>> {
        self.with_read(move |conn| {
            conn.prepare_cached(&format!(
                "SELECT {COLUMNS} FROM deliveries
                 WHERE state = 'pending' AND next_attempt_at <= ?1
                 ORDER BY next_attempt_at, id LIMIT ?2"
            ))
            .map_err(be)?
            .query_map(params![to_nanos(now), limit], read)
            .map_err(be)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(be)
        })
        .await
    }

    async fn update_delivery(&self, delivery: &Delivery) -> Result<()> {
        let d = delivery.clone();
        self.with_write(move |conn| {
            conn.execute(
                "UPDATE deliveries SET state = ?3, attempts = ?4, next_attempt_at = ?5,
                                       last_error = ?6, updated_at = ?7
                 WHERE project = ?1 AND id = ?2",
                params![
                    d.project,
                    d.id,
                    d.state.as_str(),
                    d.attempts,
                    to_nanos(d.next_attempt_at),
                    d.last_error,
                    to_nanos(d.updated_at)
                ],
            )
            .map(|_| ())
            .map_err(be)
        })
        .await
    }

    async fn get_delivery(&self, project: &str, id: &str) -> Result<Option<Delivery>> {
        let (p, i) = (project.to_owned(), id.to_owned());
        self.with_read(move |conn| {
            conn.query_row(
                &format!("SELECT {COLUMNS} FROM deliveries WHERE project = ?1 AND id = ?2"),
                params![p, i],
                read,
            )
            .optional()
            .map_err(be)
        })
        .await
    }

    async fn list_deliveries(&self, q: &DeliveryQuery) -> Result<Vec<Delivery>> {
        let q = q.clone();
        self.with_read(move |conn| {
            conn.prepare_cached(&format!(
                "SELECT {COLUMNS} FROM deliveries
                 WHERE project = ?1 AND (?2 IS NULL OR state = ?2)
                   AND (?3 IS NULL OR destination_id = ?3)
                 ORDER BY created_at DESC, id DESC LIMIT ?4"
            ))
            .map_err(be)?
            .query_map(
                params![q.project, q.state.map(DeliveryState::as_str), q.destination_id, q.limit],
                read,
            )
            .map_err(be)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(be)
        })
        .await
    }

    async fn pending_deliveries(&self, project: &str) -> Result<u64> {
        let p = project.to_owned();
        self.with_read(move |conn| {
            conn.query_row(
                "SELECT COUNT(*) FROM deliveries WHERE project = ?1 AND state = 'pending'",
                [p],
                |r| r.get::<_, i64>(0),
            )
            .map(|n| n.max(0) as u64)
            .map_err(be)
        })
        .await
    }

    async fn prune_deliveries(&self, before: OffsetDateTime) -> Result<u64> {
        self.with_write(move |conn| {
            conn.execute(
                "DELETE FROM deliveries WHERE state <> 'pending' AND updated_at < ?1",
                [to_nanos(before)],
            )
            .map(|n| n as u64)
            .map_err(be)
        })
        .await
    }
}
