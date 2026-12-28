//! Datasets, their cases and history, and experiments, on ClickHouse.

use super::{json_text, opt, parse_json, parse_ts, quote, ts_str, ClickHouseStore};
use crate::cases::{change_row, changes_for, emptied, empty_version, Reach};
use crate::{correlation_of, CaseState, DocKind, Error, ExperimentCase, Result};
use mcpd_core::{
    Dataset, DatasetItem, DatasetItemChange, DatasetItemChangeKind, Experiment, ExperimentStatus,
};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::str::FromStr;
use time::OffsetDateTime;

const ITEM_COLUMNS: &str =
    "item_id, dataset_id, input, expected, metadata, source_trace_id, turns, tool_mocks, scorers";

/// How many ids one statement names, which keeps it well under the server's
/// 256 KiB limit on a query's length.
const IDS_PER_QUERY: usize = 1000;

fn enc<T: Serialize>(v: &Option<T>) -> String {
    v.as_ref().and_then(|v| serde_json::to_string(v).ok()).unwrap_or_default()
}

fn dec<T: DeserializeOwned>(s: &str) -> Option<T> {
    if s.is_empty() {
        None
    } else {
        serde_json::from_str(s).ok()
    }
}

fn present(v: &Option<Value>) -> Option<Value> {
    v.clone().filter(|v| !v.is_null())
}

#[derive(Deserialize)]
struct ItemRow {
    item_id: String,
    dataset_id: String,
    input: String,
    expected: String,
    metadata: String,
    source_trace_id: String,
    turns: String,
    tool_mocks: String,
    scorers: String,
}

impl From<ItemRow> for DatasetItem {
    fn from(r: ItemRow) -> Self {
        Self {
            item_id: r.item_id,
            dataset_id: r.dataset_id,
            input: parse_json(&r.input).unwrap_or(Value::Null),
            expected: parse_json(&r.expected),
            metadata: parse_json(&r.metadata),
            source_trace_id: opt(r.source_trace_id),
            turns: dec(&r.turns),
            tool_mocks: dec(&r.tool_mocks),
            scorers: dec(&r.scorers),
        }
    }
}

fn item_json(dataset_id: &str, i: &DatasetItem) -> String {
    json!({
        "item_id": i.item_id, "dataset_id": dataset_id,
        "input": i.input.to_string(),
        "expected": json_text(&present(&i.expected)),
        "metadata": json_text(&present(&i.metadata)),
        "source_trace_id": i.source_trace_id.clone().unwrap_or_default(),
        "turns": enc(&i.turns), "tool_mocks": enc(&i.tool_mocks), "scorers": enc(&i.scorers),
    })
    .to_string()
}

fn change_json(c: &DatasetItemChange) -> Result<String> {
    let item = serde_json::to_string(&c.item).map_err(|e| Error::Backend(e.to_string()))?;
    Ok(json!({
        "change_id": c.change_id, "dataset_id": c.dataset_id, "item_id": c.item_id,
        "change": c.change.as_str(), "item": item,
        "source_trace_id": c.item.source_trace_id.clone().unwrap_or_default(),
        "changed_by": c.changed_by.clone().unwrap_or_default(),
        "changed_at": ts_str(c.changed_at),
    })
    .to_string())
}

#[derive(Deserialize)]
struct ChangeRow {
    change_id: String,
    dataset_id: String,
    item_id: String,
    change: String,
    item: String,
    changed_by: String,
    changed_at: String,
}

impl TryFrom<ChangeRow> for DatasetItemChange {
    type Error = Error;
    fn try_from(r: ChangeRow) -> Result<Self> {
        Ok(Self {
            change_id: r.change_id,
            dataset_id: r.dataset_id,
            item_id: r.item_id,
            change: DatasetItemChangeKind::from_str(&r.change)
                .unwrap_or(DatasetItemChangeKind::Updated),
            item: serde_json::from_str(&r.item).map_err(|e| Error::Backend(e.to_string()))?,
            changed_by: opt(r.changed_by),
            changed_at: parse_ts(&r.changed_at),
        })
    }
}

const CHANGE_COLUMNS: &str = "change_id, dataset_id, item_id, change, item, changed_by, changed_at";

impl ClickHouseStore {
    async fn ch_insert(&self, table: &str, rows: Vec<String>) -> Result<()> {
        if rows.is_empty() {
            return Ok(());
        }
        self.post(
            &format!("INSERT INTO {} FORMAT JSONEachRow", self.table(table)),
            Some(rows.join("\n")),
        )
        .await
        .map(|_| ())
    }

    async fn ch_delete(&self, table: &str, predicate: &str) -> Result<()> {
        self.execute(&format!(
            "DELETE FROM {} WHERE {predicate} SETTINGS mutations_sync = 2",
            self.table(table)
        ))
        .await
    }

    pub(super) async fn ch_put_dataset(&self, d: &Dataset) -> Result<()> {
        let row = json!({
            "dataset_id": d.dataset_id, "name": d.name,
            "description": d.description.clone().unwrap_or_default(),
            "item_count": d.item_count, "created_at": ts_str(d.created_at),
            "project": d.correlation.project,
            "environment": d.correlation.environment.clone().unwrap_or_default(),
            "input_schema": json_text(&present(&d.input_schema)),
            "expected_schema": json_text(&present(&d.expected_schema)),
        });
        self.ch_insert("datasets", vec![row.to_string()]).await
    }

    pub(super) async fn ch_list_datasets(&self, project: &str) -> Result<Vec<Dataset>> {
        #[derive(Deserialize)]
        struct Row {
            dataset_id: String,
            name: String,
            description: String,
            created_at: String,
            project: String,
            environment: String,
            input_schema: String,
            expected_schema: String,
        }
        #[derive(Deserialize)]
        struct Count {
            dataset_id: String,
            n: u32,
        }
        let rows: Vec<Row> = self
            .select(&format!(
                "SELECT dataset_id, name, description, created_at, project, environment,
                        input_schema, expected_schema
                 FROM {} FINAL WHERE project = {} ORDER BY created_at DESC, dataset_id",
                self.table("datasets"),
                quote(project)
            ))
            .await?;
        // Counted on every read. The column holds what the caller sent, and an
        // insert here cannot update a row of another table in one step.
        let counts: HashMap<String, u32> = self
            .select::<Count>(&format!(
                "SELECT dataset_id, toUInt32(count()) AS n FROM {} FINAL
                 WHERE dataset_id IN (SELECT dataset_id FROM {} WHERE project = {})
                 GROUP BY dataset_id",
                self.table("dataset_items"),
                self.table("datasets"),
                quote(project)
            ))
            .await?
            .into_iter()
            .map(|c| (c.dataset_id, c.n))
            .collect();
        Ok(rows
            .into_iter()
            .map(|r| Dataset {
                item_count: counts.get(&r.dataset_id).copied().unwrap_or(0),
                dataset_id: r.dataset_id,
                name: r.name,
                description: opt(r.description),
                created_at: parse_ts(&r.created_at),
                correlation: correlation_of(r.project, opt(r.environment)),
                input_schema: parse_json(&r.input_schema),
                expected_schema: parse_json(&r.expected_schema),
            })
            .collect())
    }

    async fn ch_items(&self, predicate: &str) -> Result<Vec<DatasetItem>> {
        Ok(self
            .select::<ItemRow>(&format!(
                "SELECT {ITEM_COLUMNS} FROM {} FINAL WHERE {predicate}",
                self.table("dataset_items")
            ))
            .await?
            .into_iter()
            .map(DatasetItem::from)
            .collect())
    }

    pub(super) async fn ch_add_items(
        &self,
        dataset_id: &str,
        items: &[DatasetItem],
        by: Option<&str>,
    ) -> Result<u32> {
        let mut held = Vec::new();
        for ids in items.chunks(IDS_PER_QUERY) {
            let list = ids.iter().map(|i| quote(&i.item_id)).collect::<Vec<_>>().join(", ");
            held.extend(
                self.ch_items(&format!(
                    "dataset_id = {} AND item_id IN ({list})",
                    quote(dataset_id)
                ))
                .await?,
            );
        }
        let changes = changes_for(dataset_id, items, &held, by, OffsetDateTime::now_utc());
        // The case first: a history row for a write that then failed would
        // describe a change nobody can find.
        self.ch_insert("dataset_items", items.iter().map(|i| item_json(dataset_id, i)).collect())
            .await?;
        self.ch_insert(
            "dataset_item_changes",
            changes.iter().map(change_json).collect::<Result<_>>()?,
        )
        .await?;
        Ok(items.len() as u32)
    }

    pub(super) async fn ch_list_items(
        &self,
        dataset_id: &str,
        limit: u32,
    ) -> Result<Vec<DatasetItem>> {
        self.ch_items(&format!(
            "dataset_id = {} ORDER BY item_id LIMIT {}",
            quote(dataset_id),
            limit.clamp(1, 5001)
        ))
        .await
    }

    pub(super) async fn ch_item(
        &self,
        dataset_id: &str,
        item_id: &str,
    ) -> Result<Option<DatasetItem>> {
        let one = format!("dataset_id = {} AND item_id = {}", quote(dataset_id), quote(item_id));
        Ok(self.ch_items(&one).await?.into_iter().next())
    }

    pub(super) async fn ch_delete_item(
        &self,
        project: &str,
        dataset_id: &str,
        item_id: &str,
        purge: bool,
        by: Option<&str>,
    ) -> Result<bool> {
        let one = format!("dataset_id = {} AND item_id = {}", quote(dataset_id), quote(item_id));
        let held = self.ch_item(dataset_id, item_id).await?;
        let mut found = held.is_some();
        if found {
            self.ch_delete("dataset_items", &one).await?;
        }
        if purge {
            found |= !self.ch_list_changes(dataset_id, item_id, 1).await?.is_empty();
            self.ch_delete("dataset_item_changes", &one).await?;
            found |=
                self.ch_empty_versions(project, Some(dataset_id), &Reach::Case(item_id)).await?;
        } else if let Some(item) = held {
            let now = OffsetDateTime::now_utc();
            let row = change_row(DatasetItemChangeKind::Deleted, item, by, now);
            self.ch_insert("dataset_item_changes", vec![change_json(&row)?]).await?;
        }
        Ok(found)
    }

    pub(super) async fn ch_list_changes(
        &self,
        dataset_id: &str,
        item_id: &str,
        limit: u32,
    ) -> Result<Vec<DatasetItemChange>> {
        self.select::<ChangeRow>(&format!(
            "SELECT {CHANGE_COLUMNS} FROM {} FINAL
             WHERE dataset_id = {} AND item_id = {}
             ORDER BY changed_at DESC, change_id LIMIT {}",
            self.table("dataset_item_changes"),
            quote(dataset_id),
            quote(item_id),
            limit.clamp(1, 500)
        ))
        .await?
        .into_iter()
        .map(DatasetItemChange::try_from)
        .collect()
    }

    pub(super) async fn ch_delete_dataset(
        &self,
        project: &str,
        dataset_id: &str,
    ) -> Result<Option<u32>> {
        let held = self.ch_list_datasets(project).await?;
        let Some(d) = held.into_iter().find(|d| d.dataset_id == dataset_id) else {
            return Ok(None);
        };
        // The dataset's own row goes last, so a deletion that failed part way
        // can be repeated.
        let of = format!("dataset_id = {}", quote(dataset_id));
        self.ch_delete("dataset_items", &of).await?;
        self.ch_delete("dataset_item_changes", &of).await?;
        self.ch_delete(
            "documents",
            &format!(
                "project = {} AND kind = {} AND id = {}",
                quote(project),
                quote(DocKind::DatasetVersion.as_str()),
                quote(dataset_id)
            ),
        )
        .await?;
        self.ch_delete("datasets", &format!("project = {} AND {of}", quote(project))).await?;
        Ok(Some(d.item_count))
    }

    /// Empty the cases `reach` covers in the project's frozen versions.
    ///
    /// A version is one row, and the row with the earliest `created_at` wins
    /// for its number. The emptied copy goes in one nanosecond earlier, so it
    /// is what every reader gets from that moment, and then the original is
    /// deleted. The other way round, a crash in between would lose the version.
    async fn ch_empty_versions(
        &self,
        project: &str,
        dataset_id: Option<&str>,
        reach: &Reach<'_>,
    ) -> Result<bool> {
        let kind = DocKind::DatasetVersion;
        let ids: Vec<String> = match dataset_id {
            Some(id) => vec![id.to_owned()],
            None => self
                .ch_documents(project, kind, None, None)
                .await?
                .into_iter()
                .map(|d| d.id)
                .collect::<HashSet<_>>()
                .into_iter()
                .collect(),
        };
        let mut changed = false;
        for id in ids {
            for mut doc in self.ch_documents(project, kind, Some(&id), None).await? {
                if !empty_version(&mut doc.body, reach) {
                    continue;
                }
                changed = true;
                let before = doc.created_at - time::Duration::nanoseconds(1);
                let row = json!({
                    "project": project, "kind": kind.as_str(), "id": id,
                    "version": doc.version, "body": doc.body.to_string(),
                    "note": doc.note.unwrap_or_default(),
                    "created_by": doc.created_by.unwrap_or_default(),
                    "created_at": ts_str(before), "writer": mcpd_core::ids::new_trace_id(),
                });
                self.ch_insert("documents", vec![row.to_string()]).await?;
                self.ch_delete(
                    "documents",
                    &format!(
                        "project = {} AND kind = {} AND id = {} AND version = {}
                         AND created_at > toDateTime64({}, 9, 'UTC')",
                        quote(project),
                        quote(kind.as_str()),
                        quote(&id),
                        doc.version,
                        quote(&ts_str(before))
                    ),
                )
                .await?;
            }
        }
        Ok(changed)
    }

    /// Empty every copy of a case captured from an erased run: the case, its
    /// history and the frozen versions that hold it. Returns how many current
    /// cases were emptied and the datasets they are in.
    ///
    /// A captured case keeps a verbatim copy of a production input, so erasing
    /// the run and leaving the copy would leave the subject's words in the
    /// dataset. The case is emptied rather than deleted: somebody put it there
    /// to keep a bug from coming back, and destroying it silently is its own
    /// harm.
    ///
    /// Emptied by writing the row again under the same key, which is what a
    /// ReplacingMergeTree is for. An `ALTER TABLE ... UPDATE` would be a
    /// mutation that rewrites whole parts in the background, and the old text
    /// would stay readable until it finished.
    pub(super) async fn ch_erase_captured(
        &self,
        project: &str,
        runs: HashSet<String>,
    ) -> Result<(u32, Vec<String>)> {
        if runs.is_empty() {
            return Ok((0, Vec::new()));
        }
        let owned = format!(
            "source_trace_id IN ({}) AND dataset_id IN (
               SELECT dataset_id FROM {} FINAL WHERE project = {})",
            runs.iter().map(|r| quote(r)).collect::<Vec<_>>().join(", "),
            self.table("datasets"),
            quote(project)
        );
        let items = self.ch_items(&owned).await?;
        self.ch_insert(
            "dataset_items",
            items.iter().map(|i| item_json(&i.dataset_id, &emptied(i))).collect(),
        )
        .await?;
        let history: Vec<ChangeRow> = self
            .select(&format!(
                "SELECT {CHANGE_COLUMNS} FROM {} FINAL WHERE {owned}",
                self.table("dataset_item_changes")
            ))
            .await?;
        let rows = history
            .into_iter()
            .map(|r| {
                let mut c = DatasetItemChange::try_from(r)?;
                c.item = emptied(&c.item);
                change_json(&c)
            })
            .collect::<Result<_>>()?;
        self.ch_insert("dataset_item_changes", rows).await?;
        self.ch_empty_versions(project, None, &Reach::CapturedFrom(&runs)).await?;
        let mut datasets: Vec<String> = items.iter().map(|i| i.dataset_id.clone()).collect();
        datasets.sort();
        datasets.dedup();
        Ok((u32::try_from(items.len()).unwrap_or(u32::MAX), datasets))
    }

    pub(super) async fn ch_put_experiment(&self, e: &Experiment) -> Result<()> {
        let row = json!({
            "experiment_id": e.experiment_id, "name": e.name, "dataset_id": e.dataset_id,
            "status": e.status.as_str(),
            "started_at": e.started_at.map(ts_str), "finished_at": e.finished_at.map(ts_str),
            "item_count": e.item_count, "summary": json_text(&e.summary),
            "baseline_id": e.baseline_id.clone().unwrap_or_default(),
            "cost_json": enc(&e.cost),
            "error": e.error.clone().unwrap_or_default(),
            "metadata": json_text(&e.metadata),
            "project": e.correlation.project,
            "environment": e.correlation.environment.clone().unwrap_or_default(),
            "dataset_version": e.dataset_version.unwrap_or(0),
            "scorers": enc(&e.scorers), "config": enc(&e.config),
            "pass_marks": enc(&e.pass_marks), "verdict": enc(&e.verdict),
            "workflow": enc(&e.workflow),
        });
        self.ch_insert("experiments", vec![row.to_string()]).await
    }

    pub(super) async fn ch_list_experiments(&self, project: &str) -> Result<Vec<Experiment>> {
        self.ch_experiments(&format!("project = {}", quote(project))).await
    }

    pub(super) async fn ch_running_experiments(&self) -> Result<Vec<Experiment>> {
        self.ch_experiments("status = 'running' AND workflow != ''").await
    }

    async fn ch_experiments(&self, filter: &str) -> Result<Vec<Experiment>> {
        #[derive(Deserialize)]
        struct Row {
            experiment_id: String,
            name: String,
            dataset_id: String,
            status: String,
            started_at: Option<String>,
            finished_at: Option<String>,
            item_count: u32,
            summary: String,
            baseline_id: String,
            cost_json: String,
            error: String,
            metadata: String,
            project: String,
            environment: String,
            dataset_version: u32,
            scorers: String,
            config: String,
            pass_marks: String,
            verdict: String,
            workflow: String,
        }
        let rows: Vec<Row> = self
            .select(&format!(
                "SELECT * FROM {} FINAL WHERE {filter}
                 ORDER BY started_at DESC NULLS LAST, experiment_id",
                self.table("experiments")
            ))
            .await?;
        Ok(rows
            .into_iter()
            .map(|r| Experiment {
                experiment_id: r.experiment_id,
                name: r.name,
                dataset_id: r.dataset_id,
                status: ExperimentStatus::from_str(&r.status).unwrap_or(ExperimentStatus::Pending),
                started_at: r.started_at.as_deref().map(parse_ts),
                finished_at: r.finished_at.as_deref().map(parse_ts),
                item_count: r.item_count,
                summary: parse_json(&r.summary),
                baseline_id: opt(r.baseline_id),
                cost: dec(&r.cost_json),
                error: opt(r.error),
                metadata: parse_json(&r.metadata),
                correlation: correlation_of(r.project, opt(r.environment)),
                dataset_version: (r.dataset_version > 0).then_some(r.dataset_version),
                scorers: dec(&r.scorers),
                config: dec(&r.config),
                pass_marks: dec(&r.pass_marks),
                verdict: dec(&r.verdict),
                workflow: dec(&r.workflow),
            })
            .collect())
    }

    pub(super) async fn ch_delete_experiment(&self, project: &str, id: &str) -> Result<bool> {
        let held = self.ch_list_experiments(project).await?;
        if !held.iter().any(|e| e.experiment_id == id) {
            return Ok(false);
        }
        let one = format!("project = {} AND experiment_id = {}", quote(project), quote(id));
        self.ch_delete("experiment_cases", &one).await?;
        self.ch_delete("experiments", &one).await?;
        Ok(true)
    }

    pub(super) async fn ch_put_case(&self, project: &str, c: &ExperimentCase) -> Result<()> {
        let row = json!({
            "project": project, "experiment_id": c.experiment_id, "item_id": c.item_id,
            "turn": c.turn, "run_id": c.run_id, "trace_id": c.trace_id,
            "state": c.state.as_str(), "updated_at": ts_str(OffsetDateTime::now_utc()),
        });
        self.ch_insert("experiment_cases", vec![row.to_string()]).await
    }

    pub(super) async fn ch_list_cases(
        &self,
        project: &str,
        experiment_id: &str,
    ) -> Result<Vec<ExperimentCase>> {
        #[derive(Deserialize)]
        struct Row {
            item_id: String,
            turn: u32,
            run_id: String,
            trace_id: String,
            state: String,
        }
        Ok(self
            .select::<Row>(&format!(
                "SELECT item_id, turn, run_id, trace_id, state FROM {} FINAL
                 WHERE project = {} AND experiment_id = {} ORDER BY item_id, turn",
                self.table("experiment_cases"),
                quote(project),
                quote(experiment_id)
            ))
            .await?
            .into_iter()
            .map(|r| ExperimentCase {
                experiment_id: experiment_id.to_owned(),
                item_id: r.item_id,
                turn: r.turn,
                run_id: r.run_id,
                trace_id: r.trace_id,
                state: CaseState::read(&r.state),
            })
            .collect())
    }

    pub(super) async fn ch_erase_project_records(&self, project: &str) -> Result<()> {
        let of = format!("project = {}", quote(project));
        let owned =
            format!("dataset_id IN (SELECT dataset_id FROM {} WHERE {of})", self.table("datasets"));
        self.ch_delete("dataset_item_changes", &owned).await?;
        self.ch_delete("dataset_items", &owned).await?;
        for table in [
            "datasets",
            "experiment_cases",
            "experiments",
            "document_labels",
            "documents",
            "project_documents",
            "deliveries",
        ] {
            self.ch_delete(table, &of).await?;
        }
        Ok(())
    }
}
