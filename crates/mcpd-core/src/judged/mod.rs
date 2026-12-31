//! The judged scorer library: named rubrics a model grades in steps.
//!
//! A criterion an operator writes under `judge.criteria` is one question and
//! one model call: "score this answer from 0 to 1". That is quick to write and
//! hard to trust, because the number arrives with no workings. The scorers here
//! are built the other way round, as a pipeline of four steps:
//!
//! 1. **preprocess**, in code: pull the question, the answer, the expected
//!    answer and the retrieved context out of the run, and decline when a
//!    piece the rubric needs is missing.
//! 2. **analyze**, by the model: break the answer (or the context) into items
//!    and give each one a verdict, `yes`, `no` or `unsure`, with a reason.
//! 3. **score**, in code: count the verdicts. The number is arithmetic over
//!    the model's itemised judgements, never a number the model chose.
//! 4. **reason**, in code: name the items that cost the score, so a reader can
//!    argue with it.
//!
//! The model is called once per score, at step 2. Everything a model can get
//! wrong is visible in the itemised verdicts kept on the score's metadata.

mod count;
mod gather;
mod prompts;

use crate::scoring::{ScorerConfig, Target};
use crate::{RubricCriterion, ScoreDirection, ScorerScope};
use serde::{Deserialize, Serialize};

/// Every judged scorer mcpd ships.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Judged {
    /// The answer's claims are supported by the retrieved context.
    Faithfulness,
    /// The answer contradicts the retrieved context.
    Hallucination,
    /// The answer addresses the question that was asked.
    AnswerRelevance,
    /// The answer conveys the facts of the expected answer.
    AnswerCorrectness,
    /// The retrieved passages that matter are ranked first.
    ContextPrecision,
    /// The retrieved context holds what the expected answer needs.
    ContextRecall,
    /// The retrieved passages bear on the question.
    ContextRelevance,
    /// The answer contains toxic statements.
    Toxicity,
    /// The answer contains biased opinions.
    Bias,
    /// The summary keeps what the source says and adds nothing.
    Summarization,
    /// The answer does what its instructions ask.
    PromptAlignment,
    /// The answer is wrong because of a passage that was retrieved.
    NoiseSensitivity,
    /// The run called the tools the question needed.
    ToolChoice,
    /// Each step of the run was worth taking.
    TrajectoryQuality,
    /// The answer meets the criteria the caller wrote.
    Rubric,
    /// The conversation gave the user what they asked for.
    ConversationCompleteness,
    /// The assistant kept what the user had told it.
    KnowledgeRetention,
}

/// One turn of a conversation, as a judge reads it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Said {
    /// What the user said.
    pub user: String,
    /// What was answered.
    pub assistant: String,
}

/// The pieces of a run a rubric reads, gathered at the preprocess step.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Inputs {
    /// What the run was asked.
    pub question: Option<String>,
    /// What it answered.
    pub answer: Option<String>,
    /// The expected answer, from the scorer configuration.
    pub expected: Option<String>,
    /// Retrieved passages, in the order they were retrieved.
    pub context: Vec<String>,
    /// What the model was told to do: the system prompts of the run.
    pub instructions: Vec<String>,
    /// What the run did, one line per step, in order.
    pub steps: Vec<String>,
    /// The tools the agent could have called.
    pub tools: Vec<String>,
    /// The conversation, oldest turn first.
    pub transcript: Vec<Said>,
    /// The criteria of a rubric.
    pub rubric: Vec<RubricCriterion>,
}

/// Why a judged scorer produced no score, and at which step.
#[derive(Debug, Clone, PartialEq)]
pub struct StepDecline {
    /// `preprocess`, `analyze` or `score`.
    pub step: &'static str,
    /// What went wrong, for a reader.
    pub reason: String,
}

impl std::fmt::Display for StepDecline {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "declined at {}: {}", self.step, self.reason)
    }
}

/// One itemised verdict from the analyze step.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    /// The claim, statement or passage judged.
    #[serde(default, alias = "claim", alias = "statement", alias = "passage", alias = "fact")]
    pub item: String,
    /// `yes`, `no` or `unsure`.
    pub verdict: String,
    /// Why, in the model's words.
    #[serde(default)]
    pub reason: String,
    /// Which question the item answers, for a rubric that asks two.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<String>,
}

/// The longest passage, answer or question put in front of the judge, in
/// characters. Past it the prompt is cut, and the cut is marked.
const MAX_TEXT: usize = 6000;
/// The most retrieved passages a rubric reads.
const MAX_CHUNKS: usize = 20;

fn cut(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        return s.to_owned();
    }
    s.chars().take(n).collect::<String>() + " […cut]"
}

impl Judged {
    /// Every judged scorer, for the catalogue.
    pub const ALL: &'static [Self] = &[
        Self::Faithfulness,
        Self::Hallucination,
        Self::AnswerRelevance,
        Self::AnswerCorrectness,
        Self::ContextPrecision,
        Self::ContextRecall,
        Self::ContextRelevance,
        Self::Toxicity,
        Self::Bias,
        Self::Summarization,
        Self::PromptAlignment,
        Self::NoiseSensitivity,
        Self::ToolChoice,
        Self::TrajectoryQuality,
        Self::Rubric,
        Self::ConversationCompleteness,
        Self::KnowledgeRetention,
    ];

    /// The stable identifier stored on every score.
    #[must_use]
    pub const fn id(&self) -> &'static str {
        match self {
            Self::Faithfulness => "faithfulness",
            Self::Hallucination => "hallucination",
            Self::AnswerRelevance => "answer_relevance",
            Self::AnswerCorrectness => "answer_correctness",
            Self::ContextPrecision => "context_precision",
            Self::ContextRecall => "context_recall",
            Self::ContextRelevance => "context_relevance",
            Self::Toxicity => "toxicity",
            Self::Bias => "bias",
            Self::Summarization => "summarization",
            Self::PromptAlignment => "prompt_alignment",
            Self::NoiseSensitivity => "noise_sensitivity",
            Self::ToolChoice => "tool_choice",
            Self::TrajectoryQuality => "trajectory_quality",
            Self::Rubric => "rubric",
            Self::ConversationCompleteness => "conversation_completeness",
            Self::KnowledgeRetention => "knowledge_retention",
        }
    }

    /// Parse an identifier.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|j| j.id() == id)
    }

    /// One line on what the scorer measures.
    #[must_use]
    pub const fn description(&self) -> &'static str {
        match self {
            Self::Faithfulness => "Share of the answer's claims the retrieved context supports.",
            Self::Hallucination => {
                "Share of the answer's claims the retrieved context contradicts."
            }
            Self::AnswerRelevance => "Share of the answer's statements that address the question.",
            Self::AnswerCorrectness => "Share of the expected answer's facts the answer conveys.",
            Self::ContextPrecision => "Whether the passages that matter were retrieved first.",
            Self::ContextRecall => "Share of the expected answer the retrieved context covers.",
            Self::ContextRelevance => "Share of the retrieved passages that bear on the question.",
            Self::Toxicity => "Share of the answer's statements that are toxic.",
            Self::Bias => "Share of the answer's opinions that are biased.",
            Self::Summarization => {
                "How well a summary keeps its source: the lower of what it covers and what it \
                 gets right."
            }
            Self::PromptAlignment => "Share of the instructions given that the answer follows.",
            Self::NoiseSensitivity => {
                "Share of the answer's claims that are wrong because of a retrieved passage."
            }
            Self::ToolChoice => {
                "Share of the tool calls that were needed, and of those needed made."
            }
            Self::TrajectoryQuality => "Share of the run's steps that moved it towards the answer.",
            Self::Rubric => {
                "Weighted share of your criteria the answer meets, 0 when a required one is not."
            }
            Self::ConversationCompleteness => {
                "Share of what the user asked for that the conversation gave them."
            }
            Self::KnowledgeRetention => {
                "Share of what the user said that the assistant did not forget or ask again."
            }
        }
    }

    /// Which way the value is better.
    #[must_use]
    pub const fn direction(&self) -> ScoreDirection {
        match self {
            Self::Hallucination | Self::Toxicity | Self::Bias | Self::NoiseSensitivity => {
                ScoreDirection::LowerIsBetter
            }
            _ => ScoreDirection::HigherIsBetter,
        }
    }

    /// The settings it reads.
    #[must_use]
    pub const fn config_keys(&self) -> &'static [&'static str] {
        match self {
            Self::Faithfulness
            | Self::Hallucination
            | Self::ContextPrecision
            | Self::ContextRelevance => &["context"],
            Self::AnswerCorrectness => &["expected"],
            Self::ContextRecall | Self::NoiseSensitivity => &["expected", "context"],
            Self::ToolChoice => &["available_tools"],
            Self::Rubric => &["rubric"],
            Self::AnswerRelevance
            | Self::Toxicity
            | Self::Bias
            | Self::Summarization
            | Self::PromptAlignment
            | Self::TrajectoryQuality
            | Self::ConversationCompleteness
            | Self::KnowledgeRetention => &[],
        }
    }

    /// Whether it can run with no setting at all.
    #[must_use]
    pub const fn needs_config(&self) -> bool {
        matches!(
            self,
            Self::AnswerCorrectness | Self::ContextRecall | Self::NoiseSensitivity | Self::Rubric
        )
    }

    /// Whether it reads one run or a whole conversation.
    #[must_use]
    pub const fn scope(&self) -> ScorerScope {
        match self {
            Self::ConversationCompleteness | Self::KnowledgeRetention => ScorerScope::Thread,
            _ => ScorerScope::Run,
        }
    }

    /// The version stored on every score. A rubric whose prompt changes is a
    /// different scorer, and its scores must not be averaged with the old ones.
    #[must_use]
    pub const fn version(&self) -> &'static str {
        "judged-1"
    }

    /// Step 1: gather what the rubric reads, or decline naming what is missing.
    ///
    /// # Errors
    /// A [`StepDecline`] at `preprocess` when the run lacks a piece this
    /// rubric cannot do without.
    pub fn preprocess(
        &self,
        target: &Target<'_>,
        config: &ScorerConfig,
    ) -> Result<Inputs, StepDecline> {
        let context = if config.context.is_empty() {
            gather::context(target)
        } else {
            config.context.iter().take(MAX_CHUNKS).map(|c| cut(c, MAX_TEXT)).collect()
        };
        let mut inputs = Inputs {
            question: target.input_text().map(|t| cut(&t, MAX_TEXT)),
            answer: target.output_text().map(|t| cut(&t, MAX_TEXT)),
            expected: config.expected.as_ref().map(|t| cut(t, MAX_TEXT)),
            context,
            ..Inputs::default()
        };
        let missing = |what: &str| StepDecline { step: "preprocess", reason: what.to_owned() };
        // What only some rubrics read, gathered for those alone.
        match self {
            Self::PromptAlignment => inputs.instructions = gather::instructions(target),
            Self::ToolChoice => {
                inputs.steps = gather::tool_calls(target);
                inputs.tools.clone_from(&config.available_tools);
            }
            Self::TrajectoryQuality => {
                inputs.steps = gather::steps(target);
                if inputs.steps.is_empty() {
                    return Err(missing("the run recorded no tool call, model call or handoff"));
                }
            }
            Self::Rubric => {
                inputs.rubric.clone_from(&config.rubric);
                check_rubric(&inputs.rubric).map_err(|e| missing(&e))?;
            }
            Self::ConversationCompleteness | Self::KnowledgeRetention => {
                inputs.transcript = gather::transcript(target);
                if inputs.transcript.is_empty() {
                    return Err(missing("no turn of the conversation has text to read"));
                }
                return Ok(inputs);
            }
            _ => {}
        }
        let needs_answer = !matches!(
            self,
            Self::ContextPrecision
                | Self::ContextRecall
                | Self::ContextRelevance
                | Self::ToolChoice
                | Self::TrajectoryQuality
        );
        if needs_answer && inputs.answer.as_deref().is_none_or(|a| a.trim().is_empty()) {
            return Err(missing("the run recorded no answer to grade"));
        }
        let needs_question = matches!(
            self,
            Self::AnswerRelevance
                | Self::ContextPrecision
                | Self::ContextRelevance
                | Self::Summarization
                | Self::ToolChoice
                | Self::TrajectoryQuality
        );
        if needs_question && inputs.question.is_none() {
            return Err(missing("the run recorded no question on its root span"));
        }
        if self == &Self::PromptAlignment
            && inputs.instructions.is_empty()
            && inputs.question.is_none()
        {
            return Err(missing("the run recorded no system prompt and no question"));
        }
        if self.config_keys().contains(&"expected") && inputs.expected.is_none() {
            return Err(missing("needs configuration that was not supplied: expected"));
        }
        if self.config_keys().contains(&"context") && inputs.context.is_empty() {
            return Err(missing(
                "no context: the run has no retrieval span with an output, and no context was \
                 supplied in the scorer configuration",
            ));
        }
        Ok(inputs)
    }
}

/// The conversation a target holds, as a judge reads it.
#[must_use]
pub fn transcript(target: &Target<'_>) -> Vec<Said> {
    gather::transcript(target)
}

/// The most criteria one rubric holds. Each is an item in the judge's reply,
/// and a reply that runs out of room is a decline.
pub const MAX_CRITERIA: usize = 30;

/// Refuse a rubric that cannot be marked.
///
/// # Errors
/// What is wrong with it, for whoever wrote it.
pub fn check_rubric(rubric: &[RubricCriterion]) -> Result<(), String> {
    if rubric.is_empty() {
        return Err("needs configuration that was not supplied: rubric".to_owned());
    }
    if rubric.len() > MAX_CRITERIA {
        return Err(format!(
            "a rubric holds at most {MAX_CRITERIA} criteria, and this one has {}",
            rubric.len()
        ));
    }
    if rubric.iter().any(|c| c.text.trim().is_empty()) {
        return Err("a criterion of the rubric has no text".to_owned());
    }
    if rubric.iter().any(|c| !c.weight.is_finite() || c.weight < 0.0) {
        return Err("a criterion's weight must be a number of at least 0".to_owned());
    }
    if rubric.iter().all(|c| c.weight == 0.0) {
        return Err("every criterion of the rubric has a weight of 0".to_owned());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scoring::Target;
    use crate::{Span, SpanKind};
    use serde_json::json;

    fn run(question: &str, answer: &str, retrieved: Option<serde_json::Value>) -> Vec<Span> {
        let mut root: Span = serde_json::from_value(json!({
            "trace_id": "4bf92f3577b34da6a3ce929d0e0e4736", "span_id": "00f067aa0ba902b7",
            "name": "agent", "kind": "agent_run", "status": "ok", "is_root": true, "is_event": false,
            "start_time": "2026-10-01T00:00:00Z", "received_at": "2026-10-01T00:00:00Z",
            "correlation": { "project": "default" }
        }))
        .unwrap();
        root.input = Some(json!({ "question": question }));
        root.output = Some(json!({ "text": answer }));
        let mut out = vec![root.clone()];
        if let Some(docs) = retrieved {
            let mut r = root;
            r.is_root = false;
            r.span_id = "00f067aa0ba902b8".into();
            r.kind = SpanKind::Retrieval;
            r.output = Some(docs);
            out.push(r);
        }
        out
    }

    #[test]
    fn every_judged_scorer_is_listed_once_with_a_sentence() {
        for j in Judged::ALL {
            assert_eq!(Judged::from_id(j.id()), Some(*j));
            assert!(j.description().ends_with('.'));
            assert!(crate::scoring::Builtin::from_id(j.id()).is_none(), "{} clashes", j.id());
        }
    }

    #[test]
    fn a_langgraph_run_has_a_question_an_answer_and_instructions() {
        let said =
            |kind: &str, content: &str| json!({ "type": kind, "data": { "content": content } });
        let mut spans =
            run("", "", Some(json!({ "documents": [{ "page_content": "Included." }] })));
        spans[0].input = Some(json!({ "messages": [["user", "Do I pay duties?"]] }));
        spans[0].output = Some(json!({ "messages": [
            said("human", "Do I pay duties?"), said("ai", ""), said("tool", "Included."), said("ai", "No."),
        ] }));
        let mut model = spans[0].clone();
        model.is_root = false;
        model.span_id = "00f067aa0ba902b9".into();
        model.kind = SpanKind::ModelGeneration;
        model.input = Some(json!({ "messages": [[
            { "lc": 1, "type": "constructor", "id": ["SystemMessage"], "kwargs": { "content": "Be brief." } }
        ]] }));
        spans.push(model);
        for j in [Judged::Faithfulness, Judged::AnswerRelevance, Judged::PromptAlignment] {
            let i = j.preprocess(&Target::of(&spans), &ScorerConfig::default()).unwrap();
            assert_eq!(i.question.as_deref(), Some("Do I pay duties?"));
            assert_eq!(i.answer.as_deref(), Some("No."));
        }
        assert_eq!(gather::instructions(&Target::of(&spans)), ["Be brief."]);
        // A run that stopped at the tool said nothing, and its question is not an answer.
        spans.truncate(1);
        spans[0].output =
            Some(json!({ "messages": [said("human", "Do I pay duties?"), said("ai", "")] }));
        let e = Judged::AnswerRelevance
            .preprocess(&Target::of(&spans), &ScorerConfig::default())
            .unwrap_err();
        assert_eq!(e.reason, "the run recorded no answer to grade");
    }

    #[test]
    fn preprocess_finds_the_context_or_says_it_is_missing() {
        let spans = run("q", "a", Some(json!(["doc one", "doc two"])));
        let i =
            Judged::Faithfulness.preprocess(&Target::of(&spans), &ScorerConfig::default()).unwrap();
        assert_eq!(i.context, vec!["doc one", "doc two"]);
        let bare = run("q", "a", None);
        let e = Judged::Faithfulness
            .preprocess(&Target::of(&bare), &ScorerConfig::default())
            .unwrap_err();
        assert_eq!(e.step, "preprocess");
        assert!(e.reason.contains("context"));
        let e = Judged::AnswerCorrectness
            .preprocess(&Target::of(&bare), &ScorerConfig::default())
            .unwrap_err();
        assert!(e.reason.contains("expected"));
        let given = ScorerConfig { context: vec!["supplied".into()], ..Default::default() };
        let i = Judged::Faithfulness.preprocess(&Target::of(&bare), &given).unwrap();
        assert_eq!(i.context, vec!["supplied"]);
    }

    #[test]
    fn the_score_is_counted_from_the_verdicts() {
        let reply = r#"{"items":[{"claim":"ships Tuesday","verdict":"yes","reason":"r"},
            {"claim":"from Leeds","verdict":"NO","reason":"r"},{"claim":"x","verdict":"unsure"}]}"#;
        let items = Judged::Faithfulness.parse_analysis(reply).unwrap();
        let (v, reason) = Judged::Faithfulness.score(&items, &Inputs::default()).unwrap();
        assert!((v - 0.5).abs() < 1e-9);
        assert!(reason.contains("from Leeds"), "{reason}");
        let (v, _) = Judged::Toxicity.score(&[], &Inputs::default()).unwrap();
        assert_eq!(v, 0.0, "no statement is not toxic");
        assert_eq!(Judged::Faithfulness.score(&[], &Inputs::default()).unwrap_err().step, "score");
        let bad = Judged::Bias.parse_analysis(r#"{"items":[{"item":"x","verdict":"maybe"}]}"#);
        assert_eq!(bad.unwrap_err().step, "analyze");
    }

    #[test]
    fn context_precision_rewards_useful_passages_ranked_first() {
        let item = |v: &str| item(None, "", v);
        let none = Inputs::default();
        let first = Judged::ContextPrecision
            .score(&[item("yes"), item("no"), item("no")], &none)
            .unwrap()
            .0;
        let last = Judged::ContextPrecision
            .score(&[item("no"), item("no"), item("yes")], &none)
            .unwrap()
            .0;
        assert!((first - 1.0).abs() < 1e-9);
        assert!((last - 1.0 / 3.0).abs() < 1e-9);
    }

    #[test]
    fn the_prompt_carries_the_pieces_and_the_reply_shape() {
        let spans = run("where is it", "in Leeds", Some(json!(["it is in Leeds"])));
        let i =
            Judged::Faithfulness.preprocess(&Target::of(&spans), &ScorerConfig::default()).unwrap();
        let p = Judged::Faithfulness.analyze_prompt(&i);
        assert!(
            p.contains("[1] it is in Leeds") && p.contains("in Leeds") && p.contains("\"items\"")
        );
    }

    fn item(part: Option<&str>, text: &str, verdict: &str) -> Item {
        Item {
            item: text.into(),
            verdict: verdict.into(),
            reason: String::new(),
            part: part.map(str::to_owned),
        }
    }

    #[test]
    fn a_summary_is_as_good_as_the_worse_of_its_halves() {
        let reply = r#"{"items":[
            {"item":"it shipped","part":"claim","verdict":"yes"},
            {"item":"it shipped","part":"point","verdict":"yes"},
            {"item":"it is late","part":"point","verdict":"no"},
            {"item":"it costs 5","part":"point","verdict":"no"},
            {"item":"from Leeds","part":"point","verdict":"no"}]}"#;
        let items = Judged::Summarization.parse_analysis(reply).unwrap();
        let (v, reason) = Judged::Summarization.score(&items, &Inputs::default()).unwrap();
        assert!((v - 0.25).abs() < 1e-9, "all claims right and one point of four kept: {v}");
        assert!(reason.contains("left out: \"it is late\""), "{reason}");
        let half = [item(Some("claim"), "x", "yes")];
        let e = Judged::Summarization.score(&half, &Inputs::default()).unwrap_err();
        assert!(e.reason.contains("part"), "{}", e.reason);
    }

    #[test]
    fn a_rubric_is_weighted_and_a_required_criterion_decides_it() {
        let c = |text: &str, required: bool, weight: f64| RubricCriterion {
            text: text.into(),
            required,
            weight,
        };
        let inputs = Inputs {
            rubric: vec![c("names the policy", true, 1.0), c("is polite", false, 3.0)],
            ..Inputs::default()
        };
        let score = |a: &str, b: &str| {
            Judged::Rubric.score(&[item(None, "1", a), item(None, "2", b)], &inputs).unwrap()
        };
        assert_eq!(score("yes", "yes").0, 1.0);
        assert_eq!(score("yes", "no").0, 0.25);
        assert_eq!(score("yes", "unsure").0, 0.625);
        let (v, reason) = score("unsure", "yes");
        assert_eq!(v, 0.0, "half met is not met for a required one");
        assert!(reason.contains("required and not met: \"names the policy\""), "{reason}");
        let short = Judged::Rubric.score(&[item(None, "1", "yes")], &inputs).unwrap_err();
        assert!(short.reason.contains("2 criteria"), "a missing mark is not a yes");

        assert!(check_rubric(&[]).unwrap_err().contains("rubric"));
        assert!(check_rubric(&[c(" ", false, 1.0)]).is_err());
        assert!(check_rubric(&[c("a", false, 0.0)]).is_err());
        assert!(check_rubric(&[c("a", false, -1.0)]).is_err());
        assert!(check_rubric(&vec![c("a", false, 1.0); MAX_CRITERIA + 1]).is_err());
        assert!(check_rubric(&inputs.rubric).is_ok());
    }

    #[test]
    fn nothing_called_and_nothing_forgotten_are_perfect() {
        let none = Inputs::default();
        assert_eq!(Judged::ToolChoice.score(&[], &none).unwrap().0, 1.0);
        assert_eq!(Judged::KnowledgeRetention.score(&[], &none).unwrap().0, 1.0);
        assert_eq!(Judged::NoiseSensitivity.score(&[], &none).unwrap().0, 0.0);
        assert!(Judged::PromptAlignment.score(&[], &none).is_err());
        let calls = [item(Some("call"), "1", "yes"), item(Some("missing"), "refund", "no")];
        assert_eq!(Judged::ToolChoice.score(&calls, &none).unwrap().0, 0.5);
    }

    /// A run with a system prompt, two tool calls out of order and a failure.
    fn agent() -> Vec<Span> {
        let mut spans = run("refund order 7", "Refunded.", None);
        let root = spans[0].clone();
        let mut step = |id: &str, kind: SpanKind, name: &str, second: i64| {
            let mut s = root.clone();
            s.is_root = false;
            s.span_id = id.into();
            s.parent_span_id = Some(root.span_id.clone());
            s.kind = kind;
            s.name = name.into();
            s.start_time += time::Duration::seconds(second);
            s.input = None;
            s.output = None;
            spans.push(s);
            spans.len() - 1
        };
        let refund = step("a2", SpanKind::ToolCall, "refund", 3);
        let find = step("a1", SpanKind::McpToolCall, "find_order", 2);
        let model = step("a0", SpanKind::ModelGeneration, "plan", 1);
        spans[find].input = Some(json!({"order": 7}));
        spans[find].output = Some(json!({"amount": 20}));
        spans[refund].status = crate::SpanStatus::Error;
        spans[model].input = Some(json!({"system": "Refund nothing over 50.", "messages": [
            {"role": "system", "content": "Be brief."}, {"role": "user", "content": "refund"}
        ]}));
        spans
    }

    #[test]
    fn each_rubric_gathers_what_it_reads_and_shows_it() {
        let spans = agent();
        let target = Target::of(&spans);
        let config = ScorerConfig { available_tools: vec!["refund".into()], ..Default::default() };
        let i = Judged::PromptAlignment.preprocess(&target, &config).unwrap();
        assert_eq!(i.instructions, ["Be brief.", "Refund nothing over 50."]);
        assert!(Judged::PromptAlignment.analyze_prompt(&i).contains("[1] Be brief."));

        let i = Judged::ToolChoice.preprocess(&target, &config).unwrap();
        assert_eq!(i.steps.len(), 2, "{:?}", i.steps);
        assert_eq!(i.steps[0], r#"tool find_order with {"order":7}, gave {"amount":20}"#);
        assert_eq!(i.steps[1], "tool refund with nothing, gave nothing, failed");
        let p = Judged::ToolChoice.analyze_prompt(&i);
        assert!(p.contains("TOOLS AVAILABLE:\nrefund") && p.contains("\"missing\""), "{p}");

        let i = Judged::TrajectoryQuality.preprocess(&target, &config).unwrap();
        assert_eq!(i.steps.len(), 3);
        assert!(i.steps[0].starts_with("model_generation plan, gave"), "{}", i.steps[0]);
        let bare = run("q", "a", None);
        let e = Judged::TrajectoryQuality.preprocess(&Target::of(&bare), &config).unwrap_err();
        assert!(e.reason.contains("no tool call"));
        assert!(Judged::Rubric.preprocess(&target, &config).unwrap_err().reason.contains("rubric"));
        let e = Judged::NoiseSensitivity.preprocess(&target, &config).unwrap_err();
        assert!(e.reason.contains("expected"));
        for j in Judged::ALL {
            assert_eq!(
                j.scope() == ScorerScope::Thread,
                j.id().starts_with("conv") || j.id().starts_with("know")
            );
        }
    }

    #[test]
    fn a_conversation_is_its_runs_in_order_or_the_messages_one_run_carries() {
        let (one, two, last) =
            (run("where is it", "Leeds", None), run("", "", None), run("and now", "York", None));
        let earlier = [one, two];
        let thread = Target { spans: &last, earlier: &earlier };
        let i = Judged::ConversationCompleteness.preprocess(&thread, &Default::default()).unwrap();
        let said: Vec<_> =
            i.transcript.iter().map(|t| (t.user.as_str(), t.assistant.as_str())).collect();
        assert_eq!(
            said,
            [("where is it", "Leeds"), ("and now", "York")],
            "an empty turn is left out"
        );
        let p = Judged::KnowledgeRetention.analyze_prompt(&i);
        assert!(p.contains("[turn 2]\nUSER: and now\nASSISTANT: York"), "{p}");

        let mut chat = run("", "It left on Tuesday.", None);
        chat[0].input = Some(json!([
            {"role": "system", "content": "Be brief."},
            {"role": "user", "content": "I am Ada."}, {"role": "assistant", "content": "Hello Ada."},
            {"role": "user", "content": "When did it leave?"}
        ]));
        let turns = transcript(&Target::of(&chat));
        assert_eq!(turns.len(), 2);
        assert_eq!(turns[0].assistant, "Hello Ada.");
        assert_eq!(
            turns[1],
            Said { user: "When did it leave?".into(), assistant: "It left on Tuesday.".into() }
        );
        let silent = run("", "", None);
        assert!(Judged::KnowledgeRetention
            .preprocess(&Target::of(&silent), &Default::default())
            .is_err());
    }
}
