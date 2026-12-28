//! A project's model settings over HTTP.

use super::{complete, for_project, truncate, Settings, API_KEY, SETTINGS};
use crate::auth::{authorize, authorize_project, principal, Grant, Scope};
use crate::error::{ApiError, ApiResult};
use crate::judge::{DEFAULT_TIMEOUT_SECONDS, TIMEOUT_SECONDS_MAX};
use crate::query::{audited, webhook_host, Peer};
use crate::runs::select_project;
use crate::state::AppState;
use axum::extract::{Query, State};
use axum::http::HeaderMap;
use axum::Json;
use mcpd_core::{
    DeleteResult, ModelSettings, ModelSettingsSource, ModelTest, PutModelSettingsRequest,
};
use mcpd_store::project_documents::{self, Expected, Saved};
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Longest model name taken, in characters.
const MAX_MODEL_CHARS: usize = 200;
/// Longest API key taken, in bytes.
const MAX_KEY_BYTES: usize = 4096;

/// The query every route here takes.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettingsQuery {
    project: Option<String>,
}

fn bad(field: &str, message: impl Into<String>) -> ApiError {
    ApiError::BadParam { field: field.to_owned(), message: message.into() }
}

fn shown(state: &AppState, saved: Option<&Saved<Settings>>) -> ModelSettings {
    match (saved, &state.config.judge) {
        (Some(s), _) => ModelSettings {
            source: ModelSettingsSource::Project,
            base_url: Some(s.body.base_url.clone()),
            model: Some(s.body.model.clone()),
            has_api_key: s.body.api_key.is_some(),
            timeout_seconds: Some(u32::try_from(s.body.timeout_seconds).unwrap_or(u32::MAX)),
            version: Some(s.version),
            updated_at: Some(s.updated_at),
        },
        // The host only: the operator's URL is not the project's to read.
        (None, Some(j)) => ModelSettings {
            source: ModelSettingsSource::Daemon,
            base_url: webhook_host(Some(&j.endpoint)),
            model: Some(j.model.clone()),
            has_api_key: !j.api_key.is_empty(),
            timeout_seconds: Some(u32::try_from(j.timeout_seconds).unwrap_or(u32::MAX)),
            version: None,
            updated_at: None,
        },
        (None, None) => ModelSettings {
            source: ModelSettingsSource::None,
            base_url: None,
            model: None,
            has_api_key: false,
            timeout_seconds: None,
            version: None,
            updated_at: None,
        },
    }
}

async fn saved(state: &AppState, project: &str) -> ApiResult<Option<Saved<Settings>>> {
    Ok(project_documents::get(state.store.as_ref(), project, SETTINGS).await?)
}

/// Authorise a change to where the project's prompts and runs are sent, and
/// record it.
async fn admin(
    state: &AppState,
    headers: &HeaderMap,
    peer: Peer,
    (grant, asked): (Grant, Option<&str>),
    action: &str,
) -> ApiResult<String> {
    let project = select_project(state, &grant, asked)?;
    let decision = authorize_project(state, headers, Scope::Admin, &project);
    audited(state, headers, peer.0, decision, action, &project, None).await?;
    Ok(project)
}

/// `GET /v1/api/model-settings`
pub async fn get_model_settings(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<SettingsQuery>,
) -> ApiResult<Json<ModelSettings>> {
    let grant = authorize(&state, &headers, Scope::Read)?;
    let project = select_project(&state, &grant, q.project.as_deref())?;
    Ok(Json(shown(&state, saved(&state, &project).await?.as_ref())))
}

/// `PUT /v1/api/model-settings`
pub async fn put_model_settings(
    State(state): State<Arc<AppState>>,
    peer: Peer,
    headers: HeaderMap,
    Query(q): Query<SettingsQuery>,
    Json(req): Json<PutModelSettingsRequest>,
) -> ApiResult<Json<ModelSettings>> {
    let who = (authorize(&state, &headers, Scope::Admin)?, q.project.as_deref());
    let project = admin(&state, &headers, peer, who, "put_model_settings").await?;
    let base_url = req.base_url.trim().trim_end_matches('/').to_owned();
    state.notifications.client.check("base_url", &base_url).await?;
    if url::Url::parse(&base_url).is_ok_and(|u| u.query().is_some() || !u.username().is_empty()) {
        // Shown to every reader of the project, so nothing secret goes in it.
        return Err(bad("base_url", "leave out the query and any user name; use `api_key`"));
    }
    if base_url.ends_with("/chat/completions") {
        return Err(bad("base_url", "leave out /chat/completions; mcpd adds it"));
    }
    let model = req.model.trim().to_owned();
    if model.is_empty() || model.chars().count() > MAX_MODEL_CHARS {
        return Err(bad("model", format!("name a model in 1 to {MAX_MODEL_CHARS} characters")));
    }
    let timeout_seconds = req.timeout_seconds.map_or(DEFAULT_TIMEOUT_SECONDS, u64::from);
    if !(1..=TIMEOUT_SECONDS_MAX).contains(&timeout_seconds) {
        return Err(bad(
            "timeout_seconds",
            format!("must be from 1 to {TIMEOUT_SECONDS_MAX}, got {timeout_seconds}"),
        ));
    }
    let held = saved(&state, &project).await?;
    let api_key = match req.api_key.as_deref().map(str::trim) {
        Some("") => None,
        Some(k) if k.len() > MAX_KEY_BYTES => {
            return Err(bad("api_key", format!("must be at most {MAX_KEY_BYTES} bytes")))
        }
        Some(k) => Some(
            state
                .notifications
                .sealer
                .seal(&project, API_KEY, k)
                .map_err(|e| ApiError::Conflict(e.to_string()))?,
        ),
        // A stored key goes only where it was meant to. Keeping it for a new
        // host would let someone who may change the URL and not read the key
        // have it sent to a server of their own.
        None => match &held {
            Some(h) if h.body.api_key.is_some() => {
                let host = |u: &str| webhook_host(Some(u));
                if host(&h.body.base_url) != host(&base_url) {
                    return Err(bad("api_key", "give the key again for a new host"));
                }
                h.body.api_key.clone()
            }
            _ => None,
        },
    };
    let expected = match (&held, req.version) {
        (None, None) => Expected::Absent,
        (_, Some(v)) => Expected::Version(v),
        (Some(_), None) => {
            return Err(bad(
                "version",
                "a change names the version it replaces, from the answer that was read",
            ))
        }
    };
    let body = Settings { base_url, model, api_key, timeout_seconds };
    let by = principal(&headers);
    let store = state.store.as_ref();
    let s = project_documents::put(store, &project, SETTINGS, &body, expected, Some(&by)).await?;
    Ok(Json(shown(&state, Some(&s))))
}

/// `DELETE /v1/api/model-settings`
pub async fn delete_model_settings(
    State(state): State<Arc<AppState>>,
    peer: Peer,
    headers: HeaderMap,
    Query(q): Query<SettingsQuery>,
) -> ApiResult<Json<DeleteResult>> {
    let who = (authorize(&state, &headers, Scope::Admin)?, q.project.as_deref());
    let project = admin(&state, &headers, peer, who, "delete_model_settings").await?;
    let store = state.store.as_ref();
    let deleted = project_documents::delete::<Settings, _>(store, &project, SETTINGS).await?;
    Ok(Json(DeleteResult { deleted: u32::from(deleted) }))
}

/// `POST /v1/api/model-settings/test`
pub async fn test_model_settings(
    State(state): State<Arc<AppState>>,
    peer: Peer,
    headers: HeaderMap,
    Query(q): Query<SettingsQuery>,
) -> ApiResult<Json<ModelTest>> {
    let who = (authorize(&state, &headers, Scope::Admin)?, q.project.as_deref());
    let project = admin(&state, &headers, peer, who, "test_model_settings").await?;
    let model = for_project(&state, &project).await?.ok_or_else(|| {
        ApiError::Conflict("no model is set for this project, and the daemon has none".to_owned())
    })?;
    let ask = json!([{ "role": "user", "content": "Reply with the word ok." }]);
    let body = json!({ "messages": ask }).as_object().cloned().unwrap_or_default();
    let started = Instant::now();
    let deadline = Duration::from_secs(state.config.request_timeout_seconds.max(2) - 1);
    let answer = complete(&state, &model, &body, started + deadline).await;
    let latency_ms = started.elapsed().as_millis().try_into().unwrap_or(u64::MAX);
    Ok(Json(match answer {
        Ok(r) => ModelTest { ok: true, detail: truncate(&r.content), latency_ms },
        Err(e) => ModelTest { ok: false, detail: e.to_string(), latency_ms },
    }))
}
