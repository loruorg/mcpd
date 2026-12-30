//! The tools: what each takes, what it asks the API, and what it says.
//!
//! Ten, and no more. Every further endpoint mcpd has would be another entry an
//! agent reads past on every call, and an agent with forty tools picks badly.

use super::render::{
    clip, fmt_age, fmt_count, fmt_money, fmt_ns, fmt_time, one_line, payload_text, plural,
    render_run, render_run_list, render_stats, Out, Table,
};
use super::rpc::RpcError;
use super::{docs, ProjectTools};
use mcpd_core::{
    AnalyticsSummary, Experiment, ExperimentComparison, ExperimentResults, Prompt,
    PromptVersionsResponse, RunDetail, RunListResponse, ScoreListResponse, SpanListResponse,
    StepCause, TraceDetail, TraceListResponse,
};
use serde_json::{json, Map, Value};
use time::OffsetDateTime;

/// Characters of payload text one step may contribute before it is cut.
const DEFAULT_PAYLOAD_CHARS: i64 = 1200;

/// What an argument is.
enum Kind {
    Text,
    Whole,
    Texts,
    OneOf(&'static [&'static str]),
}

struct Arg {
    name: &'static str,
    kind: Kind,
    about: &'static str,
    required: bool,
}

const fn arg(name: &'static str, kind: Kind, about: &'static str) -> Arg {
    Arg { name, kind, about, required: false }
}

const fn need(name: &'static str, kind: Kind, about: &'static str) -> Arg {
    Arg { name, kind, about, required: true }
}

struct Tool {
    name: &'static str,
    about: &'static str,
    args: &'static [Arg],
}

const PROJECT: Arg =
    arg("project", Kind::Text, "The project to read. Defaults to the one the key belongs to.");
const SINCE: Arg = arg(
    "since",
    Kind::Text,
    "Start of the window: -15m, -1h, -7d, or an RFC 3339 timestamp. Default -24h.",
);
const UNTIL: Arg = arg("until", Kind::Text, "End of the window, same format. Default now.");
const CURSOR: Arg = arg("cursor", Kind::Text, "The cursor printed by a previous call.");

const TOOLS: &[Tool] = &[
    Tool {
        name: "find_runs",
        about: "Search agent runs and return one line each: trace id, age, status, duration, \
                cost, step count and name. Every filter is optional and they combine. Use \
                status=\"error\" to list failures, sort=\"duration\" for the slowest, q for free \
                text across names and payloads. The window defaults to the last 24 hours; widen \
                it with since. Pass a returned trace id to get_run.",
        args: &[
            PROJECT,
            arg("status", Kind::OneOf(&["ok", "error", "unset", "cancelled"]), "Keep only runs that ended this way."),
            arg("q", Kind::Text, "Free text, matched across run names and payloads."),
            arg("name", Kind::Text, "Exact root span name, such as support_agent."),
            arg("model", Kind::Text, "Keep only runs that called this model."),
            arg("environment", Kind::Text, "Deployment environment, such as production."),
            arg("session_id", Kind::Text, "All the runs in one conversation."),
            arg("user_id", Kind::Text, "One end user. Pass the raw id; mcpd hashes it the same way it hashed the stored one."),
            arg("tags", Kind::Texts, "Tags on the root span. A run must carry all of them."),
            SINCE,
            UNTIL,
            arg("min_duration_ms", Kind::Whole, "Keep only runs at least this slow."),
            arg("sort", Kind::OneOf(&["start_time", "duration", "cost", "span_count"]), "Largest or newest first. Default start_time."),
            arg("limit", Kind::Whole, "How many runs to return, 1 to 100. Default 20."),
            CURSOR,
        ],
    },
    Tool {
        name: "get_run",
        about: "Everything about one run: which step failed and why, a waterfall of every step \
                with its timing, the prompts and completions of each model call, the logs, and \
                any scores or feedback. This is the tool that answers why a run failed. Payloads \
                are included by default and each one is capped; pass payloads=\"errors\" for a \
                cheaper read, or \"none\" for the shape alone.",
        args: &[
            need("trace_id", Kind::Text, "The 32-character run id, from find_runs."),
            PROJECT,
            arg("payloads", Kind::OneOf(&["all", "errors", "none"]), "Which steps show their input and output. Default all."),
            arg("max_payload_chars", Kind::Whole, "Characters per payload before it is cut. Default 1200."),
        ],
    },
    Tool {
        name: "run_stats",
        about: "Cost, failure rate, latency and token use over a window, optionally broken down \
                by model, run name, status, environment or user. Use it to tell one bad run from \
                a broken deployment: if the failure rate is 40% the run you are reading is not \
                the problem.",
        args: &[
            PROJECT,
            SINCE,
            UNTIL,
            arg("group_by", Kind::OneOf(&["model", "provider", "entity_name", "environment", "status", "session_id", "user_id", "service_name", "name"]), "Break the window down by this dimension."),
            arg("limit", Kind::Whole, "How many groups to show, 1 to 50. Default 10."),
        ],
    },
    Tool {
        name: "find_spans",
        about: "Search single steps across every run: model calls, tool calls, retrievals. Use \
                it when the question is about a step rather than a run, such as every failing \
                call of one tool, or the slowest calls of one model. Each line names the run the \
                step is in, for get_run.",
        args: &[
            PROJECT,
            arg("kind", Kind::Text, "Keep one kind of step, such as model_generation, tool_call or retrieval."),
            arg("status", Kind::OneOf(&["ok", "error", "unset", "cancelled"]), "Keep only steps that ended this way."),
            arg("name", Kind::Text, "Exact step name, such as returns_policy."),
            arg("model", Kind::Text, "Keep only calls to this model."),
            arg("prompt", Kind::Text, "Keep only steps that used this stored prompt."),
            arg("q", Kind::Text, "Free text, matched across names and payloads."),
            SINCE,
            UNTIL,
            arg("min_duration_ms", Kind::Whole, "Keep only steps at least this slow."),
            arg("sort", Kind::OneOf(&["start_time", "duration", "cost"]), "Largest or newest first. Default start_time."),
            arg("limit", Kind::Whole, "How many steps to return, 1 to 100. Default 20."),
            CURSOR,
        ],
    },
    Tool {
        name: "find_scores",
        about: "Read evaluation scores, newest first: which scorer, the value, the judge's \
                reason and the run it graded. Use max_value to find what scored badly.",
        args: &[
            PROJECT,
            arg("scorer_id", Kind::Text, "Keep one scorer, such as faithfulness."),
            arg("trace_id", Kind::Text, "Keep the scores of one run."),
            arg("experiment_id", Kind::Text, "Keep the scores of one experiment."),
            arg("min_value", Kind::Text, "Keep scores at or above this number."),
            arg("max_value", Kind::Text, "Keep scores at or below this number."),
            SINCE,
            UNTIL,
            arg("limit", Kind::Whole, "How many scores to return, 1 to 100. Default 30."),
            CURSOR,
        ],
    },
    Tool {
        name: "experiments",
        about: "Read offline experiments. With no id, list the newest ones. With experiment_id, \
                the mean of each scorer and the cases that failed. With baseline as well, whether \
                the experiment got better or worse than it, with a confidence interval for each \
                scorer.",
        args: &[
            PROJECT,
            arg("experiment_id", Kind::Text, "The experiment to read, or the candidate of a comparison."),
            arg("baseline", Kind::Text, "The experiment to compare it with."),
        ],
    },
    Tool {
        name: "workflow_runs",
        about: "Read durable workflow runs. With no run_id, list the newest, filtered by status \
                or definition. With one, every step attempt with its status and error, what the \
                run waits for, and its input and output. A workflow run is not a trace; its \
                trace_id is printed, for get_run.",
        args: &[
            PROJECT,
            arg("run_id", Kind::Text, "The run to read."),
            arg("status", Kind::OneOf(&["running", "succeeded", "failed", "cancelled", "timed_out"]), "Keep only runs in this state."),
            arg("definition_id", Kind::Text, "Keep only runs of this workflow."),
            arg("limit", Kind::Whole, "How many runs to list, 1 to 100. Default 20."),
            CURSOR,
        ],
    },
    Tool {
        name: "step_cause",
        about: "Why a step of a durable workflow run got the input it got: the chain of earlier \
                steps whose output it used, and the first one that succeeded with an empty or \
                odd value. Use it when a step fails on bad input and the fault is upstream.",
        args: &[
            need("run_id", Kind::Text, "The workflow run, from workflow_runs."),
            need("step", Kind::Text, "The step's key, as workflow_runs prints it."),
        ],
    },
    Tool {
        name: "prompts",
        about: "Read the prompts stored in mcpd. With no name, list them with their labels. With \
                a name, the text of the version a label points at, or of one version, or of the \
                newest, and the history of its versions.",
        args: &[
            PROJECT,
            arg("name", Kind::Text, "The prompt to read."),
            arg("label", Kind::Text, "The version this label points at, such as production."),
            arg("version", Kind::Whole, "One version by number."),
        ],
    },
    Tool {
        name: "search_docs",
        about: "Search mcpd's own documentation, at the version that is running and with no \
                internet access. Use it for how to instrument an SDK, write a workflow, set a \
                monitor or configure the daemon.",
        args: &[
            need("query", Kind::Text, "What you want to know, in a few words."),
            arg("limit", Kind::Whole, "How many sections to return, 1 to 10. Default 4."),
        ],
    },
];

/// The tools as `tools/list` returns them.
pub(super) fn catalogue() -> Vec<Value> {
    TOOLS
        .iter()
        .map(|t| {
            let mut properties = Map::new();
            for a in t.args {
                let mut p = match a.kind {
                    Kind::Text => json!({ "type": "string" }),
                    Kind::Whole => json!({ "type": "integer" }),
                    Kind::Texts => json!({ "type": "array", "items": { "type": "string" } }),
                    Kind::OneOf(values) => json!({ "type": "string", "enum": values }),
                };
                p["description"] = json!(a.about);
                properties.insert(a.name.to_owned(), p);
            }
            let mut schema = json!({
                "type": "object",
                "properties": properties,
                "additionalProperties": false,
            });
            let required: Vec<&str> =
                t.args.iter().filter(|a| a.required).map(|a| a.name).collect();
            if !required.is_empty() {
                schema["required"] = json!(required);
            }
            json!({
                "name": t.name,
                "description": t.about,
                "inputSchema": schema,
                "annotations": {
                    "readOnlyHint": true,
                    "destructiveHint": false,
                    "openWorldHint": false,
                },
            })
        })
        .collect()
}

/// Refuse a tool that is not there, and an argument the tool does not have.
///
/// Silently ignoring `trace` for `trace_id`, or `from` for `since`, returns a
/// plausible wrong answer: the whole project instead of one run. Naming the
/// mistake costs one round trip and saves the agent from acting on it.
pub(super) fn check(name: &str, args: &Value) -> Result<(), RpcError> {
    let list = |names: Vec<&str>| names.join(", ");
    let tool = TOOLS.iter().find(|t| t.name == name).ok_or_else(|| {
        let names = list(TOOLS.iter().map(|t| t.name).collect());
        RpcError::new(-32602, format!("there is no tool called {name:?}; this server has {names}"))
    })?;
    for key in args.as_object().into_iter().flat_map(Map::keys) {
        if !tool.args.iter().any(|a| a.name == key) {
            let takes = list(tool.args.iter().map(|a| a.name).collect());
            return Err(RpcError::new(
                -32602,
                format!("{key:?} is not an argument of {name}; it takes {takes}"),
            ));
        }
    }
    Ok(())
}

/// The arguments of one call, read by the types [`TOOLS`] gives them.
struct Args<'a> {
    tool: &'static Tool,
    given: &'a Value,
}

impl<'a> Args<'a> {
    fn text(&self, key: &str) -> Option<&'a str> {
        self.given.get(key).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty())
    }

    fn need(&self, key: &str) -> Result<&'a str, String> {
        self.text(key).ok_or_else(|| format!("{} needs `{key}`", self.tool.name))
    }

    /// Read a whole number. A model that sends `"20"` where a number belongs
    /// is common enough that accepting it is worth more than being strict.
    fn whole(&self, key: &str) -> Result<Option<i64>, String> {
        let bad = |v: &Value| format!("{key} must be a whole number, got {v}");
        match self.given.get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(v @ Value::Number(n)) => n.as_i64().map(Some).ok_or_else(|| bad(v)),
            Some(v @ Value::String(s)) => s.trim().parse().map(Some).map_err(|_| bad(v)),
            Some(v) => Err(bad(v)),
        }
    }

    fn limit(&self, default: i64, most: i64) -> Result<usize, String> {
        let n = self.whole("limit")?.unwrap_or(default).clamp(1, most);
        Ok(usize::try_from(n).unwrap_or(1))
    }

    /// Every optional filter that was given, as query parameters. `since` and
    /// `until` are the API's `from` and `to`.
    fn filters(&self, skip: &[&str]) -> Result<Vec<(String, String)>, String> {
        let mut out = Vec::new();
        for a in self.tool.args {
            if skip.contains(&a.name) || a.name == "project" || a.name == "limit" {
                continue;
            }
            let value = match a.kind {
                Kind::Whole => self.whole(a.name)?.map(|n| n.to_string()),
                Kind::Texts => self.texts(a.name)?,
                Kind::OneOf(allowed) => match self.text(a.name) {
                    Some(v) if !allowed.contains(&v) => {
                        let allowed = allowed.join(", ");
                        return Err(format!("{}={v:?} is not one of: {allowed}", a.name));
                    }
                    v => v.map(str::to_owned),
                },
                Kind::Text => self.given.get(a.name).and_then(|v| match v {
                    Value::String(s) => Some(s.trim().to_owned()).filter(|s| !s.is_empty()),
                    Value::Number(n) => Some(n.to_string()),
                    _ => None,
                }),
            };
            let name = match a.name {
                "since" => "from",
                "until" => "to",
                other => other,
            };
            out.extend(value.map(|v| (name.to_owned(), v)));
        }
        Ok(out)
    }

    /// A list, as an array or a comma-separated string.
    fn texts(&self, key: &str) -> Result<Option<String>, String> {
        let joined = match self.given.get(key) {
            None | Some(Value::Null) => return Ok(None),
            Some(Value::String(s)) => s.clone(),
            Some(Value::Array(items)) => {
                let mut all = Vec::new();
                for v in items {
                    all.push(v.as_str().ok_or_else(|| {
                        format!("every entry of {key} must be a string, got {v}")
                    })?);
                }
                all.join(",")
            }
            Some(other) => return Err(format!("{key} must be an array of strings, got {other}")),
        };
        Ok(Some(joined).filter(|j| !j.trim().is_empty()))
    }
}

/// One path segment. The value comes from a model, and a `/` or a `?` in it
/// must not become part of the request's shape.
fn segment(raw: &str) -> String {
    raw.bytes().fold(String::new(), |mut out, b| {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') && raw != ".." {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
        out
    })
}

/// Run a tool whose name and arguments [`check`] accepted.
pub(super) async fn run(t: &ProjectTools<'_>, name: &str, given: &Value) -> Result<String, String> {
    let Some(tool) = TOOLS.iter().find(|x| x.name == name) else {
        return Err(format!("there is no tool called {name:?}"));
    };
    let a = Args { tool, given };
    match name {
        "find_runs" => find_runs(t, &a).await,
        "get_run" => get_run(t, &a).await,
        "run_stats" => run_stats(t, &a).await,
        "find_spans" => find_spans(t, &a).await,
        "find_scores" => find_scores(t, &a).await,
        "experiments" => experiments(t, &a).await,
        "workflow_runs" => workflow_runs(t, &a).await,
        "step_cause" => step_cause(t, &a).await,
        "prompts" => prompts(t, &a).await,
        _ => search_docs(&a),
    }
}

impl ProjectTools<'_> {
    fn project(&self, a: &Args<'_>) -> Result<String, String> {
        a.text("project").map_or_else(|| self.api.project(), |p| Ok(p.to_owned()))
    }

    /// The query every windowed search starts from.
    fn window(
        &self,
        a: &Args<'_>,
        limit: usize,
    ) -> Result<(String, Vec<(String, String)>), String> {
        let project = self.project(a)?;
        let mut q =
            vec![("project".to_owned(), project.clone()), ("limit".to_owned(), limit.to_string())];
        q.extend(a.filters(&[])?);
        if !q.iter().any(|(k, _)| k == "from") {
            q.push(("from".to_owned(), "-24h".to_owned()));
        }
        Ok((project, q))
    }
}

/// How the filters of a call read in a heading.
fn said(query: &[(String, String)]) -> String {
    let shown = query.iter().filter(|(k, _)| k != "project" && k != "limit" && k != "cursor");
    shown.map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join(", ")
}

async fn find_runs(t: &ProjectTools<'_>, a: &Args<'_>) -> Result<String, String> {
    let (project, q) = t.window(a, a.limit(20, 100)?)?;
    let page: TraceListResponse = t.get("/v1/api/traces", &q).await?;
    let mut text = render_run_list(&page, &project, &said(&q));
    if page.traces.is_empty() {
        text.push_str(&elsewhere(t, &project).await);
    }
    Ok(text)
}

/// The other projects this key reads that hold data. An app that names its own
/// project in code, which wins over the environment, stores its runs there.
async fn elsewhere(t: &ProjectTools<'_>, project: &str) -> String {
    let Ok(mut names) = t.get::<Vec<String>>("/v1/api/projects", &[]).await else {
        return String::new();
    };
    names.retain(|n| n != project);
    if names.is_empty() {
        return String::new();
    }
    let shown = names.iter().take(20).map(|n| format!("{n:?}")).collect::<Vec<_>>().join(", ");
    format!("\nOther projects with data: {shown}.")
}

async fn get_run(t: &ProjectTools<'_>, a: &Args<'_>) -> Result<String, String> {
    let trace_id = a.need("trace_id")?;
    let project = t.project(a)?;
    let filters = a.filters(&["trace_id"])?;
    let payloads = filters.iter().find(|(k, _)| k == "payloads").map_or("all", |(_, v)| v);
    let chars = a.whole("max_payload_chars")?.unwrap_or(DEFAULT_PAYLOAD_CHARS).clamp(1, 20_000);
    let q = vec![
        ("project".to_owned(), project.clone()),
        ("include".to_owned(), "logs,scores,feedback".to_owned()),
    ];
    let path = format!("/v1/api/traces/{}", segment(trace_id));
    let detail: TraceDetail = match t.get(&path, &q).await {
        Ok(detail) => detail,
        Err(e) if e.starts_with("Nothing found") => {
            return Err(format!(
                "{e} No run {trace_id:?} in project {project:?}. Check the project, or search \
                 for the run with find_runs.{}",
                elsewhere(t, &project).await
            ))
        }
        Err(e) => return Err(e),
    };
    Ok(render_run(&detail, &project, payloads, usize::try_from(chars).unwrap_or(1)))
}

async fn run_stats(t: &ProjectTools<'_>, a: &Args<'_>) -> Result<String, String> {
    let limit = a.limit(10, 50)?;
    let (project, mut q) = t.window(a, limit)?;
    q.retain(|(k, _)| k != "limit");
    let summary: AnalyticsSummary = t.get("/v1/api/analytics/summary", &q).await?;
    Ok(render_stats(&summary, &project, a.text("group_by"), limit))
}

async fn find_spans(t: &ProjectTools<'_>, a: &Args<'_>) -> Result<String, String> {
    let (project, q) = t.window(a, a.limit(20, 100)?)?;
    let page: SpanListResponse = t.get("/v1/api/spans", &q).await?;
    let mut out = Out::default();
    let n = page.spans.len() as u64;
    out.line(format!("{} in project {project:?}, matching {}.", plural(n, "step"), said(&q)));
    if n == 0 {
        out.line("Widen the window with since (-7d), or drop a filter.");
        return Ok(out.finish());
    }
    out.blank();
    let now = OffsetDateTime::now_utc();
    let mut table = Table::new(
        &["trace_id", "age", "kind", "status", "duration", "cost", "name", "error"],
        &[false, true, false, false, true, true, false, false],
    );
    for s in &page.spans {
        let cost = s.cost.as_ref().and_then(|c| c.total_cost);
        table.row(vec![
            s.trace_id.clone(),
            fmt_age(s.start_time, now),
            s.kind.as_str().to_owned(),
            s.status.as_str().to_owned(),
            s.duration_ns.map_or_else(|| "running".to_owned(), fmt_ns),
            cost.map_or_else(|| "-".to_owned(), fmt_money),
            s.model.as_ref().map_or_else(|| s.name.clone(), |m| format!("{} ({m})", s.name)),
            s.error.as_ref().map_or_else(String::new, |e| one_line(&e.message, 120)),
        ]);
    }
    out.lines(table.render(""));
    out.more(page.page.next_cursor.as_deref());
    out.line("Pass a trace_id to get_run to see the step inside its run.");
    Ok(out.finish())
}

async fn find_scores(t: &ProjectTools<'_>, a: &Args<'_>) -> Result<String, String> {
    let (project, q) = t.window(a, a.limit(30, 100)?)?;
    let page: ScoreListResponse = t.get("/v1/api/scores", &q).await?;
    let mut out = Out::default();
    let n = page.scores.len() as u64;
    out.line(format!("{} in project {project:?}, matching {}.", plural(n, "score"), said(&q)));
    if n == 0 {
        out.line("Widen the window with since (-7d), or drop a filter.");
        return Ok(out.finish());
    }
    out.blank();
    let now = OffsetDateTime::now_utc();
    let mut table = Table::new(
        &["scorer", "value", "age", "trace_id", "reason"],
        &[false, true, true, false, false],
    );
    for s in &page.scores {
        table.row(vec![
            s.scorer_id.clone(),
            format!("{:.3}", s.value),
            fmt_age(s.timestamp, now),
            s.trace_id.clone().unwrap_or_else(|| "-".to_owned()),
            s.reason.as_deref().map_or_else(String::new, |r| one_line(r, 200)),
        ]);
    }
    out.lines(table.render(""));
    out.more(page.page.next_cursor.as_deref());
    Ok(out.finish())
}

async fn experiments(t: &ProjectTools<'_>, a: &Args<'_>) -> Result<String, String> {
    let project = ("project".to_owned(), t.project(a)?);
    let mut out = Out::default();
    match (a.text("experiment_id"), a.text("baseline")) {
        (None, Some(_)) => Err("name the experiment to compare in `experiment_id`".to_owned()),
        (Some(candidate), Some(baseline)) => {
            let q = vec![
                project,
                ("baseline".to_owned(), baseline.to_owned()),
                ("candidate".to_owned(), candidate.to_owned()),
            ];
            let c: ExperimentComparison = t.get("/v1/api/experiments/compare", &q).await?;
            out.line(format!(
                "{candidate} {} {baseline}.",
                if c.regressed { "is worse than" } else { "did not regress against" }
            ));
            out.blank();
            let mut table = Table::new(
                &["scorer", "baseline", "candidate", "change", "95% interval", "verdict"],
                &[false, true, true, true, true, false],
            );
            let number = |v: Option<f64>| v.map_or_else(|| "-".to_owned(), |v| format!("{v:.3}"));
            for s in &c.scorers {
                let interval = match (s.ci_low, s.ci_high) {
                    (Some(l), Some(h)) => format!("{l:+.3} to {h:+.3}"),
                    _ => "-".to_owned(),
                };
                table.row(vec![
                    s.scorer_id.clone(),
                    format!("{} (n={})", number(s.baseline_mean), s.baseline_n),
                    format!("{} (n={})", number(s.candidate_mean), s.candidate_n),
                    s.delta.map_or_else(|| "-".to_owned(), |d| format!("{d:+.3}")),
                    interval,
                    match (s.regressed, s.decidable) {
                        (true, _) => "worse",
                        (false, true) => "not worse",
                        (false, false) => "too few to say",
                    }
                    .to_owned(),
                ]);
            }
            out.lines(table.render(""));
            Ok(out.finish())
        }
        (Some(id), None) => {
            let path = format!("/v1/api/experiments/{}/results", segment(id));
            let r: ExperimentResults = t.get(&path, &[project]).await?;
            out.line(format!(
                "Experiment {id}: {}, {} failed.",
                plural(u64::from(r.runs), "run"),
                r.failed
            ));
            out.blank();
            let whole = |v: Value| clip(&payload_text(&v), 12_000);
            out.line("Scorers:");
            out.line(whole(json!(r.scorers)));
            out.blank();
            out.line("Cases:");
            out.line(whole(json!(r.items)));
            Ok(out.finish())
        }
        (None, None) => {
            let mut all: Vec<Experiment> = t.get("/v1/api/experiments", &[project]).await?;
            all.sort_by_key(|e| std::cmp::Reverse(e.started_at));
            out.line(format!("{}, newest first.", plural(all.len() as u64, "experiment")));
            out.blank();
            let mut table = Table::new(
                &["experiment_id", "status", "started", "cases", "dataset", "name"],
                &[false, false, false, true, false, false],
            );
            for e in all.iter().take(30) {
                table.row(vec![
                    e.experiment_id.clone(),
                    e.status.as_str().to_owned(),
                    e.started_at.map_or_else(|| "-".to_owned(), fmt_time),
                    fmt_count(u64::from(e.item_count)),
                    e.dataset_id.clone(),
                    e.name.clone(),
                ]);
            }
            out.lines(table.render(""));
            out.blank();
            out.line("Pass an experiment_id for its results, and a baseline to compare the two.");
            Ok(out.finish())
        }
    }
}

async fn workflow_runs(t: &ProjectTools<'_>, a: &Args<'_>) -> Result<String, String> {
    let mut out = Out::default();
    let now = OffsetDateTime::now_utc();
    if let Some(id) = a.text("run_id") {
        let d: RunDetail = t.get(&format!("/v1/api/runs/{}", segment(id)), &[]).await?;
        let r = &d.run;
        out.line(format!(
            "Run {} of {} v{}: {}, {} used, {}. Started {}.",
            r.run_id,
            r.definition_id,
            r.definition_version,
            r.status.as_str(),
            plural(u64::from(r.steps_used), "step"),
            fmt_money(r.cost_usd),
            fmt_time(r.created_at)
        ));
        out.line(format!("Its trace is {}, for get_run.", r.trace_id));
        if let Some(e) = &r.error {
            out.line(format!("Error: {}", one_line(e, 1000)));
        }
        out.blank();
        let mut table = Table::new(
            &["step", "attempt", "kind", "status", "took", "error"],
            &[false, true, false, false, true, false],
        );
        for s in &d.attempts {
            let took = s.started_at.zip(s.ended_at).map(|(from, to)| to - from);
            let ns = took.and_then(|t| u64::try_from(t.whole_nanoseconds()).ok());
            table.row(vec![
                s.step_key.clone(),
                s.attempt.to_string(),
                s.kind.as_str().to_owned(),
                s.status.as_str().to_owned(),
                ns.map_or_else(|| "-".to_owned(), fmt_ns),
                s.error.as_ref().map_or_else(String::new, |e| one_line(&e.message, 300)),
            ]);
        }
        out.lines(table.render(""));
        for (what, held) in [("Waits for", json!(d.waits)), ("Timers", json!(d.timers))] {
            if held.as_array().is_some_and(|h| !h.is_empty()) {
                out.blank();
                out.line(format!("{what}:"));
                out.line(clip(&payload_text(&held), 2000));
            }
        }
        for (what, value) in [("Input", &r.input), ("Output", &r.output)] {
            if let Some(v) = value {
                out.blank();
                out.line(format!("{what}:"));
                out.line(clip(&payload_text(v), 4000));
            }
        }
        out.blank();
        out.line("Pass a step to step_cause to see where its input came from.");
        return Ok(out.finish());
    }
    let project = t.project(a)?;
    let mut q = vec![
        ("project".to_owned(), project.clone()),
        ("limit".to_owned(), a.limit(20, 100)?.to_string()),
    ];
    q.extend(a.filters(&["run_id"])?);
    let page: RunListResponse = t.get("/v1/api/runs", &q).await?;
    let n = page.runs.len() as u64;
    out.line(format!("{} in project {project:?}, newest first.", plural(n, "workflow run")));
    if n == 0 {
        return Ok(out.finish());
    }
    out.blank();
    let mut table = Table::new(
        &["run_id", "age", "status", "steps", "cost", "workflow", "error"],
        &[false, true, false, true, true, false, false],
    );
    for r in &page.runs {
        table.row(vec![
            r.run_id.clone(),
            fmt_age(r.created_at, now),
            r.status.as_str().to_owned(),
            fmt_count(u64::from(r.steps_used)),
            fmt_money(r.cost_usd),
            format!("{} v{}", r.definition_id, r.definition_version),
            r.error.as_deref().map_or_else(String::new, |e| one_line(e, 120)),
        ]);
    }
    out.lines(table.render(""));
    out.more(page.page.next_cursor.as_deref());
    out.line("Pass a run_id to read its steps.");
    Ok(out.finish())
}

async fn step_cause(t: &ProjectTools<'_>, a: &Args<'_>) -> Result<String, String> {
    let (run, step) = (a.need("run_id")?, a.need("step")?);
    let q = vec![("step".to_owned(), step.to_owned())];
    let c: StepCause = t.get(&format!("/v1/api/runs/{}/cause", segment(run)), &q).await?;
    let mut out = Out::default();
    let attempts = plural(u64::from(c.attempts), "attempt");
    out.line(format!("Step {} is {} after {attempts}.", c.step_key, c.status.as_str()));
    if let Some(e) = &c.error {
        out.line(format!("Error: {}", one_line(&e.message, 1000)));
    }
    out.blank();
    if c.chain.is_empty() {
        out.line("It used the output of no earlier step, so the fault is in the step or in the run's own input.");
        return Ok(out.finish());
    }
    out.line("What it used, nearest first:");
    let mut table = Table::new(
        &["step", "status", "attempts", "read as", "by", "value"],
        &[false, false, true, false, false, false],
    );
    for l in &c.chain {
        let kind = l.value_kind.map_or("unknown", |k| k.as_str());
        let empty = if l.value_empty == Some(true) { ", empty" } else { "" };
        let silent = if l.silent_producer { ", succeeded without a usable value" } else { "" };
        table.row(vec![
            l.step_key.clone(),
            l.status.as_str().to_owned(),
            l.attempts.to_string(),
            l.template_path.clone(),
            l.consumed_by.clone(),
            format!("{kind}{empty}{silent}"),
        ]);
    }
    out.lines(table.render(""));
    if c.truncated {
        out.line("The chain goes further back than this.");
    }
    if let Some(l) = c.chain.iter().find(|l| l.silent_producer) {
        out.blank();
        out.line(format!("Look at {} first: it succeeded and gave nothing usable.", l.step_key));
    }
    Ok(out.finish())
}

async fn prompts(t: &ProjectTools<'_>, a: &Args<'_>) -> Result<String, String> {
    let project = ("project".to_owned(), t.project(a)?);
    let mut out = Out::default();
    let labels = |p: &Prompt| {
        if p.labels.is_empty() {
            "-".to_owned()
        } else {
            p.labels.join(", ")
        }
    };
    let Some(name) = a.text("name") else {
        let all: Vec<Prompt> = t.get("/v1/api/prompts", &[project]).await?;
        out.line(format!("{}.", plural(all.len() as u64, "stored prompt")));
        out.blank();
        let mut table =
            Table::new(&["name", "newest", "labels", "variables"], &[false, true, false, false]);
        for p in &all {
            let version = p.version.to_string();
            table.row(vec![p.name.clone(), version, labels(p), p.variables.join(", ")]);
        }
        out.lines(table.render(""));
        return Ok(out.finish());
    };
    let path = format!("/v1/api/prompts/{}", segment(name));
    let mut q = vec![project.clone()];
    q.extend(a.filters(&["name"])?);
    let p: Prompt = t.get(&path, &q).await?;
    let history: PromptVersionsResponse = t.get(&format!("{path}/versions"), &[project]).await?;
    out.line(format!(
        "{} version {}, stored {}. Labels: {}.",
        p.name,
        p.version,
        fmt_time(p.created_at),
        labels(&p)
    ));
    if !p.variables.is_empty() {
        out.line(format!("Variables: {}.", p.variables.join(", ")));
    }
    out.blank();
    if let Some(template) = &p.template {
        out.line(clip(template, 12_000));
    }
    if let Some(messages) = &p.messages {
        out.line(clip(&payload_text(messages), 12_000));
    }
    if let Some(config) = &p.config {
        out.blank();
        out.line(format!("Settings: {config}"));
    }
    out.blank();
    out.line("Versions:");
    for v in history.versions.iter().take(20) {
        let note = v.note.as_deref().map_or_else(String::new, |n| format!(" {}", one_line(n, 160)));
        out.line(format!("  {} {} [{}]{note}", v.version, fmt_time(v.created_at), labels(v)));
    }
    Ok(out.finish())
}

fn search_docs(a: &Args<'_>) -> Result<String, String> {
    let query = a.need("query")?;
    let hits = docs::search(query, a.limit(4, 10)?).ok_or_else(|| {
        "this build of mcpd has no documentation compiled in, because it was built without its \
         interface. The same pages are at https://mcpd.sh/docs"
            .to_owned()
    })?;
    let mut out = Out::default();
    if hits.is_empty() {
        out.line(format!("Nothing in the documentation mentions {query:?}. Try other words."));
        return Ok(out.finish());
    }
    for h in hits {
        let title = if h.heading == h.page { h.page } else { format!("{}: {}", h.page, h.heading) };
        out.line(format!("{title} ({})", h.path));
        out.line(h.excerpt);
        out.blank();
    }
    Ok(out.finish())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tool_says_what_it_takes_and_only_reads() {
        let tools = catalogue();
        assert_eq!(tools.len(), 10, "an agent picks badly from a long list");
        for t in &tools {
            assert!(t["description"].as_str().unwrap().len() > 80, "{}", t["name"]);
            assert_eq!(t["inputSchema"]["additionalProperties"], false);
            assert_eq!(t["annotations"]["readOnlyHint"], true);
            for (name, p) in t["inputSchema"]["properties"].as_object().unwrap() {
                assert!(p["description"].is_string(), "{}: {name}", t["name"]);
            }
        }
    }

    #[test]
    fn an_unknown_tool_or_argument_is_refused_by_name() {
        let e = check("get_run", &json!({ "trace": "abc" })).unwrap_err();
        assert!(e.message.contains("\"trace\"") && e.message.contains("trace_id"), "{}", e.message);
        assert!(check("get_run", &json!({ "trace_id": "abc" })).is_ok());
        assert!(check("drop_table", &json!({})).unwrap_err().message.contains("find_runs"));
    }

    fn args(name: &str, given: &'static str) -> Args<'static> {
        let given: &'static Value = Box::leak(Box::new(serde_json::from_str(given).unwrap()));
        Args { tool: TOOLS.iter().find(|t| t.name == name).unwrap(), given }
    }

    #[test]
    fn filters_become_the_parameters_the_api_takes() {
        let a = args(
            "find_runs",
            r#"{"since":"-1h","tags":["a","b"],"min_duration_ms":"20","q":" x ","limit":5}"#,
        );
        let pairs: Vec<String> =
            a.filters(&[]).unwrap().into_iter().map(|(k, v)| format!("{k}={v}")).collect();
        assert_eq!(pairs, ["q=x", "tags=a,b", "from=-1h", "min_duration_ms=20"]);
        assert_eq!(a.limit(20, 100).unwrap(), 5);
        assert!(args("find_runs", r#"{"status":"bad"}"#).filters(&[]).unwrap_err().contains("ok"));
        assert!(args("find_runs", r#"{"limit":"many"}"#).limit(20, 100).is_err());
    }

    #[test]
    fn a_model_cannot_write_the_path_of_a_request() {
        assert_eq!(segment("../../x?project=y"), "..%2F..%2Fx%3Fproject%3Dy");
        assert_eq!(segment(".."), "%2E%2E");
        assert_eq!(segment("greet-v1.2"), "greet-v1.2");
    }
}
