//! `mcpd eval` as a CI job runs it: the built binary against a daemon over
//! HTTP, read by its exit code and by what it prints.

use serde_json::{json, Value};
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

struct Daemon {
    child: Child,
    endpoint: String,
    http: reqwest::Client,
}

impl Drop for Daemon {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn mcpd() -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_mcpd"));
    c.env_clear().env("PATH", std::env::var("PATH").unwrap_or_default());
    c
}

/// A directory of this test's own: one in-memory database is shared by every
/// store in a process, and these tests each start a daemon process, but the
/// run store beside it writes a file.
fn temp_dir() -> std::path::PathBuf {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = std::env::temp_dir().join(format!("mcpd-eval-cli-{}-{stamp}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create the test directory");
    dir
}

async fn daemon() -> Daemon {
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .and_then(|l| l.local_addr())
        .expect("a free port")
        .port();
    let child = mcpd()
        .arg("--data")
        .arg(temp_dir().join("mcpd.db"))
        .args(["--listen", &format!("127.0.0.1:{port}")])
        .args(["--read-key", "reader", "--write-key", "writer", "--ingest-key", "writer"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start mcpd");
    let d = Daemon {
        child,
        endpoint: format!("http://127.0.0.1:{port}"),
        http: reqwest::Client::new(),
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
    async fn post(&self, path: &str, body: Value) -> Value {
        let res = self
            .http
            .post(format!("{}{path}", self.endpoint))
            .bearer_auth("writer")
            .json(&body)
            .send()
            .await
            .expect("the daemon answered");
        let status = res.status();
        let v: Value = res.json().await.unwrap_or(Value::Null);
        assert!(status.is_success(), "{path}: {status} {v}");
        v
    }

    fn eval(&self, key: &str, args: &[&str]) -> Output {
        mcpd()
            .args(["eval", "--endpoint", &self.endpoint, "--api-key", key])
            .args(args)
            .output()
            .expect("run mcpd eval")
    }
}

impl Daemon {
    /// With the keys in the variables that `mcpd signup` writes, and no flag.
    fn eval_with_keys(&self, keys: &[(&str, &str)], args: &[&str]) -> Output {
        mcpd()
            .args(["eval", "--endpoint", &self.endpoint])
            .args(args)
            .envs(keys.iter().copied())
            .output()
            .expect("run mcpd eval")
    }
}

fn told(o: &Output) -> (Option<i32>, String) {
    let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    (o.status.code(), text(&o.stdout) + &text(&o.stderr))
}

#[tokio::test(flavor = "multi_thread")]
async fn an_experiment_is_gated_on_its_own_scores() {
    let d = daemon().await;
    let correlation = json!({"project": "default", "experiment_id": "exp"});
    d.post(
        "/v1/api/experiments",
        json!({"experiment_id": "exp", "name": "v1", "dataset_id": "", "status": "running",
               "item_count": 0, "correlation": {"project": "default"}}),
    )
    .await;
    let spans: Vec<Value> = [("hello", 1), ("hello", 2), ("goodbye", 3)]
        .iter()
        .map(|(answer, n)| {
            json!({
                "trace_id": format!("{n:032x}"), "span_id": format!("{n:016x}"), "name": "agent",
                "kind": "agent_run", "status": "ok", "is_root": true, "is_event": false,
                "start_time": "2026-10-01T00:00:00Z", "end_time": "2026-10-01T00:00:01Z",
                "received_at": "2026-10-01T00:00:01Z", "input": "hi", "output": answer,
                "correlation": correlation
            })
        })
        .collect();
    d.post("/v1/ingest", json!({ "spans": spans })).await;

    let early = ["--experiment", "exp", "--gate", "contains", "--no-store"];
    let (code, text) = told(&d.eval("reader", &early));
    assert_eq!(code, Some(2), "nothing is scored yet: {text}");
    let keys = [("MCPD_API_KEY", "nobody"), ("MCPD_READ_KEY", "reader")];
    let (_, same) = told(&d.eval_with_keys(&keys, &early));
    assert_eq!(same, text, "the read key of the environment asks");
    d.post(
        "/v1/api/experiments/exp/score",
        json!({"scorers": ["no_errors", "contains"], "config": {"needle": "hello"}}),
    )
    .await;

    let (code, text) = told(&d.eval("writer", &["--experiment", "exp"]));
    assert_eq!(code, Some(2), "no mark to hold it to: {text}");
    assert!(text.contains("--gate"), "{text}");

    let passing = ["--experiment", "exp", "--gate", "no_errors", "--min", "contains=0.6"];
    let (code, text) = told(&d.eval("writer", &passing));
    assert_eq!(code, Some(0), "{text}");
    let (code, text) = told(&d.eval("writer", &["--experiment", "exp"]));
    assert_eq!(code, Some(0), "the marks were stored with the verdict: {text}");

    let failing = ["--experiment", "exp", "--gate", "contains", "--no-store"];
    let (code, text) = told(&d.eval("reader", &failing));
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("FAILED") && text.contains("does not pass: contains"), "{text}");
    let out = d.eval("reader", &["--experiment", "exp", "--no-store", "--json"]);
    let v: Value = serde_json::from_slice(&out.stdout).expect("JSON on stdout");
    assert_eq!(v["status"], "passed", "--no-store changed the stored marks: {v}");
    assert_eq!(out.status.code(), Some(0));

    let (code, text) = told(&d.eval("reader", &passing));
    assert_eq!(code, Some(2), "{text}");
    assert!(text.contains("--no-store"), "a read key is told what it can do: {text}");
    let (code, _) = told(&d.eval("writer", &["--experiment", "nope", "--gate", "x"]));
    assert_eq!(code, Some(2));

    let (code, text) = told(&d.eval("reader", &["--baseline", "exp", "--candidate", "exp"]));
    assert_eq!(code, Some(0), "comparing still works: {text}");
}
