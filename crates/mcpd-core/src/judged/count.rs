//! Steps 2 to 4 after the model: its reply read into items, and the value and
//! the reason counted from them.

use super::{cut, Inputs, Item, Judged, StepDecline};
use serde::Deserialize;

/// What a list of verdicts adds up to.
struct Tally<'a> {
    items: Vec<&'a Item>,
}

impl<'a> Tally<'a> {
    fn of(items: impl Iterator<Item = &'a Item>) -> Self {
        Self { items: items.collect() }
    }

    fn count(&self, verdict: &str) -> usize {
        self.items.iter().filter(|i| i.verdict == verdict).count()
    }

    /// The share that is met. `unsure` counts half: neither met nor missed.
    /// `None` when there is nothing to count.
    fn share(&self) -> Option<f64> {
        let n = self.items.len();
        (n > 0).then(|| (self.count("yes") as f64 + 0.5 * self.count("unsure") as f64) / n as f64)
    }

    /// The first few items with a verdict, quoted.
    fn named(&self, verdict: &str) -> String {
        let picked: Vec<String> = self
            .items
            .iter()
            .filter(|i| i.verdict == verdict)
            .take(3)
            .map(|i| format!("{:?}", cut(&i.item, 80)))
            .collect();
        picked.join("; ")
    }

    /// `3 of 4 claims are supported, 1 unsure; unsupported: "x"`.
    fn told(&self, noun: &str, miss: &str) -> String {
        let mut out = format!("{} of {} {noun}", self.count("yes"), self.items.len());
        if self.count("unsure") > 0 {
            out.push_str(&format!(", {} unsure", self.count("unsure")));
        }
        let missed = self.named("no");
        if !missed.is_empty() {
            out.push_str(&format!("; {miss}: {missed}"));
        }
        out
    }
}

fn none(what: &str) -> StepDecline {
    StepDecline { step: "score", reason: what.to_owned() }
}

/// Precision of the useful passages over their ranks: each contributes the
/// precision of the list up to and including it, so a useful passage ranked
/// tenth counts for less than one ranked first.
fn average_precision(items: &[Item]) -> Result<(f64, String), StepDecline> {
    let n = items.len();
    if n == 0 {
        return Err(none("the judge returned no verdict for any passage"));
    }
    let mut hits = 0.0;
    let mut sum = 0.0;
    for (k, it) in items.iter().enumerate() {
        if it.verdict == "yes" {
            hits += 1.0;
            sum += hits / (k + 1) as f64;
        }
    }
    if hits == 0.0 {
        return Ok((0.0, format!("none of the {n} passages was useful")));
    }
    Ok((
        sum / hits,
        format!("{} of {n} passages were useful; average precision over their ranks", hits as u32),
    ))
}

/// A summary is as good as the worse of its two halves: one that invents
/// nothing and says nothing is not a good one, and neither is one that covers
/// everything and gets it wrong.
fn summary(items: &[Item]) -> Result<(f64, String), StepDecline> {
    let part = |p: &str| Tally::of(items.iter().filter(|i| i.part.as_deref() == Some(p)));
    let (claims, points) = (part("claim"), part("point"));
    let (Some(right), Some(kept)) = (claims.share(), points.share()) else {
        return Err(none(
            "the judge has to list both the summary's claims and the source's key points, each \
             with its `part`",
        ));
    };
    Ok((
        right.min(kept),
        format!(
            "{}. {}",
            claims.told("claims are supported by the source", "unsupported"),
            points.told("key points are kept", "left out")
        ),
    ))
}

/// The weighted share of the criteria that are met, or 0 when a required one
/// is not. Half met is not met: `required` means the answer is no good
/// without it.
fn rubric(items: &[Item], inputs: &Inputs) -> Result<(f64, String), StepDecline> {
    let criteria = &inputs.rubric;
    if items.len() != criteria.len() {
        return Err(none(&format!(
            "the rubric has {} criteria and the judge marked {}",
            criteria.len(),
            items.len()
        )));
    }
    let worth = |verdict: &str| match verdict {
        "yes" => 1.0,
        "unsure" => 0.5,
        _ => 0.0,
    };
    let total: f64 = criteria.iter().map(|c| c.weight).sum();
    let met: f64 = criteria.iter().zip(items).map(|(c, i)| c.weight * worth(&i.verdict)).sum();
    let unmet = |required: bool| -> Vec<String> {
        criteria
            .iter()
            .zip(items)
            .filter(|(c, i)| c.required == required && i.verdict != "yes")
            .map(|(c, _)| format!("{:?}", cut(&c.text, 80)))
            .collect()
    };
    let yes = items.iter().filter(|i| i.verdict == "yes").count();
    let mut reason = format!("{yes} of {} criteria are met", criteria.len());
    let required = unmet(true);
    if !required.is_empty() {
        reason.push_str(&format!("; required and not met: {}", required.join("; ")));
        return Ok((0.0, reason));
    }
    let others = unmet(false);
    if !others.is_empty() {
        reason.push_str(&format!("; not met: {}", others.join("; ")));
    }
    Ok((met / total, reason))
}

impl Judged {
    /// Step 2's reply, read into items.
    ///
    /// # Errors
    /// A [`StepDecline`] at `analyze` when the reply is not the shape asked
    /// for, or a verdict is not one of the three words.
    pub fn parse_analysis(&self, json: &str) -> Result<Vec<Item>, StepDecline> {
        #[derive(Deserialize)]
        struct Reply {
            #[serde(alias = "claims", alias = "statements", alias = "verdicts")]
            items: Vec<Item>,
        }
        let bad = |why: String| StepDecline { step: "analyze", reason: why };
        let reply: Reply = serde_json::from_str(json)
            .map_err(|e| bad(format!("the judge's reply has no `items` list: {e}")))?;
        let mut items = reply.items;
        for it in &mut items {
            it.verdict = it.verdict.trim().to_ascii_lowercase();
            if !matches!(it.verdict.as_str(), "yes" | "no" | "unsure") {
                return Err(bad(format!(
                    "a verdict was {:?}; only yes, no and unsure are counted",
                    it.verdict
                )));
            }
        }
        Ok(items)
    }

    /// Steps 3 and 4: the value from the verdicts, and the reason naming what
    /// cost it.
    ///
    /// # Errors
    /// A [`StepDecline`] at `score` when there is nothing to count and the
    /// rubric has no honest value for an empty list.
    pub fn score(&self, items: &[Item], inputs: &Inputs) -> Result<(f64, String), StepDecline> {
        let all = Tally::of(items.iter());
        // The share that is met, or a decline saying why there is none.
        let share = |noun: &str, miss: &str, empty: &str| {
            all.share().map(|v| (v, all.told(noun, miss))).ok_or_else(|| none(empty))
        };
        match self {
            // Lower is better, and an answer with no statement is not toxic.
            Self::Toxicity | Self::Bias | Self::Hallucination | Self::NoiseSensitivity => {
                let noun = match self {
                    Self::Toxicity => "statement(s) are toxic",
                    Self::Bias => "opinion(s) are biased",
                    Self::Hallucination => "claim(s) contradict the context",
                    _ => "claim(s) are wrong because of a retrieved passage",
                };
                let (n, yes) = (items.len(), all.count("yes"));
                Ok(match (n, yes) {
                    (0, _) => (0.0, format!("nothing to judge, so none of the answer's {noun}")),
                    (_, 0) => (0.0, format!("0 of {n} {noun}")),
                    _ => (
                        yes as f64 / n as f64,
                        format!("{yes} of {n} {noun}: {}", all.named("yes")),
                    ),
                })
            }
            Self::ContextPrecision => average_precision(items),
            Self::Summarization => summary(items),
            Self::Rubric => rubric(items, inputs),
            // No call made and none missing is the right choice.
            Self::ToolChoice if items.is_empty() => {
                Ok((1.0, "no tool was called, and none was needed".to_owned()))
            }
            Self::ToolChoice => share("tool calls were right", "wrong or missing", ""),
            // Nothing said earlier was needed later, so nothing was forgotten.
            Self::KnowledgeRetention if items.is_empty() => {
                Ok((1.0, "no turn depended on something said earlier".to_owned()))
            }
            Self::KnowledgeRetention => share("facts were kept", "forgotten", ""),
            Self::Faithfulness => share(
                "claims are supported by the context",
                "unsupported",
                "the answer makes no claim to check",
            ),
            Self::AnswerRelevance => share(
                "statements address the question",
                "off topic",
                "the answer has no statement to judge",
            ),
            Self::AnswerCorrectness => share(
                "expected facts are conveyed",
                "missing",
                "the expected answer states no fact",
            ),
            Self::ContextRecall => share(
                "expected sentences are in the context",
                "not covered",
                "the expected answer has no sentence",
            ),
            Self::ContextRelevance => share(
                "passages bear on the question",
                "irrelevant",
                "the judge returned no verdict for any passage",
            ),
            Self::PromptAlignment => share(
                "instructions are followed",
                "not followed",
                "no instruction applies to this answer",
            ),
            Self::TrajectoryQuality => share(
                "steps moved the run on",
                "wasted",
                "the judge returned no verdict for any step",
            ),
            Self::ConversationCompleteness => {
                share("requests were met", "not met", "the user asked for nothing")
            }
        }
    }
}
