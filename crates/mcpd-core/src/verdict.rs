//! Pass marks: whether an experiment is good enough on its own scores.
//!
//! A comparison needs a baseline and asks whether a version got worse. A pass
//! mark needs neither: it says what good enough is. The rules live here, away
//! from the server, so `mcpd eval` can decide from results it read with a key
//! that may not write.

use crate::{
    ExperimentVerdict, PassMarkKind, PassMarkResult, PassMarks, ScoreDirection, ScorerSummary,
    VerdictStatus,
};
use time::OffsetDateTime;

/// How far a score may be from perfect and still be perfect: the error of a
/// number that went through JSON and an average, and nothing more.
const EXACT: f64 = 1e-9;

/// Refuse pass marks that can never be decided.
///
/// # Errors
/// A message naming the mark and what is wrong with it.
pub fn check(marks: &PassMarks) -> Result<(), String> {
    if marks.gates.is_empty() && marks.thresholds.is_empty() {
        return Err("name at least one gate or threshold".to_owned());
    }
    for (i, g) in marks.gates.iter().enumerate() {
        if g.trim().is_empty() {
            return Err("a gate has no scorer id".to_owned());
        }
        if marks.gates[..i].contains(g) {
            return Err(format!("the gate {g:?} is named twice"));
        }
    }
    for (i, t) in marks.thresholds.iter().enumerate() {
        let id = &t.scorer_id;
        if id.trim().is_empty() {
            return Err("a threshold has no scorer id".to_owned());
        }
        if marks.thresholds[..i].iter().any(|o| o.scorer_id == *id) {
            return Err(format!("the threshold for {id:?} is named twice"));
        }
        if [t.min, t.max].into_iter().flatten().any(|v| !v.is_finite()) {
            return Err(format!("the threshold for {id:?} is not a number"));
        }
        match (t.min, t.max) {
            (None, None) => return Err(format!("the threshold for {id:?} has no min and no max")),
            (Some(min), Some(max)) if min > max => {
                return Err(format!(
                    "the threshold for {id:?} has a min of {min} over its max of {max}"
                ))
            }
            _ => {}
        }
    }
    Ok(())
}

fn scores(n: u32) -> String {
    if n == 1 {
        "1 score".to_owned()
    } else {
        format!("{n} scores")
    }
}

/// Hold an experiment's scores to pass marks.
///
/// With no marks the verdict is `scored`: there are numbers, and nothing says
/// what they should be.
#[must_use]
pub fn decide(
    marks: Option<&PassMarks>,
    scorers: &[ScorerSummary],
    now: OffsetDateTime,
) -> ExperimentVerdict {
    let of = |id: &str| scorers.iter().find(|s| s.scorer_id == id && s.n > 0);
    let mut out: Vec<PassMarkResult> = Vec::new();
    for id in marks.iter().flat_map(|m| &m.gates) {
        let s = of(id);
        let (passed, reason) = match s {
            None => (false, "it produced no score".to_owned()),
            Some(s) => {
                let (perfect, worst) = match s.direction {
                    ScoreDirection::HigherIsBetter => (1.0, s.min),
                    ScoreDirection::LowerIsBetter => (0.0, s.max),
                };
                if (worst - perfect).abs() > EXACT {
                    (false, format!("the worst of {} is {worst:.3}, not {perfect}", scores(s.n)))
                } else if s.missing > 0 {
                    (false, format!("{} scores are perfect and {} runs have none", s.n, s.missing))
                } else {
                    (
                        true,
                        if s.n == 1 {
                            format!("the one score is {perfect}")
                        } else {
                            format!("all {} scores are {perfect}", s.n)
                        },
                    )
                }
            }
        };
        out.push(result(id, PassMarkKind::Gate, passed, None, None, s, reason));
    }
    for t in marks.iter().flat_map(|m| &m.thresholds) {
        let s = of(&t.scorer_id);
        let (passed, reason) = match s {
            None => (false, "it produced no score".to_owned()),
            Some(s) => match (t.min, t.max) {
                (Some(min), _) if s.mean < min - EXACT => {
                    (false, format!("the mean {:.3} is below {min}", s.mean))
                }
                (_, Some(max)) if s.mean > max + EXACT => {
                    (false, format!("the mean {:.3} is above {max}", s.mean))
                }
                _ => (true, format!("the mean of {} is {:.3}", scores(s.n), s.mean)),
            },
        };
        // The mean says nothing about a run with no score, such as one that
        // failed before it answered, so the reason does.
        let reason = match s.map_or(0, |s| s.missing) {
            0 => reason,
            n => format!("{reason}, and {n} runs have none"),
        };
        out.push(result(&t.scorer_id, PassMarkKind::Threshold, passed, t.min, t.max, s, reason));
    }
    let status = if out.is_empty() {
        VerdictStatus::Scored
    } else if out.iter().all(|m| m.passed) {
        VerdictStatus::Passed
    } else {
        VerdictStatus::Failed
    };
    ExperimentVerdict { status, marks: out, decided_at: now }
}

fn result(
    id: &str,
    kind: PassMarkKind,
    passed: bool,
    min: Option<f64>,
    max: Option<f64>,
    s: Option<&ScorerSummary>,
    reason: String,
) -> PassMarkResult {
    PassMarkResult {
        scorer_id: id.to_owned(),
        kind,
        passed,
        min,
        max,
        mean: s.map(|s| s.mean),
        n: s.map_or(0, |s| s.n),
        missing: s.map_or(0, |s| s.missing),
        reason,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ScoreThreshold;

    fn summary(id: &str, values: &[f64], missing: u32, direction: ScoreDirection) -> ScorerSummary {
        ScorerSummary {
            scorer_id: id.into(),
            n: values.len() as u64,
            missing,
            mean: values.iter().sum::<f64>() / values.len().max(1) as f64,
            min: values.iter().copied().fold(f64::INFINITY, f64::min),
            max: values.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            direction,
        }
    }

    fn at(scorer: &str, min: Option<f64>, max: Option<f64>) -> ScoreThreshold {
        ScoreThreshold { scorer_id: scorer.into(), min, max }
    }

    fn verdict(marks: &PassMarks, scorers: &[ScorerSummary]) -> ExperimentVerdict {
        decide(Some(marks), scorers, OffsetDateTime::UNIX_EPOCH)
    }

    #[test]
    fn a_gate_needs_every_score_perfect_and_none_missing() {
        use ScoreDirection::{HigherIsBetter as Up, LowerIsBetter as Down};
        let gate = |id: &str| PassMarks { gates: vec![id.into()], thresholds: vec![] };
        for (values, missing, direction, want) in [
            (&[1.0, 1.0][..], 0, Up, VerdictStatus::Passed),
            (&[1.0, 0.999], 0, Up, VerdictStatus::Failed),
            (&[1.0, 1.0], 1, Up, VerdictStatus::Failed),
            (&[0.0, 0.0], 0, Down, VerdictStatus::Passed),
            (&[0.0, 0.1], 0, Down, VerdictStatus::Failed),
        ] {
            let v = verdict(&gate("s"), &[summary("s", values, missing, direction)]);
            assert_eq!(v.status, want, "{values:?} missing {missing}: {}", v.marks[0].reason);
        }
        let v = verdict(&gate("never_ran"), &[summary("s", &[1.0], 0, Up)]);
        assert_eq!(v.status, VerdictStatus::Failed);
        assert_eq!((v.marks[0].n, v.marks[0].mean), (0, None));
    }

    #[test]
    fn a_threshold_reads_the_mean_against_both_limits() {
        use ScoreDirection::HigherIsBetter as Up;
        let marks = PassMarks {
            gates: vec![],
            thresholds: vec![at("a", Some(0.7), None), at("b", None, Some(0.1))],
        };
        // 0.7 through an average is not exactly 0.7, and still meets it.
        let a = summary("a", &[0.8, 0.6, 0.7], 0, Up);
        let v = verdict(&marks, &[a.clone(), summary("b", &[0.1], 0, Up)]);
        assert_eq!(v.status, VerdictStatus::Passed, "{:?}", v.marks);
        let v = verdict(&marks, &[a, summary("b", &[0.3], 0, Up)]);
        assert_eq!(v.status, VerdictStatus::Failed);
        assert_eq!(v.marks.iter().map(|m| m.passed).collect::<Vec<_>>(), [true, false]);
        assert!(v.marks[1].reason.contains("above 0.1"), "{}", v.marks[1].reason);
        let v = verdict(&marks, &[summary("a", &[0.9], 2, Up)]);
        assert!(v.marks[0].passed && v.marks[0].reason.contains("2 runs have none"));
    }

    #[test]
    fn no_marks_is_scored_and_marks_that_cannot_be_decided_are_refused() {
        assert_eq!(decide(None, &[], OffsetDateTime::UNIX_EPOCH).status, VerdictStatus::Scored);
        let bad = |gates: &[&str], thresholds: Vec<ScoreThreshold>| {
            check(&PassMarks { gates: gates.iter().map(|g| (*g).into()).collect(), thresholds })
                .unwrap_err()
        };
        assert!(bad(&[], vec![]).contains("at least one"));
        assert!(bad(&["a", "a"], vec![]).contains("twice"));
        assert!(bad(&[], vec![at("a", None, None)]).contains("no min and no max"));
        assert!(bad(&[], vec![at("a", Some(0.9), Some(0.1))]).contains("over its max"));
        assert!(bad(&[], vec![at("a", Some(f64::NAN), None)]).contains("not a number"));
        let ok = PassMarks { gates: vec!["a".into()], thresholds: vec![at("a", Some(0.5), None)] };
        assert!(check(&ok).is_ok());
    }
}
