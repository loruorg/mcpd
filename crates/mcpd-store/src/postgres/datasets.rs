//! Datasets, their cases and history, and experiments, on Postgres.

use super::{be, dec, enc, from_nanos, json_in, json_out, to_nanos, PostgresStore};
use crate::cases::{change_row, changes_for, emptied, empty_version, Reach};
use crate::{correlation_of, CaseState, DocKind, Error, ExperimentCase, Result};
use deadpool_postgres::GenericClient;
use mcpd_core::{Cost, Dataset, DatasetItem, DatasetItemChange, DatasetItemChangeKind, Experiment};
use serde_json::Value;
use std::collections::HashSet;
use std::str::FromStr;
use time::OffsetDateTime;
use tokio_postgres::Row;

const ITEM_COLUMNS: &str =
    "item_id, dataset_id, input, expected, metadata, source_trace_id, turns, tool_mocks, scorers";

fn row_to_item(r: &Row) -> DatasetItem {
    DatasetItem {
        item_id: r.get(0),
        dataset_id: r.get(1),
        input: json_in(r.get(2)).unwrap_or(Value::Null),
        expected: json_in(r.get(3)),
        metadata: json_in(r.get(4)),
        source_trace_id: r.get(5),
        turns: dec(r.get(6)),
        tool_mocks: dec(r.get(7)),
        scorers: dec(r.get(8)),
    }
}

async fn write_items(
    db: &impl GenericClient,
    dataset_id: &str,
    items: &[DatasetItem],
) -> Result<()> {
    let stmt = db
        .prepare(&format!(
            "INSERT INTO dataset_items ({ITEM_COLUMNS}) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9)
             ON CONFLICT (item_id) DO UPDATE SET
                input = EXCLUDED.input, expected = EXCLUDED.expected,
                metadata = EXCLUDED.metadata, source_trace_id = EXCLUDED.source_trace_id,
                turns = EXCLUDED.turns, tool_mocks = EXCLUDED.tool_mocks,
                scorers = EXCLUDED.scorers
             WHERE dataset_items.dataset_id = EXCLUDED.dataset_id"
        ))
        .await
        .map_err(be)?;
    for it in items {
        let stored = db
            .execute(
                &stmt,
                &[
                    &it.item_id,
                    &dataset_id,
                    &it.input.to_string(),
                    &json_out(&it.expected),
                    &json_out(&it.metadata),
                    &it.source_trace_id,
                    &enc(&it.turns),
                    &enc(&it.tool_mocks),
                    &enc(&it.scorers),
                ],
            )
            .await
            .map_err(be)?;
        // Another dataset took the id between the check and this write.
        if stored == 0 {
            return Err(crate::item_taken(&it.item_id));
        }
    }
    Ok(())
}

async fn write_changes(db: &impl GenericClient, rows: &[DatasetItemChange]) -> Result<()> {
    if rows.is_empty() {
        return Ok(());
    }
    let stmt = db
        .prepare(
            "INSERT INTO dataset_item_changes
             (change_id, dataset_id, item_id, change, item, source_trace_id, changed_by, changed_at)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8)",
        )
        .await
        .map_err(be)?;
    for c in rows {
        let item = serde_json::to_string(&c.item).map_err(|e| Error::Backend(e.to_string()))?;
        db.execute(
            &stmt,
            &[
                &c.change_id,
                &c.dataset_id,
                &c.item_id,
                &c.change.as_str(),
                &item,
                &c.item.source_trace_id,
                &c.changed_by,
                &to_nanos(c.changed_at),
            ],
        )
        .await
        .map_err(be)?;
    }
    Ok(())
}

/// Counted rather than incremented, so a retried write does not inflate it.
async fn recount(db: &impl GenericClient, dataset_id: &str) -> Result<()> {
    db.execute(
        "UPDATE datasets SET item_count =
            (SELECT COUNT(*) FROM dataset_items WHERE dataset_id = $1)
         WHERE dataset_id = $1",
        &[&dataset_id],
    )
    .await
    .map_err(be)?;
    Ok(())
}

/// Empty the cases `reach` covers in the project's frozen versions.
async fn empty_versions(
    db: &impl GenericClient,
    project: &str,
    dataset_id: Option<&str>,
    reach: &Reach<'_>,
) -> Result<bool> {
    let kind = DocKind::DatasetVersion.as_str();
    let rows = db
        .query(
            "SELECT id, version, body FROM documents
             WHERE project = $1 AND kind = $2 AND ($3::text IS NULL OR id = $3) FOR UPDATE",
            &[&project, &kind, &dataset_id],
        )
        .await
        .map_err(be)?;
    let mut changed = false;
    for r in &rows {
        let (id, version, body): (String, i64, String) = (r.get(0), r.get(1), r.get(2));
        let Ok(mut body) = serde_json::from_str::<Value>(&body) else { continue };
        if !empty_version(&mut body, reach) {
            continue;
        }
        changed = true;
        db.execute(
            "UPDATE documents SET body = $5
             WHERE project = $1 AND kind = $2 AND id = $3 AND version = $4",
            &[&project, &kind, &id, &version, &body.to_string()],
        )
        .await
        .map_err(be)?;
    }
    Ok(changed)
}

/// Empty every copy of a case captured from an erased run: the case itself,
/// its history and the frozen versions that hold it. Returns how many current
/// cases were emptied and the datasets they are in. Reads the runs from the
/// transaction's `erasure_targets`.
///
/// A captured case keeps a verbatim copy of a production input, so erasing the
/// run and leaving the copy would leave the subject's words in the dataset.
/// The case is emptied rather than deleted: somebody put it there to keep a
/// bug from coming back, and destroying it silently is its own harm. The link
/// to the run goes with the payload, which is also what makes a repeat erasure
/// a no-op instead of reporting the same cases again.
pub(super) async fn erase_captured(
    tx: &impl GenericClient,
    project: &str,
) -> Result<(u32, Vec<String>)> {
    let runs: HashSet<String> = tx
        .query("SELECT trace_id FROM erasure_targets", &[])
        .await
        .map_err(be)?
        .iter()
        .map(|r| r.get(0))
        .collect();
    if runs.is_empty() {
        return Ok((0, Vec::new()));
    }
    let reach = Reach::CapturedFrom(&runs);
    let owned = "dataset_id IN (SELECT dataset_id FROM datasets WHERE project = $1)
                 AND source_trace_id IN (SELECT trace_id FROM erasure_targets)";
    let items: Vec<DatasetItem> = tx
        .query(
            &format!("SELECT {ITEM_COLUMNS} FROM dataset_items WHERE {owned} FOR UPDATE"),
            &[&project],
        )
        .await
        .map_err(be)?
        .iter()
        .map(row_to_item)
        .collect();
    for it in &items {
        write_items(tx, &it.dataset_id, &[emptied(it)]).await?;
    }
    let history = tx
        .query(
            &format!("SELECT change_id, item FROM dataset_item_changes WHERE {owned}"),
            &[&project],
        )
        .await
        .map_err(be)?;
    for r in &history {
        let (id, item): (String, String) = (r.get(0), r.get(1));
        let item: DatasetItem =
            serde_json::from_str(&item).map_err(|e| Error::Backend(e.to_string()))?;
        let body =
            serde_json::to_string(&emptied(&item)).map_err(|e| Error::Backend(e.to_string()))?;
        tx.execute(
            "UPDATE dataset_item_changes SET item = $2, source_trace_id = NULL
             WHERE change_id = $1",
            &[&id, &body],
        )
        .await
        .map_err(be)?;
    }
    empty_versions(tx, project, None, &reach).await?;
    let mut datasets: Vec<String> = items.iter().map(|i| i.dataset_id.clone()).collect();
    datasets.sort();
    datasets.dedup();
    Ok((u32::try_from(items.len()).unwrap_or(u32::MAX), datasets))
}

impl PostgresStore {
    pub(super) async fn pg_put_dataset(&self, d: &Dataset) -> Result<()> {
        let conn = self.conn().await?;
        // The count and the creation time of a stored row are the store's, and
        // a rename must not reset either.
        conn.execute(
            "INSERT INTO datasets (dataset_id, name, description, item_count, created_at,
                project, environment, input_schema, expected_schema)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9)
             ON CONFLICT (dataset_id) DO UPDATE SET
                name = EXCLUDED.name, description = EXCLUDED.description,
                project = EXCLUDED.project, environment = EXCLUDED.environment,
                input_schema = EXCLUDED.input_schema,
                expected_schema = EXCLUDED.expected_schema",
            &[
                &d.dataset_id,
                &d.name,
                &d.description,
                &i64::from(d.item_count),
                &to_nanos(d.created_at),
                &d.correlation.project,
                &d.correlation.environment,
                &json_out(&d.input_schema),
                &json_out(&d.expected_schema),
            ],
        )
        .await
        .map_err(be)?;
        Ok(())
    }

    pub(super) async fn pg_list_datasets(&self, project: &str) -> Result<Vec<Dataset>> {
        let conn = self.conn().await?;
        Ok(conn
            .query(
                "SELECT dataset_id, name, description, item_count, created_at, project,
                        environment, input_schema, expected_schema
                 FROM datasets WHERE project = $1 ORDER BY created_at DESC, dataset_id",
                &[&project],
            )
            .await
            .map_err(be)?
            .iter()
            .map(|r| Dataset {
                dataset_id: r.get(0),
                name: r.get(1),
                description: r.get(2),
                item_count: r.get::<_, i64>(3).max(0) as u32,
                created_at: from_nanos(r.get(4)),
                correlation: correlation_of(r.get(5), r.get(6)),
                input_schema: json_in(r.get(7)),
                expected_schema: json_in(r.get(8)),
            })
            .collect())
    }

    pub(super) async fn pg_add_items(
        &self,
        dataset_id: &str,
        items: &[DatasetItem],
        by: Option<&str>,
    ) -> Result<u32> {
        let mut conn = self.conn().await?;
        let tx = conn.transaction().await.map_err(be)?;
        // Locked, so two writers of one case take turns and the history says
        // what each of them replaced.
        let ids: Vec<&str> = items.iter().map(|it| it.item_id.as_str()).collect();
        let held: Vec<DatasetItem> = tx
            .query(
                &format!(
                    "SELECT {ITEM_COLUMNS} FROM dataset_items
                     WHERE item_id = ANY($1) ORDER BY item_id FOR UPDATE"
                ),
                &[&ids],
            )
            .await
            .map_err(be)?
            .iter()
            .map(row_to_item)
            .collect();
        // An item id another dataset holds is refused before anything is
        // written.
        if let Some(other) = held.iter().find(|i| i.dataset_id != dataset_id) {
            return Err(crate::item_taken(&other.item_id));
        }
        let changes = changes_for(dataset_id, items, &held, by, OffsetDateTime::now_utc());
        write_changes(&tx, &changes).await?;
        write_items(&tx, dataset_id, items).await?;
        recount(&tx, dataset_id).await?;
        tx.commit().await.map_err(be)?;
        Ok(u32::try_from(items.len()).unwrap_or(u32::MAX))
    }

    pub(super) async fn pg_list_items(
        &self,
        dataset_id: &str,
        limit: u32,
    ) -> Result<Vec<DatasetItem>> {
        let conn = self.conn().await?;
        Ok(conn
            .query(
                &format!(
                    "SELECT {ITEM_COLUMNS} FROM dataset_items
                     WHERE dataset_id = $1 ORDER BY item_id COLLATE \"C\" LIMIT $2"
                ),
                &[&dataset_id, &i64::from(limit.clamp(1, 5001))],
            )
            .await
            .map_err(be)?
            .iter()
            .map(row_to_item)
            .collect())
    }

    pub(super) async fn pg_item(
        &self,
        dataset_id: &str,
        item_id: &str,
    ) -> Result<Option<DatasetItem>> {
        let conn = self.conn().await?;
        Ok(conn
            .query_opt(
                &format!(
                    "SELECT {ITEM_COLUMNS} FROM dataset_items
                     WHERE item_id = $1 AND dataset_id = $2"
                ),
                &[&item_id, &dataset_id],
            )
            .await
            .map_err(be)?
            .map(|r| row_to_item(&r)))
    }

    pub(super) async fn pg_delete_item(
        &self,
        project: &str,
        dataset_id: &str,
        item_id: &str,
        purge: bool,
        by: Option<&str>,
    ) -> Result<bool> {
        let mut conn = self.conn().await?;
        let tx = conn.transaction().await.map_err(be)?;
        let held = tx
            .query_opt(
                &format!(
                    "DELETE FROM dataset_items WHERE item_id = $1 AND dataset_id = $2
                     RETURNING {ITEM_COLUMNS}"
                ),
                &[&item_id, &dataset_id],
            )
            .await
            .map_err(be)?
            .map(|r| row_to_item(&r));
        let mut found = held.is_some();
        if purge {
            found |= tx
                .execute(
                    "DELETE FROM dataset_item_changes WHERE dataset_id = $1 AND item_id = $2",
                    &[&dataset_id, &item_id],
                )
                .await
                .map_err(be)?
                > 0;
            found |= empty_versions(&tx, project, Some(dataset_id), &Reach::Case(item_id)).await?;
        } else if let Some(item) = held {
            let now = OffsetDateTime::now_utc();
            write_changes(&tx, &[change_row(DatasetItemChangeKind::Deleted, item, by, now)])
                .await?;
        }
        recount(&tx, dataset_id).await?;
        tx.commit().await.map_err(be)?;
        Ok(found)
    }

    pub(super) async fn pg_list_changes(
        &self,
        dataset_id: &str,
        item_id: &str,
        limit: u32,
    ) -> Result<Vec<DatasetItemChange>> {
        let conn = self.conn().await?;
        conn.query(
            "SELECT change_id, dataset_id, item_id, change, item, changed_by, changed_at
             FROM dataset_item_changes WHERE dataset_id = $1 AND item_id = $2
             ORDER BY changed_at DESC, change_id LIMIT $3",
            &[&dataset_id, &item_id, &i64::from(limit.clamp(1, 500))],
        )
        .await
        .map_err(be)?
        .iter()
        .map(|r| {
            Ok(DatasetItemChange {
                change_id: r.get(0),
                dataset_id: r.get(1),
                item_id: r.get(2),
                change: DatasetItemChangeKind::from_str(r.get(3))
                    .unwrap_or(DatasetItemChangeKind::Updated),
                item: serde_json::from_str(r.get(4)).map_err(|e| Error::Backend(e.to_string()))?,
                changed_by: r.get(5),
                changed_at: from_nanos(r.get(6)),
            })
        })
        .collect()
    }

    pub(super) async fn pg_delete_dataset(
        &self,
        project: &str,
        dataset_id: &str,
    ) -> Result<Option<u32>> {
        let mut conn = self.conn().await?;
        let tx = conn.transaction().await.map_err(be)?;
        let gone = tx
            .execute(
                "DELETE FROM datasets WHERE dataset_id = $1 AND project = $2",
                &[&dataset_id, &project],
            )
            .await
            .map_err(be)?;
        if gone == 0 {
            return Ok(None);
        }
        let items = tx
            .execute("DELETE FROM dataset_items WHERE dataset_id = $1", &[&dataset_id])
            .await
            .map_err(be)?;
        tx.execute("DELETE FROM dataset_item_changes WHERE dataset_id = $1", &[&dataset_id])
            .await
            .map_err(be)?;
        tx.execute(
            "DELETE FROM documents WHERE project = $1 AND kind = $2 AND id = $3",
            &[&project, &DocKind::DatasetVersion.as_str(), &dataset_id],
        )
        .await
        .map_err(be)?;
        tx.commit().await.map_err(be)?;
        Ok(Some(u32::try_from(items).unwrap_or(u32::MAX)))
    }

    pub(super) async fn pg_put_experiment(&self, e: &Experiment) -> Result<()> {
        let conn = self.conn().await?;
        let stored = conn
            .execute(
                "INSERT INTO experiments (experiment_id, name, dataset_id, status, started_at,
                    finished_at, item_count, summary, baseline_id, cost_json, error, metadata,
                    project, environment, dataset_version, scorers, config, pass_marks, verdict,
                    workflow)
                 VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19,$20)
                 ON CONFLICT (experiment_id) DO UPDATE SET
                    name = EXCLUDED.name, dataset_id = EXCLUDED.dataset_id,
                    status = EXCLUDED.status, started_at = EXCLUDED.started_at,
                    finished_at = EXCLUDED.finished_at, item_count = EXCLUDED.item_count,
                    summary = EXCLUDED.summary, baseline_id = EXCLUDED.baseline_id,
                    cost_json = EXCLUDED.cost_json, error = EXCLUDED.error,
                    metadata = EXCLUDED.metadata, environment = EXCLUDED.environment,
                    dataset_version = EXCLUDED.dataset_version, scorers = EXCLUDED.scorers,
                    config = EXCLUDED.config, pass_marks = EXCLUDED.pass_marks,
                    verdict = EXCLUDED.verdict, workflow = EXCLUDED.workflow
                 WHERE experiments.project = EXCLUDED.project",
                &[
                    &e.experiment_id,
                    &e.name,
                    &e.dataset_id,
                    &e.status.as_str(),
                    &e.started_at.map(to_nanos),
                    &e.finished_at.map(to_nanos),
                    &i64::from(e.item_count),
                    &json_out(&e.summary),
                    &e.baseline_id,
                    &enc(&e.cost),
                    &e.error,
                    &json_out(&e.metadata),
                    &e.correlation.project,
                    &e.correlation.environment,
                    &e.dataset_version.map(i64::from),
                    &enc(&e.scorers),
                    &enc(&e.config),
                    &enc(&e.pass_marks),
                    &enc(&e.verdict),
                    &enc(&e.workflow),
                ],
            )
            .await
            .map_err(be)?;
        if stored == 0 {
            return Err(crate::experiment_taken(&e.experiment_id));
        }
        Ok(())
    }

    pub(super) async fn pg_list_experiments(&self, project: &str) -> Result<Vec<Experiment>> {
        self.pg_experiments("project = $1", &[&project]).await
    }

    pub(super) async fn pg_running_experiments(&self) -> Result<Vec<Experiment>> {
        self.pg_experiments("status = 'running' AND workflow IS NOT NULL", &[]).await
    }

    async fn pg_experiments(
        &self,
        filter: &str,
        binds: &[&(dyn tokio_postgres::types::ToSql + Sync)],
    ) -> Result<Vec<Experiment>> {
        let conn = self.conn().await?;
        Ok(conn
            .query(
                &format!(
                    "SELECT experiment_id, name, dataset_id, status, started_at, finished_at,
                        item_count, summary, baseline_id, cost_json, error, metadata, project,
                        environment, dataset_version, scorers, config, pass_marks, verdict,
                        workflow
                 FROM experiments WHERE {filter}
                 ORDER BY started_at DESC NULLS LAST, experiment_id"
                ),
                binds,
            )
            .await
            .map_err(be)?
            .iter()
            .map(|r| Experiment {
                experiment_id: r.get(0),
                name: r.get(1),
                dataset_id: r.get(2),
                status: mcpd_core::ExperimentStatus::from_str(r.get::<_, &str>(3))
                    .unwrap_or(mcpd_core::ExperimentStatus::Running),
                started_at: r.get::<_, Option<i64>>(4).map(from_nanos),
                finished_at: r.get::<_, Option<i64>>(5).map(from_nanos),
                item_count: r.get::<_, i64>(6).max(0) as u32,
                summary: json_in(r.get(7)),
                baseline_id: r.get(8),
                cost: dec::<Cost>(r.get(9)),
                error: r.get(10),
                metadata: json_in(r.get(11)),
                correlation: correlation_of(r.get(12), r.get(13)),
                dataset_version: r.get::<_, Option<i64>>(14).and_then(|v| u32::try_from(v).ok()),
                scorers: dec(r.get(15)),
                config: dec(r.get(16)),
                pass_marks: dec(r.get(17)),
                verdict: dec(r.get(18)),
                workflow: dec(r.get(19)),
            })
            .collect())
    }

    pub(super) async fn pg_delete_experiment(&self, project: &str, id: &str) -> Result<bool> {
        let mut conn = self.conn().await?;
        let tx = conn.transaction().await.map_err(be)?;
        let mut gone = 0;
        for table in ["experiment_cases", "experiments"] {
            gone = tx
                .execute(
                    &format!("DELETE FROM {table} WHERE experiment_id = $1 AND project = $2"),
                    &[&id, &project],
                )
                .await
                .map_err(be)?;
        }
        tx.commit().await.map_err(be)?;
        Ok(gone > 0)
    }

    pub(super) async fn pg_put_case(&self, project: &str, c: &ExperimentCase) -> Result<()> {
        let conn = self.conn().await?;
        conn.execute(
            "INSERT INTO experiment_cases
             (project, experiment_id, item_id, turn, run_id, trace_id, state)
             VALUES ($1,$2,$3,$4,$5,$6,$7)
             ON CONFLICT (project, experiment_id, item_id, turn) DO UPDATE SET
                run_id = EXCLUDED.run_id, trace_id = EXCLUDED.trace_id, state = EXCLUDED.state",
            &[
                &project,
                &c.experiment_id,
                &c.item_id,
                &i64::from(c.turn),
                &c.run_id,
                &c.trace_id,
                &c.state.as_str(),
            ],
        )
        .await
        .map_err(be)?;
        Ok(())
    }

    pub(super) async fn pg_list_cases(
        &self,
        project: &str,
        experiment_id: &str,
    ) -> Result<Vec<ExperimentCase>> {
        let conn = self.conn().await?;
        Ok(conn
            .query(
                "SELECT item_id, turn, run_id, trace_id, state FROM experiment_cases
                 WHERE project = $1 AND experiment_id = $2 ORDER BY item_id COLLATE \"C\", turn",
                &[&project, &experiment_id],
            )
            .await
            .map_err(be)?
            .iter()
            .map(|r| ExperimentCase {
                experiment_id: experiment_id.to_owned(),
                item_id: r.get(0),
                turn: u32::try_from(r.get::<_, i64>(1)).unwrap_or(u32::MAX),
                run_id: r.get(2),
                trace_id: r.get(3),
                state: CaseState::read(r.get(4)),
            })
            .collect())
    }

    pub(super) async fn pg_erase_project_records(&self, project: &str) -> Result<()> {
        let mut conn = self.conn().await?;
        let tx = conn.transaction().await.map_err(be)?;
        let owned = "dataset_id IN (SELECT dataset_id FROM datasets WHERE project = $1)";
        for sql in [
            format!("DELETE FROM dataset_item_changes WHERE {owned}"),
            format!("DELETE FROM dataset_items WHERE {owned}"),
            "DELETE FROM datasets WHERE project = $1".to_owned(),
            "DELETE FROM experiment_cases WHERE project = $1".to_owned(),
            "DELETE FROM experiments WHERE project = $1".to_owned(),
            "DELETE FROM document_labels WHERE project = $1".to_owned(),
            "DELETE FROM documents WHERE project = $1".to_owned(),
            "DELETE FROM project_documents WHERE project = $1".to_owned(),
            "DELETE FROM deliveries WHERE project = $1".to_owned(),
        ] {
            tx.execute(&sql, &[&project]).await.map_err(be)?;
        }
        tx.commit().await.map_err(be)
    }
}
