//! The columns added to tables that already existed.
//!
//! Both schema files create what is missing and change nothing that is there,
//! so a table made by an earlier version keeps the columns it was made with.
//! This list is the difference. Each backend applies it before its schema
//! file, because an index in that file may name a column this list adds.
//!
//! A new table needs nothing here. A new column goes in both schema files and
//! in this list, and `an_old_database_gains_every_column` fails when one of
//! the three is forgotten.

use crate::db::Dialect;

/// What a column holds, in the words of each backend.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Holds {
    Text,
    Int,
}

/// One column an earlier version did not have.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Added {
    pub(crate) table: &'static str,
    pub(crate) column: &'static str,
    holds: Holds,
}

impl Added {
    /// The statement that adds it. On SQLite the caller has already found that
    /// the table exists and the column does not, because SQLite has no way to
    /// say so in the statement.
    pub(crate) fn statement(&self, dialect: Dialect) -> String {
        let Self { table, column, holds } = self;
        match dialect {
            Dialect::Sqlite => {
                let kind = match holds {
                    Holds::Text => "TEXT",
                    Holds::Int => "INTEGER",
                };
                format!("ALTER TABLE {table} ADD COLUMN {column} {kind}")
            }
            Dialect::Postgres => {
                let kind = match holds {
                    Holds::Text => "TEXT COLLATE \"C\"",
                    Holds::Int => "BIGINT",
                };
                format!("ALTER TABLE IF EXISTS {table} ADD COLUMN IF NOT EXISTS {column} {kind}")
            }
        }
    }
}

const fn text(table: &'static str, column: &'static str) -> Added {
    Added { table, column, holds: Holds::Text }
}

const fn int(table: &'static str, column: &'static str) -> Added {
    Added { table, column, holds: Holds::Int }
}

/// Every column added since the first schema each backend shipped, oldest
/// first.
pub(crate) const ADDED: &[Added] = &[
    text("waits", "message"),
    text("waits", "payload_schema"),
    text("runs", "schedule_id"),
    text("runs", "rerun_of"),
    text("runs", "rerun_from"),
    text("step_attempts", "state_patch"),
    text("step_attempts", "copied_from"),
    int("runs", "priority"),
    text("runs", "concurrency_key"),
    int("runs", "concurrency_limit"),
    text("runs", "concurrency_per"),
    int("runs", "slot_at"),
    text("runs", "on_end"),
    int("runs", "notify_at"),
    text("schedules", "on_end"),
    text("step_attempts", "resume"),
    text("waits", "on_timeout"),
];
