//! The outbox on Postgres.

use super::{be, from_nanos, to_nanos, PostgresStore};
use crate::{Deliveries, Delivery, DeliveryQuery, DeliveryState, Result};
use time::OffsetDateTime;
use tokio_postgres::Row;

const COLUMNS: &str = "project, id, destination_id, address, event, state, attempts, \
                       next_attempt_at, last_error, created_at, updated_at";

fn read(r: &Row) -> Delivery {
    let json = |s: &str| serde_json::from_str(s).unwrap_or(serde_json::Value::Null);
    Delivery {
        project: r.get(0),
        id: r.get(1),
        destination_id: r.get(2),
        address: json(r.get(3)),
        event: json(r.get(4)),
        state: DeliveryState::parse(r.get(5)).unwrap_or(DeliveryState::Dead),
        attempts: r.get::<_, i64>(6).clamp(0, i64::from(u32::MAX)) as u32,
        next_attempt_at: from_nanos(r.get(7)),
        last_error: r.get(8),
        created_at: from_nanos(r.get(9)),
        updated_at: from_nanos(r.get(10)),
    }
}

#[async_trait::async_trait]
impl Deliveries for PostgresStore {
    async fn enqueue_delivery(&self, d: &Delivery) -> Result<bool> {
        self.conn()
            .await?
            .execute(
                &format!(
                    "INSERT INTO deliveries ({COLUMNS})
                     VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
                     ON CONFLICT (project, id) DO NOTHING"
                ),
                &[
                    &d.project,
                    &d.id,
                    &d.destination_id,
                    &d.address.to_string(),
                    &d.event.to_string(),
                    &d.state.as_str(),
                    &i64::from(d.attempts),
                    &to_nanos(d.next_attempt_at),
                    &d.last_error,
                    &to_nanos(d.created_at),
                    &to_nanos(d.updated_at),
                ],
            )
            .await
            .map(|n| n > 0)
            .map_err(be)
    }

    async fn due_deliveries(&self, now: OffsetDateTime, limit: u32) -> Result<Vec<Delivery>> {
        let rows = self
            .conn()
            .await?
            .query(
                &format!(
                    "SELECT {COLUMNS} FROM deliveries
                     WHERE state = 'pending' AND next_attempt_at <= $1
                     ORDER BY next_attempt_at, id LIMIT $2"
                ),
                &[&to_nanos(now), &i64::from(limit)],
            )
            .await
            .map_err(be)?;
        Ok(rows.iter().map(read).collect())
    }

    async fn update_delivery(&self, d: &Delivery) -> Result<()> {
        self.conn()
            .await?
            .execute(
                "UPDATE deliveries SET state = $3, attempts = $4, next_attempt_at = $5,
                                       last_error = $6, updated_at = $7
                 WHERE project = $1 AND id = $2",
                &[
                    &d.project,
                    &d.id,
                    &d.state.as_str(),
                    &i64::from(d.attempts),
                    &to_nanos(d.next_attempt_at),
                    &d.last_error,
                    &to_nanos(d.updated_at),
                ],
            )
            .await
            .map(|_| ())
            .map_err(be)
    }

    async fn get_delivery(&self, project: &str, id: &str) -> Result<Option<Delivery>> {
        let row = self
            .conn()
            .await?
            .query_opt(
                &format!("SELECT {COLUMNS} FROM deliveries WHERE project = $1 AND id = $2"),
                &[&project, &id],
            )
            .await
            .map_err(be)?;
        Ok(row.as_ref().map(read))
    }

    async fn list_deliveries(&self, q: &DeliveryQuery) -> Result<Vec<Delivery>> {
        let rows = self
            .conn()
            .await?
            .query(
                &format!(
                    "SELECT {COLUMNS} FROM deliveries
                     WHERE project = $1 AND ($2::text IS NULL OR state = $2)
                       AND ($3::text IS NULL OR destination_id = $3)
                     ORDER BY created_at DESC, id DESC LIMIT $4"
                ),
                &[
                    &q.project,
                    &q.state.map(DeliveryState::as_str),
                    &q.destination_id,
                    &i64::from(q.limit),
                ],
            )
            .await
            .map_err(be)?;
        Ok(rows.iter().map(read).collect())
    }

    async fn pending_deliveries(&self, project: &str) -> Result<u64> {
        let row = self
            .conn()
            .await?
            .query_one(
                "SELECT COUNT(*) FROM deliveries WHERE project = $1 AND state = 'pending'",
                &[&project],
            )
            .await
            .map_err(be)?;
        Ok(row.get::<_, i64>(0).max(0) as u64)
    }

    async fn prune_deliveries(&self, before: OffsetDateTime) -> Result<u64> {
        self.conn()
            .await?
            .execute(
                "DELETE FROM deliveries WHERE state <> 'pending' AND updated_at < $1",
                &[&to_nanos(before)],
            )
            .await
            .map_err(be)
    }
}
