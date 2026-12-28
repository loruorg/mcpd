//! Project documents on Postgres.

use super::{be, from_nanos, to_nanos, PostgresStore};
use crate::{
    Expected, ProjectDocument, ProjectDocumentKind, ProjectDocumentWrite, ProjectDocuments, Result,
};
use tokio_postgres::Row;

const COLUMNS: &str = "project, id, version, body, created_at, updated_at, updated_by";

fn read(kind: ProjectDocumentKind, r: &Row) -> ProjectDocument {
    ProjectDocument {
        project: r.get(0),
        kind,
        id: r.get(1),
        version: r.get::<_, i64>(2).clamp(0, i64::from(u32::MAX)) as u32,
        body: serde_json::from_str(r.get(3)).unwrap_or(serde_json::Value::Null),
        created_at: from_nanos(r.get(4)),
        updated_at: from_nanos(r.get(5)),
        updated_by: r.get(6),
    }
}

#[async_trait::async_trait]
impl ProjectDocuments for PostgresStore {
    async fn put_project_document(&self, w: &ProjectDocumentWrite) -> Result<ProjectDocument> {
        let conn = self.conn().await?;
        let (kind, body, at) = (w.kind.as_str(), w.body.to_string(), to_nanos(w.at));
        // One statement each, so it is the compare-and-set: a rival write to
        // the same row waits for this one and then finds a version it did not
        // expect.
        let row = match w.expected {
            Expected::Absent => {
                conn.query_opt(
                    "INSERT INTO project_documents
                       (project, kind, id, version, body, created_at, updated_at, updated_by)
                     VALUES ($1, $2, $3, 1, $4, $5, $5, $6)
                     ON CONFLICT (project, kind, id) DO NOTHING
                     RETURNING created_at",
                    &[&w.project, &kind, &w.id, &body, &at, &w.by],
                )
                .await
            }
            Expected::Version(v) => {
                conn.query_opt(
                    "UPDATE project_documents
                     SET version = version + 1, body = $4, updated_at = $5, updated_by = $6
                     WHERE project = $1 AND kind = $2 AND id = $3 AND version = $7
                     RETURNING created_at",
                    &[&w.project, &kind, &w.id, &body, &at, &w.by, &i64::from(v)],
                )
                .await
            }
        }
        .map_err(be)?;
        let row = row.ok_or_else(|| w.conflict())?;
        Ok(w.stored(from_nanos(row.get(0))))
    }

    async fn get_project_document(
        &self,
        project: &str,
        kind: ProjectDocumentKind,
        id: &str,
    ) -> Result<Option<ProjectDocument>> {
        let row = self
            .conn()
            .await?
            .query_opt(
                &format!(
                    "SELECT {COLUMNS} FROM project_documents
                     WHERE project = $1 AND kind = $2 AND id = $3"
                ),
                &[&project, &kind.as_str(), &id],
            )
            .await
            .map_err(be)?;
        Ok(row.map(|r| read(kind, &r)))
    }

    // `COLLATE "C"`, so the order is by byte, the same as the other backends,
    // whatever locale the cluster was created with.
    async fn list_project_documents(
        &self,
        project: &str,
        kind: ProjectDocumentKind,
    ) -> Result<Vec<ProjectDocument>> {
        let rows = self
            .conn()
            .await?
            .query(
                &format!(
                    "SELECT {COLUMNS} FROM project_documents
                     WHERE project = $1 AND kind = $2 ORDER BY id COLLATE \"C\""
                ),
                &[&project, &kind.as_str()],
            )
            .await
            .map_err(be)?;
        Ok(rows.iter().map(|r| read(kind, r)).collect())
    }

    async fn scan_project_documents(
        &self,
        kind: ProjectDocumentKind,
    ) -> Result<Vec<ProjectDocument>> {
        let rows = self
            .conn()
            .await?
            .query(
                &format!(
                    "SELECT {COLUMNS} FROM project_documents WHERE kind = $1
                     ORDER BY project COLLATE \"C\", id COLLATE \"C\""
                ),
                &[&kind.as_str()],
            )
            .await
            .map_err(be)?;
        Ok(rows.iter().map(|r| read(kind, r)).collect())
    }

    async fn delete_project_document(
        &self,
        project: &str,
        kind: ProjectDocumentKind,
        id: &str,
    ) -> Result<bool> {
        self.conn()
            .await?
            .execute(
                "DELETE FROM project_documents WHERE project = $1 AND kind = $2 AND id = $3",
                &[&project, &kind.as_str(), &id],
            )
            .await
            .map(|n| n > 0)
            .map_err(be)
    }

    async fn erase_saved_documents(&self, project: &str) -> Result<u64> {
        let mut conn = self.conn().await?;
        let tx = conn.transaction().await.map_err(be)?;
        let mut n = 0;
        for table in crate::SAVED_DOCUMENT_TABLES {
            n += tx
                .execute(&format!("DELETE FROM {table} WHERE project = $1"), &[&project])
                .await
                .map_err(be)?;
        }
        tx.commit().await.map_err(be)?;
        Ok(n)
    }
}
