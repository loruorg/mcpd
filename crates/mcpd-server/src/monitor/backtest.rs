//! What a monitor would have done over data that is already stored.
//!
//! The daemon's own evaluation and the daemon's own latch, at moments in the
//! past, so the answer cannot disagree with what the monitor does once saved.

use super::definition::Watched;
use super::latch::{AlertState, Moved};
use super::{measure, pass, Monitor, Reading};
use crate::state::AppState;
use futures::StreamExt;
use mcpd_core::{Backtest, BacktestSeries};
use std::collections::BTreeMap;
use time::{Duration, OffsetDateTime};

/// The most moments one backtest evaluates, five minutes apart over a day.
pub const MAX_POINTS: i64 = 288;

/// Moments evaluated at once.
const AT_ONCE: usize = 4;

/// Evaluate `m` at moments from `from` to `to`.
///
/// # Errors
/// A storage error if a query fails.
pub async fn run(
    state: &AppState,
    m: &Monitor,
    from: OffsetDateTime,
    to: OffsetDateTime,
) -> mcpd_store::Result<Backtest> {
    let interval = state.config.monitor_interval_seconds.max(pass::MIN_INTERVAL_SECONDS);
    let interval = i64::try_from(interval).unwrap_or(i64::MAX);
    let step = ((to - from).whole_seconds() / MAX_POINTS).max(interval).max(1);
    let count = (to - from).whole_seconds() / step;
    let moments = (0..=count).rev().map(|i| to - Duration::seconds(i * step));

    let mut found = futures::stream::iter(moments)
        .map(|at| async move { measure::evaluate_groups(state, m, &[], at).await })
        .buffered(AT_ONCE);
    let mut held = AlertState::new(m.measures());
    let mut series: BTreeMap<String, (u32, Vec<Reading>)> = BTreeMap::new();
    let mut alerts = 0;
    while let Some(readings) = found.next().await {
        let readings = readings?;
        let moves = pass::fold_groups(m, &mut held, &readings);
        for (key, mut reading) in readings {
            // Where it would stand, not only what this one moment found.
            if let Some(latch) = held.latches.get(&key) {
                reading.condition = latch.condition;
            }
            let entry = series.entry(key.clone()).or_default();
            let tripped = moves.iter().any(|(k, moved)| *k == key && *moved == Moved::Tripped);
            entry.0 += u32::from(tripped);
            alerts += u32::from(tripped);
            entry.1.push(reading);
        }
    }
    let mut series: Vec<BacktestSeries> = series
        .into_iter()
        .map(|(key, (alerts, readings))| BacktestSeries {
            key: Some(key).filter(|k| !k.is_empty()),
            alerts,
            readings,
        })
        .collect();
    series.sort_by_key(|s| std::cmp::Reverse(s.alerts));
    Ok(Backtest {
        from: to - Duration::seconds(count * step),
        to,
        step_seconds: u32::try_from(step).unwrap_or(u32::MAX),
        alerts,
        series,
    })
}
