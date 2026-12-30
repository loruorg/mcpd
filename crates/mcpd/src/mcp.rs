//! `mcpd mcp`: the project tools over stdio, for an agent on this machine.
//!
//! The tools are the daemon's own, [`mcpd_server::mcp`], and this is only how
//! they reach it. It is a client of a deployed daemon, never of the store:
//!
//! * SQLite takes one writer, and the daemon already holds it. A second process
//!   opening the same file would fight the one that is serving traffic.
//! * The deployment worth investigating is usually somewhere else. A store
//!   handle only works on the machine the data is on; an HTTP call works from a
//!   laptop.
//! * Going over HTTP means this obeys the same key scopes as everything else.
//!
//! A client that speaks MCP over HTTP needs none of this: it connects to
//! `POST /mcp` on the daemon with the same key.

use anyhow::{Context, Result};
use mcpd_server::mcp::{rpc, Api, ProjectTools};
use reqwest::Method;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

/// Where `mcpd mcp` finds the daemon it reads.
#[derive(Debug, Clone, clap::Args)]
pub struct Args {
    /// The running daemon to query. This is a client: it opens no store.
    #[arg(long, env = "MCPD_ENDPOINT", default_value = "http://127.0.0.1:4317")]
    endpoint: String,

    /// A read key for that daemon. Omit when the daemon has no keys set.
    /// MCPD_READ_KEY is used first when it is set.
    ///
    /// Whatever this key reaches is what the tools reach. A key scoped to one
    /// project cannot read another through here, because the server decides
    /// that and this is an ordinary client of it.
    #[arg(long, env = "MCPD_API_KEY")]
    api_key: Option<String>,
}

/// Serve MCP over stdio until stdin closes.
///
/// `default_project` is the daemon-wide `--project`, used when a tool call does
/// not name one.
///
/// # Errors
/// Returns an error if the HTTP client cannot be built, or if stdin or stdout
/// fails. A failure to answer one request is reported to the client instead,
/// because a debugging session should survive a bad tool call.
pub async fn run(args: &Args, default_project: &str) -> Result<()> {
    let daemon = Daemon::new(args, default_project)?;
    let tools = ProjectTools::new(&daemon);

    // Newline-delimited JSON is the stdio framing MCP defines. Nothing else may
    // ever reach stdout: one stray log line and the client's parser is done for
    // the rest of the session. That is why this subcommand is dispatched before
    // the tracing subscriber is installed.
    let mut lines = BufReader::new(tokio::io::stdin()).lines();
    let mut out = tokio::io::stdout();

    while let Some(line) = lines.next_line().await.context("reading stdin")? {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some((_, reply)) = rpc::answer(&tools, line.as_bytes(), None).await {
            let mut text = serde_json::to_string(&reply).context("encoding a JSON-RPC reply")?;
            text.push('\n');
            out.write_all(text.as_bytes()).await.context("writing to stdout")?;
            out.flush().await.context("flushing stdout")?;
        }
    }
    Ok(())
}

/// An HTTP client for one deployed daemon.
struct Daemon {
    http: reqwest::Client,
    endpoint: String,
    api_key: Option<String>,
    project: String,
}

impl Daemon {
    fn new(args: &Args, project: &str) -> Result<Self> {
        let http = reqwest::Client::builder()
            .user_agent(format!("mcpd-mcp/{}", mcpd_core::VERSION))
            // An MCP host blocks on a tool call, so a hung request is a hung
            // agent. Fail with something readable instead.
            .connect_timeout(std::time::Duration::from_secs(10))
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .context("building the HTTP client")?;
        Ok(Self {
            http,
            endpoint: args.endpoint.trim_end_matches('/').to_owned(),
            api_key: crate::agents::key_for(args.api_key.as_deref(), "read"),
            project: project.to_owned(),
        })
    }
}

#[async_trait::async_trait]
impl Api for Daemon {
    async fn send(
        &self,
        method: Method,
        path: &str,
        query: &[(String, String)],
    ) -> std::result::Result<(u16, Vec<u8>), String> {
        let mut request =
            self.http.request(method, format!("{}{path}", self.endpoint)).query(query);
        if let Some(key) = &self.api_key {
            request = request.bearer_auth(key);
        }
        // The endpoint is named once, here; the error is quoted without its
        // URL, which repeats the endpoint and adds the query.
        let response = request.send().await.map_err(|e| {
            format!(
                "Cannot reach the mcpd daemon at {}: {}. Check that it is running, and that \
                 --endpoint (or MCPD_ENDPOINT) names it.",
                self.endpoint,
                mcpd_server::outbound_error(e)
            )
        })?;
        let status = response.status().as_u16();
        let body = response.bytes().await.map_err(|e| {
            format!(
                "The daemon at {} closed the response early: {}",
                self.endpoint,
                mcpd_server::outbound_error(e)
            )
        })?;
        Ok((status, body.to_vec()))
    }

    fn project(&self) -> std::result::Result<String, String> {
        Ok(self.project.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Not a JSON-RPC error: the model has to see this and act on it, and a
    /// transport error only ever reaches the host.
    #[tokio::test]
    async fn a_daemon_that_is_not_there_is_a_readable_tool_failure() {
        let args = Args { endpoint: "http://127.0.0.1:1".to_owned(), api_key: None };
        let daemon = Daemon::new(&args, "default").unwrap();
        let call = br#"{"jsonrpc":"2.0","id":1,"method":"tools/call",
                        "params":{"name":"run_stats","arguments":{}}}"#;
        let (_, reply) = rpc::answer(&ProjectTools::new(&daemon), call, None).await.unwrap();
        assert_eq!(reply["result"]["isError"], true);
        let text = reply["result"]["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("Cannot reach the mcpd daemon"), "{text}");
        assert!(text.contains("MCPD_ENDPOINT"), "{text}");
    }
}
