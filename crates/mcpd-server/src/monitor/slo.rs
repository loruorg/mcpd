//! Service level objectives, and the burn rates that alert on them.

use super::latch::{AlertState, Evaluation};
use super::{default_min_samples, yes, Condition};
use crate::state::AppState;
use mcpd_core::SloReading;
use mcpd_store::{DocumentBody, ProjectDocumentKind};
use serde::{Deserialize, Serialize};
use time::{Duration, OffsetDateTime};

/// A service level objective, and the alerting that follows from it.
///
/// A monitor asks "is the error rate above five percent right now". An SLO asks
/// a different and more useful question: "are we going to miss the target we
/// promised, and how fast are we heading there". The difference matters because
/// a threshold alone cannot tell a two minute blip apart from a slow leak, and
/// those need opposite responses: ignore the first, act on the second.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Slo {
    /// Stable identifier. A stored objective takes it from its row.
    #[serde(default)]
    pub id: String,
    /// What a person should read.
    pub name: String,
    /// Which project it covers. A stored objective takes it from its row.
    #[serde(default)]
    pub project: String,
    /// The fraction of runs that must succeed, between 0 and 1. `0.995` is
    /// "ninety-nine and a half percent of runs succeed".
    pub objective: f64,
    /// How long the promise is measured over.
    #[serde(default = "default_slo_days")]
    pub window_days: u32,
    /// The fewest runs a burn window must hold before it may trip.
    #[serde(default = "default_min_samples")]
    pub min_samples: u64,
    /// The project's destinations to notify.
    #[serde(default)]
    pub destinations: Vec<String>,
    /// Where to POST on a transition. Only in the configuration file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub webhook: Option<String>,
    /// Whether it is evaluated at all.
    #[serde(default = "yes")]
    pub enabled: bool,
}

impl DocumentBody for Slo {
    const KIND: ProjectDocumentKind = ProjectDocumentKind::Slo;
}

impl Evaluation for SloReading {
    fn condition(&self) -> Condition {
        self.condition
    }
    fn at(&self) -> OffsetDateTime {
        self.at
    }
}

impl DocumentBody for AlertState<SloReading> {
    const KIND: ProjectDocumentKind = ProjectDocumentKind::SloState;
}

fn default_slo_days() -> u32 {
    30
}

/// The longest window an objective is measured over, in days: a year.
///
/// The window's start is now minus this many days, and a count past the
/// calendar's range made that subtraction panic inside the timer, on every
/// tick, for every objective after it.
pub const SLO_WINDOW_DAYS_MAX: u32 = 365;

/// The longest wait between two evaluations, in seconds: a day.
///
/// A monitor read less often than daily is not watching anything, and an
/// interval near the top of the integer range overflows the timer's own
/// arithmetic.
pub const INTERVAL_SECONDS_MAX: u64 = 86_400;

/// Refuse the settings that the timer would otherwise fail on, or that can
/// never mean what they say.
///
/// Called at start-up, before the timer exists. Every one of these used to be
/// accepted and then either panicked a tick or quietly evaluated something
/// else: an objective of `99.5` was read as a fraction above one, which leaves
/// a budget of nothing and burns on every run. `mcpd doctor` reported that one
/// as a fault and the daemon started anyway, so the report and the daemon
/// disagreed about whether the configuration was usable.
///
/// # Errors
/// Returns a message naming the objective and the setting, with the range it
/// must be in.
pub fn check_config(slos: &[Slo], interval_seconds: Option<u64>) -> Result<(), String> {
    if let Some(n) = interval_seconds.filter(|n| *n > INTERVAL_SECONDS_MAX) {
        return Err(format!(
            "monitor_interval_seconds must be at most {INTERVAL_SECONDS_MAX}, a day, got {n}"
        ));
    }
    for s in slos {
        if !(0.0..1.0).contains(&s.objective) {
            return Err(format!(
                "objective {} has an objective of {}, which is not a fraction from 0 up to 1. \
                 The error budget is 1 minus this number, so it leaves none and the objective \
                 can never be met. Write 99.5% as 0.995",
                s.id, s.objective
            ));
        }
        if s.window_days == 0 || s.window_days > SLO_WINDOW_DAYS_MAX {
            return Err(format!(
                "objective {} has a window_days of {}; it must be from 1 to \
                 {SLO_WINDOW_DAYS_MAX}. Omit it for the default of {}",
                s.id,
                s.window_days,
                default_slo_days()
            ));
        }
    }
    Ok(())
}

/// The two burn windows, and the rate each must exceed together.
///
/// These are the Google SRE multi-window values and they are not arbitrary. A
/// burn rate of 1 spends the whole budget exactly over the whole window, so 14.4
/// over an hour means "at this rate the month's budget is gone in about two
/// days". Requiring the six hour window to agree is what stops a brief spike
/// paging anyone: a blip moves the one hour number and cannot move the six.
const FAST_WINDOW_HOURS: i64 = 1;
const SLOW_WINDOW_HOURS: i64 = 6;
const FAST_BURN_TRIP: f64 = 14.4;
const SLOW_BURN_TRIP: f64 = 6.0;

/// Say how much budget is left in words a person can act on.
///
/// The raw fraction is kept on the reading because it is data, but printing it
/// as a percentage stops being useful the moment it goes negative: "-9900% of
/// the error budget left" is arithmetically true and tells nobody anything. Once
/// the budget is gone the useful number is how far past it you are.
fn budget_phrase(remaining: f64) -> String {
    if remaining >= 0.0 {
        format!("{:.0}% of the error budget left", remaining * 100.0)
    } else {
        format!("the error budget is spent {:.1}x over", 1.0 - remaining)
    }
}

/// The error rate over one window, and how many runs it saw.
async fn error_rate_over(
    state: &AppState,
    project: &str,
    from: OffsetDateTime,
    to: OffsetDateTime,
) -> Result<(f64, u64), mcpd_store::Error> {
    let s = state.store.analytics_summary(project, from, to, None).await?;
    Ok((s.error_rate, s.trace_count))
}

/// Evaluate one objective.
///
/// # Errors
/// Returns a storage error if the underlying queries fail.
pub async fn evaluate_slo(
    state: &AppState,
    slo: &Slo,
    now: OffsetDateTime,
) -> Result<SloReading, mcpd_store::Error> {
    // An objective of 1.0 leaves no budget to burn and every burn rate would be
    // a division by zero. It is also not a promise anyone can keep.
    let budget = (1.0 - slo.objective).max(f64::EPSILON);

    // Saturating, as a second line behind `check_config`: a configuration
    // built without going through start-up must not panic the timer.
    let window_start = now
        .checked_sub(Duration::days(i64::from(slo.window_days.max(1))))
        .unwrap_or(OffsetDateTime::UNIX_EPOCH);
    let (window_errors, samples) = error_rate_over(state, &slo.project, window_start, now).await?;

    let thin = |detail: String| SloReading {
        slo_id: slo.id.clone(),
        at: now,
        success_rate: None,
        budget_remaining: None,
        burn_fast: None,
        burn_slow: None,
        samples,
        condition: Condition::Insufficient,
        detail,
    };

    if samples < slo.min_samples {
        return Ok(thin(format!(
            "{samples} run(s) in {} days; needs at least {}",
            slo.window_days, slo.min_samples
        )));
    }

    let success_rate = 1.0 - window_errors;
    let budget_remaining = 1.0 - (window_errors / budget);

    let (fast_rate, fast_n) =
        error_rate_over(state, &slo.project, now - Duration::hours(FAST_WINDOW_HOURS), now).await?;
    let (slow_rate, slow_n) =
        error_rate_over(state, &slo.project, now - Duration::hours(SLOW_WINDOW_HOURS), now).await?;

    let burn_fast = fast_rate / budget;
    let burn_slow = slow_rate / budget;

    // Both windows must agree, and both must hold enough runs to mean anything.
    // Either one alone is the failure mode this design exists to avoid: the fast
    // window alone pages on a blip, the slow window alone notices a leak hours
    // late.
    let enough = fast_n >= slo.min_samples && slow_n >= slo.min_samples;
    let burning = burn_fast > FAST_BURN_TRIP && burn_slow > SLOW_BURN_TRIP;

    let condition = if enough && burning { Condition::Tripped } else { Condition::Nominal };
    let detail = if !enough {
        format!(
            "{:.3}% of runs succeeded over {} days, {:.0}% of the error budget left. \
             Burn is not judged: {fast_n} run(s) in the last hour and {slow_n} in six, \
             needs {} in each",
            success_rate * 100.0,
            slo.window_days,
            budget_remaining * 100.0,
            slo.min_samples
        )
    } else if burning {
        format!(
            "burning at {burn_fast:.1}x over 1h and {burn_slow:.1}x over 6h, \
             past {FAST_BURN_TRIP}x and {SLOW_BURN_TRIP}x. {}",
            budget_phrase(budget_remaining)
        )
    } else {
        format!(
            "{:.3}% of runs succeeded over {} days against a {:.3}% objective. {}. \
             Burn {burn_fast:.1}x over 1h, {burn_slow:.1}x over 6h",
            success_rate * 100.0,
            slo.window_days,
            slo.objective * 100.0,
            budget_phrase(budget_remaining)
        )
    };

    Ok(SloReading {
        slo_id: slo.id.clone(),
        at: now,
        success_rate: Some(success_rate),
        budget_remaining: Some(budget_remaining),
        burn_fast: Some(burn_fast),
        burn_slow: Some(burn_slow),
        samples,
        condition,
        detail,
    })
}

#[cfg(test)]
mod slo_tests {
    use super::*;

    fn slo(objective: f64) -> Slo {
        Slo {
            id: "s".to_owned(),
            name: "n".to_owned(),
            project: "default".to_owned(),
            objective,
            window_days: 30,
            min_samples: 20,
            destinations: Vec::new(),
            webhook: None,
            enabled: true,
        }
    }

    /// The whole reason an SLO is not just a threshold: a spike moves the one
    /// hour number and cannot move the six, so it must not page.
    #[test]
    fn a_blip_does_not_trip_because_both_windows_must_agree() {
        let budget: f64 = 1.0 - 0.995;
        // Five minutes of total failure inside an hour: a very high fast burn.
        let fast = 0.08 / budget;
        // The same outage spread over six hours barely moves that window.
        let slow = 0.013 / budget;
        assert!(fast > FAST_BURN_TRIP, "the fast window should see it");
        assert!(slow < SLOW_BURN_TRIP, "the slow window should not, {slow}");
        assert!(!(fast > FAST_BURN_TRIP && slow > SLOW_BURN_TRIP), "so it must not trip");
    }

    /// And the case it must catch: a sustained leak moves both.
    ///
    /// The numbers are worth stating, because they set how bad things must be
    /// before anyone is woken. On a 99.5% objective the budget is 0.5%, so the
    /// fast threshold of 14.4x is an error rate of about 7.2%. A five percent
    /// error rate is 10x: over the slow threshold, under the fast one, and
    /// therefore deliberately not a page. That is the tuning, not an oversight.
    #[test]
    fn a_sustained_leak_trips_because_both_windows_see_it() {
        let budget: f64 = 1.0 - 0.995;

        let leaking = 0.10;
        assert!(leaking / budget > FAST_BURN_TRIP, "{}", leaking / budget);
        assert!(leaking / budget > SLOW_BURN_TRIP);

        // Just under the fast threshold: the budget is being spent faster than
        // planned, but not fast enough to wake somebody.
        let steady = 0.05;
        assert!(steady / budget > SLOW_BURN_TRIP);
        assert!(steady / budget < FAST_BURN_TRIP, "{}", steady / budget);
    }

    /// An objective of 1.0 leaves no budget. Dividing by it would produce an
    /// infinite burn rate and page for ever, so the epsilon floor matters.
    #[test]
    fn a_perfect_objective_does_not_divide_by_zero() {
        let s = slo(1.0);
        let budget = (1.0 - s.objective).max(f64::EPSILON);
        assert!(budget > 0.0 && (0.0_f64 / budget).is_finite());
    }
}
