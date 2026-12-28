//! The part of the Model Context Protocol every server here shares.
//!
//! JSON-RPC 2.0, four methods and version negotiation, over whatever carries
//! the messages: lines on stdio, or a POST. Written by hand for the same
//! reason the OTLP decoder is: the surface is this file, and the product is
//! one binary with nothing to install.

use serde_json::{json, Value};

/// Protocol revisions spoken here, newest first.
///
/// A client that asks for one of these gets that one back. A client that asks
/// for anything else gets the newest, which is what the specification says to
/// do: the client then decides whether it can live with the answer.
pub const PROTOCOL_VERSIONS: [&str; 3] = ["2025-06-18", "2025-03-26", "2024-11-05"];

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
}

impl RpcError {
    /// Build one.
    #[must_use]
    pub fn new(code: i64, message: impl Into<String>) -> Self {
        Self { code, message: message.into() }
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
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": e.code, "message": e.message } })
}

/// Answer a message, or a batch of them. `None` when there is nothing to
/// answer, because everything in it was a notification.
///
/// JSON-RPC forbids a reply to a notification, and a client sends
/// `notifications/initialized` in every session, so getting this wrong puts a
/// spurious reply before the first real call.
pub async fn answer<T: Toolbox + ?Sized>(tools: &T, raw: &[u8]) -> Option<Value> {
    let message: Value = match serde_json::from_slice(raw) {
        Ok(v) => v,
        Err(e) => {
            let error = RpcError::new(-32700, format!("the message is not JSON: {e}"));
            return Some(err_reply(&Value::Null, &error));
        }
    };
    let Value::Array(batch) = message else { return one(tools, &message).await };
    if batch.is_empty() {
        return Some(err_reply(&Value::Null, &RpcError::new(-32600, "the batch is empty")));
    }
    let mut replies = Vec::new();
    for m in &batch {
        replies.extend(one(tools, m).await);
    }
    (!replies.is_empty()).then_some(Value::Array(replies))
}

async fn one<T: Toolbox + ?Sized>(tools: &T, message: &Value) -> Option<Value> {
    let Some(object) = message.as_object() else {
        let error = RpcError::new(-32600, "a JSON-RPC request must be an object");
        return Some(err_reply(&Value::Null, &error));
    };
    // An absent id means a notification. A null id is a request with a null
    // id, which is legal, so the two are not the same thing.
    let id = object.get("id")?;
    let result = match object.get("method").and_then(Value::as_str) {
        None => Err(RpcError::new(-32600, "the request has no `method` string")),
        Some(method) => dispatch(tools, method, object.get("params").unwrap_or(&Value::Null)).await,
    };
    Some(match result {
        Ok(value) => ok_reply(id, value),
        Err(e) => err_reply(id, &e),
    })
}

async fn dispatch<T: Toolbox + ?Sized>(
    tools: &T,
    method: &str,
    params: &Value,
) -> Result<Value, RpcError> {
    match method {
        "initialize" => Ok(initialize(tools, params)),
        "ping" => Ok(json!({})),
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
                "{other:?} is not a method this server has; it serves initialize, ping, \
                 tools/list and tools/call"
            ),
        )),
    }
}

fn initialize<T: Toolbox + ?Sized>(tools: &T, params: &Value) -> Value {
    let asked = params.get("protocolVersion").and_then(Value::as_str);
    let chosen = asked.filter(|v| PROTOCOL_VERSIONS.contains(v)).unwrap_or(PROTOCOL_VERSIONS[0]);
    json!({
        "protocolVersion": chosen,
        "capabilities": { "tools": { "listChanged": false } },
        "serverInfo": { "name": tools.name(), "version": mcpd_core::VERSION },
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
        answer(&Echo, raw.as_bytes()).await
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
        for v in PROTOCOL_VERSIONS {
            assert_eq!(initialize(&Echo, &json!({ "protocolVersion": v }))["protocolVersion"], v);
        }
        // Anything else, a version nobody has heard of included, is answered
        // with the newest one spoken here. The client then decides.
        for asked in [json!({ "protocolVersion": "1999-01-01" }), json!({})] {
            assert_eq!(initialize(&Echo, &asked)["protocolVersion"], PROTOCOL_VERSIONS[0]);
        }
    }
}
