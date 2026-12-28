//! `mcpd import` as an operator runs it: the built binary between a stand-in
//! for the source's API and a real daemon, read back through that daemon's API.

use axum::extract::{Request, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use axum::Json;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::{Child, Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

struct Daemon {
    child: Child,
    endpoint: String,
    http: reqwest::Client,
    dir: PathBuf,
}

impl Drop for Daemon {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn mcpd() -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_mcpd"));
    c.env_clear().env("PATH", std::env::var("PATH").unwrap_or_default());
    c
}

async fn daemon(name: &str) -> Daemon {
    let dir = std::env::temp_dir().join(format!("mcpd-import-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create the test directory");
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .and_then(|l| l.local_addr())
        .expect("a free port")
        .port();
    let child = mcpd()
        .arg("--data")
        .arg(dir.join("mcpd.db"))
        .args(["--listen", &format!("127.0.0.1:{port}")])
        .args(["--read-key", "reader", "--ingest-key", "sender"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start mcpd");
    let d = Daemon {
        child,
        endpoint: format!("http://127.0.0.1:{port}"),
        http: reqwest::Client::new(),
        dir,
    };
    let started = Instant::now();
    while !d
        .http
        .get(format!("{}/healthz", d.endpoint))
        .send()
        .await
        .is_ok_and(|r| r.status().is_success())
    {
        assert!(started.elapsed() < Duration::from_secs(20), "mcpd never answered /healthz");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    d
}

impl Daemon {
    /// The list at `key` of a read endpoint.
    async fn list(&self, path: &str, key: &str) -> Vec<Value> {
        let res = self
            .http
            .get(format!("{}{path}", self.endpoint))
            .bearer_auth("reader")
            .send()
            .await
            .expect("the daemon answered");
        let status = res.status();
        let mut v: Value = res.json().await.expect("JSON");
        assert!(status.is_success(), "{path}: {status} {v}");
        serde_json::from_value(v[key].take()).unwrap_or_else(|e| panic!("{path}: {e}"))
    }

    async fn spans(&self) -> BTreeMap<String, Value> {
        let spans = self.list("/v1/api/spans?limit=100", "spans").await;
        let n = spans.len();
        let by_name: BTreeMap<String, Value> =
            spans.into_iter().map(|s| (s["name"].as_str().unwrap_or("").to_owned(), s)).collect();
        assert_eq!(by_name.len(), n, "each span of these fixtures has its own name");
        by_name
    }

    fn import(&self, source: &Source, keys: &[&str], args: &[&str]) -> (bool, String) {
        let out: Output = mcpd()
            .current_dir(&self.dir)
            .arg("import")
            .args(keys)
            .args(["--url", &source.url, "--endpoint", &self.endpoint, "--api-key", "sender"])
            .args(args)
            .output()
            .expect("run mcpd import");
        let text = String::from_utf8_lossy(&out.stdout).into_owned()
            + &String::from_utf8_lossy(&out.stderr);
        assert!(!text.contains("sk-secret"), "a key was printed: {text}");
        (out.status.success(), text)
    }
}

/// What the stand-in was asked.
#[derive(Debug, Clone)]
struct Asked {
    path: String,
    query: BTreeMap<String, String>,
    headers: HeaderMap,
    body: Value,
}

impl Asked {
    fn q(&self, name: &str) -> &str {
        self.query.get(name).map_or("", String::as_str)
    }
}

type Answer = Box<dyn Fn(&Asked) -> (u16, Value) + Send + Sync>;

struct Source {
    url: String,
    asked: Arc<Mutex<Vec<Asked>>>,
    server: tokio::task::JoinHandle<()>,
}

impl Drop for Source {
    fn drop(&mut self) {
        self.server.abort();
    }
}

impl Source {
    async fn new(answer: impl Fn(&Asked) -> (u16, Value) + Send + Sync + 'static) -> Self {
        type Held = (Arc<Answer>, Arc<Mutex<Vec<Asked>>>);
        async fn handle(State((answer, asked)): State<Held>, req: Request) -> impl IntoResponse {
            let (parts, body) = req.into_parts();
            let body = axum::body::to_bytes(body, 1 << 20).await.unwrap_or_default();
            let url = reqwest::Url::parse(&format!("http://x{}", parts.uri)).expect("a URL");
            let one = Asked {
                path: parts.uri.path().to_owned(),
                query: url.query_pairs().into_owned().collect(),
                headers: parts.headers,
                body: serde_json::from_slice(&body).unwrap_or(Value::Null),
            };
            let (status, body) = answer(&one);
            asked.lock().expect("the lock").push(one);
            // Every refusal asks for no wait, so a retried one costs no time.
            let status = StatusCode::from_u16(status).expect("a status");
            (status, [("retry-after", "0")], Json(body))
        }
        let asked = Arc::<Mutex<Vec<Asked>>>::default();
        let answer: Answer = Box::new(answer);
        let app =
            axum::Router::new().fallback(handle).with_state((Arc::new(answer), Arc::clone(&asked)));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("a port");
        let url = format!("http://{}", listener.local_addr().expect("an address"));
        let server = tokio::spawn(async move { axum::serve(listener, app).await.expect("serve") });
        Self { url, asked, server }
    }

    fn asked(&self, path: &str) -> Vec<Asked> {
        self.asked.lock().expect("the lock").iter().filter(|a| a.path == path).cloned().collect()
    }
}

const LANGFUSE: [&str; 5] = ["langfuse", "--public-key", "pk-1", "--secret-key", "sk-secret"];
const TRACE: &str = "0af7651916cd43dd8448eb211c80319c";

fn long() -> String {
    "a long value ".repeat(40)
}

fn observations(ask: &Asked) -> (u16, Value) {
    let cut = |s: String| if ask.q("expandMetadata") == "note" { s } else { s[..200].to_owned() };
    match ask.q("cursor") {
        "" => (
            200,
            json!({"meta": {"cursor": "two"}, "data": [
                {"id": "b7ad6b7169203331", "traceId": TRACE, "type": "AGENT", "name": "agent-span",
                 "traceName": "support", "isRootObservation": true, "level": "DEFAULT",
                 "startTime": "2026-12-01T10:00:00.000Z", "endTime": "2026-12-01T10:00:05.000Z",
                 "input": "{\"question\":\"where is it\"}", "output": "on its way",
                 "userId": "u-1", "sessionId": "chat-1", "environment": "production",
                 "tags": ["vip"], "release": "r7", "metadata": {"note": cut(long()), "tier": "gold"}},
                {"id": "gen-1", "traceId": TRACE, "parentObservationId": "b7ad6b7169203331",
                 "type": "GENERATION", "name": "answer", "model": "gpt-4o",
                 "startTime": "2026-12-01T10:00:01.000Z", "endTime": "2026-12-01T10:00:03.000Z",
                 "completionStartTime": "2026-12-01T10:00:01.250Z",
                 "modelParameters": "{\"temperature\":\"0.2\",\"max_tokens\":300}",
                 "usageDetails": {"input": 100, "input_cached_tokens": 40, "output": 20,
                                  "output_reasoning_tokens": 5, "total": 165},
                 "costDetails": {"input": 0.01, "input_cached_tokens": 0.001, "output": 0.02,
                                 "total": 0.031},
                 "promptName": "support", "promptVersion": 3},
            ]}),
        ),
        // A page may be empty and still have one after it.
        "two" => (200, json!({"meta": {"cursor": "three"}, "data": []})),
        "three" => (
            200,
            json!({"meta": {}, "data": [
                {"id": "tool-1", "traceId": TRACE, "parentObservationId": "b7ad6b7169203331",
                 "type": "TOOL", "name": "lookup", "level": "ERROR", "statusMessage": "no such order",
                 "startTime": "2026-12-01T10:00:03.000Z", "endTime": "2026-12-01T10:00:04.000Z"},
                {"id": "broken", "traceId": TRACE, "type": "SPAN", "name": "no time"},
            ]}),
        ),
        other => panic!("an unknown cursor {other}"),
    }
}

fn scores() -> Value {
    json!({"meta": {"limit": 100}, "data": [
        {"id": "s1", "name": "helpfulness", "source": "EVAL", "dataType": "NUMERIC", "value": 0.8,
         "timestamp": "2026-12-01T11:00:00Z", "comment": "clear",
         "subject": {"kind": "observation", "id": "gen-1", "traceId": TRACE}},
        {"id": "s2", "name": "resolved", "source": "ANNOTATION", "dataType": "BOOLEAN", "value": true,
         "timestamp": "2026-12-01T11:00:00Z", "subject": {"kind": "trace", "id": TRACE}},
        {"id": "s3", "name": "tone", "source": "ANNOTATION", "dataType": "CATEGORICAL",
         "value": "warm", "timestamp": "2026-12-01T11:00:00Z", "authorUserId": "ann",
         "subject": {"kind": "trace", "id": TRACE}},
        {"id": "s4", "name": "accuracy", "source": "API", "dataType": "NUMERIC", "value": 1,
         "timestamp": "2026-12-01T11:00:00Z", "subject": {"kind": "experiment", "id": "run-9"}},
    ]})
}

#[tokio::test(flavor = "multi_thread")]
async fn a_langfuse_project_arrives_whole_and_a_second_import_adds_nothing() {
    let d = daemon("langfuse").await;
    let limited = Mutex::new(true);
    let source = Source::new(move |ask| match ask.path.as_str() {
        "/api/public/v2/observations" => {
            // The first request meets a rate limit, which is waited out.
            if std::mem::take(&mut *limited.lock().expect("the lock")) {
                return (429, json!({"message": "slow down"}));
            }
            observations(ask)
        }
        "/api/public/v3/scores" => (200, scores()),
        _ => (404, json!({"message": "no such path"})),
    })
    .await;

    let window = ["--since", "2026-11-01", "--until", "2026-12-28T00:00:00Z"];
    let (ok, text) = d.import(&source, &LANGFUSE, &[&window[..], &["--dry-run"]].concat());
    assert!(ok, "{text}");
    assert!(text.contains("read 3 spans, 2 scores, 1 feedback"), "{text}");
    assert!(text.contains("dry run"), "{text}");
    assert!(d.spans().await.is_empty(), "a dry run stores nothing");

    let (ok, text) = d.import(&source, &LANGFUSE, &window);
    assert!(ok, "{text}");
    assert!(text.contains("stored 6, already there 0"), "{text}");
    assert!(text.contains("skipped 1: a record without a time"), "{text}");
    assert!(text.contains("skipped 1: a score that is on no trace and no session"), "{text}");
    assert!(!d.dir.join("mcpd-import-langfuse.json").exists(), "a finished import leaves no state");

    let first = &source.asked("/api/public/v2/observations")[0];
    assert_eq!(first.q("fromStartTime"), "2026-11-01T00:00:00Z");
    assert_eq!(first.q("toStartTime"), "2026-12-28T00:00:00Z");
    assert_eq!(first.headers["authorization"], "Basic cGstMTpzay1zZWNyZXQ=");

    let spans = d.spans().await;
    let (root, answer, lookup) = (&spans["support"], &spans["answer"], &spans["lookup"]);
    assert_eq!(root["trace_id"], TRACE);
    assert_eq!(root["span_id"], "b7ad6b7169203331", "an id mcpd can hold is kept");
    assert_eq!((&root["kind"], &root["is_root"]), (&json!("agent_run"), &json!(true)));
    assert_eq!(root["input"], json!({"question": "where is it"}));
    assert_eq!(root["output"], "on its way");
    assert_eq!(root["tags"], json!(["vip"]));
    assert_eq!(root["metadata"]["note"], long(), "a value the list cut is asked for whole");
    assert_eq!(root["metadata"]["tier"], "gold");
    assert_eq!(root["metadata"]["imported_from"]["name"], "agent-span");
    assert_eq!(root["correlation"]["environment"], "production");
    assert_eq!(root["correlation"]["thread_id"], "chat-1");
    assert_eq!(root["correlation"]["release"], "r7");

    assert_eq!(answer["kind"], "model_generation");
    assert_eq!(answer["parent_span_id"], root["span_id"]);
    assert_eq!(answer["model"], "gpt-4o");
    assert_eq!(answer["usage"]["input_tokens"], 140);
    assert_eq!(answer["usage"]["output_tokens"], 25);
    assert_eq!(answer["usage"]["total_tokens"], 165);
    assert_eq!(answer["usage"]["input_details"]["cache_read"], 40);
    assert_eq!(answer["usage"]["output_details"]["reasoning"], 5);
    assert_eq!(answer["cost"]["total_cost"], 0.031, "the price it had then, not today's");
    assert_eq!(answer["time_to_first_token_ms"], 250.0);
    assert_eq!(lookup["status"], "error");
    assert_eq!(lookup["error"]["message"], "no such order");
    let linked = d.list("/v1/api/spans?prompt=support&prompt_version=3", "spans").await;
    assert_eq!(linked.len(), 1, "the prompt's own page finds the call");

    let scores = d.list("/v1/api/scores?limit=50", "scores").await;
    assert_eq!(scores.len(), 2);
    let of = |id: &str| scores.iter().find(|s| s["scorer_id"] == id).expect("the score").clone();
    assert_eq!(of("helpfulness")["span_id"], answer["span_id"]);
    assert_eq!(of("helpfulness")["reason"], "clear");
    assert_eq!(of("helpfulness")["max"], Value::Null, "the scale is not guessed");
    assert_eq!(
        (&of("resolved")["value"], &of("resolved")["source"]),
        (&json!(1.0), &json!("manual"))
    );
    let feedback = d.list("/v1/api/feedback?limit=50", "feedback").await;
    assert_eq!(feedback.len(), 1);
    assert_eq!((&feedback[0]["kind"], &feedback[0]["value"]), (&json!("tag"), &json!("warm")));

    let (ok, text) = d.import(&source, &LANGFUSE, &window);
    assert!(ok, "{text}");
    assert!(text.contains("stored 0, already there 6"), "{text}");
    assert_eq!(d.spans().await.len(), 3);
    assert_eq!(d.list("/v1/api/scores?limit=50", "scores").await.len(), 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_stopped_import_goes_on_from_the_page_it_had_come_to() {
    let d = daemon("resume").await;
    let broken = Arc::new(Mutex::new(true));
    let source = Source::new({
        let broken = Arc::clone(&broken);
        move |ask| match (ask.path.as_str(), ask.q("cursor")) {
            ("/api/public/v2/observations", "three") if *broken.lock().expect("the lock") => {
                (403, json!({"message": "this key was revoked"}))
            }
            ("/api/public/v2/observations", _) => observations(ask),
            _ => (200, json!({"meta": {}, "data": []})),
        }
    })
    .await;
    let state = d.dir.join("mcpd-import-langfuse.json");

    let (ok, text) = d.import(&source, &LANGFUSE, &["--resume"]);
    assert!(!ok && text.contains("no import to resume"), "{text}");
    let (ok, text) = d.import(&source, &LANGFUSE, &[]);
    assert!(!ok && text.contains("--since"), "{text}");

    let (ok, text) = d.import(&source, &LANGFUSE, &["--since", "2026-11-01"]);
    assert!(!ok, "{text}");
    assert!(text.contains("this key was revoked") && text.contains("--resume"), "{text}");
    assert_eq!(d.spans().await.len(), 2, "the page before the failure is stored");
    let saved = std::fs::read_to_string(&state).expect("the state file");
    assert!(!saved.contains("sk-secret") && !saved.contains("sender"), "no key is kept: {saved}");

    let (ok, text) = d.import(&source, &LANGFUSE, &["--since", "2026-11-01"]);
    assert!(!ok && text.contains("--resume"), "a second start would lose the first: {text}");
    let mut other = LANGFUSE;
    other[2] = "pk-2";
    let (ok, text) = d.import(&source, &other, &["--resume"]);
    assert!(!ok && text.contains("belongs to an import of"), "{text}");

    *broken.lock().expect("the lock") = false;
    let before = source.asked("/api/public/v2/observations").len();
    let (ok, text) = d.import(&source, &LANGFUSE, &["--resume"]);
    assert!(ok, "{text}");
    let asked = source.asked("/api/public/v2/observations");
    assert_eq!(asked[before..].iter().map(|a| a.q("cursor")).collect::<Vec<_>>(), ["three"]);
    assert_eq!(asked[before].q("toStartTime"), asked[0].q("toStartTime"), "the same stretch");
    assert!(text.contains("read 3 spans"), "the count carries on: {text}");
    assert_eq!(d.spans().await.len(), 3);
    assert!(!state.exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn an_older_langfuse_is_read_trace_by_trace() {
    let d = daemon("older").await;
    let source = Source::new(|ask| match (ask.path.as_str(), ask.q("page")) {
        ("/api/public/v2/observations", _) => (501, json!({"message": "only on the cloud"})),
        ("/api/public/traces", "1") => (
            200,
            json!({"data": [{"id": "order/7"}, {"id": "gone"}], "meta": {"page": 1, "totalPages": 2}}),
        ),
        ("/api/public/traces", "2") => {
            (200, json!({"data": [{"id": "single"}], "meta": {"page": 2, "totalPages": 2}}))
        }
        // An id from before Langfuse took OpenTelemetry's is any text at all.
        ("/api/public/traces/order%2F7", _) => (
            200,
            json!({"id": "order/7", "name": "checkout", "timestamp": "2026-12-02T09:00:00Z",
                "input": {"cart": 3}, "output": "done", "userId": "u-2", "sessionId": null,
                "tags": ["old"], "metadata": {"region": "eu"}, "observations": [
                    {"id": "a", "type": "SPAN", "name": "price", "level": "DEFAULT",
                     "startTime": "2026-12-02T09:00:01Z", "endTime": "2026-12-02T09:00:02Z"},
                    {"id": "b", "type": "GENERATION", "name": "confirm", "level": "DEFAULT",
                     "startTime": "2026-12-02T09:00:02Z", "endTime": "2026-12-02T09:00:04Z",
                     "model": "gpt-4o", "usage": {"input": 7, "output": 3, "total": 10, "unit": "TOKENS"},
                     "calculatedTotalCost": 0.004},
                    {"id": "c", "type": "EVENT", "name": "sent", "parentObservationId": "b",
                     "startTime": "2026-12-02T09:00:03Z"},
                ]}),
        ),
        ("/api/public/traces/single", _) => (
            200,
            json!({"id": "single", "name": "greeting", "timestamp": "2026-12-02T10:00:00Z",
                "input": "hi", "output": "hello", "metadata": {"plan": "pro"}, "observations": [
                    {"id": "only", "type": "SPAN", "name": "handler",
                     "startTime": "2026-12-02T10:00:00Z", "endTime": "2026-12-02T10:00:01Z"}]}),
        ),
        // Neither newer score listing, so the oldest one is read.
        ("/api/public/scores", "1") => (
            200,
            json!({"data": [
                {"id": "s", "traceId": "single", "name": "tone", "source": "API", "value": 0,
                 "stringValue": "flat", "dataType": "CATEGORICAL", "timestamp": "2026-12-02T10:00:02Z"},
                {"id": "t", "traceId": "single", "observationId": "only", "name": "speed",
                 "source": "API", "value": 4, "dataType": "NUMERIC", "timestamp": "2026-12-02T10:00:02Z"},
            ], "meta": {"page": 1, "totalPages": 1}}),
        ),
        _ => (404, json!({"message": "not found"})),
    })
    .await;

    let (ok, text) = d.import(&source, &LANGFUSE, &["--since", "2026-12-01"]);
    assert!(ok, "{text}");
    assert!(text.contains("skipped 1: a trace that was deleted during the import"), "{text}");
    let spans = d.spans().await;
    let root = &spans["checkout"];
    assert_eq!(root["is_root"], true, "a trace with two tops gets one above them");
    assert_eq!((&root["input"], &root["output"]), (&json!({"cart": 3}), &json!("done")));
    assert_eq!(root["end_time"], "2026-12-02T09:00:04Z");
    assert_eq!(root["metadata"]["region"], "eu");
    for child in ["price", "confirm"] {
        assert_eq!(spans[child]["parent_span_id"], root["span_id"]);
        assert_eq!(spans[child]["trace_id"], root["trace_id"]);
    }
    assert_eq!(spans["confirm"]["usage"]["input_tokens"], 7);
    assert_eq!(spans["confirm"]["cost"]["total_cost"], 0.004);
    assert_eq!(spans["sent"]["is_event"], true);
    assert_eq!(spans["sent"]["parent_span_id"], spans["confirm"]["span_id"]);

    let single = &spans["greeting"];
    assert_eq!(single["is_root"], true, "one top is the run, under the trace's name");
    assert_eq!((&single["input"], &single["output"]), (&json!("hi"), &json!("hello")));
    assert_eq!(single["metadata"]["imported_from"]["trace_metadata"], json!({"plan": "pro"}));

    let scores = d.list("/v1/api/scores", "scores").await;
    assert_eq!(scores.len(), 1, "a category is not a score of nought");
    assert_eq!(scores[0]["span_id"], single["span_id"]);
    let feedback = d.list("/v1/api/feedback", "feedback").await;
    assert_eq!(feedback[0]["value"], "flat");
}

const LANGSMITH: [&str; 5] = ["langsmith", "--key", "sk-secret", "--tracing-project", "prod"];

#[tokio::test(flavor = "multi_thread")]
async fn a_langsmith_project_arrives_with_its_feedback() {
    let d = daemon("langsmith").await;
    let trace = "018f3c1e-0000-7000-8000-0000000000aa";
    let model = "018f3c1e-0000-7000-8000-0000000000bb";
    let source = Source::new(move |ask| match ask.path.as_str() {
        "/api/v1/sessions" if ask.q("name") == "prod" => {
            (200, json!([{"id": "5e55", "name": "prod"}]))
        }
        "/api/v1/sessions" => (200, json!([])),
        "/api/v1/runs/query" if ask.body["cursor"].is_null() => (
            200,
            json!({"cursors": {"next": "more"}, "runs": [
                {"id": trace, "trace_id": trace, "parent_run_id": null, "name": "graph",
                 "run_type": "chain", "status": "success", "start_time": "2026-12-03T08:00:00.100000",
                 "end_time": "2026-12-03T08:00:04.100000", "inputs": {"q": "hi"}, "outputs": {"a": "yo"},
                 "extra": {"metadata": {"user_id": "u-3", "revision_id": "abc"}, "runtime": {"os": "x"}},
                 "tags": ["beta"], "thread_id": "th-1", "total_tokens": 30, "prompt_tokens": 20,
                 "completion_tokens": 10, "total_cost": "0.5"}]}),
        ),
        "/api/v1/runs/query" => (
            200,
            json!({"cursors": {"next": null}, "runs": [
                {"id": model, "trace_id": trace, "parent_run_id": trace, "name": "ChatOpenAI",
                 "run_type": "llm", "status": "error", "error": "RateLimit\nTraceback: line 1",
                 "start_time": "2026-12-03T08:00:01", "end_time": "2026-12-03T08:00:03",
                 "first_token_time": "2026-12-03T08:00:01.400", "inputs": {}, "outputs": null,
                 "extra": {"metadata": {"ls_model_name": "gpt-4o", "ls_provider": "openai",
                           "ls_temperature": 0.7}, "invocation_params": {"stop": ["END"]}},
                 "total_tokens": 30, "prompt_tokens": 20, "completion_tokens": 10,
                 "prompt_token_details": {"cache_read": 4}, "completion_token_details": null,
                 "prompt_cost": "0.3", "completion_cost": "0.2", "total_cost": "0.5"}]}),
        ),
        "/api/v1/feedback" => (
            200,
            json!([
                {"id": "f1", "key": "correct", "score": true, "value": null, "comment": "ok",
                 "run_id": model, "trace_id": trace, "created_at": "2026-12-03T09:00:00",
                 "feedback_source": {"type": "app", "user_id": "ann"}},
                {"id": "f2", "key": "note", "score": null, "value": null, "comment": "too short",
                 "run_id": trace, "trace_id": trace, "created_at": "2026-12-03T09:00:00",
                 "feedback_source": {"type": "api"}},
                {"id": "f3", "key": "fix", "score": null, "correction": {"a": "hello"},
                 "run_id": trace, "trace_id": trace, "created_at": "2026-12-03T09:00:00",
                 "feedback_source": null},
            ]),
        ),
        _ => (404, json!({"detail": "not found"})),
    })
    .await;

    let mut nowhere = LANGSMITH;
    nowhere[4] = "staging";
    let (ok, text) = d.import(&source, &nowhere, &["--since", "30d"]);
    assert!(!ok && text.contains("no tracing project \"staging\""), "{text}");

    let (ok, text) =
        d.import(&source, &LANGSMITH, &["--since", "2026-12-01", "--until", "2026-12-20"]);
    assert!(ok, "{text}");
    let first = &source.asked("/api/v1/runs/query")[0];
    assert_eq!(first.headers["x-api-key"], "sk-secret");
    assert_eq!(first.body["session"], json!(["5e55"]));
    assert_eq!(first.body["filter"], "lt(start_time, \"2026-12-20T00:00:00Z\")");

    let spans = d.spans().await;
    let (graph, call) = (&spans["graph"], &spans["ChatOpenAI"]);
    assert_eq!(graph["trace_id"], trace.replace('-', ""));
    assert_eq!(graph["kind"], "workflow_run");
    assert_eq!(graph["correlation"]["thread_id"], "th-1");
    assert_eq!(graph["correlation"]["release"], "abc");
    assert_eq!(graph["usage"], Value::Null, "a sum of the calls below is not counted again");
    assert_eq!(call["parent_span_id"], graph["span_id"]);
    assert_eq!((&call["model"], &call["provider"]), (&json!("gpt-4o"), &json!("openai")));
    assert_eq!(call["usage"]["input_details"]["cache_read"], 4);
    assert_eq!(call["cost"]["total_cost"], 0.5);
    assert_eq!(call["time_to_first_token_ms"], 400.0);
    assert_eq!(call["error"]["message"], "RateLimit");
    assert!(call["error"]["stack"].as_str().is_some_and(|s| s.contains("Traceback")));

    let scores = d.list("/v1/api/scores", "scores").await;
    assert_eq!(scores.len(), 1);
    assert_eq!((&scores[0]["value"], &scores[0]["source"]), (&json!(1.0), &json!("manual")));
    assert_eq!(scores[0]["span_id"], call["span_id"]);
    let feedback = d.list("/v1/api/feedback", "feedback").await;
    let kinds: BTreeMap<&str, &str> = feedback
        .iter()
        .map(|f| (f["kind"].as_str().unwrap_or(""), f["value"].as_str().unwrap_or("")))
        .collect();
    assert_eq!(
        kinds,
        BTreeMap::from([("comment", "too short"), ("correction", "{\"a\":\"hello\"}")])
    );
}
