//! Project documents on ClickHouse.
//!
//! There is no compare-and-set here, so a write appends a row for the next
//! version and reads back which row won it: the one that landed first by the
//! server's clock. One daemon writes one document at a time, held by a lock,
//! so its own requests never race. Two replicas that write one version within
//! the same instant can both be told they succeeded; every reader still agrees
//! on one of them.

use super::{parse_ts, quote, ts_str, ClickHouseStore};
use crate::{
    Expected, ProjectDocument, ProjectDocumentKind, ProjectDocumentWrite, ProjectDocuments, Result,
};
use serde::Deserialize;
use serde_json::json;

/// How many writes to one document pass between two clean-ups of the versions
/// they replaced.
const PRUNE_EVERY: u32 = 16;

#[derive(Deserialize)]
struct Stored {
    project: String,
    id: String,
    version: u32,
    body: String,
    created_at: String,
    updated_at: String,
    updated_by: String,
}

impl ClickHouseStore {
    /// The winning row of the newest version of each document `predicate`
    /// selects.
    async fn newest_documents(
        &self,
        kind: ProjectDocumentKind,
        predicate: &str,
    ) -> Result<Vec<ProjectDocument>> {
        let rows: Vec<Stored> = self
            .select(&format!(
                "SELECT project, id, version, body, toString(created_at) AS created_at,
                        toString(updated_at) AS updated_at, updated_by
                 FROM {} AS d WHERE kind = {}{predicate}
                 ORDER BY project, id, version DESC, landed_at, writer LIMIT 1 BY project, id",
                self.table("project_documents"),
                quote(kind.as_str())
            ))
            .await?;
        Ok(rows
            .into_iter()
            .map(|r| ProjectDocument {
                project: r.project,
                kind,
                id: r.id,
                version: r.version,
                body: serde_json::from_str(&r.body).unwrap_or(serde_json::Value::Null),
                created_at: parse_ts(&r.created_at),
                updated_at: parse_ts(&r.updated_at),
                updated_by: Some(r.updated_by).filter(|b| !b.is_empty()),
            })
            .collect())
    }

    fn one_document(project: &str, id: &str) -> String {
        format!(" AND project = {} AND id = {}", quote(project), quote(id))
    }
}

#[async_trait::async_trait]
impl ProjectDocuments for ClickHouseStore {
    async fn put_project_document(&self, w: &ProjectDocumentWrite) -> Result<ProjectDocument> {
        let _one_at_a_time = self.document_writes.lock().await;
        let held = self.get_project_document(&w.project, w.kind, &w.id).await?;
        let created_at = match (w.expected, &held) {
            (Expected::Absent, None) => w.at,
            (Expected::Version(v), Some(h)) if h.version == v => h.created_at,
            _ => return Err(w.conflict()),
        };
        let stored = w.stored(created_at);
        let writer = mcpd_core::ids::new_trace_id();
        let row = json!({
            "project": w.project, "kind": w.kind.as_str(), "id": w.id,
            "version": stored.version, "body": w.body.to_string(),
            "created_at": ts_str(created_at), "updated_at": ts_str(w.at),
            "updated_by": w.by.clone().unwrap_or_default(), "writer": writer,
        });
        self.post(
            &format!(
                "INSERT INTO {} (project, kind, id, version, body, created_at, updated_at,
                                 updated_by, writer) FORMAT JSONEachRow",
                self.table("project_documents")
            ),
            Some(row.to_string()),
        )
        .await?;

        #[derive(Deserialize)]
        struct Won {
            writer: String,
        }
        let which = Self::one_document(&w.project, &w.id);
        let kind = quote(w.kind.as_str());
        let won: Vec<Won> = self
            .select(&format!(
                "SELECT writer FROM {} WHERE kind = {kind}{which} AND version = {}
                 ORDER BY landed_at, writer LIMIT 1",
                self.table("project_documents"),
                stored.version
            ))
            .await?;
        if won.first().is_none_or(|x| x.writer != writer) {
            return Err(w.conflict());
        }
        if stored.version.is_multiple_of(PRUNE_EVERY) {
            // The write is done; a clean-up that fails is tried again at the
            // next multiple.
            if let Err(e) = self
                .execute(&format!(
                    "DELETE FROM {} WHERE kind = {kind}{which} AND version < {}",
                    self.table("project_documents"),
                    stored.version
                ))
                .await
            {
                tracing::warn!("replaced versions of a project document stay stored: {e}");
            }
        }
        Ok(stored)
    }

    async fn get_project_document(
        &self,
        project: &str,
        kind: ProjectDocumentKind,
        id: &str,
    ) -> Result<Option<ProjectDocument>> {
        let found = self.newest_documents(kind, &Self::one_document(project, id)).await?;
        Ok(found.into_iter().next())
    }

    async fn list_project_documents(
        &self,
        project: &str,
        kind: ProjectDocumentKind,
    ) -> Result<Vec<ProjectDocument>> {
        self.newest_documents(kind, &format!(" AND project = {}", quote(project))).await
    }

    async fn scan_project_documents(
        &self,
        kind: ProjectDocumentKind,
    ) -> Result<Vec<ProjectDocument>> {
        self.newest_documents(kind, "").await
    }

    async fn delete_project_document(
        &self,
        project: &str,
        kind: ProjectDocumentKind,
        id: &str,
    ) -> Result<bool> {
        let _one_at_a_time = self.document_writes.lock().await;
        let predicate =
            format!("kind = {}{}", quote(kind.as_str()), Self::one_document(project, id));
        Ok(self.count_then_delete_now("project_documents", &predicate).await? > 0)
    }

    async fn erase_saved_documents(&self, project: &str) -> Result<u64> {
        let predicate = format!("project = {}", quote(project));
        let mut n = 0;
        for table in crate::SAVED_DOCUMENT_TABLES {
            n += u64::from(self.count_then_delete_now(table, &predicate).await?);
        }
        Ok(n)
    }
}
