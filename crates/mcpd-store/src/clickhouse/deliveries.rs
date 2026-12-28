//! The outbox on ClickHouse.
//!
//! An update is a newer copy of the whole row, and `FINAL` reads the newest.
//! One replica holds the sending lease, so one process writes the updates.

use super::{parse_ts, quote, ts_exact, ts_str, ClickHouseStore, CountRow};
use crate::{Deliveries, Delivery, DeliveryQuery, DeliveryState, Result};
use serde::Deserialize;
use serde_json::json;
use time::OffsetDateTime;

#[derive(Deserialize)]
struct Stored {
    project: String,
    id: String,
    destination_id: String,
    address: String,
    event: String,
    state: String,
    attempts: u32,
    due: String,
    last_error: String,
    created: String,
    updated: String,
}

impl ClickHouseStore {
    async fn write_delivery(&self, d: &Delivery) -> Result<()> {
        let row = json!({
            "project": d.project, "id": d.id,
            "destination_id": d.destination_id.clone().unwrap_or_default(),
            "address": d.address.to_string(), "event": d.event.to_string(),
            "state": d.state.as_str(), "attempts": d.attempts,
            "next_attempt_at": ts_str(d.next_attempt_at),
            "last_error": d.last_error.clone().unwrap_or_default(),
            "created_at": ts_str(d.created_at), "updated_at": ts_str(d.updated_at),
        });
        self.post(
            &format!("INSERT INTO {} FORMAT JSONEachRow", self.table("deliveries")),
            Some(row.to_string()),
        )
        .await
        .map(|_| ())
    }

    /// The deliveries `rest` selects, as a predicate, an order and a limit.
    async fn read_deliveries(&self, rest: &str) -> Result<Vec<Delivery>> {
        let rows: Vec<Stored> = self
            .select(&format!(
                "SELECT project, id, destination_id, address, event, state, attempts,
                        toString(next_attempt_at) AS due, last_error,
                        toString(created_at) AS created, toString(updated_at) AS updated
                 FROM {} FINAL WHERE {rest}",
                self.table("deliveries")
            ))
            .await?;
        let json = |s: &str| serde_json::from_str(s).unwrap_or(serde_json::Value::Null);
        Ok(rows
            .into_iter()
            .map(|r| Delivery {
                project: r.project,
                id: r.id,
                destination_id: Some(r.destination_id).filter(|d| !d.is_empty()),
                address: json(&r.address),
                event: json(&r.event),
                state: DeliveryState::parse(&r.state).unwrap_or(DeliveryState::Dead),
                attempts: r.attempts,
                next_attempt_at: parse_ts(&r.due),
                last_error: Some(r.last_error).filter(|e| !e.is_empty()),
                created_at: parse_ts(&r.created),
                updated_at: parse_ts(&r.updated),
            })
            .collect())
    }
}

#[async_trait::async_trait]
impl Deliveries for ClickHouseStore {
    async fn enqueue_delivery(&self, d: &Delivery) -> Result<bool> {
        let _one_at_a_time = self.document_writes.lock().await;
        if self.get_delivery(&d.project, &d.id).await?.is_some() {
            return Ok(false);
        }
        self.write_delivery(d).await?;
        Ok(true)
    }

    async fn due_deliveries(&self, now: OffsetDateTime, limit: u32) -> Result<Vec<Delivery>> {
        self.read_deliveries(&format!(
            "state = 'pending' AND next_attempt_at <= {} ORDER BY next_attempt_at, id LIMIT {limit}",
            ts_exact(now)
        ))
        .await
    }

    async fn update_delivery(&self, d: &Delivery) -> Result<()> {
        self.write_delivery(d).await
    }

    async fn get_delivery(&self, project: &str, id: &str) -> Result<Option<Delivery>> {
        let found = self
            .read_deliveries(&format!(
                "project = {} AND id = {} LIMIT 1",
                quote(project),
                quote(id)
            ))
            .await?;
        Ok(found.into_iter().next())
    }

    async fn list_deliveries(&self, q: &DeliveryQuery) -> Result<Vec<Delivery>> {
        let mut rest = format!("project = {}", quote(&q.project));
        if let Some(s) = q.state {
            rest.push_str(&format!(" AND state = {}", quote(s.as_str())));
        }
        if let Some(d) = &q.destination_id {
            rest.push_str(&format!(" AND destination_id = {}", quote(d)));
        }
        rest.push_str(&format!(" ORDER BY created_at DESC, id DESC LIMIT {}", q.limit));
        self.read_deliveries(&rest).await
    }

    async fn pending_deliveries(&self, project: &str) -> Result<u64> {
        let rows: Vec<CountRow> = self
            .select(&format!(
                "SELECT toUInt32(count()) AS n FROM {} FINAL
                 WHERE project = {} AND state = 'pending'",
                self.table("deliveries"),
                quote(project)
            ))
            .await?;
        Ok(rows.first().map_or(0, |r| u64::from(r.n)))
    }

    async fn prune_deliveries(&self, before: OffsetDateTime) -> Result<u64> {
        // By id rather than by state. A lightweight delete sees every copy of
        // a row, so a predicate on `state` alone would take the newest copy of
        // a finished delivery and leave its pending one standing, to be sent
        // again.
        let predicate = format!(
            "(project, id) IN (SELECT project, id FROM {} FINAL
                               WHERE state <> 'pending' AND updated_at < {})",
            self.table("deliveries"),
            ts_exact(before)
        );
        self.count_then_delete_now("deliveries", &predicate).await.map(u64::from)
    }
}
