//! The operator surface: one bearer token that acts as one account, for the
//! agent that sets up a new product on a hosted daemon.
//!
//! Two doors, both behind the same token:
//!
//! * `POST /mcp/admin` speaks the Model Context Protocol over streamable HTTP.
//!   Its tools list, create, rename and delete the account's projects and mint
//!   their keys.
//! * `GET /v1/admin/keys/{key_id}/secret` hands out the secret of a key the
//!   tools minted, once.
//!
//! The split is the point. A secret that comes back in a tool result is in the
//! agent's context and in every transcript of it. A secret read by `curl` in a
//! shell pipeline goes straight to where it is used. So the tools answer with a
//! key's id and prefix, and the daemon holds the secret in memory until the
//! pipeline collects it or [`PICKUP_TTL`] passes. It is never written to disk,
//! and a restart drops it: the operator then rotates the key again.
//!
//! The token is configured, not stored: `--operator-token-sha256` holds its
//! SHA-256 and `--operator-account` names the account it acts as, by id. The token acts
//! with that account's roles, so it reaches the account's organisations and
//! nothing else. The one exception is `set_org_plan`, which sets the plan of any
//! organisation and reads nothing from it. A daemon without both flags answers 404 on both doors.
//!
//! Every tool call and every pickup is written to the audit log under the
//! operator account's organisation, as `operator_<tool>`, with the arguments in
//! the row's resource. No argument is a secret.

use crate::accounts::roles::Role;
use crate::accounts::{self, blocking, AccountStore};
use crate::auth::presented_key;
use crate::error::{ApiError, ApiResult};
use crate::query::audited_as;
use crate::state::AppState;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use mcpd_core::{AccountKey, KeyScope};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::str::FromStr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use time::OffsetDateTime;

/// How long a minted key's secret waits for its pickup.
pub const PICKUP_TTL: Duration = Duration::from_secs(30 * 60);

/// Most secrets waiting at once. Past it the oldest is dropped, so a loop that
/// mints keys and never collects them cannot grow the map.
pub const MAX_PICKUPS: usize = 100;

/// Longest argument text kept in an audit row, in characters.
const MAX_AUDIT_ARGS: usize = 500;

/// Protocol revisions this server speaks, newest first.
const PROTOCOL_VERSIONS: [&str; 3] = ["2025-06-18", "2025-03-26", "2024-11-05"];

/// The operator token and the account it acts as.
#[derive(Clone)]
pub struct OperatorSettings {
    /// The id of the account the token acts as.
    pub account_id: String,
    /// The SHA-256 of the token.
    pub token_sha256: [u8; 32],
}

impl std::fmt::Debug for OperatorSettings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OperatorSettings")
            .field("account_id", &self.account_id)
            .finish_non_exhaustive()
    }
}

impl OperatorSettings {
    /// Build from the two flags. Both or neither: a digest with no account, or
    /// an account with no digest, is refused rather than half on.
    ///
    /// # Errors
    /// A sentence naming the flag that is wrong and what it needs.
    pub fn from_flags(account: Option<&str>, sha256: Option<&str>) -> Result<Option<Self>, String> {
        let account = account.map(str::trim).filter(|a| !a.is_empty());
        let sha256 = sha256.map(str::trim).filter(|s| !s.is_empty());
        match (account, sha256) {
            (None, None) => Ok(None),
            (Some(_), None) => Err("--operator-account is set with no --operator-token-sha256; \
                 set both, or neither"
                .to_owned()),
            (None, Some(_)) => Err("--operator-token-sha256 is set with no --operator-account; \
                 set both, or neither"
                .to_owned()),
            (Some(account), Some(hex_digest)) => {
                if !account.starts_with("acct_") {
                    return Err(format!(
                        "--operator-account takes an account id such as \
                         acct_0123456789abcdef01234567, got {account:?}"
                    ));
                }
                let bytes = hex::decode(hex_digest.to_ascii_lowercase()).ok();
                let token_sha256: [u8; 32] =
                    bytes.and_then(|b| b.try_into().ok()).ok_or_else(|| {
                        "--operator-token-sha256 must be 64 hex characters, the SHA-256 of the \
                         token, such as the output of `printf %s \"$TOKEN\" | sha256sum`"
                            .to_owned()
                    })?;
                Ok(Some(Self { account_id: account.to_owned(), token_sha256 }))
            }
        }
    }
}

/// Secrets of minted keys, by key id, until collected or expired.
#[derive(Default)]
pub struct Pickups(Mutex<HashMap<String, (String, Instant)>>);

impl Pickups {
    fn put(&self, key_id: &str, secret: String) {
        let Ok(mut map) = self.0.lock() else { return };
        let now = Instant::now();
        map.retain(|_, (_, at)| now.duration_since(*at) < PICKUP_TTL);
        while map.len() >= MAX_PICKUPS {
            let oldest = map.iter().min_by_key(|(_, (_, at))| *at).map(|(k, _)| k.clone());
            match oldest {
                Some(k) => map.remove(&k),
                None => break,
            };
        }
        map.insert(key_id.to_owned(), (secret, now));
    }

    fn take(&self, key_id: &str) -> Option<String> {
        let mut map = self.0.lock().ok()?;
        let (secret, at) = map.remove(key_id)?;
        (at.elapsed() < PICKUP_TTL).then_some(secret)
    }

    fn drop_key(&self, key_id: &str) {
        if let Ok(mut map) = self.0.lock() {
            map.remove(key_id);
        }
    }

    fn waiting(&self, key_id: &str) -> bool {
        self.0.lock().is_ok_and(|m| m.get(key_id).is_some_and(|(_, at)| at.elapsed() < PICKUP_TTL))
    }
}

/// The two operator doors. No CORS: they are for a shell and an agent, never
/// for a page in a browser.
pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/mcp/admin", post(operator_mcp))
        .route("/mcp/admin", get(mcp_get))
        .route("/v1/admin/keys/{key_id}/secret", get(take_key_secret))
}

/// The account the token acts as.
pub(crate) struct Operator {
    accounts: Arc<AccountStore>,
    account_id: String,
    email: String,
}

/// Check the operator token, and find the account it acts as.
///
/// # Errors
/// 404 when the daemon has no operator token, 401 for a missing or wrong
/// token, 500 when the configured account does not exist.
pub(crate) async fn authorize_operator(
    state: &AppState,
    headers: &HeaderMap,
) -> ApiResult<Operator> {
    let not_here = || {
        ApiError::NotFound(
            "this daemon has no operator token; start it with --operator-account and \
             --operator-token-sha256"
                .to_owned(),
        )
    };
    let settings = state.config.account_settings.operator.clone().ok_or_else(not_here)?;
    let accounts = accounts::store(state).map_err(|_| not_here())?;
    let presented = presented_key(headers).ok_or_else(|| {
        ApiError::Unauthorized(
            "send the operator token as `Authorization: Bearer <token>`".to_owned(),
        )
    })?;
    // Hashing first makes the comparison fixed length; the loop does not stop
    // at the first difference.
    let got: [u8; 32] = Sha256::digest(presented.as_bytes()).into();
    let diff = got.iter().zip(settings.token_sha256.iter()).fold(0u8, |d, (a, b)| d | (a ^ b));
    if diff != 0 {
        return Err(ApiError::Unauthorized("that is not the operator token".to_owned()));
    }
    let a = Arc::clone(&accounts);
    let id = settings.account_id.clone();
    let email = blocking(move || a.account(&id)).await.map_err(|_| {
        ApiError::Internal(format!(
            "--operator-account names {:?}, and no account has that id",
            settings.account_id
        ))
    })?;
    Ok(Operator { accounts, account_id: settings.account_id, email: email.email })
}

/// `GET /mcp/admin`. This server opens no event stream; the specification
/// says to answer 405 then.
async fn mcp_get() -> Response {
    (StatusCode::METHOD_NOT_ALLOWED, [(header::ALLOW, "POST")]).into_response()
}

/// `POST /mcp/admin`
pub async fn operator_mcp(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let op = match authorize_operator(&state, &headers).await {
        Ok(op) => op,
        Err(e) => return refusal(e),
    };
    let base = api_base(&headers);
    let Ok(message) = serde_json::from_slice::<Value>(&body) else {
        return Json(rpc_error(&Value::Null, -32700, "the body is not JSON")).into_response();
    };
    let ctx = Ctx { state: &state, headers: &headers, op: &op, base: &base };
    match message {
        Value::Array(batch) => {
            let mut replies = Vec::new();
            for m in batch {
                if let Some(r) = handle(&ctx, m).await {
                    replies.push(r);
                }
            }
            if replies.is_empty() {
                StatusCode::ACCEPTED.into_response()
            } else {
                Json(Value::Array(replies)).into_response()
            }
        }
        m => match handle(&ctx, m).await {
            Some(r) => Json(r).into_response(),
            None => StatusCode::ACCEPTED.into_response(),
        },
    }
}

/// `GET /v1/admin/keys/{key_id}/secret`
///
/// The secret as plain text with no newline, once. A second read, a read after
/// [`PICKUP_TTL`] or after a restart answers 404, and the fix is to rotate the
/// key again.
pub async fn take_key_secret(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(key_id): Path<String>,
) -> ApiResult<Response> {
    let op = authorize_operator(&state, &headers).await?;
    let org = home_org(&op).await.unwrap_or_default();
    let taken = state.operator_pickups.take(&key_id);
    let outcome: ApiResult<()> = if taken.is_some() {
        Ok(())
    } else {
        Err(ApiError::NotFound(format!(
            "no secret is waiting for key {key_id:?}. A secret is collected once, within 30 \
             minutes of minting, and a restart drops it; rotate the key to mint a new one"
        )))
    };
    let args = json!({ "key_id": key_id }).to_string();
    audited_as(
        &state,
        &headers,
        None,
        outcome,
        "operator_key_secret",
        &org,
        Some(&args),
        &op.email,
    )
    .await?;
    let secret = taken.unwrap_or_default();
    let mut res = secret.into_response();
    res.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("text/plain"));
    res.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok(res)
}

/// An error before the protocol starts, as the HTTP status it carries. A 401
/// names the scheme, so a client knows what to send.
fn refusal(e: ApiError) -> Response {
    let unauthorized = matches!(e, ApiError::Unauthorized(_));
    let mut res = e.into_response();
    if unauthorized {
        res.headers_mut()
            .insert(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer realm=\"mcpd\""));
    }
    res
}

/// Where this daemon's API is, as the caller reached it. The agent connected
/// to this URL, so it is the one a product can reach too.
fn api_base(headers: &HeaderMap) -> String {
    let host = headers
        .get("x-forwarded-host")
        .or_else(|| headers.get(header::HOST))
        .and_then(|v| v.to_str().ok())
        .unwrap_or("localhost:4317");
    let local = host.starts_with("localhost") || host.starts_with("127.") || host.starts_with('[');
    let scheme = headers
        .get("x-forwarded-proto")
        .and_then(|v| v.to_str().ok())
        .unwrap_or(if local { "http" } else { "https" });
    format!("{scheme}://{host}")
}

struct Ctx<'a> {
    state: &'a AppState,
    headers: &'a HeaderMap,
    op: &'a Operator,
    base: &'a str,
}

fn rpc_ok(id: &Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn rpc_error(id: &Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

/// One JSON-RPC message. `None` for a notification, which gets no reply.
async fn handle(ctx: &Ctx<'_>, message: Value) -> Option<Value> {
    let id = message.get("id").cloned();
    let method = message.get("method").and_then(Value::as_str).unwrap_or_default();
    let params = message.get("params").cloned().unwrap_or(Value::Null);
    let id = id?;
    Some(match method {
        "initialize" => rpc_ok(&id, initialize(&params)),
        "ping" => rpc_ok(&id, json!({})),
        "tools/list" => rpc_ok(&id, json!({ "tools": tools() })),
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or_default();
            let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            if !TOOLS.iter().any(|t| t.name == name) {
                return Some(rpc_error(&id, -32602, &format!("there is no tool {name:?}")));
            }
            let outcome = call(ctx, name, &args).await;
            audit(ctx, name, &args, &outcome).await;
            let result = match outcome {
                Ok(v) => json!({
                    "content": [{ "type": "text", "text": pretty(&v) }],
                    "structuredContent": v,
                    "isError": false,
                }),
                Err(e) => json!({
                    "content": [{ "type": "text", "text": e.to_string() }],
                    "isError": true,
                }),
            };
            rpc_ok(&id, result)
        }
        "resources/list" => rpc_ok(&id, json!({ "resources": [] })),
        "prompts/list" => rpc_ok(&id, json!({ "prompts": [] })),
        other => rpc_error(&id, -32601, &format!("this server has no method {other:?}")),
    })
}

fn pretty(v: &Value) -> String {
    serde_json::to_string_pretty(v).unwrap_or_default()
}

const INSTRUCTIONS: &str = "\
mcpd records what AI agents do (traces, spans, logs, scores) and runs durable \
workflows whose steps execute in your own worker process. This server manages \
the projects of one mcpd account, the operator account.

A project is the tenancy boundary: everything a product sends lands in one \
project, and its keys reach only that project. Set up a new product like this:
1. overview, to see the account, its organisation and the API endpoint.
2. create_project with the product's name. Check list_projects first; reuse \
a project that already has the name.
3. create_project_key once per scope the product needs: `ingest` for the \
process that sends traces, `execute` for code that starts workflow runs, \
`worker` for the worker process that runs steps, `read` for code that reads \
results back.
4. Each key tool answers with a key id and a `pickup` command. The secret is \
NOT in the answer, on purpose. Run the pickup command in a shell and pipe its \
output straight to where the product keeps secrets (a deployment env var, a \
secret store). Never print it. It works once, within 30 minutes.
5. Give the product MCPD_ENDPOINT, MCPD_PROJECT and MCPD_API_KEY, from \
`sdk_env` in the answer.

rotate_project_key replaces the keys of one scope; use it when a secret was \
lost or leaked, or the pickup expired. delete_project erases the project's \
data for good and needs confirm set to the project id. Every call is \
audited; list_audit reads the log.";

fn initialize(params: &Value) -> Value {
    let asked = params.get("protocolVersion").and_then(Value::as_str);
    let chosen = asked.filter(|v| PROTOCOL_VERSIONS.contains(v)).unwrap_or(PROTOCOL_VERSIONS[0]);
    json!({
        "protocolVersion": chosen,
        "capabilities": { "tools": { "listChanged": false } },
        "serverInfo": { "name": "mcpd-admin", "version": env!("CARGO_PKG_VERSION") },
        "instructions": INSTRUCTIONS,
    })
}

struct Tool {
    name: &'static str,
    description: &'static str,
    schema: fn() -> Value,
    destructive: bool,
    read_only: bool,
}

fn no_args() -> Value {
    json!({ "type": "object", "properties": {}, "additionalProperties": false })
}

fn project_arg() -> Value {
    json!({
        "type": "object",
        "properties": { "project": { "type": "string", "description": "The project id, such as prj_0123456789abcdef0123." } },
        "required": ["project"],
        "additionalProperties": false,
    })
}

fn scope_prop() -> Value {
    json!({
        "type": "string",
        "enum": ["ingest", "read", "write", "admin", "execute", "worker"],
        "description": "What the key may do. ingest: send traces, logs and metrics. read: read them. write: scores, feedback, datasets. execute: start, cancel and signal workflow runs. worker: claim and finish workflow steps. admin: delete data and read the project's audit log. Default ingest.",
    })
}

const TOOLS: &[Tool] = &[
    Tool {
        name: "overview",
        description: "Who this token acts as, its organisations, how many projects each holds, the API endpoint products send to, and how to set up a new product. Call this first.",
        schema: no_args,
        destructive: false,
        read_only: true,
    },
    Tool {
        name: "list_orgs",
        description: "The organisations the operator account belongs to, with its role, member and project counts. A project always belongs to one organisation.",
        schema: no_args,
        destructive: false,
        read_only: true,
    },
    Tool {
        name: "list_projects",
        description: "Every project the operator account reaches, with its id, name, organisation, creation time and key count. Filter by org_id or by a name substring.",
        schema: || json!({
            "type": "object",
            "properties": {
                "org_id": { "type": "string", "description": "Only this organisation's projects." },
                "name": { "type": "string", "description": "Only projects whose name contains this text, ignoring case." },
            },
            "additionalProperties": false,
        }),
        destructive: false,
        read_only: true,
    },
    Tool {
        name: "get_project",
        description: "One project: its name, organisation, keys (id, scope, prefix, who made it; never the secret) and the SDK settings a product needs to send to it.",
        schema: project_arg,
        destructive: false,
        read_only: true,
    },
    Tool {
        name: "create_project",
        description: "Create a project for a new product and return its id. The id is generated; the name is a label you can change later. Refused when a project in the organisation already has that name, so a retry does not make a second one.",
        schema: || json!({
            "type": "object",
            "properties": {
                "name": { "type": "string", "description": "The product's name, 1 to 100 characters." },
                "org_id": { "type": "string", "description": "The organisation to create it in. Default: the operator account's own organisation." },
            },
            "required": ["name"],
            "additionalProperties": false,
        }),
        destructive: false,
        read_only: false,
    },
    Tool {
        name: "update_project",
        description: "Rename a project. Its id, keys and data stay as they are.",
        schema: || json!({
            "type": "object",
            "properties": {
                "project": { "type": "string", "description": "The project id." },
                "name": { "type": "string", "description": "The new name, 1 to 100 characters." },
            },
            "required": ["project", "name"],
            "additionalProperties": false,
        }),
        destructive: false,
        read_only: false,
    },
    Tool {
        name: "delete_project",
        description: "Delete a project: revoke its keys and erase all of its traces, logs, metrics and runs. This cannot be undone. Set confirm to the project id. An organisation keeps at least one project, and an account's own first project cannot be deleted.",
        schema: || json!({
            "type": "object",
            "properties": {
                "project": { "type": "string", "description": "The project id." },
                "confirm": { "type": "string", "description": "The project id again, to confirm the deletion." },
            },
            "required": ["project", "confirm"],
            "additionalProperties": false,
        }),
        destructive: true,
        read_only: false,
    },
    Tool {
        name: "create_project_key",
        description: "Mint a new key with one scope on a project. Answers with the key id, its prefix and a pickup command; the secret is never in the answer. Run the pickup command in a shell and pipe it to where the product keeps secrets. It works once, within 30 minutes.",
        schema: || json!({
            "type": "object",
            "properties": {
                "project": { "type": "string", "description": "The project id." },
                "scope": scope_prop(),
                "name": { "type": "string", "description": "A label for the key, such as `production ingest`." },
            },
            "required": ["project"],
            "additionalProperties": false,
        }),
        destructive: false,
        read_only: false,
    },
    Tool {
        name: "rotate_project_key",
        description: "Replace the operator's keys of one scope on a project: mint a new key, then revoke every older key of that scope the operator made there. Anything still using an old key stops working at once. Answers like create_project_key, with a pickup command for the new secret.",
        schema: || json!({
            "type": "object",
            "properties": {
                "project": { "type": "string", "description": "The project id." },
                "scope": scope_prop(),
                "name": { "type": "string", "description": "A label for the new key." },
            },
            "required": ["project"],
            "additionalProperties": false,
        }),
        destructive: true,
        read_only: false,
    },
    Tool {
        name: "revoke_project_key",
        description: "Revoke one key of a project by its id. Anything using it stops working at once.",
        schema: || json!({
            "type": "object",
            "properties": {
                "project": { "type": "string", "description": "The project id." },
                "key_id": { "type": "string", "description": "The key id, such as key_0123456789abcdef." },
            },
            "required": ["project", "key_id"],
            "additionalProperties": false,
        }),
        destructive: true,
        read_only: false,
    },
    Tool {
        name: "set_org_plan",
        description: "Set the plan of any organisation on this daemon by hand: an enterprise contract, or an organisation of your own. The plan holds until it is set again, whatever its Stripe subscription does. Pass plan \"subscription\" to hand it back to its subscription, which is the free plan when there is none.",
        schema: || json!({
            "type": "object",
            "properties": {
                "org_id": { "type": "string", "description": "The organisation's id, such as org_0123456789abcdef01234567." },
                "plan": { "type": "string", "enum": ["free", "pro", "scale", "enterprise", "subscription"] },
            },
            "required": ["org_id", "plan"],
            "additionalProperties": false,
        }),
        destructive: false,
        read_only: false,
    },
    Tool {
        name: "list_audit",
        description: "The newest operator calls from the audit log: when, which tool, its arguments and whether it was allowed.",
        schema: || json!({
            "type": "object",
            "properties": {
                "limit": { "type": "integer", "minimum": 1, "maximum": 500, "description": "Most rows, default 50." },
            },
            "additionalProperties": false,
        }),
        destructive: false,
        read_only: true,
    },
];

fn tools() -> Vec<Value> {
    TOOLS
        .iter()
        .map(|t| {
            json!({
                "name": t.name,
                "description": t.description,
                "inputSchema": (t.schema)(),
                "annotations": {
                    "readOnlyHint": t.read_only,
                    "destructiveHint": t.destructive,
                    "openWorldHint": false,
                },
            })
        })
        .collect()
}

fn bad(field: &str, message: impl Into<String>) -> ApiError {
    ApiError::BadParam { field: field.to_owned(), message: message.into() }
}

fn str_arg<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args.get(key).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty())
}

fn need_str<'a>(args: &'a Value, key: &str) -> ApiResult<&'a str> {
    str_arg(args, key).ok_or_else(|| bad(key, format!("`{key}` is required")))
}

fn name_arg(args: &Value) -> ApiResult<String> {
    let n = need_str(args, "name")?;
    if n.chars().count() > crate::orgs::MAX_NAME_CHARS || n.chars().any(char::is_control) {
        return Err(bad("name", "a name is 1 to 100 characters with no control characters"));
    }
    Ok(n.to_owned())
}

fn scope_arg(args: &Value) -> ApiResult<KeyScope> {
    let raw = str_arg(args, "scope").unwrap_or("ingest");
    KeyScope::from_str(raw).map_err(|()| {
        bad(
            "scope",
            format!("{raw:?} is not a scope; use ingest, read, write, admin, execute or worker"),
        )
    })
}

fn rfc3339(t: OffsetDateTime) -> String {
    t.format(&time::format_description::well_known::Rfc3339).unwrap_or_default()
}

fn key_json(k: &AccountKey) -> Value {
    json!({
        "key_id": k.id,
        "scope": k.scope.as_str(),
        "name": k.name,
        "prefix": k.prefix,
        "created_at": rfc3339(k.created_at),
        "created_by": k.created_by,
        "last_used_at": k.last_used_at.map(rfc3339),
    })
}

fn sdk_env(base: &str, project: &str) -> Value {
    json!({
        "MCPD_ENDPOINT": base,
        "MCPD_PROJECT": project,
        "MCPD_API_KEY": "the secret from a pickup; a process uses the key of the scope it needs",
    })
}

/// The organisation an operator call is recorded under: the first one the
/// account owns, which is its own unless it gave that away.
async fn home_org(op: &Operator) -> Option<String> {
    let a = Arc::clone(&op.accounts);
    let id = op.account_id.clone();
    let orgs = blocking(move || a.orgs_of(&id)).await.ok()?;
    orgs.iter()
        .find(|o| op.accounts.role_in(&op.account_id, &o.id) == Some(Role::Owner))
        .or(orgs.first())
        .map(|o| o.id.clone())
}

/// The project's organisation and the operator's role on it, or the 404 a
/// project out of reach gets. The same answer for one that does not exist, so
/// the refusal does not say which ids are real.
fn reach(op: &Operator, project: &str) -> ApiResult<(String, Role)> {
    op.accounts.role_on(&op.account_id, project).ok_or_else(|| {
        ApiError::NotFound(format!(
            "the operator account reaches no project {project:?}; list_projects shows the ones it does"
        ))
    })
}

async fn audit(ctx: &Ctx<'_>, tool: &str, args: &Value, outcome: &ApiResult<Value>) {
    let org = home_org(ctx.op).await.unwrap_or_default();
    let mut text = args.to_string();
    if text.chars().count() > MAX_AUDIT_ARGS {
        text = text.chars().take(MAX_AUDIT_ARGS).collect();
    }
    let decision: ApiResult<()> = match outcome {
        Ok(_) => Ok(()),
        Err(e) => Err(ApiError::BadRequest(e.to_string())),
    };
    let _ = audited_as(
        ctx.state,
        ctx.headers,
        None,
        decision,
        &format!("operator_{tool}"),
        &org,
        Some(&text),
        &ctx.op.email,
    )
    .await;
}

async fn call(ctx: &Ctx<'_>, name: &str, args: &Value) -> ApiResult<Value> {
    if !args.is_object() {
        return Err(ApiError::BadRequest("arguments must be a JSON object".to_owned()));
    }
    match name {
        "overview" => overview(ctx).await,
        "list_orgs" => list_orgs(ctx).await,
        "list_projects" => list_projects(ctx, args).await,
        "get_project" => get_project(ctx, args).await,
        "create_project" => create_project(ctx, args).await,
        "update_project" => update_project(ctx, args).await,
        "delete_project" => delete_project(ctx, args).await,
        "create_project_key" => mint(ctx, args, false).await,
        "rotate_project_key" => mint(ctx, args, true).await,
        "revoke_project_key" => revoke(ctx, args).await,
        "set_org_plan" => set_org_plan(ctx, args).await,
        "list_audit" => list_audit(ctx, args).await,
        other => Err(ApiError::NotFound(format!("there is no tool {other:?}"))),
    }
}

async fn orgs_json(ctx: &Ctx<'_>) -> ApiResult<Vec<Value>> {
    let a = Arc::clone(&ctx.op.accounts);
    let id = ctx.op.account_id.clone();
    let orgs = blocking(move || a.orgs_of(&id)).await?;
    Ok(orgs
        .into_iter()
        .map(|o| {
            let role = ctx.op.accounts.role_in(&ctx.op.account_id, &o.id);
            json!({
                "org_id": o.id,
                "name": o.name,
                "role": role.map(|r| r.as_str()),
                "members": o.members,
                "projects": o.projects,
            })
        })
        .collect())
}

async fn overview(ctx: &Ctx<'_>) -> ApiResult<Value> {
    let a = Arc::clone(&ctx.op.accounts);
    let id = ctx.op.account_id.clone();
    let keys = blocking(move || a.list_keys(&id)).await?.len();
    Ok(json!({
        "account": { "account_id": ctx.op.account_id, "email": ctx.op.email },
        "default_org": home_org(ctx.op).await,
        "orgs": orgs_json(ctx).await?,
        "keys_held": keys,
        "keys_limit": accounts::MAX_KEYS_PER_ACCOUNT,
        "api_endpoint": ctx.base,
        "pickup": format!("curl -sf -H \"Authorization: Bearer $MCPD_ADMIN_TOKEN\" {}/v1/admin/keys/<key_id>/secret", ctx.base),
        "sdk_env": sdk_env(ctx.base, "<project id>"),
        "next": "create_project, then create_project_key for each scope the product needs, then run each pickup into the product's secret store.",
    }))
}

async fn list_orgs(ctx: &Ctx<'_>) -> ApiResult<Value> {
    Ok(json!({ "orgs": orgs_json(ctx).await? }))
}

async fn set_org_plan(ctx: &Ctx<'_>, args: &Value) -> ApiResult<Value> {
    let billing = ctx.state.billing.as_ref().ok_or_else(|| {
        ApiError::NotFound("this daemon sells no plans, so there is none to set".to_owned())
    })?;
    let org = need_str(args, "org_id")?.to_owned();
    let plan = match need_str(args, "plan")? {
        "subscription" => None,
        p => Some(mcpd_core::PlanId::from_str(p).map_err(|()| {
            bad("plan", format!("{p:?} is not free, pro, scale, enterprise or subscription"))
        })?),
    };
    let (a, o) = (Arc::clone(&ctx.op.accounts), org.clone());
    if !blocking(move || a.grant_plan(&o, plan)).await? {
        return Err(ApiError::NotFound(format!("there is no organisation {org:?}")));
    }
    billing.sync();
    let (a, o) = (Arc::clone(&ctx.op.accounts), org.clone());
    let now_on = blocking(move || a.billing(&o)).await?;
    Ok(json!({ "org_id": org, "plan": now_on.plan().id.as_str(), "granted": now_on.granted }))
}

/// Every project the operator reaches, with its organisation.
async fn all_projects(ctx: &Ctx<'_>) -> ApiResult<Vec<(String, mcpd_core::OrgProject)>> {
    let a = Arc::clone(&ctx.op.accounts);
    let id = ctx.op.account_id.clone();
    let rows = blocking(move || {
        let mut out = Vec::new();
        for org in a.orgs_of(&id)? {
            for p in a.org_projects(&org.id)? {
                out.push((org.id.clone(), p));
            }
        }
        Ok(out)
    })
    .await?;
    Ok(rows
        .into_iter()
        .filter(|(_, p)| ctx.op.accounts.role_on(&ctx.op.account_id, &p.project).is_some())
        .collect())
}

async fn keys_of(ctx: &Ctx<'_>, org: &str, project: &str) -> ApiResult<Vec<AccountKey>> {
    let a = Arc::clone(&ctx.op.accounts);
    let org = org.to_owned();
    let project = project.to_owned();
    Ok(blocking(move || a.org_keys(&org))
        .await?
        .into_iter()
        .filter(|k| k.project == project)
        .collect())
}

async fn list_projects(ctx: &Ctx<'_>, args: &Value) -> ApiResult<Value> {
    let org_filter = str_arg(args, "org_id");
    let name_filter = str_arg(args, "name").map(str::to_lowercase);
    let mut out = Vec::new();
    for (org, p) in all_projects(ctx).await? {
        if org_filter.is_some_and(|o| o != org) {
            continue;
        }
        let label = p.label.clone().unwrap_or_default();
        if name_filter.as_deref().is_some_and(|n| !label.to_lowercase().contains(n)) {
            continue;
        }
        let keys = keys_of(ctx, &org, &p.project).await?.len();
        out.push(json!({
            "project": p.project,
            "name": p.label,
            "org_id": org,
            "created_at": rfc3339(p.created_at),
            "keys": keys,
        }));
    }
    Ok(json!({ "projects": out }))
}

async fn get_project(ctx: &Ctx<'_>, args: &Value) -> ApiResult<Value> {
    let project = need_str(args, "project")?;
    let (org, role) = reach(ctx.op, project)?;
    let a = Arc::clone(&ctx.op.accounts);
    let o = org.clone();
    let row = blocking(move || a.org_projects(&o))
        .await?
        .into_iter()
        .find(|p| p.project == project)
        .ok_or_else(|| ApiError::NotFound(format!("the project {project:?} is gone")))?;
    let keys: Vec<Value> = keys_of(ctx, &org, project)
        .await?
        .iter()
        .map(|k| {
            let mut v = key_json(k);
            v["pickup_waiting"] = json!(ctx.state.operator_pickups.waiting(&k.id));
            v
        })
        .collect();
    Ok(json!({
        "project": row.project,
        "name": row.label,
        "org_id": org,
        "role": role.as_str(),
        "created_at": rfc3339(row.created_at),
        "keys": keys,
        "sdk_env": sdk_env(ctx.base, project),
    }))
}

async fn create_project(ctx: &Ctx<'_>, args: &Value) -> ApiResult<Value> {
    let name = name_arg(args)?;
    let org = match str_arg(args, "org_id") {
        Some(o) => o.to_owned(),
        None => home_org(ctx.op).await.ok_or_else(|| {
            ApiError::Conflict("the operator account belongs to no organisation".to_owned())
        })?,
    };
    let role = ctx.op.accounts.role_in(&ctx.op.account_id, &org).ok_or_else(|| {
        ApiError::NotFound(format!("the operator account belongs to no organisation {org:?}"))
    })?;
    if !role.manages() {
        return Err(ApiError::Forbidden(format!(
            "the operator account is a {} in {org:?}; creating a project needs admin or owner",
            role.as_str()
        )));
    }
    let a = Arc::clone(&ctx.op.accounts);
    let o = org.clone();
    let existing = blocking(move || a.org_projects(&o)).await?;
    if let Some(p) = existing
        .iter()
        .find(|p| p.label.as_deref().is_some_and(|l| l.trim().eq_ignore_ascii_case(name.trim())))
    {
        return Err(ApiError::Conflict(format!(
            "the organisation already has a project named {name:?}: {}. Use it, or pick another name",
            p.project
        )));
    }
    let a = Arc::clone(&ctx.op.accounts);
    let (o, n) = (org.clone(), name.clone());
    let made = blocking(move || a.create_project(&o, Some(&n))).await?.ok_or_else(|| {
        ApiError::Conflict(format!(
            "an organisation owns at most {} projects; delete one first",
            accounts::org_store::MAX_PROJECTS_PER_ORG
        ))
    })?;
    crate::orgs::sync_quotas(ctx.state);
    Ok(json!({
        "project": made.project,
        "name": made.label,
        "org_id": org,
        "created_at": rfc3339(made.created_at),
        "sdk_env": sdk_env(ctx.base, &made.project),
        "next": "create_project_key for each scope the product needs.",
    }))
}

async fn update_project(ctx: &Ctx<'_>, args: &Value) -> ApiResult<Value> {
    let project = need_str(args, "project")?.to_owned();
    let name = name_arg(args)?;
    let (org, role) = reach(ctx.op, &project)?;
    if !role.manages() {
        return Err(ApiError::Forbidden("renaming a project needs admin or owner".to_owned()));
    }
    let a = Arc::clone(&ctx.op.accounts);
    let (o, p, n) = (org.clone(), project.clone(), name.clone());
    if !blocking(move || a.set_project_label(&o, &p, Some(&n))).await? {
        return Err(ApiError::NotFound(format!("the project {project:?} is gone")));
    }
    Ok(json!({ "project": project, "name": name, "org_id": org }))
}

async fn delete_project(ctx: &Ctx<'_>, args: &Value) -> ApiResult<Value> {
    let project = need_str(args, "project")?.to_owned();
    if str_arg(args, "confirm") != Some(project.as_str()) {
        return Err(bad(
            "confirm",
            format!("set confirm to {project:?} to delete it; this erases its data for good"),
        ));
    }
    let (org, role) = reach(ctx.op, &project)?;
    if !role.manages() {
        return Err(ApiError::Forbidden("deleting a project needs admin or owner".to_owned()));
    }
    let a = Arc::clone(&ctx.op.accounts);
    let (o, p) = (org.clone(), project.clone());
    if let Some(why) = blocking(move || a.project_delete_blocker(&o, &p)).await? {
        return Err(ApiError::Conflict(why));
    }
    let keys = keys_of(ctx, &org, &project).await?;
    let a = Arc::clone(&ctx.op.accounts);
    let (o, p) = (org.clone(), project.clone());
    if !blocking(move || a.delete_project(&o, &p)).await? {
        return Err(ApiError::NotFound(format!("the project {project:?} is gone")));
    }
    for k in &keys {
        ctx.state.operator_pickups.drop_key(&k.id);
    }
    crate::orgs::erase_project(ctx.state, &project).await;
    crate::orgs::sync_quotas(ctx.state);
    Ok(json!({ "deleted": project, "keys_revoked": keys.len() }))
}

async fn mint(ctx: &Ctx<'_>, args: &Value, rotate: bool) -> ApiResult<Value> {
    let project = need_str(args, "project")?.to_owned();
    let scope = scope_arg(args)?;
    let name = str_arg(args, "name").map(str::to_owned);
    if name.as_deref().is_some_and(|n| n.chars().count() > accounts::MAX_KEY_NAME_CHARS) {
        return Err(bad("name", "a key name is at most 100 characters"));
    }
    let (org, role) = reach(ctx.op, &project)?;
    let held = accounts::scope_from_wire(scope);
    if !role.permits(held) {
        return Err(ApiError::Forbidden(format!(
            "the operator account's role on {project:?} does not allow the {} scope",
            scope.as_str()
        )));
    }
    let old: Vec<String> = if rotate {
        let a = Arc::clone(&ctx.op.accounts);
        let id = ctx.op.account_id.clone();
        blocking(move || a.list_keys(&id))
            .await?
            .into_iter()
            .filter(|k| k.project == project && k.scope == scope)
            .map(|k| k.id)
            .collect()
    } else {
        Vec::new()
    };
    // Minted before the old keys go, so a refusal here (the account is at its
    // key limit) leaves the product with the keys it had rather than none.
    let a = Arc::clone(&ctx.op.accounts);
    let (id, p) = (ctx.op.account_id.clone(), project.clone());
    let created =
        blocking(move || a.create_key(&id, &p, held, name, None)).await?.ok_or_else(|| {
            ApiError::Conflict(format!(
                "the operator account already holds {} keys; revoke one first",
                accounts::MAX_KEYS_PER_ACCOUNT
            ))
        })?;
    let mut revoked = Vec::new();
    for key_id in old {
        let a = Arc::clone(&ctx.op.accounts);
        let (acct, k) = (ctx.op.account_id.clone(), key_id.clone());
        if blocking(move || a.revoke_key(&acct, &k)).await? {
            ctx.state.operator_pickups.drop_key(&key_id);
            revoked.push(key_id);
        }
    }
    let key = created.key;
    ctx.state.operator_pickups.put(&key.id, created.secret);
    let url = format!("{}/v1/admin/keys/{}/secret", ctx.base, key.id);
    Ok(json!({
        "key": key_json(&key),
        "project": project,
        "org_id": org,
        "revoked": revoked,
        "pickup": {
            "url": url,
            "expires_in_seconds": PICKUP_TTL.as_secs(),
            "command": format!("curl -sf -H \"Authorization: Bearer $MCPD_ADMIN_TOKEN\" {url}"),
            "note": "Prints the secret with no newline, once. Pipe it to its destination; never print it.",
        },
        "sdk_env": sdk_env(ctx.base, &project),
    }))
}

async fn revoke(ctx: &Ctx<'_>, args: &Value) -> ApiResult<Value> {
    let project = need_str(args, "project")?.to_owned();
    let key_id = need_str(args, "key_id")?.to_owned();
    let (org, role) = reach(ctx.op, &project)?;
    if !keys_of(ctx, &org, &project).await?.iter().any(|k| k.id == key_id) {
        return Err(ApiError::NotFound(format!("the project {project:?} holds no key {key_id:?}")));
    }
    let a = Arc::clone(&ctx.op.accounts);
    let (acct, k) = (ctx.op.account_id.clone(), key_id.clone());
    // The operator's own key goes by the account match; another member's key
    // needs the role that manages the organisation's keys.
    let mut done = blocking(move || a.revoke_key(&acct, &k)).await?;
    if !done {
        if !role.manages() {
            return Err(ApiError::Forbidden(
                "revoking another member's key needs admin or owner".to_owned(),
            ));
        }
        let a = Arc::clone(&ctx.op.accounts);
        let (o, k) = (org.clone(), key_id.clone());
        done = blocking(move || a.revoke_org_key(&o, &k)).await?;
    }
    if !done {
        return Err(ApiError::NotFound(format!("the project {project:?} holds no key {key_id:?}")));
    }
    ctx.state.operator_pickups.drop_key(&key_id);
    Ok(json!({ "revoked": key_id, "project": project }))
}

async fn list_audit(ctx: &Ctx<'_>, args: &Value) -> ApiResult<Value> {
    let limit = match args.get("limit") {
        None | Some(Value::Null) => 50,
        Some(v) => v
            .as_u64()
            .filter(|n| (1..=500).contains(n))
            .ok_or_else(|| bad("limit", "limit is a whole number from 1 to 500"))?,
    };
    let Some(org) = home_org(ctx.op).await else {
        return Ok(json!({ "events": [] }));
    };
    let q = mcpd_store::AuditQuery { project: org, action: None, from: None, to: None, limit: 500 };
    let rows = ctx.state.store.list_audit(&q).await?;
    let events: Vec<Value> = rows
        .into_iter()
        .filter(|e| e.action.starts_with("operator_"))
        .take(usize::try_from(limit).unwrap_or(50))
        .map(|e| {
            json!({
                "at": rfc3339(e.timestamp),
                "action": e.action,
                "arguments": e.resource,
                "result": e.result.as_str(),
                "token": e.principal,
            })
        })
        .collect();
    Ok(json!({ "events": events }))
}
