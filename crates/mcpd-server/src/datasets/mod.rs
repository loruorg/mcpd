//! Datasets: the cases an experiment runs against, their history, and the
//! frozen versions an experiment pins.
//!
//! A dataset captured from production holds real inputs and outputs, so every
//! read of a payload here is audited, and every id is resolved to the project
//! that owns it rather than taken from the caller. An unknown id is refused
//! only after the key passed, so nothing here tests which ids exist.

pub mod import;
pub mod schema;

use crate::auth::{authorize, authorize_project, principal, Grant, Scope};
use crate::error::{ApiError, ApiResult};
use crate::query::{audited, audited_valid, Peer};
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::Json;
use mcpd_core::{
    CreateDatasetVersionRequest, Dataset, DatasetDiff, DatasetItem, DatasetItemChange,
    DatasetItemDiff, DatasetVersion, DeleteResult, ImportDatasetRequest, ImportDatasetResult,
    ImportError, UpdateDatasetRequest,
};
use mcpd_store::{DocKind, Include, NewDocument, Projects, StoredDocument};
use schema::Schemas;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::Arc;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

/// The most cases one dataset version freezes, and one request reads.
pub const MAX_VERSION_ITEMS: u32 = 5000;

/// The most rows of an import that `errors` lists.
const MAX_IMPORT_ERRORS: usize = 100;

/// The query the dataset routes take.
#[derive(Debug, Default, Deserialize)]
pub struct DatasetQuery {
    project: Option<String>,
    limit: Option<u32>,
    version: Option<u32>,
    from: Option<u32>,
    to: Option<u32>,
    #[serde(default)]
    purge: bool,
}

impl DatasetQuery {
    /// The project a request that names no dataset means, resolved as every
    /// other list resolves it.
    fn project(&self, state: &AppState, headers: &HeaderMap) -> String {
        match self.project.as_deref().filter(|p| !p.is_empty()) {
            Some(named) => named.to_owned(),
            None => crate::auth::pinned_project(state, headers)
                .unwrap_or_else(|| state.config.default_project.clone()),
        }
    }
}

/// The project that owns a dataset, refusing a key that does not reach it.
///
/// The scope is checked before the id is looked up, and the order is the
/// whole point: the other way round answered 404 for an id that does not exist
/// and 401 for one that does, so anyone who could reach the port could
/// enumerate dataset ids with no credential.
async fn owner(state: &AppState, grant: &Grant, id: &str) -> ApiResult<String> {
    match state.store.dataset_project(id).await? {
        Some(owner) if grant.covers(&owner) => Ok(owner),
        Some(_) => Err(ApiError::Forbidden(format!(
            "that key does not reach the project that owns dataset {id}"
        ))),
        None => Err(ApiError::NotFound(format!("no dataset with id {id}"))),
    }
}

/// [`owner`], with an audit row written whichever way the decision went.
///
/// `granted` is the key check, passed in so each handler names the scope it
/// needs. The row records the last decision, whether the key reaches the
/// project that owns the dataset.
async fn audited_owner(
    state: &AppState,
    headers: &HeaderMap,
    peer: &Peer,
    granted: ApiResult<Grant>,
    id: &str,
    action: &str,
) -> ApiResult<String> {
    // Looked up whatever the key check said, so a refusal is filed under the
    // project it was aimed at. The caller still gets the key's own refusal,
    // which says nothing about the id.
    let found = state.store.dataset_project(id).await?;
    let decision = granted.and_then(|grant| match &found {
        Some(owner) if grant.covers(owner) => Ok(grant),
        Some(_) => Err(ApiError::Forbidden(format!(
            "that key does not reach the project that owns dataset {id}"
        ))),
        None => Err(ApiError::NotFound(format!("no dataset with id {id}"))),
    });
    let project = found.unwrap_or_else(|| {
        crate::auth::pinned_project(state, headers)
            .unwrap_or_else(|| state.config.default_project.clone())
    });
    audited(state, headers, peer.0, decision, action, &project, Some(id)).await?;
    Ok(project)
}

/// A dataset's own record.
///
/// # Errors
/// [`ApiError::NotFound`] when the project has no such dataset.
pub async fn dataset(state: &AppState, project: &str, id: &str) -> ApiResult<Dataset> {
    state
        .store
        .list_datasets(project)
        .await?
        .into_iter()
        .find(|d| d.dataset_id == id)
        .ok_or_else(|| ApiError::NotFound(format!("no dataset with id {id}")))
}

/// `GET /v1/api/datasets`
pub async fn list_datasets(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<DatasetQuery>,
) -> ApiResult<Json<Vec<Dataset>>> {
    let project = q.project(&state, &headers);
    authorize_project(&state, &headers, Scope::Read, &project)?;
    Ok(Json(state.store.list_datasets(&project).await?))
}

/// Check a dataset's own fields and, when it has a schema, the cases it
/// already holds. Then store it.
async fn save(state: &AppState, d: &Dataset) -> ApiResult<()> {
    if d.name.trim().is_empty() {
        return Err(ApiError::BadParam {
            field: "name".to_owned(),
            message: "a dataset needs a name a person can recognise later".to_owned(),
        });
    }
    let schemas = Schemas::of(d)?;
    if !schemas.is_empty() {
        let held = state.store.list_dataset_items(&d.dataset_id, MAX_VERSION_ITEMS + 1).await?;
        if held.len() > MAX_VERSION_ITEMS as usize {
            return Err(ApiError::BadRequest(format!(
                "dataset {} holds more than {MAX_VERSION_ITEMS} cases, the most one request can \
                 check against a schema; split it into smaller datasets first",
                d.dataset_id
            )));
        }
        if let Some((item, why)) = held.iter().find_map(|i| schemas.violation(i).map(|w| (i, w))) {
            return Err(ApiError::BadRequest(format!(
                "case {} already in the dataset would not satisfy it: {why}. Change the case or \
                 the schema",
                item.item_id
            )));
        }
    }
    state.store.put_dataset(d).await?;
    Ok(())
}

/// `POST /v1/api/datasets`
pub async fn create_dataset(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(mut body): Json<Value>,
) -> ApiResult<Json<Dataset>> {
    // What only the daemon knows is not asked for: a new dataset has no cases,
    // and it is made now, in the key's own project unless the body names one.
    let grant = authorize(&state, &headers, Scope::Write)?;
    if let Some(fields) = body.as_object_mut() {
        fields.entry("dataset_id").or_insert_with(|| json!(""));
        fields.entry("item_count").or_insert_with(|| json!(0));
        let now = OffsetDateTime::now_utc().format(&Rfc3339).unwrap_or_default();
        fields.entry("created_at").or_insert_with(|| json!(now));
        if !fields.contains_key("correlation") {
            let project = crate::runs::select_project(&state, &grant, None)?;
            fields.insert("correlation".to_owned(), json!({ "project": project }));
        }
    }
    let mut d: Dataset = serde_json::from_value(body)
        .map_err(|e| ApiError::BadRequest(format!("that is not a dataset: {e}")))?;
    let grant = authorize_project(&state, &headers, Scope::Write, &d.correlation.project)?;
    // A caller-supplied id that already belongs to somebody else is refused
    // before anything is written. Without this the tenancy boundary on datasets
    // is decoration: the read paths resolve the owner with `dataset_project`,
    // so re-creating another project's id under your own moves the owner and
    // every one of those checks then says yes. Reproduced end to end before it
    // was closed: a 403 on the items endpoint became a 200 after three
    // requests, and the other team's payload came back out.
    if d.dataset_id.is_empty() {
        d.dataset_id = mcpd_core::ids::new_trace_id();
    } else if let Some(owner) = state.store.dataset_project(&d.dataset_id).await? {
        if !grant.covers(&owner) {
            return Err(ApiError::Forbidden(format!(
                "dataset {} belongs to another project",
                d.dataset_id
            )));
        }
    }
    save(&state, &d).await?;
    Ok(Json(d))
}

/// `PATCH /v1/api/datasets/{dataset_id}`
pub async fn update_dataset(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<UpdateDatasetRequest>,
) -> ApiResult<Json<Dataset>> {
    let grant = authorize(&state, &headers, Scope::Write)?;
    let project = owner(&state, &grant, &id).await?;
    let mut d = dataset(&state, &project, &id).await?;
    if let Some(name) = req.name {
        d.name = name;
    }
    if let Some(text) = req.description {
        d.description = Some(text).filter(|t| !t.trim().is_empty());
    }
    // An empty schema accepts everything, which is what having none means.
    let given = |s: Value| Some(s).filter(|s| s.as_object().is_none_or(|m| !m.is_empty()));
    if let Some(s) = req.input_schema {
        d.input_schema = given(s);
    }
    if let Some(s) = req.expected_schema {
        d.expected_schema = given(s);
    }
    save(&state, &d).await?;
    Ok(Json(d))
}

/// `DELETE /v1/api/datasets/{dataset_id}`
pub async fn delete_dataset(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Path(id): Path<String>,
) -> ApiResult<Json<DeleteResult>> {
    let project = audited_owner(
        &state,
        &headers,
        &peer,
        authorize(&state, &headers, Scope::Write),
        &id,
        "delete_dataset",
    )
    .await?;
    match state.store.delete_dataset(&project, &id).await? {
        Some(cases) => Ok(Json(DeleteResult { deleted: cases.saturating_add(1) })),
        None => Err(ApiError::NotFound(format!("no dataset with id {id}"))),
    }
}

// ------------------------------------------------------------------ cases ---

/// `GET /v1/api/datasets/{dataset_id}/items`
pub async fn list_dataset_items(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Path(id): Path<String>,
    Query(q): Query<DatasetQuery>,
) -> ApiResult<Json<Vec<DatasetItem>>> {
    let project = audited_owner(
        &state,
        &headers,
        &peer,
        authorize(&state, &headers, Scope::Read),
        &id,
        "list_dataset_items",
    )
    .await?;
    let limit = q.limit.unwrap_or(500).clamp(1, MAX_VERSION_ITEMS);
    Ok(Json(match q.version {
        Some(version) => version_items(&state, &project, &id, version, limit).await?,
        None => state.store.list_dataset_items(&id, limit).await?,
    }))
}

/// Fill in what a case leaves to the daemon and refuse one that cannot run.
///
/// Every payload goes through the redactor, like every other write path. This
/// door holds captured production inputs and once stored them exactly as sent,
/// so a credential in a field named after what it is survived here while the
/// same field was masked everywhere else.
fn settle(state: &AppState, dataset_id: &str, it: &mut DatasetItem) -> Result<(), String> {
    if it.item_id.trim().is_empty() {
        it.item_id = mcpd_core::ids::new_trace_id();
    }
    it.dataset_id = dataset_id.to_owned();
    let r = &state.redactor;
    it.input = r.redact(&it.input);
    it.expected = r.redact_opt(&it.expected).filter(|v| !v.is_null());
    it.metadata = r.redact_opt(&it.metadata).filter(|v| !v.is_null());
    if let Some(turns) = &mut it.turns {
        if turns.is_empty() {
            return Err("`turns` is empty; leave it out for a case with one input".to_owned());
        }
        for t in turns {
            t.input = r.redact(&t.input);
            t.expected = r.redact_opt(&t.expected).filter(|v| !v.is_null());
        }
    }
    for m in it.tool_mocks.iter_mut().flatten() {
        if m.tool.trim().is_empty() {
            return Err("a tool mock needs the `tool` it answers for".to_owned());
        }
        if m.output.is_some() && m.error.is_some() {
            return Err(format!(
                "the mock for {:?} has both an `output` and an `error`; a call does one of them",
                m.tool
            ));
        }
        m.input = r.redact_opt(&m.input);
        m.output = r.redact_opt(&m.output);
    }
    Ok(())
}

/// Refuse scorers a case names that this project does not have, so a typo is
/// found when it is written rather than when an experiment is scored.
async fn check_scorers(
    state: &Arc<AppState>,
    project: &str,
    items: &[DatasetItem],
) -> ApiResult<()> {
    let mut ids: Vec<String> = items
        .iter()
        .flat_map(|i| {
            i.scorers
                .iter()
                .flatten()
                .chain(i.turns.iter().flatten().flat_map(|t| t.scorers.iter().flatten()))
        })
        .cloned()
        .collect();
    ids.sort();
    ids.dedup();
    if !ids.is_empty() {
        crate::eval::plan(state, project, &ids).await?;
    }
    Ok(())
}

/// `POST /v1/api/datasets/{dataset_id}/items`
pub async fn add_dataset_items(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(mut items): Json<Vec<DatasetItem>>,
) -> ApiResult<Json<Value>> {
    let grant = authorize(&state, &headers, Scope::Write)?;
    let project = owner(&state, &grant, &id).await?;
    let schemas = Schemas::of(&dataset(&state, &project, &id).await?)?;
    for (n, it) in items.iter_mut().enumerate() {
        let refused = settle(&state, &id, it).err().or_else(|| schemas.violation(it));
        if let Some(why) = refused {
            return Err(ApiError::BadRequest(format!("case {n} of the request: {why}")));
        }
    }
    check_scorers(&state, &project, &items).await?;
    let n = state.store.add_dataset_items(&id, &items, Some(&principal(&headers))).await?;
    Ok(Json(json!({ "added": n })))
}

async fn held_item(state: &AppState, id: &str, item_id: &str) -> ApiResult<DatasetItem> {
    state
        .store
        .get_dataset_item(id, item_id)
        .await?
        .ok_or_else(|| ApiError::NotFound(format!("dataset {id} has no case {item_id}")))
}

/// `PATCH /v1/api/datasets/{dataset_id}/items/{item_id}`
///
/// The body is read as the raw object, because `null` and absent mean two
/// different things here: one removes the field and the other keeps it.
pub async fn update_dataset_item(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path((id, item_id)): Path<(String, String)>,
    Json(body): Json<serde_json::Map<String, Value>>,
) -> ApiResult<Json<DatasetItem>> {
    let grant = authorize(&state, &headers, Scope::Write)?;
    let project = owner(&state, &grant, &id).await?;
    let held = held_item(&state, &id, &item_id).await?;
    let mut next = serde_json::to_value(&held).map_err(|e| ApiError::Internal(e.to_string()))?;
    for (field, value) in body {
        if !matches!(
            field.as_str(),
            "input" | "expected" | "metadata" | "turns" | "tool_mocks" | "scorers"
        ) {
            return Err(ApiError::BadParam {
                message: format!(
                    "a case has no field {field:?} to change; use input, expected, metadata, \
                     turns, tool_mocks or scorers"
                ),
                field,
            });
        }
        next[field] = value;
    }
    let mut item: DatasetItem =
        serde_json::from_value(next).map_err(|e| ApiError::BadRequest(e.to_string()))?;
    let schemas = Schemas::of(&dataset(&state, &project, &id).await?)?;
    if let Some(why) = settle(&state, &id, &mut item).err().or_else(|| schemas.violation(&item)) {
        return Err(ApiError::BadRequest(why));
    }
    let items = [item];
    check_scorers(&state, &project, &items).await?;
    state.store.add_dataset_items(&id, &items, Some(&principal(&headers))).await?;
    let [item] = items;
    Ok(Json(item))
}

/// `DELETE /v1/api/datasets/{dataset_id}/items/{item_id}`
pub async fn delete_dataset_item(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Path((id, item_id)): Path<(String, String)>,
    Query(q): Query<DatasetQuery>,
) -> ApiResult<Json<DeleteResult>> {
    let project = audited_owner(
        &state,
        &headers,
        &peer,
        authorize(&state, &headers, Scope::Write),
        &id,
        "delete_dataset_item",
    )
    .await?;
    let by = principal(&headers);
    if state.store.delete_dataset_item(&project, &id, &item_id, q.purge, Some(&by)).await? {
        Ok(Json(DeleteResult { deleted: 1 }))
    } else {
        Err(ApiError::NotFound(format!("dataset {id} has no case {item_id}")))
    }
}

/// `GET /v1/api/datasets/{dataset_id}/items/{item_id}/history`
pub async fn list_dataset_item_changes(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Path((id, item_id)): Path<(String, String)>,
    Query(q): Query<DatasetQuery>,
) -> ApiResult<Json<Vec<DatasetItemChange>>> {
    audited_owner(
        &state,
        &headers,
        &peer,
        authorize(&state, &headers, Scope::Read),
        &id,
        "list_dataset_item_changes",
    )
    .await?;
    let limit = q.limit.unwrap_or(100).clamp(1, 500);
    Ok(Json(state.store.list_dataset_item_changes(&id, &item_id, limit).await?))
}

/// `POST /v1/api/datasets/{dataset_id}/import`
pub async fn import_dataset_items(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<ImportDatasetRequest>,
) -> ApiResult<Json<ImportDatasetResult>> {
    let grant = authorize(&state, &headers, Scope::Write)?;
    let project = owner(&state, &grant, &id).await?;
    let schemas = Schemas::of(&dataset(&state, &project, &id).await?)?;
    let parsed = import::read(&req)
        .map_err(|(field, message)| ApiError::BadParam { field: field.to_owned(), message })?;
    let rows = u32::try_from(parsed.rows.len()).unwrap_or(u32::MAX);
    let mut items = Vec::with_capacity(parsed.rows.len());
    let mut errors = Vec::new();
    for row in parsed.rows {
        let case = row.case.and_then(|mut it| {
            settle(&state, &id, &mut it)?;
            schemas.violation(&it).map_or(Ok(it), Err)
        });
        match case {
            Ok(it) => items.push(it),
            Err(message) => errors.push(ImportError { line: row.line, message }),
        }
    }
    check_scorers(&state, &project, &items).await?;
    let sample = items.iter().take(5).cloned().collect();
    // All or nothing: half a file is a dataset nobody meant to have, and a
    // second try would store the good half twice.
    let imported = if errors.is_empty() && !req.dry_run {
        state.store.add_dataset_items(&id, &items, Some(&principal(&headers))).await?
    } else {
        0
    };
    errors.truncate(MAX_IMPORT_ERRORS);
    Ok(Json(ImportDatasetResult { rows, imported, columns: parsed.columns, sample, errors }))
}

/// `POST /v1/api/datasets/{dataset_id}/capture`: turn stored runs into cases.
///
/// This is the point of datasets: a production run that went wrong becomes a
/// permanent regression test, carrying its own trace id so anyone can go back
/// and read what actually happened.
pub async fn capture_into_dataset(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Path(dataset_id): Path<String>,
    Query(q): Query<DatasetQuery>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let project = q.project(&state, &headers);
    // Two projects are involved and both have to be covered: the runs are read
    // out of `project`, and the cases are written into whichever project owns
    // the dataset. Without the second check a key scoped to one team could copy
    // its own runs into another team's regression suite.
    //
    // Both decisions are made before the row is written, because a row written
    // between them recorded `allowed` for a request the owner check then refused
    // with a 403. A log that reports the wrong outcome is worse than one with a
    // gap in it: the gap is visible, and this is read as fact.
    let owner = state.store.dataset_project(&dataset_id).await?;
    // Write, not ingest, and audited. This reads any named run's input and
    // output and copies them into a dataset, so authorising it with the key that
    // lives in every container that emits a span was the wrong door entirely.
    // An unknown id is refused the same way as one the key may not reach, and
    // only after the read side passed, so this cannot be used to test which ids
    // exist.
    let decision =
        authorize_project(&state, &headers, Scope::Write, &project).and_then(|grant| match owner {
            Some(ref owner) => {
                authorize_project(&state, &headers, Scope::Write, owner).map(|_| grant)
            }
            None => Err(ApiError::NotFound(format!("no dataset with id {dataset_id}"))),
        });
    // The body is checked before the row, for the reason `audited_valid`
    // gives: a capture that names no run reads nothing and copies nothing.
    let trace_ids: Vec<String> = audited_valid(
        &state,
        &headers,
        peer.0,
        decision,
        || {
            let trace_ids: Vec<String> = body
                .get("trace_ids")
                .and_then(|v| v.as_array())
                .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect())
                .unwrap_or_default();
            if trace_ids.is_empty() {
                return Err(ApiError::BadParam {
                    field: "trace_ids".to_owned(),
                    message: "name the runs to capture, as a non-empty `trace_ids` array of \
                              trace id strings"
                        .to_owned(),
                });
            }
            Ok(trace_ids)
        },
        "capture_into_dataset",
        &Projects::from(&project),
        Some(&dataset_id),
    )
    .await?;
    let owner = owner.unwrap_or_default();
    let schemas = Schemas::of(&dataset(&state, &owner, &dataset_id).await?)?;

    let mut items = Vec::new();
    for trace_id in &trace_ids {
        let detail = match state.store.get_trace(&project, trace_id, &Include::default()).await {
            Ok(d) => d,
            Err(mcpd_store::Error::NotFound { .. }) => continue,
            Err(e) => return Err(e.into()),
        };
        let root = detail.spans.iter().find(|s| s.is_root).or_else(|| detail.spans.first());
        let Some(root) = root else { continue };
        let item = DatasetItem {
            item_id: mcpd_core::ids::new_trace_id(),
            dataset_id: dataset_id.clone(),
            input: root.input.clone().unwrap_or(Value::Null),
            // The run's own output becomes the reference only when it was
            // right. Capturing a bad answer as "expected" would enshrine the
            // bug, so the caller says so explicitly.
            expected: body
                .get("use_output_as_expected")
                .and_then(Value::as_bool)
                .unwrap_or(false)
                .then(|| root.output.clone())
                .flatten(),
            turns: None,
            tool_mocks: None,
            scorers: None,
            metadata: Some(json!({
                "captured_from": trace_id,
                "captured_at": OffsetDateTime::now_utc().unix_timestamp(),
                "original_status": root.status.as_str(),
            })),
            source_trace_id: Some(trace_id.clone()),
        };
        if let Some(why) = schemas.violation(&item) {
            return Err(ApiError::BadRequest(format!("run {trace_id}: {why}")));
        }
        items.push(item);
    }

    let by = principal(&headers);
    let n = state.store.add_dataset_items(&dataset_id, &items, Some(&by)).await?;
    Ok(Json(json!({ "captured": n, "requested": trace_ids.len() })))
}

// --------------------------------------------------------------- versions ---

fn to_version(doc: &StoredDocument) -> DatasetVersion {
    DatasetVersion {
        dataset_id: doc.id.clone(),
        version: doc.version,
        item_count: doc
            .body
            .get("items")
            .and_then(Value::as_array)
            .map_or(0, |a| u32::try_from(a.len()).unwrap_or(u32::MAX)),
        note: doc.note.clone(),
        created_by: doc.created_by.clone(),
        created_at: doc.created_at,
    }
}

/// Freeze the dataset's cases as they are now.
///
/// Freezing the same cases twice is the same body, so it confirms the latest
/// version rather than storing a copy: the store returns cases ordered by id.
/// `None` when the dataset holds more cases than one version can.
///
/// # Errors
/// A storage failure.
pub async fn freeze(
    state: &AppState,
    project: &str,
    id: &str,
    note: Option<String>,
    by: String,
) -> ApiResult<Option<DatasetVersion>> {
    let mut items = state.store.list_dataset_items(id, MAX_VERSION_ITEMS + 1).await?;
    if items.len() > MAX_VERSION_ITEMS as usize {
        return Ok(None);
    }
    items.sort_by(|a, b| a.item_id.cmp(&b.item_id));
    let (doc, _) = state
        .store
        .put_document(&NewDocument {
            project: project.to_owned(),
            kind: DocKind::DatasetVersion,
            id: id.to_owned(),
            body: json!({ "items": items }),
            note: note.filter(|n| !n.trim().is_empty()),
            created_by: Some(by),
            created_at: OffsetDateTime::now_utc(),
        })
        .await?;
    Ok(Some(to_version(&doc)))
}

/// `POST /v1/api/datasets/{dataset_id}/versions`
pub async fn create_dataset_version(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<CreateDatasetVersionRequest>,
) -> ApiResult<Json<DatasetVersion>> {
    let grant = authorize(&state, &headers, Scope::Write)?;
    let project = owner(&state, &grant, &id).await?;
    freeze(&state, &project, &id, req.note, principal(&headers)).await?.map(Json).ok_or_else(|| {
        ApiError::BadRequest(format!(
            "dataset {id} holds more than {MAX_VERSION_ITEMS} cases, the most one version \
             freezes; split it into smaller datasets"
        ))
    })
}

/// `GET /v1/api/datasets/{dataset_id}/versions`
pub async fn list_dataset_versions(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> ApiResult<Json<Vec<DatasetVersion>>> {
    let grant = authorize(&state, &headers, Scope::Read)?;
    let project = owner(&state, &grant, &id).await?;
    let docs = state.store.list_documents(&project, DocKind::DatasetVersion, Some(&id)).await?;
    Ok(Json(docs.iter().map(to_version).collect()))
}

/// The cases a frozen version holds.
///
/// # Errors
/// A version that does not exist.
pub async fn version_items(
    state: &AppState,
    project: &str,
    id: &str,
    version: u32,
    limit: u32,
) -> ApiResult<Vec<DatasetItem>> {
    let doc = state
        .store
        .get_document(project, DocKind::DatasetVersion, id, Some(version))
        .await?
        .ok_or_else(|| ApiError::NotFound(format!("dataset {id} has no version {version}")))?;
    let items: Vec<DatasetItem> =
        serde_json::from_value(doc.body.get("items").cloned().unwrap_or(Value::Null))
            .map_err(|e| ApiError::Internal(format!("dataset {id} version {version}: {e}")))?;
    Ok(items.into_iter().take(limit as usize).collect())
}

/// `GET /v1/api/datasets/{dataset_id}/versions/diff`
pub async fn diff_dataset_versions(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Path(id): Path<String>,
    Query(q): Query<DatasetQuery>,
) -> ApiResult<Json<DatasetDiff>> {
    // Validated before the audit row, for the reason `audited_valid` gives,
    // and only for a caller with a key.
    let from = match (q.from, authorize(&state, &headers, Scope::Read)) {
        (None, Ok(_)) => {
            return Err(ApiError::BadParam {
                field: "from".to_owned(),
                message: "name the version to compare from".to_owned(),
            })
        }
        (from, _) => from.unwrap_or_default(),
    };
    let project = audited_owner(
        &state,
        &headers,
        &peer,
        authorize(&state, &headers, Scope::Read),
        &id,
        "diff_dataset_versions",
    )
    .await?;
    let before = version_items(&state, &project, &id, from, MAX_VERSION_ITEMS).await?;
    let after = match q.to {
        Some(to) => version_items(&state, &project, &id, to, MAX_VERSION_ITEMS).await?,
        None => state.store.list_dataset_items(&id, MAX_VERSION_ITEMS).await?,
    };
    Ok(Json(diff(id, from, q.to, before, after)))
}

fn diff(
    dataset_id: String,
    from: u32,
    to: Option<u32>,
    before: Vec<DatasetItem>,
    after: Vec<DatasetItem>,
) -> DatasetDiff {
    let mut old: BTreeMap<String, DatasetItem> =
        before.into_iter().map(|i| (i.item_id.clone(), i)).collect();
    let mut out = DatasetDiff {
        dataset_id,
        from,
        to,
        added: Vec::new(),
        removed: Vec::new(),
        changed: Vec::new(),
        unchanged: 0,
    };
    for item in after {
        match old.remove(&item.item_id) {
            None => out.added.push(item),
            Some(was) if was == item => out.unchanged += 1,
            Some(was) => out.changed.push(DatasetItemDiff {
                item_id: item.item_id.clone(),
                before: was,
                after: item,
            }),
        }
    }
    out.removed = old.into_values().collect();
    out
}
