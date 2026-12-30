//! The part of the Model Context Protocol every server here shares.
//!
//! JSON-RPC 2.0, five methods and version negotiation, over whatever carries
//! the messages: lines on stdio, or a POST. Written by hand for the same
//! reason the OTLP decoder is: the surface is this file, and the product is
//! one binary with nothing to install.
//!
//! Two generations of the protocol arrive at the same door. From
//! [`STATELESS_VERSION`] on, each request carries its version in `_meta` and
//! there is no handshake. Before it, a client opens with `initialize`. A
//! request is answered by the rules of the generation it speaks, and nothing
//! is kept between two requests in either.

use axum::http::{HeaderMap, StatusCode};
use base64::Engine as _;
use serde_json::{json, Value};

/// The first revision without a handshake.
pub const STATELESS_VERSION: &str = "2026-07-28";

/// The revisions that open with `initialize`, newest first.
///
/// A client that asks for one of these gets that one back. A client that asks
/// for anything else gets the newest, which is what the specification says to
/// do: the client then decides whether it can live with the answer.
pub const HANDSHAKE_VERSIONS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

const VERSION_KEY: &str = "io.modelcontextprotocol/protocolVersion";
const CAPABILITIES_KEY: &str = "io.modelcontextprotocol/clientCapabilities";
const SERVER_KEY: &str = "io.modelcontextprotocol/serverInfo";

const HEADER_MISMATCH: i64 = -32020;
const UNSUPPORTED_VERSION: i64 = -32022;

/// How long a client may keep the tool list. It changes only with a release.
const LIST_TTL_MS: u64 = 3_600_000;

fn supported_versions() -> Vec<&'static str> {
    std::iter::once(STATELESS_VERSION).chain(HANDSHAKE_VERSIONS).collect()
}

/// A JSON-RPC failure: the request could not be dispatched at all.
///
/// Distinct from a tool that ran and failed, which is a successful response
/// carrying `isError`. Collapsing the two would hide a daemon outage from the
/// model behind a transport error only the host ever sees.
#[derive(Debug)]
pub struct RpcError {
    /// The JSON-RPC code.
    pub code: i64,
    /// What went wrong.
    pub message: String,
    /// What a client can act on, such as the versions this server speaks.
    pub data: Option<Value>,
}

impl RpcError {
    /// Build one.
    #[must_use]
    pub fn new(code: i64, message: impl Into<String>) -> Self {
        Self { code, message: message.into(), data: None }
    }
}

/// What a tool that ran has to say.
#[derive(Debug)]
pub struct Answer {
    /// The text a model reads.
    pub text: String,
    /// The same as data, for a client that reads it.
    pub data: Option<Value>,
}

/// A set of tools and how to introduce them.
#[async_trait::async_trait]
pub trait Toolbox: Sync {
    /// The server's name.
    fn name(&self) -> &'static str;
    /// What a model should know before it calls anything.
    fn instructions(&self) -> &'static str;
    /// The tools, as `tools/list` returns them.
    fn tools(&self) -> Vec<Value>;
    /// Run one. The outer error is a call that could not be dispatched, the
    /// inner one a tool that ran and failed.
    async fn call(&self, name: &str, args: &Value) -> Result<Result<Answer, String>, RpcError>;
}

fn ok_reply(id: &Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn err_reply(id: &Value, e: &RpcError) -> Value {
    let mut error = json!({ "code": e.code, "message": e.message });
    if let Some(data) = &e.data {
        error["data"] = data.clone();
    }
    json!({ "jsonrpc": "2.0", "id": id, "error": error })
}

/// Answer a message, or a batch of them. `None` when there is nothing to
/// answer, because everything in it was a notification.
///
/// JSON-RPC forbids a reply to a notification, and a client sends
/// `notifications/initialized` in every session, so getting this wrong puts a
/// spurious reply before the first real call.
///
/// `headers` are those of the POST that carried it, or `None` on stdio. The
/// status is the one the POST answers with; stdio has no use for it.
pub async fn answer<T: Toolbox + ?Sized>(
    tools: &T,
    raw: &[u8],
    headers: Option<&HeaderMap>,
) -> Option<(StatusCode, Value)> {
    let message: Value = match serde_json::from_slice(raw) {
        Ok(v) => v,
        Err(e) => {
            let error = RpcError::new(-32700, format!("the message is not JSON: {e}"));
            return Some((StatusCode::OK, err_reply(&Value::Null, &error)));
        }
    };
    let Value::Array(batch) = message else { return one(tools, &message, headers).await };
    if batch.is_empty() {
        let error = RpcError::new(-32600, "the batch is empty");
        return Some((StatusCode::OK, err_reply(&Value::Null, &error)));
    }
    let mut replies = Vec::new();
    for m in &batch {
        replies.extend(one(tools, m, headers).await.map(|(_, reply)| reply));
    }
    (!replies.is_empty()).then_some((StatusCode::OK, Value::Array(replies)))
}

async fn one<T: Toolbox + ?Sized>(
    tools: &T,
    message: &Value,
    headers: Option<&HeaderMap>,
) -> Option<(StatusCode, Value)> {
    let Some(object) = message.as_object() else {
        let error = RpcError::new(-32600, "a JSON-RPC request must be an object");
        return Some((StatusCode::OK, err_reply(&Value::Null, &error)));
    };
    // An absent id means a notification. A null id is a request with a null
    // id, which is legal, so the two are not the same thing.
    let id = object.get("id")?;
    let Some(method) = object.get("method").and_then(Value::as_str) else {
        let error = RpcError::new(-32600, "the request has no `method` string");
        return Some((StatusCode::OK, err_reply(id, &error)));
    };
    let params = object.get("params").unwrap_or(&Value::Null);
    let stateless = params["_meta"].get(VERSION_KEY).is_some()
        || headers
            .and_then(|h| header(h, "MCP-Protocol-Version"))
            .is_some_and(|v| v == STATELESS_VERSION);
    if stateless {
        if let Err(e) = check_stateless(method, params, headers) {
            return Some((StatusCode::BAD_REQUEST, err_reply(id, &e)));
        }
    }
    Some(match dispatch(tools, method, params, stateless).await {
        Ok(mut value) => {
            if stateless {
                value["resultType"] = json!("complete");
                value["_meta"] = json!({ SERVER_KEY: server_info(tools) });
            }
            (StatusCode::OK, ok_reply(id, value))
        }
        // The stateless protocol asks for a 404 here. An older client reads a
        // 404 as a server that is gone.
        Err(e) if stateless && e.code == -32601 => (StatusCode::NOT_FOUND, err_reply(id, &e)),
        Err(e) => (StatusCode::OK, err_reply(id, &e)),
    })
}

/// A header's value, decoded when it has the form `=?base64?...?=`.
fn header(headers: &HeaderMap, name: &str) -> Option<String> {
    let value = headers.get(name)?.to_str().ok()?;
    let Some(encoded) = value.strip_prefix("=?base64?").and_then(|v| v.strip_suffix("?=")) else {
        return Some(value.to_owned());
    };
    String::from_utf8(base64::engine::general_purpose::STANDARD.decode(encoded).ok()?).ok()
}

/// Check a request of the stateless protocol: `_meta` is complete, the version
/// is one spoken here, and over HTTP the headers repeat the body.
fn check_stateless(
    method: &str,
    params: &Value,
    headers: Option<&HeaderMap>,
) -> Result<(), RpcError> {
    let meta = &params["_meta"];
    let version = meta[VERSION_KEY]
        .as_str()
        .ok_or_else(|| RpcError::new(-32602, format!("params._meta needs {VERSION_KEY:?}")))?;
    if !supported_versions().contains(&version) {
        let mut e = RpcError::new(UNSUPPORTED_VERSION, "Unsupported protocol version");
        e.data = Some(json!({ "supported": supported_versions(), "requested": version }));
        return Err(e);
    }
    if version != STATELESS_VERSION {
        return Ok(());
    }
    if !meta[CAPABILITIES_KEY].is_object() {
        return Err(RpcError::new(
            -32602,
            format!("params._meta needs {CAPABILITIES_KEY:?}, an object that may be empty"),
        ));
    }
    let Some(headers) = headers else { return Ok(()) };
    let tool = (method == "tools/call").then(|| params["name"].as_str().unwrap_or_default());
    for (name, body) in
        [("MCP-Protocol-Version", Some(version)), ("Mcp-Method", Some(method)), ("Mcp-Name", tool)]
    {
        if body.is_some() && header(headers, name).as_deref() != body {
            return Err(RpcError::new(
                HEADER_MISMATCH,
                format!("the {name} header is missing or does not match the body"),
            ));
        }
    }
    Ok(())
}

async fn dispatch<T: Toolbox + ?Sized>(
    tools: &T,
    method: &str,
    params: &Value,
    stateless: bool,
) -> Result<Value, RpcError> {
    match method {
        "initialize" => Ok(initialize(tools, params)),
        "server/discover" => Ok(json!({
            "supportedVersions": supported_versions(),
            "capabilities": { "tools": {} },
            "instructions": tools.instructions(),
            "ttlMs": LIST_TTL_MS,
            "cacheScope": "public",
        })),
        "ping" => Ok(json!({})),
        "tools/list" if stateless => Ok(json!({
            "tools": tools.tools(),
            "ttlMs": LIST_TTL_MS,
            "cacheScope": "public",
        })),
        "tools/list" => Ok(json!({ "tools": tools.tools() })),
        "tools/call" => {
            let name = params
                .get("name")
                .and_then(Value::as_str)
                .ok_or_else(|| RpcError::new(-32602, "tools/call needs a `name`"))?;
            let none = json!({});
            let args = params.get("arguments").filter(|a| !a.is_null()).unwrap_or(&none);
            if !args.is_object() {
                return Err(RpcError::new(-32602, "`arguments` must be an object"));
            }
            Ok(match tools.call(name, args).await? {
                Ok(a) => {
                    let mut out = json!({
                        "content": [{ "type": "text", "text": a.text }],
                        "isError": false,
                    });
                    if let Some(data) = a.data {
                        out["structuredContent"] = data;
                    }
                    out
                }
                // The model reads the reason and can act on it.
                Err(text) => {
                    json!({ "content": [{ "type": "text", "text": text }], "isError": true })
                }
            })
        }
        // Not offered, and asked for by clients that do not read the
        // capabilities first. An empty list is what they can work with.
        "resources/list" => Ok(json!({ "resources": [] })),
        "prompts/list" => Ok(json!({ "prompts": [] })),
        other => Err(RpcError::new(
            -32601,
            format!(
                "{other:?} is not a method this server has; it serves initialize, \
                 server/discover, ping, tools/list and tools/call"
            ),
        )),
    }
}

fn server_info<T: Toolbox + ?Sized>(tools: &T) -> Value {
    json!({
        "name": tools.name(),
        "version": mcpd_core::VERSION,
        "websiteUrl": "https://mcpd.sh",
    })
}

fn initialize<T: Toolbox + ?Sized>(tools: &T, params: &Value) -> Value {
    let asked = params.get("protocolVersion").and_then(Value::as_str);
    let chosen = asked.filter(|v| HANDSHAKE_VERSIONS.contains(v)).unwrap_or(HANDSHAKE_VERSIONS[0]);
    json!({
        "protocolVersion": chosen,
        "capabilities": { "tools": { "listChanged": false } },
        "serverInfo": server_info(tools),
        "instructions": tools.instructions(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Echo;

    #[async_trait::async_trait]
    impl Toolbox for Echo {
        fn name(&self) -> &'static str {
            "echo"
        }
        fn instructions(&self) -> &'static str {
            "Say it back."
        }
        fn tools(&self) -> Vec<Value> {
            vec![json!({ "name": "echo" })]
        }
        async fn call(&self, name: &str, args: &Value) -> Result<Result<Answer, String>, RpcError> {
            match name {
                "echo" => Ok(Ok(Answer { text: args.to_string(), data: None })),
                "fail" => Ok(Err("it failed".to_owned())),
                _ => Err(RpcError::new(-32602, "no such tool")),
            }
        }
    }

    async fn ask(raw: &str) -> Option<Value> {
        answer(&Echo, raw.as_bytes(), None).await.map(|(_, reply)| reply)
    }

    /// One stateless request over HTTP, with the headers its body asks for
    /// unless `headers` replaces one.
    async fn post(
        method: &str,
        mut params: Value,
        headers: &[(&'static str, &str)],
    ) -> (StatusCode, Value) {
        if params["_meta"].is_null() {
            params["_meta"] = json!({ VERSION_KEY: STATELESS_VERSION, CAPABILITIES_KEY: {} });
        }
        let mut sent = HeaderMap::new();
        sent.insert("mcp-protocol-version", STATELESS_VERSION.parse().unwrap());
        sent.insert("mcp-method", method.parse().unwrap());
        if let Some(name) = params["name"].as_str() {
            sent.insert("mcp-name", name.parse().unwrap());
        }
        for (name, value) in headers {
            sent.insert(*name, value.parse().unwrap());
        }
        let body = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
        answer(&Echo, body.to_string().as_bytes(), Some(&sent)).await.unwrap()
    }

    #[tokio::test]
    async fn a_stateless_request_needs_no_handshake() {
        let (status, r) = post("server/discover", json!({}), &[]).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(r["result"]["supportedVersions"][0], STATELESS_VERSION);
        assert_eq!(r["result"]["resultType"], "complete");
        assert_eq!(r["result"]["_meta"][SERVER_KEY]["name"], "echo");

        let (_, r) = post("tools/list", json!({}), &[]).await;
        assert_eq!(r["result"]["tools"][0]["name"], "echo");
        assert_eq!(r["result"]["ttlMs"], LIST_TTL_MS);

        // The name may arrive encoded: `echo` in Base64.
        let call = json!({ "name": "echo", "arguments": { "a": 1 } });
        for headers in [&[][..], &[("mcp-name", "=?base64?ZWNobw==?=")][..]] {
            let (status, r) = post("tools/call", call.clone(), headers).await;
            assert_eq!(status, StatusCode::OK, "{r}");
            assert_eq!(r["result"]["content"][0]["text"], r#"{"a":1}"#);
        }
    }

    #[tokio::test]
    async fn a_stateless_request_that_is_wrong_says_how() {
        let call = json!({ "name": "echo" });
        for (method, params, headers, status, code) in [
            ("tools/call", call.clone(), &[("mcp-name", "fail")][..], 400, HEADER_MISMATCH),
            ("ping", json!({}), &[("mcp-method", "tools/list")][..], 400, HEADER_MISMATCH),
            ("ping", json!({ "_meta": {} }), &[][..], 400, -32602),
            ("ping", json!({ "_meta": { VERSION_KEY: STATELESS_VERSION } }), &[][..], 400, -32602),
            ("nope", json!({}), &[][..], 404, -32601),
        ] {
            let (got, r) = post(method, params, headers).await;
            assert_eq!((got.as_u16(), r["error"]["code"].as_i64()), (status, Some(code)), "{r}");
        }
        let unknown = json!({ "_meta": { VERSION_KEY: "2031-01-01", CAPABILITIES_KEY: {} } });
        let (status, r) = post("ping", unknown, &[]).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(r["error"]["code"], UNSUPPORTED_VERSION);
        assert_eq!(r["error"]["data"]["supported"][0], STATELESS_VERSION);
    }

    #[tokio::test]
    async fn a_notification_is_never_answered() {
        assert!(ask(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#).await.is_none());
        let batch = r#"[{"jsonrpc":"2.0","method":"a"},{"jsonrpc":"2.0","id":1,"method":"ping"}]"#;
        assert_eq!(ask(batch).await.unwrap().as_array().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn protocol_mistakes_come_back_as_json_rpc_errors() {
        for (raw, code) in [
            ("not json", -32700),
            (r#"{"jsonrpc":"2.0","id":1}"#, -32600),
            ("[]", -32600),
            ("7", -32600),
            (r#"{"jsonrpc":"2.0","id":1,"method":"nope"}"#, -32601),
            (r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"no"}}"#, -32602),
            (
                r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"echo","arguments":[]}}"#,
                -32602,
            ),
        ] {
            assert_eq!(ask(raw).await.unwrap()["error"]["code"], code, "{raw}");
        }
        assert_eq!(ask(r#"{"jsonrpc":"2.0","id":"a","method":"ping"}"#).await.unwrap()["id"], "a");
    }

    #[tokio::test]
    async fn a_tool_that_failed_is_an_answer_the_model_can_read() {
        let raw = r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"fail"}}"#;
        let r = ask(raw).await.unwrap();
        assert_eq!(r["result"]["isError"], true);
        assert_eq!(r["result"]["content"][0]["text"], "it failed");
    }

    #[test]
    fn the_negotiated_version_is_the_one_asked_for_when_supported() {
        for v in HANDSHAKE_VERSIONS {
            assert_eq!(initialize(&Echo, &json!({ "protocolVersion": v }))["protocolVersion"], v);
        }
        // Anything else, a version nobody has heard of included, is answered
        // with the newest one that has a handshake. The client then decides.
        for asked in [json!({ "protocolVersion": "1999-01-01" }), json!({})] {
            assert_eq!(initialize(&Echo, &asked)["protocolVersion"], HANDSHAKE_VERSIONS[0]);
        }
    }
}
