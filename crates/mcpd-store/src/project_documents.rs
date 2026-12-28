//! Project documents: the settings and saved views a project keeps.
//!
//! A monitor, a dashboard and a judge setting have the same life. A person
//! creates one, edits it in place and deletes it, and the last edit is the
//! only one that counts. One table holds them all, with a compare-and-set on
//! the version, so two people who edit one document never overwrite each
//! other without being told.
//!
//! Prompts and scorer definitions are different: every version of those is
//! kept and can be read back, so they live in `documents`.
//!
//! A body is reached through its type. [`DocumentBody`] ties a Rust type to
//! one [`ProjectDocumentKind`], and the functions here take the type rather
//! than a kind and a JSON value, so a monitor can never be read as a
//! dashboard, and a kind this build does not know cannot be asked for at all.

use crate::{Error, Result};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;
use time::OffsetDateTime;

/// What a project document is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProjectDocumentKind {
    /// A monitor made in the product.
    Monitor,
    /// A service level objective made in the product.
    Slo,
    /// Where a monitor stands, so a restart does not announce the same alert
    /// again.
    MonitorState,
    /// Where an objective stands, for the same reason.
    SloState,
    /// Somewhere an alert is sent.
    Destination,
    /// The model endpoint a project's judges and playground use.
    ModelSettings,
    /// A saved dashboard.
    Dashboard,
    /// The questions a project asks its reviewers.
    AnnotationFields,
}

impl ProjectDocumentKind {
    /// Every kind, in the order they are declared.
    pub const ALL: [Self; 8] = [
        Self::Monitor,
        Self::Slo,
        Self::MonitorState,
        Self::SloState,
        Self::Destination,
        Self::ModelSettings,
        Self::Dashboard,
        Self::AnnotationFields,
    ];

    /// The value stored in the `kind` column.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Monitor => "monitor",
            Self::Slo => "slo",
            Self::MonitorState => "monitor_state",
            Self::SloState => "slo_state",
            Self::Destination => "destination",
            Self::ModelSettings => "model_settings",
            Self::Dashboard => "dashboard",
            Self::AnnotationFields => "annotation_fields",
        }
    }
}

/// One stored project document.
#[derive(Debug, Clone, PartialEq)]
pub struct ProjectDocument {
    /// Which project owns it.
    pub project: String,
    /// What it is.
    pub kind: ProjectDocumentKind,
    /// Its id within the project and kind.
    pub id: String,
    /// How many times it has been written, from 1. The next write names it.
    pub version: u32,
    /// The body as stored.
    pub body: Value,
    /// When it was created.
    pub created_at: OffsetDateTime,
    /// When it was last written.
    pub updated_at: OffsetDateTime,
    /// Which key or account wrote it last.
    pub updated_by: Option<String>,
}

/// What a write expects to find.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expected {
    /// No document under this id: the write creates it.
    Absent,
    /// This version, which the write replaces.
    Version(u32),
}

/// One write of a project document.
#[derive(Debug, Clone, PartialEq)]
pub struct ProjectDocumentWrite {
    /// Which project owns it.
    pub project: String,
    /// What it is.
    pub kind: ProjectDocumentKind,
    /// Its id within the project and kind.
    pub id: String,
    /// The new body, whole.
    pub body: Value,
    /// What must be stored now for the write to happen.
    pub expected: Expected,
    /// When it is written.
    pub at: OffsetDateTime,
    /// Which key or account writes it.
    pub by: Option<String>,
}

impl ProjectDocumentWrite {
    /// The document this write stores, given when the document was created.
    #[must_use]
    pub fn stored(&self, created_at: OffsetDateTime) -> ProjectDocument {
        ProjectDocument {
            project: self.project.clone(),
            kind: self.kind,
            id: self.id.clone(),
            version: match self.expected {
                Expected::Absent => 1,
                Expected::Version(v) => v.saturating_add(1),
            },
            body: self.body.clone(),
            created_at,
            updated_at: self.at,
            updated_by: self.by.clone(),
        }
    }

    /// The refusal every backend gives when it finds something else.
    #[must_use]
    pub fn conflict(&self) -> Error {
        let kind = self.kind.as_str();
        Error::Conflict(match self.expected {
            Expected::Absent => format!("a {kind} with the id {:?} already exists", self.id),
            Expected::Version(v) => format!(
                "{kind} {:?} is no longer at version {v}: someone changed or deleted it. Read \
                 it again and repeat the change",
                self.id
            ),
        })
    }
}

/// The storage half: what a backend implements.
///
/// Callers use the typed functions of this module instead.
#[async_trait::async_trait]
pub trait ProjectDocuments: Send + Sync {
    /// Write one document if the store holds what `write.expected` says.
    ///
    /// SQLite and Postgres make this one compare-and-set. ClickHouse has none:
    /// one daemon serialises its own writes, and between replicas the row that
    /// landed first is the one every reader sees.
    ///
    /// # Errors
    /// [`Error::Conflict`] when the store holds something else, and nothing is
    /// written.
    async fn put_project_document(&self, write: &ProjectDocumentWrite) -> Result<ProjectDocument>;

    /// One document.
    async fn get_project_document(
        &self,
        project: &str,
        kind: ProjectDocumentKind,
        id: &str,
    ) -> Result<Option<ProjectDocument>>;

    /// A project's documents of one kind, sorted by id.
    async fn list_project_documents(
        &self,
        project: &str,
        kind: ProjectDocumentKind,
    ) -> Result<Vec<ProjectDocument>>;

    /// Every project's documents of one kind, sorted by project and id.
    ///
    /// For the daemon's own loops, which work for all projects at once. A
    /// request handler has a grant for one project and must call
    /// [`list_project_documents`](Self::list_project_documents).
    async fn scan_project_documents(
        &self,
        kind: ProjectDocumentKind,
    ) -> Result<Vec<ProjectDocument>>;

    /// Delete one document. `false` when there was none.
    async fn delete_project_document(
        &self,
        project: &str,
        kind: ProjectDocumentKind,
        id: &str,
    ) -> Result<bool>;
}

/// A type stored as a project document, and the one kind it is stored under.
pub trait DocumentBody: Serialize + DeserializeOwned + Send + Sync {
    /// The kind.
    const KIND: ProjectDocumentKind;
}

/// A document with its body read into its type.
#[derive(Debug, Clone, PartialEq)]
pub struct Saved<T> {
    /// Which project owns it.
    pub project: String,
    /// Its id.
    pub id: String,
    /// Its version, which the next write names.
    pub version: u32,
    /// The body.
    pub body: T,
    /// When it was created.
    pub created_at: OffsetDateTime,
    /// When it was last written.
    pub updated_at: OffsetDateTime,
    /// Which key or account wrote it last.
    pub updated_by: Option<String>,
}

fn typed<T: DocumentBody>(d: ProjectDocument) -> Result<Saved<T>> {
    let body = serde_json::from_value(d.body).map_err(|e| {
        Error::Backend(format!(
            "{} {:?} of project {:?} cannot be read by this version of mcpd: {e}",
            T::KIND.as_str(),
            d.id,
            d.project
        ))
    })?;
    Ok(Saved {
        project: d.project,
        id: d.id,
        version: d.version,
        body,
        created_at: d.created_at,
        updated_at: d.updated_at,
        updated_by: d.updated_by,
    })
}

/// Keep the documents that read, and log the ones that do not. One body
/// written by a newer daemon must not hide every other from its owner.
fn typed_all<T: DocumentBody>(docs: Vec<ProjectDocument>) -> Vec<Saved<T>> {
    docs.into_iter()
        .filter_map(|d| typed(d).map_err(|e| tracing::warn!("left out of a list: {e}")).ok())
        .collect()
}

/// Write `body` under `id` if the store holds what `expected` says.
///
/// # Errors
/// [`Error::Conflict`] when it holds something else, or a storage error.
pub async fn put<T, S>(
    store: &S,
    project: &str,
    id: &str,
    body: &T,
    expected: Expected,
    by: Option<&str>,
) -> Result<Saved<T>>
where
    T: DocumentBody,
    S: ProjectDocuments + ?Sized,
{
    let write = ProjectDocumentWrite {
        project: project.to_owned(),
        kind: T::KIND,
        id: id.to_owned(),
        body: serde_json::to_value(body).map_err(|e| {
            Error::Backend(format!("a {} does not serialise: {e}", T::KIND.as_str()))
        })?,
        expected,
        at: OffsetDateTime::now_utc(),
        by: by.map(str::to_owned),
    };
    typed(store.put_project_document(&write).await?)
}

/// One document, or `None`.
///
/// # Errors
/// A storage error, or a body this build cannot read.
pub async fn get<T, S>(store: &S, project: &str, id: &str) -> Result<Option<Saved<T>>>
where
    T: DocumentBody,
    S: ProjectDocuments + ?Sized,
{
    store.get_project_document(project, T::KIND, id).await?.map(typed).transpose()
}

/// A project's documents of one type, sorted by id.
///
/// # Errors
/// A storage error.
pub async fn list<T, S>(store: &S, project: &str) -> Result<Vec<Saved<T>>>
where
    T: DocumentBody,
    S: ProjectDocuments + ?Sized,
{
    Ok(typed_all(store.list_project_documents(project, T::KIND).await?))
}

/// Every project's documents of one type, for the daemon's own loops.
///
/// # Errors
/// A storage error.
pub async fn scan<T, S>(store: &S) -> Result<Vec<Saved<T>>>
where
    T: DocumentBody,
    S: ProjectDocuments + ?Sized,
{
    Ok(typed_all(store.scan_project_documents(T::KIND).await?))
}

/// Delete one document. `false` when there was none.
///
/// # Errors
/// A storage error.
pub async fn delete<T, S>(store: &S, project: &str, id: &str) -> Result<bool>
where
    T: DocumentBody,
    S: ProjectDocuments + ?Sized,
{
    store.delete_project_document(project, T::KIND, id).await
}
