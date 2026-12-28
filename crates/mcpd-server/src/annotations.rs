//! Annotation fields: what a project asks its reviewers, and their answers.
//!
//! An answer reaches the store by three doors, a review, the feedback route
//! and an ingest batch, and is checked against the project's fields at each.
//! What is stored under a field therefore always fitted it when it was given.

use crate::auth::{authorize, principal, Scope};
use crate::error::{ApiError, ApiResult};
use crate::query::ProjectOnly;
use crate::runs::select_project;
use crate::state::AppState;
use axum::extract::{Query, State};
use axum::http::HeaderMap;
use axum::Json;
use mcpd_core::annotations::{check_answer, check_fields};
use mcpd_core::{
    AnnotationField, AnnotationFields, Correlation, Feedback, FeedbackKind, IngestError,
    ReviewItem, ReviewStatus, SignalType, UpdateAnnotationFieldsRequest,
};
use mcpd_store::project_documents::{self, DocumentBody, Expected, ProjectDocumentKind, Saved};
use mcpd_store::{Batch, Judgement};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::sync::Arc;
use time::OffsetDateTime;

/// The fields as stored, one document per project.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Stored {
    fields: Vec<AnnotationField>,
}

impl DocumentBody for Stored {
    const KIND: ProjectDocumentKind = ProjectDocumentKind::AnnotationFields;
}

/// The id of a project's one document.
const ID: &str = "fields";

/// Answers by field name.
pub(crate) type Answers = Map<String, Value>;

fn bad(message: String) -> ApiError {
    ApiError::BadParam { field: "annotations".to_owned(), message }
}

async fn stored(state: &AppState, project: &str) -> ApiResult<Option<Saved<Stored>>> {
    Ok(project_documents::get::<Stored, _>(state.store.as_ref(), project, ID).await?)
}

/// What a project asks its reviewers.
///
/// # Errors
/// A storage failure.
pub(crate) async fn fields_of(state: &AppState, project: &str) -> ApiResult<Vec<AnnotationField>> {
    Ok(stored(state, project).await?.map(|s| s.body.fields).unwrap_or_default())
}

fn shown(project: String, saved: Option<Saved<Stored>>) -> AnnotationFields {
    match saved {
        None => AnnotationFields {
            project,
            version: 0,
            fields: Vec::new(),
            updated_by: None,
            updated_at: None,
        },
        Some(s) => AnnotationFields {
            project,
            version: s.version,
            fields: s.body.fields,
            updated_by: s.updated_by,
            updated_at: Some(s.updated_at),
        },
    }
}

/// `GET /v1/api/annotation-fields`
pub async fn get_annotation_fields(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<ProjectOnly>,
) -> ApiResult<Json<AnnotationFields>> {
    let grant = authorize(&state, &headers, Scope::Read)?;
    let project = select_project(&state, &grant, q.project.as_deref())?;
    let saved = stored(&state, &project).await?;
    Ok(Json(shown(project, saved)))
}

/// `PUT /v1/api/annotation-fields`
pub async fn update_annotation_fields(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<ProjectOnly>,
    Json(req): Json<UpdateAnnotationFieldsRequest>,
) -> ApiResult<Json<AnnotationFields>> {
    let grant = authorize(&state, &headers, Scope::Write)?;
    let project = select_project(&state, &grant, q.project.as_deref())?;
    check_fields(&req.fields)
        .map_err(|message| ApiError::BadParam { field: "fields".to_owned(), message })?;
    let now = stored(&state, &project).await?.map_or(0, |s| s.version);
    if req.version.is_some_and(|v| v != now) {
        return Err(ApiError::Conflict(format!(
            "the annotation fields are at version {now}, so somebody changed them since you read \
             them. Read them again and repeat the change"
        )));
    }
    let expected = if now == 0 { Expected::Absent } else { Expected::Version(now) };
    let by = principal(&headers);
    let body = Stored { fields: req.fields };
    let saved =
        project_documents::put(state.store.as_ref(), &project, ID, &body, expected, Some(&by))
            .await?;
    Ok(Json(shown(project, Some(saved))))
}

/// The answers of a review after a change: what it held, with each answer the
/// request gives put in and each `null` taken out.
///
/// # Errors
/// An answer that names no field, or does not fit it.
pub(crate) fn merged(
    held: Option<&Value>,
    given: Option<&Value>,
    fields: &[AnnotationField],
) -> ApiResult<Answers> {
    let mut answers = held.and_then(Value::as_object).cloned().unwrap_or_default();
    let Some(given) = given else { return Ok(answers) };
    let given = given
        .as_object()
        .ok_or_else(|| bad("annotations is an object of answers by field name".to_owned()))?;
    for (name, value) in given {
        if value.is_null() {
            answers.remove(name);
            continue;
        }
        check_answer(fields, name, value).map_err(bad)?;
        answers.insert(name.clone(), value.clone());
    }
    Ok(answers)
}

/// Whether a review with these answers may be finished.
///
/// # Errors
/// A required field has no answer.
pub(crate) fn check_complete(answers: &Answers, fields: &[AnnotationField]) -> ApiResult<()> {
    let missing: Vec<&str> = fields
        .iter()
        .filter(|f| f.required && !answers.contains_key(&f.name))
        .map(|f| f.name.as_str())
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    Err(bad(format!("a review is finished with an answer to {}", missing.join(", "))))
}

/// The answers a review gives its run: none until it is finished.
fn given_by(item: &ReviewItem) -> Answers {
    if item.status != ReviewStatus::Reviewed {
        return Answers::new();
    }
    item.annotations.as_ref().and_then(Value::as_object).cloned().unwrap_or_default()
}

/// Keep a run's `annotation` feedback the same as what its review says.
///
/// The records carry ids made from the review and the field, so a changed
/// answer replaces the one before it and a reopened review takes its own back.
///
/// # Errors
/// As [`record_feedback`](crate::judgements::record_feedback).
pub(crate) async fn publish(
    state: &AppState,
    before: &ReviewItem,
    after: &ReviewItem,
) -> ApiResult<()> {
    let (old, new) = (given_by(before), given_by(after));
    let id = |field: &str| format!("{}-{field}", after.review_id);
    for (field, _) in old.iter().filter(|(field, value)| new.get(*field) != Some(*value)) {
        state.store.delete_judgement(&after.project, Judgement::Feedback, &id(field)).await?;
    }
    for (field, value) in new.iter().filter(|(field, value)| old.get(*field) != Some(*value)) {
        let feedback = Feedback {
            feedback_id: id(field),
            trace_id: Some(after.trace_id.clone()),
            span_id: after.span_id.clone(),
            kind: FeedbackKind::Annotation,
            value: json!({ "field": field, "value": value }),
            author_id: after.updated_by.clone(),
            author_kind: Some("reviewer".to_owned()),
            timestamp: OffsetDateTime::now_utc(),
            comment: None,
            metadata: None,
            correlation: Correlation::for_project(after.project.clone(), None),
        };
        crate::judgements::record_feedback(state, feedback).await?;
    }
    Ok(())
}

/// Whether one piece of feedback may be stored: an annotation has to answer a
/// field of its project.
///
/// # Errors
/// It does not, or storage failed.
pub(crate) async fn check_feedback(state: &AppState, f: &Feedback) -> ApiResult<()> {
    if f.kind != FeedbackKind::Annotation {
        return Ok(());
    }
    let fields = fields_of(state, &f.correlation.project).await?;
    mcpd_core::annotations::check_feedback(&fields, &f.value)
        .map_err(|message| ApiError::BadParam { field: "value".to_owned(), message })
}

/// Take the annotations that answer no field out of a batch, with a reason for
/// each. The rest of the batch is stored.
///
/// # Errors
/// A storage failure.
pub(crate) async fn refuse_misfits(
    state: &AppState,
    batch: &mut Batch,
) -> ApiResult<Vec<IngestError>> {
    let mut fields: HashMap<String, Vec<AnnotationField>> = HashMap::new();
    for f in batch.feedback.iter().filter(|f| f.kind == FeedbackKind::Annotation) {
        let project = &f.correlation.project;
        if !fields.contains_key(project) {
            fields.insert(project.clone(), fields_of(state, project).await?);
        }
    }
    if fields.is_empty() {
        return Ok(Vec::new());
    }
    let mut refused = Vec::new();
    let mut index = 0;
    batch.feedback.retain(|f| {
        let at = index;
        index += 1;
        if f.kind != FeedbackKind::Annotation {
            return true;
        }
        let asked = fields.get(&f.correlation.project).map_or(&[][..], Vec::as_slice);
        let Err(message) = mcpd_core::annotations::check_feedback(asked, &f.value) else {
            return true;
        };
        refused.push(IngestError { signal: SignalType::Feedback, index: at, message });
        false
    });
    Ok(refused)
}
