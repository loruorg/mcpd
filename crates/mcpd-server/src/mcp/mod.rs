//! The MCP server a project's agents read their own data through.
//!
//! One set of tools, served two ways: `POST /mcp` on the daemon, and
//! `mcpd mcp` over stdio, which is a client of a deployed daemon. Both answer
//! from the HTTP API. Going through it means a tool obeys the same key
//! scopes, project grants and audit log as every other reader: what a key
//! reaches is decided once, in the handlers, and a tool that read the store
//! itself would be a hole straight through that decision.
//!
//! Tool results are text rather than JSON. An agent reading forty span
//! objects spends its context on punctuation; the same run as a waterfall is
//! a few hundred tokens and it can see the shape.

pub mod docs;
mod http;
mod render;
pub mod rpc;
mod tools;

pub use http::{mcp_get, project_mcp};

use reqwest::Method;
use rpc::{Answer, RpcError, Toolbox};
use serde::de::DeserializeOwned;
use serde_json::Value;

/// How a tool reaches a daemon.
#[async_trait::async_trait]
pub trait Api: Send + Sync {
    /// Make one request. An error is a daemon that could not be reached, in
    /// words for the model that called the tool.
    async fn send(
        &self,
        method: Method,
        path: &str,
        query: &[(String, String)],
    ) -> Result<(u16, Vec<u8>), String>;

    /// The project a tool reads when the call names none.
    fn project(&self) -> Result<String, String>;
}

/// The tools of one caller.
pub struct ProjectTools<'a> {
    api: &'a dyn Api,
}

impl<'a> ProjectTools<'a> {
    /// Tools that answer through `api`.
    #[must_use]
    pub fn new(api: &'a dyn Api) -> Self {
        Self { api }
    }

    async fn get<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(String, String)],
    ) -> Result<T, String> {
        let (status, body) = self.api.send(Method::GET, path, query).await?;
        if !(200..300).contains(&status) {
            return Err(explain(status, &body));
        }
        serde_json::from_slice(&body).map_err(|e| {
            format!(
                "The daemon replied with something this build does not understand: {e}. It may \
                 be a newer version than this binary; upgrade mcpd so the two match."
            )
        })
    }
}

/// Turn an error response into a sentence naming the problem and the fix.
fn explain(status: u16, body: &[u8]) -> String {
    let message = serde_json::from_slice::<Value>(body)
        .ok()
        .and_then(|v| v.get("message").and_then(Value::as_str).map(str::to_owned))
        .unwrap_or_else(|| String::from_utf8_lossy(body).chars().take(300).collect());
    match status {
        401 => format!(
            "The daemon refused the credential: {message} Use a read key: with `mcpd mcp`, pass \
             --api-key or set MCPD_API_KEY; over HTTP, send it as Authorization: Bearer."
        ),
        403 => format!(
            "That key is not allowed to read this: {message} A key scoped to a project reaches \
             that project alone, which is deliberate. Ask for a project the key covers, or use a \
             key with wider reach."
        ),
        404 => format!("Nothing found: {message}"),
        400 => format!("The daemon rejected the query: {message}"),
        _ => format!("The daemon answered {status}: {message}"),
    }
}

#[async_trait::async_trait]
impl Toolbox for ProjectTools<'_> {
    fn name(&self) -> &'static str {
        "mcpd"
    }

    fn instructions(&self) -> &'static str {
        "Read what mcpd recorded about AI agents. A run is one trace: an agent invocation and \
         every step under it. Start with find_runs to get a trace id, then get_run for the \
         waterfall, the failing step and the prompts. run_stats says whether one failure is a \
         pattern. find_spans searches steps across runs, find_scores reads evaluations, and \
         experiments compares two. workflow_runs reads durable workflow runs, which are a \
         different thing from traces, and step_cause says which earlier step gave one the input \
         it failed on. prompts reads the stored prompts, and search_docs answers how mcpd itself \
         works. Every tool only reads, and only what the key may read."
    }

    fn tools(&self) -> Vec<Value> {
        tools::catalogue()
    }

    async fn call(&self, name: &str, args: &Value) -> Result<Result<Answer, String>, RpcError> {
        tools::check(name, args)?;
        let ran = tools::run(self, name, args).await;
        Ok(ran.map(|text| Answer { text, data: None }))
    }
}
