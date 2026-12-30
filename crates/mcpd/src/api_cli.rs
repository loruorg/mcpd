//! `mcpd api`: call any endpoint of a running daemon by its id.
//!
//! The endpoints come from the specification at build time, so a new one is
//! here without a line written for it. The arguments are one JSON object:
//! each key goes into the path, the query or the body, wherever the endpoint
//! takes it, and a key it takes nowhere is refused by name.

use crate::api_endpoints::ENDPOINTS;
use anyhow::{bail, Context, Result};
use serde_json::{Map, Value};
use std::io::Read;

/// One argument of an endpoint.
#[derive(Debug)]
pub struct Arg {
    pub name: &'static str,
    pub kind: &'static str,
    pub required: bool,
    pub about: &'static str,
}

/// The body an endpoint takes.
#[derive(Debug)]
pub struct Body {
    pub kind: &'static str,
    pub fields: &'static [Arg],
}

/// One endpoint.
#[derive(Debug)]
pub struct Endpoint {
    pub id: &'static str,
    pub tag: &'static str,
    pub method: &'static str,
    pub path: &'static str,
    pub summary: &'static str,
    pub auth: &'static str,
    pub params: &'static [Arg],
    pub query: &'static [Arg],
    pub body: Option<Body>,
}

/// The `api` subcommand.
#[derive(Debug, clap::Args)]
pub struct Args {
    /// The endpoint's id, such as list_traces. With --list, the endpoint to
    /// describe, or a word to look for.
    endpoint_id: Option<String>,

    /// The arguments as one JSON object, or `-` to read it from standard
    /// input. A key named `body` is the whole body, for an endpoint whose body
    /// is not an object or shares a name with a query parameter.
    arguments: Option<String>,

    /// List every endpoint, or the arguments of the one named.
    #[arg(long)]
    list: bool,

    /// Print the answer as it arrived, not indented.
    #[arg(long)]
    raw: bool,

    /// The running daemon to call. This is a client: it opens no store.
    #[arg(long, env = "MCPD_ENDPOINT", default_value = "http://127.0.0.1:4317")]
    endpoint: String,

    /// A key for that daemon with the scope the endpoint needs. Omit when the
    /// daemon has no keys set. MCPD_READ_KEY, MCPD_WRITE_KEY and so on are used
    /// first for an endpoint of that scope.
    #[arg(long, env = "MCPD_API_KEY", hide_env_values = true)]
    api_key: Option<String>,
}

/// Run `mcpd api`.
///
/// # Errors
/// When the endpoint or an argument is not one the daemon has, when the daemon
/// cannot be reached, and when it refuses the request.
pub async fn run(args: &Args, project: &str) -> Result<()> {
    if args.list {
        print!("{}", list(args.endpoint_id.as_deref()));
        return Ok(());
    }
    let Some(id) = &args.endpoint_id else {
        bail!("name an endpoint, such as `mcpd api list_traces`; `mcpd api --list` shows them all");
    };
    let endpoint = find(id)?;
    let given = match args.arguments.as_deref() {
        None => Map::new(),
        Some(raw) => {
            let raw = if raw == "-" {
                let mut piped = String::new();
                std::io::stdin().read_to_string(&mut piped).context("reading standard input")?;
                piped
            } else {
                raw.to_owned()
            };
            match serde_json::from_str(&raw).context("the arguments are not JSON")? {
                Value::Object(map) => map,
                other => bail!("the arguments must be a JSON object, got {other}"),
            }
        }
    };
    let call = place(endpoint, given, project)?;

    let method: reqwest::Method = endpoint.method.parse().context("the endpoint's method")?;
    let url = format!("{}{}", args.endpoint.trim_end_matches('/'), call.path);
    let mut request = reqwest::Client::new()
        .request(method, url)
        .timeout(std::time::Duration::from_secs(60))
        .query(&call.query);
    if let Some(body) = &call.body {
        request = request.json(body);
    }
    if let Some(key) = crate::agents::key_for(args.api_key.as_deref(), endpoint.auth) {
        request = request.bearer_auth(key);
    }
    let response = request.send().await.map_err(|e| {
        anyhow::anyhow!(
            "cannot reach the daemon at {}: {}",
            args.endpoint,
            mcpd_server::outbound_error(e)
        )
    })?;
    let status = response.status();
    let text = response.text().await.context("reading the answer")?;
    if !status.is_success() {
        let message = serde_json::from_str::<Value>(&text)
            .ok()
            .and_then(|v| v.get("message").and_then(Value::as_str).map(str::to_owned))
            .unwrap_or(text);
        bail!("{id} answered {status}: {message}");
    }
    match serde_json::from_str::<Value>(&text) {
        Ok(v) if !args.raw => println!("{}", serde_json::to_string_pretty(&v)?),
        _ => println!("{text}"),
    }
    Ok(())
}

fn find(id: &str) -> Result<&'static Endpoint> {
    if let Some(e) = ENDPOINTS.iter().find(|e| e.id == id) {
        return Ok(e);
    }
    let words: Vec<&str> = id.split(['_', '-']).filter(|w| w.len() > 2).collect();
    let near: Vec<&str> = ENDPOINTS
        .iter()
        .filter(|e| words.iter().any(|w| e.id.contains(w.trim_end_matches('s'))))
        .map(|e| e.id)
        .take(8)
        .collect();
    if near.is_empty() {
        bail!("there is no endpoint {id:?}; `mcpd api --list` shows them all");
    }
    bail!("there is no endpoint {id:?}; did you mean {}?", near.join(", "))
}

/// A request, with every argument where the endpoint takes it.
#[derive(Debug, PartialEq)]
struct Call {
    path: String,
    query: Vec<(String, String)>,
    body: Option<Value>,
}

/// Write a value into a URL: text as it is, a list joined by commas, which is
/// how the API reads one.
fn in_url(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Array(items) => items.iter().map(in_url).collect::<Vec<_>>().join(","),
        other => other.to_string(),
    }
}

pub(crate) fn segment(raw: &str) -> String {
    raw.bytes().fold(String::new(), |mut out, b| {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
        out
    })
}

fn place(e: &Endpoint, mut given: Map<String, Value>, project: &str) -> Result<Call> {
    given.retain(|_, v| !v.is_null());
    let mut path = e.path.to_owned();
    for p in e.params {
        let Some(v) = given.remove(p.name) else {
            bail!("{} needs `{}`: {}", e.id, p.name, p.about);
        };
        path = path.replace(&format!("{{{}}}", p.name), &segment(&in_url(&v)));
    }
    let mut query = Vec::new();
    for q in e.query {
        match given.remove(q.name) {
            Some(v) => query.push((q.name.to_owned(), in_url(&v))),
            // The one argument the other client commands fill in as well.
            None if q.name == "project" && q.required => {
                query.push((q.name.to_owned(), project.to_owned()));
            }
            None if q.required => bail!("{} needs `{}`: {}", e.id, q.name, q.about),
            None => {}
        }
    }
    let body = match (&e.body, given.remove("body")) {
        (None, Some(_)) => bail!("{} takes no body", e.id),
        (None, None) => None,
        (Some(_), Some(whole)) => Some(whole),
        (Some(b), None) => {
            // A body with no described fields is a document of the caller's.
            let known: Vec<&String> = given
                .keys()
                .filter(|k| b.fields.is_empty() || b.fields.iter().any(|f| f.name == *k))
                .collect();
            let known: Vec<String> = known.into_iter().cloned().collect();
            let body: Map<String, Value> =
                known.into_iter().filter_map(|k| given.remove(&k).map(|v| (k, v))).collect();
            Some(Value::Object(body))
        }
    };
    if let Some(unknown) = given.keys().next() {
        let fields = e.body.as_ref().map_or(&[][..], |b| b.fields);
        let takes: Vec<&str> =
            e.params.iter().chain(e.query).chain(fields).map(|a| a.name).collect();
        if takes.is_empty() {
            bail!("{} takes no arguments, and was given {unknown:?}", e.id);
        }
        bail!("{unknown:?} is not an argument of {}; it takes {}", e.id, takes.join(", "));
    }
    Ok(Call { path, query, body })
}

fn list(about: Option<&str>) -> String {
    if let Some(e) = about.and_then(|id| ENDPOINTS.iter().find(|e| e.id == id)) {
        return describe(e);
    }
    let word = about.unwrap_or_default().to_lowercase();
    let mut out = String::new();
    let mut tag = "";
    for e in ENDPOINTS {
        let text = format!("{} {} {}", e.id, e.tag, e.summary).to_lowercase();
        if !text.contains(&word) {
            continue;
        }
        if e.tag != tag {
            tag = e.tag;
            out.push_str(&format!("{}{tag}\n", if out.is_empty() { "" } else { "\n" }));
        }
        out.push_str(&format!("  {:<30} {}\n", e.id, e.summary));
    }
    if out.is_empty() {
        out = format!("No endpoint mentions {word:?}.\n");
    }
    out
}

fn describe(e: &Endpoint) -> String {
    let mut out = format!("{}: {}\n{} {}\n", e.id, e.summary, e.method, e.path);
    out.push_str(&match e.auth {
        "none" => "No key.\n".to_owned(),
        scope => format!("Key scope: {scope}.\n"),
    });
    let mut section = |title: &str, args: &[Arg]| {
        if args.is_empty() {
            return;
        }
        out.push_str(&format!("\n{title}:\n"));
        for a in args {
            let must = if a.required { ", required" } else { "" };
            out.push_str(&format!("  {} ({}{must})\n      {}\n", a.name, a.kind, a.about));
        }
    };
    section("In the path", e.params);
    section("In the query", e.query);
    if let Some(b) = &e.body {
        section(&format!("In the body, a {}", b.kind), b.fields);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn call(id: &str, given: Value) -> Result<Call> {
        let Value::Object(map) = given else { panic!("not an object") };
        place(find(id).unwrap(), map, "shop")
    }

    #[test]
    fn each_argument_goes_where_the_endpoint_takes_it() {
        let c = call("list_traces", json!({ "status": "error", "tags": ["a", "b"], "limit": 5 }))
            .unwrap();
        assert_eq!(c.path, "/v1/api/traces");
        let q: Vec<String> = c.query.iter().map(|(k, v)| format!("{k}={v}")).collect();
        assert_eq!(q, ["project=shop", "status=error", "tags=a,b", "limit=5"]);
        assert_eq!(c.body, None);

        let c = call(
            "set_prompt_label",
            json!({ "name": "a/b", "label": "production", "version": 3, "project": "bank" }),
        )
        .unwrap();
        assert_eq!(c.path, "/v1/api/prompts/a%2Fb/labels/production");
        assert_eq!(c.query, [("project".to_owned(), "bank".to_owned())]);
        assert_eq!(c.body, Some(json!({ "version": 3 })));
    }

    #[test]
    fn a_missing_and_an_unknown_argument_are_named() {
        let e = call("get_trace", json!({})).unwrap_err().to_string();
        assert!(e.contains("`trace_id`"), "{e}");
        let e = call("list_traces", json!({ "statuz": "error" })).unwrap_err().to_string();
        assert!(e.contains("\"statuz\"") && e.contains("status"), "{e}");
        assert!(find("list_trace").unwrap_err().to_string().contains("list_traces"));
    }

    #[test]
    fn a_whole_body_can_be_given() {
        let batch = json!({ "spans": [] });
        assert_eq!(call("ingest_native", json!({ "body": batch })).unwrap().body, Some(batch));
    }

    #[test]
    fn every_endpoint_is_listed_and_can_be_called() {
        let all = list(None);
        for e in ENDPOINTS {
            assert!(all.contains(e.id), "{} is not listed", e.id);
            let named = e.path.matches('{').count();
            assert_eq!(named, e.params.len(), "{} has a path argument nobody can give", e.id);
        }
        assert!(list(Some("get_trace")).contains("trace_id (string, required)"));
        assert!(list(Some("prompt")).contains("set_prompt_label"));
        assert!(!list(Some("prompt")).contains("list_traces"));
    }
}
