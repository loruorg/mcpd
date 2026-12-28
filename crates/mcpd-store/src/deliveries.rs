//! The outbox: notifications waiting to be sent, and what became of them.
//!
//! A row is written where the thing it reports happened and sent by a
//! background job, so a receiver that is down, or a daemon that restarts,
//! delays a notification rather than losing it. The row stays after it is
//! sent, or after the daemon gives up on it, so its owner can see which.

use crate::Result;
use serde_json::Value;
use time::OffsetDateTime;

/// Where a delivery stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeliveryState {
    /// Waiting for its next attempt.
    Pending,
    /// The receiver took it.
    Delivered,
    /// Every attempt failed, or the receiver refused it for good.
    Dead,
}

impl DeliveryState {
    /// The value stored in the `state` column, and the one on the wire.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Delivered => "delivered",
            Self::Dead => "dead",
        }
    }

    /// Read a stored or requested value.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        [Self::Pending, Self::Delivered, Self::Dead].into_iter().find(|s| s.as_str() == raw)
    }
}

/// One notification to one receiver.
#[derive(Debug, Clone, PartialEq)]
pub struct Delivery {
    /// Which project it belongs to.
    pub project: String,
    /// Its id within the project. The same notification written twice has the
    /// same id, and is sent once.
    pub id: String,
    /// The saved destination it goes to, when it goes to one.
    pub destination_id: Option<String>,
    /// Where it goes, as the sender wrote it. Never a secret in the clear.
    pub address: Value,
    /// What it says, as the sender wrote it.
    pub event: Value,
    /// Where it stands.
    pub state: DeliveryState,
    /// How many attempts have been made.
    pub attempts: u32,
    /// When the next attempt is due. Meaningless once it is not pending.
    pub next_attempt_at: OffsetDateTime,
    /// Why the last attempt failed.
    pub last_error: Option<String>,
    /// When it was written.
    pub created_at: OffsetDateTime,
    /// When it last changed.
    pub updated_at: OffsetDateTime,
}

/// Which of a project's deliveries to list.
#[derive(Debug, Clone, Default)]
pub struct DeliveryQuery {
    /// The project.
    pub project: String,
    /// Only these.
    pub state: Option<DeliveryState>,
    /// Only the ones to this saved destination.
    pub destination_id: Option<String>,
    /// How many, newest first.
    pub limit: u32,
}

/// The storage half of the outbox.
#[async_trait::async_trait]
pub trait Deliveries: Send + Sync {
    /// Write a new delivery. `false`, and nothing changes, when the project
    /// already has one with this id.
    async fn enqueue_delivery(&self, delivery: &Delivery) -> Result<bool>;

    /// Every project's pending deliveries that are due, longest due first.
    async fn due_deliveries(&self, now: OffsetDateTime, limit: u32) -> Result<Vec<Delivery>>;

    /// Record an attempt, or a change of state, on a stored delivery.
    async fn update_delivery(&self, delivery: &Delivery) -> Result<()>;

    /// One delivery.
    async fn get_delivery(&self, project: &str, id: &str) -> Result<Option<Delivery>>;

    /// A project's deliveries, newest first.
    async fn list_deliveries(&self, q: &DeliveryQuery) -> Result<Vec<Delivery>>;

    /// How many deliveries a project has waiting.
    async fn pending_deliveries(&self, project: &str) -> Result<u64>;

    /// Delete the deliveries that ended, either way, and last changed before
    /// `before`. A pending one is never deleted.
    async fn prune_deliveries(&self, before: OffsetDateTime) -> Result<u64>;
}
