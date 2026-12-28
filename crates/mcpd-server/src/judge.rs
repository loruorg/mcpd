//! Judged evaluation: a model grades a stored run.
//!
//! The deterministic scorers in `mcpd_core::scoring` are ordinary code. They
//! cost nothing, never leave the process, and give the same answer twice. A
//! judge does none of those things, and that is the whole reason it is a
//! separate module with its own configuration: turning it on spends money on
//! every run it reads, so it is off until somebody says otherwise, and it never
//! runs unless a scorer is named explicitly.
//!
//! ## Why an OpenAI-shaped request
//!
//! `POST /v1/chat/completions` is not chosen out of preference for a vendor. It
//! is the shape that Ollama, vLLM, llama.cpp, LM Studio, OpenRouter, Together,
//! Groq and the major hosted providers all accept, so one implementation
//! reaches a laptop running a local model and a production gateway alike. The
//! same reasoning as forwarding: one protocol beats eleven integrations that go
//! stale.
//!
//! ## What it refuses to do
//!
//! A judge that returns a number it did not derive is worse than no judge,
//! because it looks like evidence. So a reply that is not the JSON that was
//! asked for is a decline with the reason attached, never a default score, and
//! a value outside the declared scale is a decline rather than a clamp.

use crate::model::{complete, truncate, CallError, Model, Reply, REPLY_BYTES_MAX};
use crate::state::AppState;
use mcpd_core::judged::{Judged, StepDecline};
use mcpd_core::scoring::{judge_request, judge_thread_request, ScorerConfig, Target};
use mcpd_core::{
    Correlation, Score, ScoreSource, ScorerScope, Span, SpanKind, SpanLink, SpanStatus,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use time::OffsetDateTime;

/// A judged score and the model call that produced it.
///
/// The call is kept so it can be stored as a run of its own: a score that
/// looks wrong is debugged by reading the prompt the judge was given and the
/// reply it wrote, like any other model call.
#[derive(Debug, Clone)]
pub struct Graded {
    /// The score, with no `score_trace_id` yet.
    pub score: Score,
    /// The model call behind it.
    pub call: JudgeCall,
}

/// One judge call, as a scorer run records it.
#[derive(Debug, Clone)]
pub struct JudgeCall {
    /// The prompt the judge was sent.
    pub prompt: String,
    /// The reply it wrote.
    pub reply: String,
    /// Which model answered.
    pub model: String,
    /// What the endpoint reported it used.
    pub usage: Option<mcpd_core::TokenUsage>,
    /// When the first attempt started.
    pub started: OffsetDateTime,
    /// When the reply arrived.
    pub ended: OffsetDateTime,
}

impl Graded {
    /// The `scorer_run` span for this score, and the score pointing at it.
    ///
    /// A trace of its own, not a step inside the run it scored: adding the
    /// judge's tokens and cost to the scored run would change the very
    /// figures a reader compares runs by. A link names the scored run, and
    /// the span carries the scored run's correlation, its thread left out, so
    /// it lands in the same project and environment.
    #[must_use]
    pub fn into_parts(mut self) -> (Score, Span) {
        let trace_id = mcpd_core::ids::new_trace_id();
        let started = self.call.started;
        let ended = self.call.ended.max(started);
        let span = Span {
            trace_id: trace_id.clone(),
            span_id: mcpd_core::ids::new_span_id(),
            parent_span_id: None,
            external_parent_span_id: None,
            name: format!("score {}", self.score.scorer_id),
            kind: SpanKind::ScorerRun,
            status: SpanStatus::Ok,
            start_time: started,
            end_time: Some(ended),
            duration_ns: u64::try_from((ended - started).whole_nanoseconds()).ok(),
            is_root: true,
            is_event: false,
            entity_kind: Some(mcpd_core::EntityKind::Scorer),
            entity_id: Some(self.score.scorer_id.clone()),
            entity_name: Some(self.score.scorer_id.clone()),
            input: Some(serde_json::json!({ "prompt": self.call.prompt })),
            output: Some(serde_json::json!({
                "reply": self.call.reply,
                "value": self.score.value,
                "reason": self.score.reason,
            })),
            attributes: Some(serde_json::json!({ "mcpd.score_id": self.score.score_id })),
            metadata: None,
            usage: self.call.usage.clone(),
            cost: self.score.cost.clone(),
            model_parameters: None,
            time_to_first_token_ms: None,
            finish_reason: None,
            outcome: None,
            tool_version: None,
            mcp_server: None,
            error: None,
            links: self.score.trace_id.clone().map(|t| {
                vec![SpanLink {
                    trace_id: t,
                    span_id: self.score.span_id.clone(),
                    kind: Some("scores".to_owned()),
                    attributes: None,
                }]
            }),
            tags: None,
            // Not the thread: the call is no turn of the conversation, and a
            // thread is listed by its turns.
            correlation: mcpd_core::Correlation {
                thread_id: None,
                ..self.score.correlation.clone()
            },
            model: Some(self.call.model.clone()),
            provider: None,
            received_at: OffsetDateTime::now_utc(),
            ingest_key: None,
        };
        self.score.score_trace_id = Some(trace_id);
        (self.score, span)
    }
}

/// Where the judge sends its prompt.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JudgeConfig {
    /// Base URL of an OpenAI-compatible API, without the path. `/v1/chat/completions`
    /// is appended, so `http://localhost:11434/v1` reaches Ollama.
    pub endpoint: String,
    /// Which model grades. A judge's answers are only comparable to answers
    /// from the same model, which is why this is recorded on every score.
    pub model: String,
    /// Sent as `Authorization: Bearer`. Empty for a local model that wants none.
    #[serde(default)]
    pub api_key: String,
    /// The criteria this deployment can grade against, by scorer id.
    ///
    /// A fixed set rather than free text on the request: a scorer id is stored
    /// on every score it produces and is what later comparisons group by, so
    /// letting each call invent both the id and the question would produce a
    /// column nobody can trust.
    #[serde(default)]
    pub criteria: std::collections::BTreeMap<String, String>,
    /// The longest one grading call may take, in seconds, from connecting to
    /// the last byte of the reply. A run that is not graded in time is
    /// declined as unreachable, with this key named.
    ///
    /// Its own setting because a model is slower than anything else the daemon
    /// calls. Grading shared the ten seconds the forwarding client allows a
    /// collector, which a local model reading a long run can need several
    /// times over, and the only way to change it was to rebuild.
    #[serde(default = "default_timeout")]
    pub timeout_seconds: u64,
}

/// How long a grading call may take when the config file does not say.
pub const DEFAULT_TIMEOUT_SECONDS: u64 = 30;

/// The longest a grading call may be allowed, in seconds: five minutes. Past
/// it a stalled endpoint holds a scoring request open for longer than any
/// client waits for an answer.
pub const TIMEOUT_SECONDS_MAX: u64 = 300;

const fn default_timeout() -> u64 {
    DEFAULT_TIMEOUT_SECONDS
}

impl JudgeConfig {
    /// Refuse a timeout that cannot work: zero gives no call time to connect,
    /// and one past the bound outlasts every client.
    ///
    /// # Errors
    /// Returns a message naming the key and the range it must be in.
    pub fn check(&self) -> Result<(), String> {
        if self.timeout_seconds == 0 || self.timeout_seconds > TIMEOUT_SECONDS_MAX {
            return Err(format!(
                "judge.timeout_seconds must be from 1 to {TIMEOUT_SECONDS_MAX}, got {}; omit it \
                 for the default of {DEFAULT_TIMEOUT_SECONDS}",
                self.timeout_seconds
            ));
        }
        Ok(())
    }
}

/// The subset of a chat completion mcpd reads.
/// What a judge is asked to reply with.
#[derive(Deserialize)]
struct Verdict {
    value: f64,
    #[serde(default)]
    reason: String,
}

/// What grades a project's runs: a model, and the criteria it can grade
/// against.
///
/// The model is the project's own when it has set one, and the daemon's
/// otherwise. The criteria are the daemon's either way: they come with the
/// deployment, and a project adds its own as stored scorer definitions.
#[derive(Debug, Clone)]
pub struct Judge {
    /// What is asked.
    pub model: Model,
    /// The criteria in the configuration file, by scorer id.
    pub criteria: std::collections::BTreeMap<String, String>,
}

impl Judge {
    /// The judge of `project`, or `None` when neither it nor the daemon has
    /// one.
    ///
    /// # Errors
    /// As [`crate::model::for_project`].
    pub async fn of(state: &AppState, project: &str) -> crate::error::ApiResult<Option<Self>> {
        let criteria = state.config.judge.as_ref().map(|j| j.criteria.clone()).unwrap_or_default();
        let model = crate::model::for_project(state, project).await?;
        Ok(model.map(|model| Self { model, criteria }))
    }
}

/// The longest one judged call of `project` may take, in seconds.
pub async fn seconds_per_call(state: &AppState, project: &str) -> u64 {
    let model = grader(state, project).await;
    model.map_or(DEFAULT_TIMEOUT_SECONDS, |m| m.timeout_seconds).max(1)
}

/// Why a judged score was not produced.
///
/// Every arm names something a reader can act on. "the judge failed" would send
/// somebody to the logs to work out which of these it was.
#[derive(Debug)]
pub enum Declined {
    /// No judge is configured, so a judged scorer cannot run at all.
    NotConfigured,
    /// The run holds no answer to grade.
    NothingToGrade,
    /// The model could not be reached, or refused the request.
    Unreachable(String),
    /// The model answered with something other than the JSON it was asked for.
    Unparsable(String),
    /// The model answered outside the scale it was given.
    OutOfScale(f64),
    /// The reply was larger than [`REPLY_BYTES_MAX`], so it was not read.
    Oversized,
    /// The request deadline had too little time left to make the call.
    OutOfTime,
    /// A step of a judged-library scorer could not produce what the next
    /// step needs.
    Step(StepDecline),
}

impl From<CallError> for Declined {
    fn from(e: CallError) -> Self {
        match e {
            CallError::Unreachable(why) => Self::Unreachable(why),
            CallError::Unparsable(why) => Self::Unparsable(why),
            CallError::Oversized => Self::Oversized,
            CallError::OutOfTime => Self::OutOfTime,
        }
    }
}

impl std::fmt::Display for Declined {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotConfigured => {
                write!(
                    f,
                    "no judge is configured; an admin can set a model for the project, or the \
                     operator can set `judge` in the config file"
                )
            }
            Self::NothingToGrade => write!(f, "the run recorded no answer to grade"),
            Self::Unreachable(e) => write!(f, "the judge model could not be reached: {e}"),
            Self::Unparsable(s) => {
                write!(f, "the judge did not answer with the JSON it was asked for: {s}")
            }
            Self::OutOfScale(v) => {
                write!(f, "the judge answered {v}, which is outside the 0 to 1 scale it was given")
            }
            Self::Oversized => write!(
                f,
                "the judge's reply was larger than the {REPLY_BYTES_MAX} bytes mcpd reads; a \
                 verdict is a few hundred bytes, so check that the endpoint is an \
                 OpenAI-compatible API"
            ),
            Self::OutOfTime => write!(
                f,
                "the request deadline left no time to call the judge for this run; send fewer \
                 runs per request, or raise --request-timeout-seconds"
            ),
            Self::Step(d) => write!(f, "{d}"),
        }
    }
}

/// Pull the JSON object out of a model's reply.
///
/// Models wrap JSON in prose and in fenced code blocks however firmly they are
/// asked not to, so the first balanced `{...}` is taken rather than requiring
/// the whole reply to parse. Anything with no object in it at all is a decline.
fn extract_json(reply: &str) -> Option<&str> {
    let start = reply.find('{')?;
    let mut depth = 0_i32;
    let mut in_string = false;
    let mut escaped = false;
    for (i, c) in reply[start..].char_indices() {
        if in_string {
            match c {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '"' => in_string = false,
                _ => {}
            }
            continue;
        }
        match c {
            '"' => in_string = true,
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&reply[start..=start + i]);
                }
            }
            _ => {}
        }
    }
    None
}

/// Send one prompt to the judge and read the reply.
async fn chat(
    state: &Arc<AppState>,
    model: &Model,
    prompt: &str,
    latest: std::time::Instant,
) -> Result<Reply, Declined> {
    let body = serde_json::json!({
        // Zero, because a judge that gives a different number for the same
        // run each time cannot be compared with itself, which is the only
        // thing scores are for.
        "temperature": 0,
        "messages": [{ "role": "user", "content": prompt }],
    });
    let body = body.as_object().cloned().unwrap_or_default();
    Ok(complete(state, model, &body, latest).await?)
}

/// The model that grades a project's runs.
async fn grader(state: &AppState, project: &str) -> Result<Model, Declined> {
    crate::model::for_project(state, project)
        .await
        .map_err(|e| Declined::Unreachable(e.to_string()))?
        .ok_or(Declined::NotConfigured)
}

/// What a judge call cost, priced with the daemon's own book, and the record
/// of the call kept on the score.
fn call_record(
    state: &AppState,
    model: &Model,
    reply: &Reply,
) -> (Option<mcpd_core::Cost>, serde_json::Value) {
    let cost = reply
        .usage
        .as_ref()
        .and_then(|u| mcpd_core::cost::compute(&state.price_book, &model.name, u));
    let record = serde_json::json!({
        "model": model.name,
        "attempts": reply.attempts,
        "usage": reply.usage,
    });
    (cost, record)
}

/// What one judged call is about, and when it has to be done.
pub struct Subject<'a> {
    /// The run, or the step read as one, with the runs before it for a scorer
    /// that reads a conversation.
    pub target: &'a Target<'a>,
    /// The run a score is stored on.
    pub trace_id: &'a str,
    /// The step it is about, when it is one step.
    pub span_id: Option<&'a str>,
    /// What the score inherits.
    pub correlation: &'a Correlation,
    /// When the pass began, which every score of it carries.
    pub now: OffsetDateTime,
    /// When the call must have finished.
    pub latest: std::time::Instant,
}

/// Grade one run against a criterion's text, under a scorer id and version.
///
/// The criterion is one from the config file, or a stored judge definition's
/// prompt. With [`ScorerScope::Thread`] it is asked of the conversation.
///
/// # Errors
/// Returns [`Declined`] rather than an error type, because none of these is a
/// server fault: each is a reason the caller should see next to the run it
/// applies to.
pub async fn grade_criterion(
    state: &Arc<AppState>,
    scorer_id: &str,
    criterion: &str,
    version: &str,
    scope: ScorerScope,
    subject: &Subject<'_>,
) -> Result<Graded, Declined> {
    let model = &grader(state, &subject.correlation.project).await?;

    // Nothing to grade is a decline, not a zero. A run with no answer has not
    // scored badly on relevance; it has not been measured.
    let req = match scope {
        ScorerScope::Run if subject.target.output_text().is_some_and(|t| !t.trim().is_empty()) => {
            judge_request(scorer_id, criterion, subject.target)
        }
        ScorerScope::Run => return Err(Declined::NothingToGrade),
        ScorerScope::Thread => judge_thread_request(scorer_id, criterion, subject.target)
            .ok_or(Declined::NothingToGrade)?,
    };
    let started = OffsetDateTime::now_utc();
    let reply = chat(state, model, &req.prompt, subject.latest).await?;
    let ended = OffsetDateTime::now_utc();

    let json = extract_json(&reply.content)
        .ok_or_else(|| Declined::Unparsable(truncate(&reply.content)))?;
    let verdict: Verdict =
        serde_json::from_str(json).map_err(|_| Declined::Unparsable(truncate(&reply.content)))?;

    if !verdict.value.is_finite() || verdict.value < req.min || verdict.value > req.max {
        return Err(Declined::OutOfScale(verdict.value));
    }
    let (cost, call) = call_record(state, model, &reply);
    let judge_call = JudgeCall {
        prompt: req.prompt.clone(),
        reply: reply.content.clone(),
        model: model.name.clone(),
        usage: reply.usage.clone(),
        started,
        ended,
    };

    let score = Score {
        score_id: mcpd_core::ids::new_trace_id(),
        trace_id: Some(subject.trace_id.to_owned()),
        span_id: subject.span_id.map(str::to_owned),
        scorer_id: scorer_id.to_owned(),
        // For a configured criterion the model is the version: two scores
        // from different judges are not comparable, and this is what says so
        // on the record. A stored definition adds its own number to it.
        scorer_version: Some(version.to_owned()),
        source: ScoreSource::Offline,
        value: verdict.value,
        min: Some(req.min),
        max: Some(req.max),
        label: None,
        reason: (!verdict.reason.trim().is_empty()).then_some(verdict.reason),
        score_trace_id: None,
        cost,
        metadata: Some(serde_json::json!({ "judge": call })),
        timestamp: subject.now,
        correlation: subject.correlation.clone(),
    };
    Ok(Graded { score, call: judge_call })
}

/// Grade one run with a scorer from the judged library, in its four steps.
///
/// The model is called once, at the analyze step. A decline names the step
/// it happened at, and the score keeps every itemised verdict, so the number
/// can be checked against the workings. `id` is what the scores are stored
/// under: the rubric's own, or a stored definition's.
///
/// # Errors
/// [`Declined`] as for [`grade_criterion`], and [`Declined::Step`] for a step that could
/// not produce what the next one needs.
pub async fn grade_judged(
    state: &Arc<AppState>,
    scorer: Judged,
    id: &str,
    version: &str,
    config: &ScorerConfig,
    subject: &Subject<'_>,
) -> Result<Graded, Declined> {
    let model = &grader(state, &subject.correlation.project).await?;
    let inputs = scorer.preprocess(subject.target, config).map_err(Declined::Step)?;
    let prompt = scorer.analyze_prompt(&inputs);
    let started = OffsetDateTime::now_utc();
    let reply = chat(state, model, &prompt, subject.latest).await?;
    let ended = OffsetDateTime::now_utc();
    let json = extract_json(&reply.content).ok_or_else(|| {
        Declined::Step(StepDecline {
            step: "analyze",
            reason: format!("the judge did not answer with JSON: {}", truncate(&reply.content)),
        })
    })?;
    let items = scorer.parse_analysis(json).map_err(Declined::Step)?;
    let (value, reason) = scorer.score(&items, &inputs).map_err(Declined::Step)?;
    let (cost, call) = call_record(state, model, &reply);
    let judge_call = JudgeCall {
        prompt,
        reply: reply.content.clone(),
        model: model.name.clone(),
        usage: reply.usage.clone(),
        started,
        ended,
    };
    let score = Score {
        score_id: mcpd_core::ids::new_trace_id(),
        trace_id: Some(subject.trace_id.to_owned()),
        span_id: subject.span_id.map(str::to_owned),
        scorer_id: id.to_owned(),
        // The rubric and the model together are the version: a change to
        // either makes the scores incomparable.
        scorer_version: Some(format!("{version}:{}", model.name)),
        source: ScoreSource::Offline,
        value,
        min: Some(0.0),
        max: Some(1.0),
        label: None,
        reason: Some(reason),
        score_trace_id: None,
        cost,
        metadata: Some(serde_json::json!({
            "judge": call,
            "steps": {
                "preprocess": {
                    "question": inputs.question.is_some(),
                    "answer": inputs.answer.is_some(),
                    "expected": inputs.expected.is_some(),
                    "context_passages": inputs.context.len(),
                    "instructions": inputs.instructions.len(),
                    "steps": inputs.steps.len(),
                    "turns": inputs.transcript.len(),
                },
                "analyze": { "items": items },
                "score": { "value": value },
                "reason": { "text": reason_text(&items) },
            }
        })),
        timestamp: subject.now,
        correlation: subject.correlation.clone(),
    };
    Ok(Graded { score, call: judge_call })
}

/// How many items took each verdict, for the reason step's record.
fn reason_text(items: &[mcpd_core::judged::Item]) -> String {
    let count = |v: &str| items.iter().filter(|i| i.verdict == v).count();
    format!("{} yes, {} no, {} unsure", count("yes"), count("no"), count("unsure"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_is_found_inside_prose_and_fences() {
        assert_eq!(
            extract_json("Sure! ```json\n{\"value\": 0.8}\n``` hope that helps"),
            Some("{\"value\": 0.8}")
        );
        assert_eq!(extract_json("{\"a\":{\"b\":1}}"), Some("{\"a\":{\"b\":1}}"));
    }

    #[test]
    fn a_brace_inside_a_string_does_not_end_the_object() {
        // The reason field is written by a model and routinely contains braces
        // and escaped quotes. Counting them would truncate the object early and
        // turn a good answer into a decline.
        let r = r#"{"value": 1, "reason": "it said \"{done}\" at the end"}"#;
        assert_eq!(extract_json(r), Some(r));
    }

    #[test]
    fn a_reply_with_no_object_is_not_guessed_at() {
        assert_eq!(extract_json("I cannot grade this."), None);
        assert_eq!(extract_json("{\"unclosed\": 1"), None);
    }
}
