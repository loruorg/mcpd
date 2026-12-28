//! Datasets, their cases and history, and experiments, on SQLite.

use super::be;
use super::convert::{dec, enc, from_nanos, json_in, json_out, to_nanos};
use super::queries::owner_of;
use crate::cases::{change_row, changes_for, emptied, empty_version, Reach};
use crate::{correlation_of, CaseState, DocKind, Error, ExperimentCase, Result};
use mcpd_core::{Dataset, DatasetItem, DatasetItemChange, DatasetItemChangeKind, Experiment};
use rusqlite::{Connection, OptionalExtension};
use serde_json::Value;
use std::str::FromStr;
use time::OffsetDateTime;

/// The columns version 9 adds, by table. A released database has already run
/// `schema.sql`, so `migrate` adds them one at a time.
pub(super) const COLUMNS_V9: [(&str, &str); 11] = [
    ("datasets", "input_schema TEXT"),
    ("datasets", "expected_schema TEXT"),
    ("dataset_items", "turns TEXT"),
    ("dataset_items", "tool_mocks TEXT"),
    ("dataset_items", "scorers TEXT"),
    ("experiments", "dataset_version INTEGER"),
    ("experiments", "scorers TEXT"),
    ("experiments", "config TEXT"),
    ("experiments", "pass_marks TEXT"),
    ("experiments", "verdict TEXT"),
    ("experiments", "workflow TEXT"),
];

const ITEM_COLUMNS: &str =
    "item_id, dataset_id, input, expected, metadata, source_trace_id, turns, tool_mocks, scorers";

pub(super) fn put_dataset_sync(conn: &Connection, d: &Dataset) -> Result<()> {
    // An upsert that leaves the count and the creation time of a stored row
    // alone: both are the store's, and a rename must not reset either.
    conn.execute(
        "INSERT INTO datasets
         (dataset_id, name, description, item_count, created_at, project, environment,
          input_schema, expected_schema)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)
         ON CONFLICT (dataset_id) DO UPDATE SET
            name = excluded.name, description = excluded.description,
            project = excluded.project, environment = excluded.environment,
            input_schema = excluded.input_schema, expected_schema = excluded.expected_schema",
        rusqlite::params![
            d.dataset_id,
            d.name,
            d.description,
            d.item_count,
            to_nanos(d.created_at),
            d.correlation.project,
            d.correlation.environment,
            json_out(&d.input_schema),
            json_out(&d.expected_schema),
        ],
    )
    .map_err(be)?;
    Ok(())
}

pub(super) fn list_datasets_sync(conn: &Connection, project: &str) -> Result<Vec<Dataset>> {
    let mut stmt = conn
        .prepare(
            "SELECT dataset_id, name, description, item_count, created_at, project, environment,
                    input_schema, expected_schema
             FROM datasets WHERE project = ?1 ORDER BY created_at DESC, dataset_id",
        )
        .map_err(be)?;
    let rows = stmt
        .query_map([project], |r| {
            Ok(Dataset {
                dataset_id: r.get(0)?,
                name: r.get(1)?,
                description: r.get(2)?,
                item_count: r.get::<_, i64>(3)?.max(0) as u32,
                created_at: from_nanos(r.get(4)?),
                correlation: correlation_of(r.get(5)?, r.get(6)?),
                input_schema: json_in(r.get(7)?),
                expected_schema: json_in(r.get(8)?),
            })
        })
        .map_err(be)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(be)?;
    Ok(rows)
}

fn row_to_item(r: &rusqlite::Row<'_>) -> rusqlite::Result<DatasetItem> {
    Ok(DatasetItem {
        item_id: r.get(0)?,
        dataset_id: r.get(1)?,
        input: json_in(r.get(2)?).unwrap_or(Value::Null),
        expected: json_in(r.get(3)?),
        metadata: json_in(r.get(4)?),
        source_trace_id: r.get(5)?,
        turns: dec(r.get(6)?),
        tool_mocks: dec(r.get(7)?),
        scorers: dec(r.get(8)?),
    })
}

pub(super) fn item_sync(
    conn: &Connection,
    dataset_id: &str,
    item_id: &str,
) -> Result<Option<DatasetItem>> {
    conn.prepare_cached(&format!(
        "SELECT {ITEM_COLUMNS} FROM dataset_items WHERE item_id = ?1 AND dataset_id = ?2"
    ))
    .map_err(be)?
    .query_row([item_id, dataset_id], row_to_item)
    .optional()
    .map_err(be)
}

fn write_items(conn: &Connection, dataset_id: &str, items: &[DatasetItem]) -> Result<()> {
    let mut stmt = conn
        .prepare_cached(&format!(
            "INSERT OR REPLACE INTO dataset_items ({ITEM_COLUMNS})
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)"
        ))
        .map_err(be)?;
    for it in items {
        stmt.execute(rusqlite::params![
            it.item_id,
            dataset_id,
            it.input.to_string(),
            json_out(&it.expected),
            json_out(&it.metadata),
            it.source_trace_id,
            enc(&it.turns),
            enc(&it.tool_mocks),
            enc(&it.scorers),
        ])
        .map_err(be)?;
    }
    Ok(())
}

fn write_changes(conn: &Connection, rows: &[DatasetItemChange]) -> Result<()> {
    let mut stmt = conn
        .prepare_cached(
            "INSERT OR REPLACE INTO dataset_item_changes
             (change_id, dataset_id, item_id, change, item, source_trace_id, changed_by, changed_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
        )
        .map_err(be)?;
    for c in rows {
        stmt.execute(rusqlite::params![
            c.change_id,
            c.dataset_id,
            c.item_id,
            c.change.as_str(),
            serde_json::to_string(&c.item).map_err(|e| Error::Backend(e.to_string()))?,
            c.item.source_trace_id,
            c.changed_by,
            to_nanos(c.changed_at),
        ])
        .map_err(be)?;
    }
    Ok(())
}

/// Counted rather than incremented, so a replaced case does not inflate it.
fn recount(conn: &Connection, dataset_id: &str) -> Result<()> {
    conn.execute(
        "UPDATE datasets SET item_count =
           (SELECT COUNT(*) FROM dataset_items WHERE dataset_id = ?1)
         WHERE dataset_id = ?1",
        [dataset_id],
    )
    .map_err(be)?;
    Ok(())
}

pub(super) fn add_items_sync(
    conn: &mut Connection,
    dataset_id: &str,
    items: &[DatasetItem],
    by: Option<&str>,
    now: OffsetDateTime,
) -> Result<u32> {
    let tx = conn.transaction().map_err(be)?;
    let mut held = Vec::new();
    {
        let mut owner = tx
            .prepare_cached("SELECT dataset_id FROM dataset_items WHERE item_id = ?1")
            .map_err(be)?;
        for it in items {
            let of = owner_of(&mut owner, [&it.item_id])?;
            if crate::foreign(of.as_deref(), dataset_id) {
                return Err(crate::item_taken(&it.item_id));
            }
            if of.is_some() {
                held.extend(item_sync(&tx, dataset_id, &it.item_id)?);
            }
        }
    }
    write_changes(&tx, &changes_for(dataset_id, items, &held, by, now))?;
    write_items(&tx, dataset_id, items)?;
    recount(&tx, dataset_id)?;
    tx.commit().map_err(be)?;
    Ok(items.len() as u32)
}

pub(super) fn list_items_sync(
    conn: &Connection,
    dataset_id: &str,
    limit: u32,
) -> Result<Vec<DatasetItem>> {
    let mut stmt = conn
        .prepare(&format!(
            "SELECT {ITEM_COLUMNS} FROM dataset_items WHERE dataset_id = ?1
             ORDER BY item_id LIMIT ?2"
        ))
        .map_err(be)?;
    let rows = stmt
        .query_map(rusqlite::params![dataset_id, limit.clamp(1, 5001)], row_to_item)
        .map_err(be)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(be)?;
    Ok(rows)
}

pub(super) fn delete_item_sync(
    conn: &mut Connection,
    project: &str,
    dataset_id: &str,
    item_id: &str,
    purge: bool,
    by: Option<&str>,
    now: OffsetDateTime,
) -> Result<bool> {
    let tx = conn.transaction().map_err(be)?;
    let held = item_sync(&tx, dataset_id, item_id)?;
    tx.execute(
        "DELETE FROM dataset_items WHERE item_id = ?1 AND dataset_id = ?2",
        [item_id, dataset_id],
    )
    .map_err(be)?;
    let mut found = held.is_some();
    if purge {
        found |= tx
            .execute(
                "DELETE FROM dataset_item_changes WHERE dataset_id = ?1 AND item_id = ?2",
                [dataset_id, item_id],
            )
            .map_err(be)?
            > 0;
        found |= empty_versions(&tx, project, Some(dataset_id), &Reach::Case(item_id))?;
    } else if let Some(item) = held {
        write_changes(&tx, &[change_row(DatasetItemChangeKind::Deleted, item, by, now)])?;
    }
    recount(&tx, dataset_id)?;
    tx.commit().map_err(be)?;
    Ok(found)
}

pub(super) fn list_changes_sync(
    conn: &Connection,
    dataset_id: &str,
    item_id: &str,
    limit: u32,
) -> Result<Vec<DatasetItemChange>> {
    let mut stmt = conn
        .prepare(
            "SELECT change_id, dataset_id, item_id, change, item, changed_by, changed_at
             FROM dataset_item_changes WHERE dataset_id = ?1 AND item_id = ?2
             ORDER BY changed_at DESC, change_id LIMIT ?3",
        )
        .map_err(be)?;
    let rows = stmt
        .query_map(rusqlite::params![dataset_id, item_id, limit.clamp(1, 500)], |r| {
            Ok(DatasetItemChange {
                change_id: r.get(0)?,
                dataset_id: r.get(1)?,
                item_id: r.get(2)?,
                change: r.get::<_, String>(3)?.parse().unwrap_or(DatasetItemChangeKind::Updated),
                item: serde_json::from_str(&r.get::<_, String>(4)?).map_err(|e| {
                    rusqlite::Error::FromSqlConversionFailure(
                        4,
                        rusqlite::types::Type::Text,
                        Box::new(e),
                    )
                })?,
                changed_by: r.get(5)?,
                changed_at: from_nanos(r.get(6)?),
            })
        })
        .map_err(be)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(be)?;
    Ok(rows)
}

pub(super) fn delete_dataset_sync(
    conn: &mut Connection,
    project: &str,
    dataset_id: &str,
) -> Result<Option<u32>> {
    let tx = conn.transaction().map_err(be)?;
    let gone = tx
        .execute(
            "DELETE FROM datasets WHERE dataset_id = ?1 AND project = ?2",
            [dataset_id, project],
        )
        .map_err(be)?;
    if gone == 0 {
        return Ok(None);
    }
    let items =
        tx.execute("DELETE FROM dataset_items WHERE dataset_id = ?1", [dataset_id]).map_err(be)?;
    tx.execute("DELETE FROM dataset_item_changes WHERE dataset_id = ?1", [dataset_id])
        .map_err(be)?;
    tx.execute(
        "DELETE FROM documents WHERE project = ?1 AND kind = ?2 AND id = ?3",
        [project, DocKind::DatasetVersion.as_str(), dataset_id],
    )
    .map_err(be)?;
    tx.commit().map_err(be)?;
    Ok(Some(items as u32))
}

/// Empty the cases `reach` covers in the project's frozen versions.
fn empty_versions(
    conn: &Connection,
    project: &str,
    dataset_id: Option<&str>,
    reach: &Reach<'_>,
) -> Result<bool> {
    let mut stmt = conn
        .prepare(
            "SELECT id, version, body FROM documents
             WHERE project = ?1 AND kind = ?2 AND (?3 IS NULL OR id = ?3)",
        )
        .map_err(be)?;
    let mut rows = stmt
        .query(rusqlite::params![project, DocKind::DatasetVersion.as_str(), dataset_id])
        .map_err(be)?;
    let mut rewritten = Vec::new();
    while let Some(r) = rows.next().map_err(be)? {
        let (id, version, body): (String, i64, String) =
            (r.get(0).map_err(be)?, r.get(1).map_err(be)?, r.get(2).map_err(be)?);
        let Ok(mut body) = serde_json::from_str::<Value>(&body) else { continue };
        if empty_version(&mut body, reach) {
            rewritten.push((id, version, body.to_string()));
        }
    }
    drop(rows);
    for (id, version, body) in &rewritten {
        conn.execute(
            "UPDATE documents SET body = ?5
             WHERE project = ?1 AND kind = ?2 AND id = ?3 AND version = ?4",
            rusqlite::params![project, DocKind::DatasetVersion.as_str(), id, version, body],
        )
        .map_err(be)?;
    }
    Ok(!rewritten.is_empty())
}

/// Empty every copy of a case captured from an erased run: the case itself,
/// its history and the frozen versions that hold it. Returns how many current
/// cases were emptied and the datasets they are in.
///
/// A captured case keeps a verbatim copy of a production input, so erasing the
/// run and leaving the copy would leave the subject's words in the dataset.
/// The case is emptied rather than deleted: somebody put it there to keep a
/// bug from coming back, and destroying it silently is its own harm. The link
/// to the run goes with the payload, which is also what makes a repeat erasure
/// a no-op instead of reporting the same cases again.
///
/// Only datasets in this project are reached. A case captured into another
/// project's dataset is out of scope, and the caller is told the erasure was
/// bounded to one project.
pub(super) fn erase_captured(
    tx: &Connection,
    project: &str,
    runs: &std::collections::HashSet<String>,
) -> Result<(u32, Vec<String>)> {
    if runs.is_empty() {
        return Ok((0, Vec::new()));
    }
    let reach = Reach::CapturedFrom(runs);
    let owned = "dataset_id IN (SELECT dataset_id FROM datasets WHERE project = ?1)
                 AND source_trace_id IN (SELECT trace_id FROM erasure_targets)";
    let items: Vec<DatasetItem> = tx
        .prepare(&format!("SELECT {ITEM_COLUMNS} FROM dataset_items WHERE {owned}"))
        .map_err(be)?
        .query_map([project], row_to_item)
        .map_err(be)?
        .collect::<rusqlite::Result<_>>()
        .map_err(be)?;
    for it in &items {
        write_items(tx, &it.dataset_id, &[emptied(it)])?;
    }
    let history: Vec<(String, String)> = tx
        .prepare(&format!("SELECT change_id, item FROM dataset_item_changes WHERE {owned}"))
        .map_err(be)?
        .query_map([project], |r| Ok((r.get(0)?, r.get(1)?)))
        .map_err(be)?
        .collect::<rusqlite::Result<_>>()
        .map_err(be)?;
    for (id, item) in &history {
        let body = serde_json::from_str::<DatasetItem>(item)
            .ok()
            .and_then(|i| serde_json::to_string(&emptied(&i)).ok());
        tx.execute(
            "UPDATE dataset_item_changes SET item = COALESCE(?2, ''), source_trace_id = NULL
             WHERE change_id = ?1",
            rusqlite::params![id, body],
        )
        .map_err(be)?;
    }
    empty_versions(tx, project, None, &reach)?;
    let mut datasets: Vec<String> = items.iter().map(|i| i.dataset_id.clone()).collect();
    datasets.sort();
    datasets.dedup();
    Ok((items.len() as u32, datasets))
}

// ------------------------------------------------------------ experiments ---

pub(super) fn put_experiment_sync(conn: &Connection, e: &Experiment) -> Result<()> {
    let owner: Option<String> = conn
        .query_row(
            "SELECT project FROM experiments WHERE experiment_id = ?1",
            [&e.experiment_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(be)?;
    if crate::foreign(owner.as_deref(), &e.correlation.project) {
        return Err(crate::experiment_taken(&e.experiment_id));
    }
    conn.execute(
        "INSERT OR REPLACE INTO experiments
         (experiment_id, name, dataset_id, status, started_at, finished_at, item_count,
          summary, baseline_id, cost_json, error, metadata, project, environment,
          dataset_version, scorers, config, pass_marks, verdict, workflow)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20)",
        rusqlite::params![
            e.experiment_id,
            e.name,
            e.dataset_id,
            e.status.as_str(),
            e.started_at.map(to_nanos),
            e.finished_at.map(to_nanos),
            e.item_count,
            json_out(&e.summary),
            e.baseline_id,
            enc(&e.cost),
            e.error,
            json_out(&e.metadata),
            e.correlation.project,
            e.correlation.environment,
            e.dataset_version,
            enc(&e.scorers),
            enc(&e.config),
            enc(&e.pass_marks),
            enc(&e.verdict),
            enc(&e.workflow),
        ],
    )
    .map_err(be)?;
    Ok(())
}

pub(super) fn list_experiments_sync(conn: &Connection, project: &str) -> Result<Vec<Experiment>> {
    experiments_sync(conn, "project = ?1", &[&project])
}

pub(super) fn running_experiments_sync(conn: &Connection) -> Result<Vec<Experiment>> {
    experiments_sync(conn, "status = 'running' AND workflow IS NOT NULL", &[])
}

fn experiments_sync(
    conn: &Connection,
    filter: &str,
    binds: &[&dyn rusqlite::ToSql],
) -> Result<Vec<Experiment>> {
    let mut stmt = conn
        .prepare(&format!(
            "SELECT experiment_id, name, dataset_id, status, started_at, finished_at,
                    item_count, summary, baseline_id, cost_json, error, metadata,
                    project, environment, dataset_version, scorers, config, pass_marks,
                    verdict, workflow
             FROM experiments WHERE {filter}
             ORDER BY COALESCE(started_at, 0) DESC, experiment_id"
        ))
        .map_err(be)?;
    let rows = stmt
        .query_map(binds, |r| {
            Ok(Experiment {
                experiment_id: r.get(0)?,
                name: r.get(1)?,
                dataset_id: r.get(2)?,
                status: mcpd_core::ExperimentStatus::from_str(&r.get::<_, String>(3)?)
                    .unwrap_or(mcpd_core::ExperimentStatus::Pending),
                started_at: r.get::<_, Option<i64>>(4)?.map(from_nanos),
                finished_at: r.get::<_, Option<i64>>(5)?.map(from_nanos),
                item_count: r.get::<_, i64>(6)?.max(0) as u32,
                summary: json_in(r.get(7)?),
                baseline_id: r.get(8)?,
                cost: dec(r.get(9)?),
                error: r.get(10)?,
                metadata: json_in(r.get(11)?),
                correlation: correlation_of(r.get(12)?, r.get(13)?),
                dataset_version: r.get(14)?,
                scorers: dec(r.get(15)?),
                config: dec(r.get(16)?),
                pass_marks: dec(r.get(17)?),
                verdict: dec(r.get(18)?),
                workflow: dec(r.get(19)?),
            })
        })
        .map_err(be)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(be)?;
    Ok(rows)
}

pub(super) fn delete_experiment_sync(
    conn: &mut Connection,
    project: &str,
    id: &str,
) -> Result<bool> {
    let tx = conn.transaction().map_err(be)?;
    let mut gone = 0;
    for table in ["experiment_cases", "experiments"] {
        gone = tx
            .execute(
                &format!("DELETE FROM {table} WHERE experiment_id = ?1 AND project = ?2"),
                [id, project],
            )
            .map_err(be)?;
    }
    tx.commit().map_err(be)?;
    Ok(gone > 0)
}

pub(super) fn put_case_sync(conn: &Connection, project: &str, c: &ExperimentCase) -> Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO experiment_cases
         (project, experiment_id, item_id, turn, run_id, trace_id, state)
         VALUES (?1,?2,?3,?4,?5,?6,?7)",
        rusqlite::params![
            project,
            c.experiment_id,
            c.item_id,
            c.turn,
            c.run_id,
            c.trace_id,
            c.state.as_str()
        ],
    )
    .map_err(be)?;
    Ok(())
}

pub(super) fn list_cases_sync(
    conn: &Connection,
    project: &str,
    experiment_id: &str,
) -> Result<Vec<ExperimentCase>> {
    let rows = conn
        .prepare_cached(
            "SELECT item_id, turn, run_id, trace_id, state FROM experiment_cases
             WHERE project = ?1 AND experiment_id = ?2 ORDER BY item_id, turn",
        )
        .map_err(be)?
        .query_map([project, experiment_id], |r| {
            Ok(ExperimentCase {
                experiment_id: experiment_id.to_owned(),
                item_id: r.get(0)?,
                turn: r.get(1)?,
                run_id: r.get(2)?,
                trace_id: r.get(3)?,
                state: CaseState::read(&r.get::<_, String>(4)?),
            })
        })
        .map_err(be)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(be)?;
    Ok(rows)
}

pub(super) fn erase_project_records_sync(conn: &mut Connection, project: &str) -> Result<()> {
    let tx = conn.transaction().map_err(be)?;
    let owned = "dataset_id IN (SELECT dataset_id FROM datasets WHERE project = ?1)";
    for sql in [
        format!("DELETE FROM dataset_item_changes WHERE {owned}"),
        format!("DELETE FROM dataset_items WHERE {owned}"),
        "DELETE FROM datasets WHERE project = ?1".to_owned(),
        "DELETE FROM experiment_cases WHERE project = ?1".to_owned(),
        "DELETE FROM experiments WHERE project = ?1".to_owned(),
        "DELETE FROM document_labels WHERE project = ?1".to_owned(),
        "DELETE FROM documents WHERE project = ?1".to_owned(),
        "DELETE FROM project_documents WHERE project = ?1".to_owned(),
        "DELETE FROM deliveries WHERE project = ?1".to_owned(),
    ] {
        tx.execute(&sql, [project]).map_err(be)?;
    }
    tx.commit().map_err(be)
}
