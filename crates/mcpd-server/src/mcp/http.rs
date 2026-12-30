//! `POST /mcp`: the project tools over streamable HTTP.

use super::rpc::answer;
use super::{Api, ProjectTools};
use crate::auth::{authorize, Grant, Scope};
use crate::error::ApiError;
use crate::query::Peer;
use crate::state::AppState;
use axum::body::{to_bytes, Body, Bytes};
use axum::extract::State;
use axum::http::{header, HeaderMap, HeaderValue, Request, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::{Json, Router};
use reqwest::Method;
use std::sync::Arc;
use tower::ServiceExt;

/// The most of one API answer a tool reads. A page of runs with their
/// payloads is bounded by the API; this bounds what one request holds.
const MAX_ANSWER_BYTES: usize = 64 * 1024 * 1024;

/// The most messages one POST may carry. Each can be a query.
const MAX_BATCH: usize = 20;

/// `GET /mcp`. This server opens no event stream, and the specification says
/// to answer 405 then.
pub async fn mcp_get() -> Response {
    (StatusCode::METHOD_NOT_ALLOWED, [(header::ALLOW, "POST")]).into_response()
}

/// `POST /mcp`
///
/// The key is checked before the body is read. Each tool then makes ordinary
/// API requests with the caller's own credential, through the daemon's own
/// routes, so scope, project and audit are what they are for anyone else.
pub async fn project_mcp(
    State(state): State<Arc<AppState>>,
    peer: Peer,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let grant = match authorize(&state, &headers, Scope::Read) {
        Ok(g) => g,
        Err(e) => return refusal(e),
    };
    if let Err(e) = from_here(&state, &headers) {
        return refusal(e);
    }
    if let Ok(serde_json::Value::Array(batch)) = serde_json::from_slice(&body) {
        if batch.len() > MAX_BATCH {
            let message =
                format!("a batch holds at most {MAX_BATCH} messages, got {}", batch.len());
            return ApiError::BadRequest(message).into_response();
        }
    }
    let api = InProcess {
        project: default_project(&state, &grant),
        routes: crate::api_router(&state.config).with_state(Arc::clone(&state)),
        headers: credentials(&headers),
        peer,
    };
    match answer(&ProjectTools::new(&api), &body, Some(&headers)).await {
        Some((status, reply)) => (status, Json(reply)).into_response(),
        None => StatusCode::ACCEPTED.into_response(),
    }
}

/// Refuse a web page on another origin.
///
/// The specification asks for this. A daemon on a laptop often has no keys,
/// and a page the user visits could otherwise reach it by pointing a name of
/// its own at this machine. A client that is not a browser sends no `Origin`.
fn from_here(state: &AppState, headers: &HeaderMap) -> Result<(), ApiError> {
    let text = |h: header::HeaderName| headers.get(h).and_then(|v| v.to_str().ok());
    let Some(origin) = text(header::ORIGIN) else { return Ok(()) };
    let same = origin.split_once("://").is_some_and(|(_, host)| Some(host) == text(header::HOST));
    if same || state.config.cors_origins.iter().any(|o| o == "*" || o == origin) {
        return Ok(());
    }
    Err(ApiError::Forbidden(format!(
        "the origin {origin} may not use this server; add it to --cors-origin to allow it"
    )))
}

/// A refusal before the protocol starts. A 401 names the scheme, so a client
/// knows what to send.
fn refusal(e: ApiError) -> Response {
    let unauthorized = matches!(e, ApiError::Unauthorized(_));
    let mut res = e.into_response();
    if unauthorized {
        res.headers_mut()
            .insert(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer realm=\"mcpd\""));
    }
    res
}

/// The project a call reads when it names none: the key's own, when it has
/// one, else the daemon's default.
fn default_project(state: &AppState, grant: &Grant) -> Result<String, String> {
    match grant {
        Grant::All => Ok(state.config.default_project.clone()),
        Grant::Only(set) if set.len() == 1 => Ok(set.iter().next().cloned().unwrap_or_default()),
        Grant::Only(set) => Err(format!(
            "this key reaches {} projects; pass `project` as one of: {}",
            set.len(),
            set.iter().take(20).cloned().collect::<Vec<_>>().join(", ")
        )),
    }
}

/// What an inner request must carry to be the same caller: every header but
/// the ones that describe the outer body.
fn credentials(headers: &HeaderMap) -> HeaderMap {
    let mut out = headers.clone();
    for h in [
        header::CONTENT_LENGTH,
        header::CONTENT_TYPE,
        header::CONTENT_ENCODING,
        header::TRANSFER_ENCODING,
        header::ACCEPT,
        header::ACCEPT_ENCODING,
        header::CONNECTION,
        header::ORIGIN,
    ] {
        out.remove(h);
    }
    out
}

struct InProcess {
    routes: Router,
    headers: HeaderMap,
    peer: Peer,
    project: Result<String, String>,
}

#[async_trait::async_trait]
impl Api for InProcess {
    async fn send(
        &self,
        method: Method,
        path: &str,
        query: &[(String, String)],
    ) -> Result<(u16, Vec<u8>), String> {
        let uri = if query.is_empty() {
            path.to_owned()
        } else {
            let encoded: String =
                url::form_urlencoded::Serializer::new(String::new()).extend_pairs(query).finish();
            format!("{path}?{encoded}")
        };
        let mut req = Request::builder()
            .method(method)
            .uri(uri)
            .body(Body::empty())
            .map_err(|e| format!("that is not a request the daemon can answer: {e}"))?;
        *req.headers_mut() = self.headers.clone();
        if let Some(addr) = self.peer.0 {
            // The address the audit log records.
            req.extensions_mut().insert(axum::extract::ConnectInfo(addr));
        }
        let res = match self.routes.clone().oneshot(req).await {
            Ok(res) => res,
            Err(never) => match never {},
        };
        let status = res.status().as_u16();
        let body = to_bytes(res.into_body(), MAX_ANSWER_BYTES)
            .await
            .map_err(|_| "the answer is too large to read; narrow the search".to_owned())?;
        Ok((status, body.to_vec()))
    }

    fn project(&self) -> Result<String, String> {
        self.project.clone()
    }
}
