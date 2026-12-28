//! Project documents on SQLite.

use super::convert::{from_nanos, to_nanos};
use super::{be, SqliteStore};
use crate::{
    Expected, ProjectDocument, ProjectDocumentKind, ProjectDocumentWrite, ProjectDocuments, Result,
};
use rusqlite::{params, OptionalExtension, Row};

const COLUMNS: &str = "project, id, version, body, created_at, updated_at, updated_by";

fn read(kind: ProjectDocumentKind, r: &Row<'_>) -> rusqlite::Result<ProjectDocument> {
    let body: String = r.get(3)?;
    Ok(ProjectDocument {
        project: r.get(0)?,
        kind,
        id: r.get(1)?,
        version: r.get(2)?,
        body: serde_json::from_str(&body).unwrap_or(serde_json::Value::Null),
        created_at: from_nanos(r.get(4)?),
        updated_at: from_nanos(r.get(5)?),
        updated_by: r.get(6)?,
    })
}

#[async_trait::async_trait]
impl ProjectDocuments for SqliteStore {
    async fn put_project_document(&self, write: &ProjectDocumentWrite) -> Result<ProjectDocument> {
        let w = write.clone();
        self.with_write(move |conn| {
            let at = to_nanos(w.at);
            // `RETURNING` answers with no row when the write matched nothing,
            // which is the conflict.
            let created = match w.expected {
                Expected::Absent => conn.query_row(
                    "INSERT INTO project_documents
                       (project, kind, id, version, body, created_at, updated_at, updated_by)
                     VALUES (?1, ?2, ?3, 1, ?4, ?5, ?5, ?6)
                     ON CONFLICT (project, kind, id) DO NOTHING
                     RETURNING created_at",
                    params![w.project, w.kind.as_str(), w.id, w.body.to_string(), at, w.by],
                    |r| r.get::<_, i64>(0),
                ),
                Expected::Version(v) => conn.query_row(
                    "UPDATE project_documents
                     SET version = version + 1, body = ?4, updated_at = ?5, updated_by = ?6
                     WHERE project = ?1 AND kind = ?2 AND id = ?3 AND version = ?7
                     RETURNING created_at",
                    params![w.project, w.kind.as_str(), w.id, w.body.to_string(), at, w.by, v],
                    |r| r.get::<_, i64>(0),
                ),
            }
            .optional()
            .map_err(be)?
            .ok_or_else(|| w.conflict())?;
            Ok(w.stored(from_nanos(created)))
        })
        .await
    }

    async fn get_project_document(
        &self,
        project: &str,
        kind: ProjectDocumentKind,
        id: &str,
    ) -> Result<Option<ProjectDocument>> {
        let (p, i) = (project.to_owned(), id.to_owned());
        self.with_read(move |conn| {
            conn.query_row(
                &format!(
                    "SELECT {COLUMNS} FROM project_documents
                     WHERE project = ?1 AND kind = ?2 AND id = ?3"
                ),
                params![p, kind.as_str(), i],
                |r| read(kind, r),
            )
            .optional()
            .map_err(be)
        })
        .await
    }

    async fn list_project_documents(
        &self,
        project: &str,
        kind: ProjectDocumentKind,
    ) -> Result<Vec<ProjectDocument>> {
        let p = project.to_owned();
        self.with_read(move |conn| {
            conn.prepare_cached(&format!(
                "SELECT {COLUMNS} FROM project_documents
                 WHERE project = ?1 AND kind = ?2 ORDER BY id"
            ))
            .map_err(be)?
            .query_map(params![p, kind.as_str()], |r| read(kind, r))
            .map_err(be)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(be)
        })
        .await
    }

    async fn scan_project_documents(
        &self,
        kind: ProjectDocumentKind,
    ) -> Result<Vec<ProjectDocument>> {
        self.with_read(move |conn| {
            conn.prepare_cached(&format!(
                "SELECT {COLUMNS} FROM project_documents WHERE kind = ?1 ORDER BY project, id"
            ))
            .map_err(be)?
            .query_map(params![kind.as_str()], |r| read(kind, r))
            .map_err(be)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(be)
        })
        .await
    }

    async fn delete_project_document(
        &self,
        project: &str,
        kind: ProjectDocumentKind,
        id: &str,
    ) -> Result<bool> {
        let (p, i) = (project.to_owned(), id.to_owned());
        self.with_write(move |conn| {
            conn.execute(
                "DELETE FROM project_documents WHERE project = ?1 AND kind = ?2 AND id = ?3",
                params![p, kind.as_str(), i],
            )
            .map(|n| n > 0)
            .map_err(be)
        })
        .await
    }

    async fn erase_saved_documents(&self, project: &str) -> Result<u64> {
        let p = project.to_owned();
        self.with_write(move |conn| {
            let tx = conn.transaction().map_err(be)?;
            let mut n = 0;
            for table in crate::SAVED_DOCUMENT_TABLES {
                n += tx
                    .execute(&format!("DELETE FROM {table} WHERE project = ?1"), [&p])
                    .map_err(be)? as u64;
            }
            tx.commit().map_err(be)?;
            Ok(n)
        })
        .await
    }
}
