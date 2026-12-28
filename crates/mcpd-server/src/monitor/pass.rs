//! The pass that evaluates every monitor and objective, and says what moved.

use super::definition::Watched;
use super::latch::{self, AlertState, Moved};
use super::{measure, slo, Condition, Monitor, MonitorState, Reading, Slo, SloReading, SloState};
use crate::error::ApiError;
use crate::outbound::{self, Event, Phase};
use crate::state::AppState;
use futures::StreamExt;
use mcpd_store::{project_documents, DocumentBody, Saved};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use time::OffsetDateTime;

/// The shortest interval the monitors and objectives are evaluated on, in
/// seconds. A smaller `monitor_interval_seconds` is raised to this, and
/// `mcpd config` prints the raised value, because that is the one that runs.
pub const MIN_INTERVAL_SECONDS: u64 = 5;

/// The name of the lease whose holder evaluates.
pub const JOB: &str = "monitors";

/// Conditions evaluated at once. The store serves requests at the same time.
const AT_ONCE: usize = 4;

/// The most alerts one grouped monitor may have up. Past it a group that
/// trips is counted in the log and not alerted.
pub const MAX_STANDING: usize = 100;

/// Evaluate on a timer for the life of the process.
///
/// Always running, because a monitor can be made in the product at any time;
/// a pass with none reads two short lists. One replica evaluates, the holder
/// of the lease, and writes what it found where every replica reads it.
///
/// The first pass is one interval after the start, so a monitor never judges
/// a window the daemon was not up for.
pub fn spawn(state: Arc<AppState>) {
    let every = std::time::Duration::from_secs(
        state.config.monitor_interval_seconds.max(MIN_INTERVAL_SECONDS),
    );
    let looped = Arc::clone(&state);
    let duty = Arc::new(crate::lease::Duty::new(JOB, crate::lease::ttl_for(every)));
    crate::lease::spawn_leased(&state, duty, every, crate::FirstPass::AfterInterval, move |g| {
        let state = Arc::clone(&looped);
        async move {
            if g.is_some() {
                let now = OffsetDateTime::now_utc();
                tick_slos(&state, now).await;
                tick(&state, now).await;
            }
        }
    });
}

/// Everything to evaluate: the configuration file's, then the stored ones.
async fn all<W: Watched>(state: &AppState) -> mcpd_store::Result<Vec<W>> {
    let mut out: Vec<W> = W::configured(state).to_vec();
    let saved = project_documents::scan::<W, _>(state.store.as_ref()).await?;
    out.extend(saved.into_iter().map(|s| s.body.named(&s.project, &s.id)));
    Ok(out)
}

/// Evaluate every enabled monitor once. Returns the ones that moved into an
/// alert or out of one.
pub async fn tick(state: &AppState, now: OffsetDateTime) -> Vec<MonitorState> {
    let moved = pass(state, |m: Monitor, held| async move {
        let mut standing = Vec::new();
        if let Some(h) = held.as_ref().filter(|h| h.body.measures == m.measures()) {
            let up = h.body.latches.iter().filter(|(k, l)| !k.is_empty() && l.standing());
            standing.extend(up.map(|(k, _)| k.clone()));
        }
        let found = match measure::evaluate_groups(state, &m, &standing, now).await {
            Ok(found) => found,
            Err(e) => {
                tracing::warn!(monitor = %m.id, project = %m.project, error = %e,
                    "could not evaluate a monitor");
                return None;
            }
        };
        settle(state, &m, held, now, |s| fold_groups(&m, s, &found)).await
    })
    .await;
    moved.into_iter().map(|(m, s)| MonitorState::of(m, s)).collect()
}

/// [`tick`] for the objectives.
pub async fn tick_slos(state: &AppState, now: OffsetDateTime) -> Vec<SloState> {
    let moved = pass(state, |s: Slo, held| async move {
        let reading = match slo::evaluate_slo(state, &s, now).await {
            Ok(r) => r,
            Err(e) => {
                tracing::warn!(slo = %s.id, project = %s.project, error = %e,
                    "could not evaluate an objective");
                return None;
            }
        };
        let fold = |a: &mut AlertState<SloReading>| {
            let latch = a.latches.entry(String::new()).or_default();
            latch.apply(reading.clone()).map(|m| (String::new(), m)).into_iter().collect()
        };
        settle(state, &s, held, now, fold).await
    })
    .await;
    moved.into_iter().map(|(s, a)| SloState::of(s, a)).collect()
}

/// One pass over every condition of one kind.
async fn pass<W, F, R>(state: &AppState, evaluate: F) -> Vec<(W, AlertState<W::Reading>)>
where
    W: Watched,
    AlertState<W::Reading>: DocumentBody,
    F: Fn(W, Option<Saved<AlertState<W::Reading>>>) -> R,
    R: std::future::Future<Output = Option<AlertState<W::Reading>>>,
{
    let store = state.store.as_ref();
    let read = async {
        let watched = all::<W>(state).await?;
        let held = project_documents::scan::<AlertState<W::Reading>, _>(store).await?;
        Ok::<_, mcpd_store::Error>((watched, held))
    };
    let (watched, held) = match read.await {
        Ok(read) => read,
        Err(e) => {
            tracing::warn!("this pass over each {} was skipped: {e}", W::NOUN);
            return Vec::new();
        }
    };
    let ids: HashSet<(String, String)> =
        watched.iter().map(|w| (w.project().to_owned(), w.id().to_owned())).collect();
    let mut by: HashMap<(String, String), Saved<AlertState<W::Reading>>> = HashMap::new();
    for h in held {
        let key = (h.project.clone(), h.id.clone());
        if ids.contains(&key) {
            by.insert(key, h);
        } else if let Err(e) =
            project_documents::delete::<AlertState<W::Reading>, _>(store, &key.0, &key.1).await
        {
            // Of a monitor that is no longer in the configuration file.
            tracing::warn!("the state of a removed {} stays stored: {e}", W::NOUN);
        }
    }
    let work = watched.into_iter().filter(Watched::enabled).map(|w| {
        let held = by.remove(&(w.project().to_owned(), w.id().to_owned()));
        let done = evaluate(w.clone(), held);
        async move { done.await.map(|s| (w, s)) }
    });
    futures::stream::iter(work)
        .buffer_unordered(AT_ONCE)
        .filter_map(|moved| async move { moved })
        .collect()
        .await
}

/// Fold what was found into the stored state, write it, and queue what there
/// is to say. `None` when nothing moved.
async fn settle<W: Watched>(
    state: &AppState,
    w: &W,
    held: Option<Saved<AlertState<W::Reading>>>,
    now: OffsetDateTime,
    mut fold: impl FnMut(&mut AlertState<W::Reading>) -> Vec<(String, Moved)>,
) -> Option<AlertState<W::Reading>>
where
    AlertState<W::Reading>: DocumentBody,
{
    // Left by a pass that wrote its state and was stopped before it queued
    // the notifications. Queuing one twice sends it once.
    let mut unsent = held.as_ref().map(|h| h.body.outgoing.clone()).unwrap_or_default();
    unsent = queue(state, w, unsent).await;
    let measures = w.measures();
    let written = latch::update(
        state.store.as_ref(),
        (w.project(), w.id(), &measures),
        held,
        |s: &mut AlertState<W::Reading>| {
            let moves = fold(s);
            s.outgoing = unsent.clone();
            for (group, moved) in &moves {
                let latch = s.latches.get(group);
                let reading = latch.and_then(|l| l.last.as_ref());
                let condition = latch.map_or(Condition::Insufficient, |l| l.condition);
                s.outgoing.push(event(state, w, group, *moved, condition, reading, now));
            }
            moves
        },
    )
    .await;
    let (next, moves) = match written {
        Ok(done) => done,
        Err(e) => {
            tracing::warn!(id = w.id(), project = w.project(), error = %e,
                "the condition of a {} could not be stored; nothing is announced and the next \
                 pass judges it again", W::NOUN);
            return None;
        }
    };
    if moves.is_empty() {
        return None;
    }
    for e in &next.outgoing {
        match e.phase {
            Phase::Open => tracing::error!(id = w.id(), project = w.project(), "{}", e.summary),
            Phase::Closed => tracing::info!(id = w.id(), project = w.project(), "{}", e.summary),
        }
    }
    queue(state, w, next.outgoing.clone()).await;
    Some(next)
}

/// Queue events to each destination. Returns the ones the store could not
/// take, to be queued again at the next pass.
async fn queue<W: Watched>(state: &AppState, w: &W, events: Vec<Event>) -> Vec<Event> {
    let mut kept = Vec::new();
    for e in events {
        let mut sent = Vec::new();
        for id in w.destinations() {
            sent.push(outbound::enqueue(state, w.project(), id, &e).await.map(|_| ()));
        }
        if let Some(hook) = w.webhook() {
            sent.push(outbound::enqueue_config(state, w.project(), hook, &e).await.map(|_| ()));
        }
        let mut again = false;
        for failed in sent.into_iter().filter_map(Result::err) {
            tracing::warn!(id = w.id(), project = w.project(), "an alert was not queued: {failed}");
            again |= matches!(failed, ApiError::Storage(_));
        }
        if again {
            kept.push(e);
        }
    }
    kept
}

fn event<W: Watched>(
    state: &AppState,
    w: &W,
    group: &str,
    moved: Moved,
    condition: Condition,
    reading: Option<&W::Reading>,
    now: OffsetDateTime,
) -> Event {
    let (verb, phase, happened) = match moved {
        Moved::Tripped => ("tripped", Phase::Open, "is alerting"),
        Moved::Recovered => ("recovered", Phase::Closed, "recovered"),
    };
    let of = if group.is_empty() { String::new() } else { format!(" for {group}") };
    let subject = format!("{}:{}:{group}", W::WHAT, w.id());
    Event {
        id: format!("{subject}:{verb}:{}", now.unix_timestamp_nanos()),
        kind: format!("{}.{verb}", W::WHAT),
        at: now,
        summary: format!("{}{of} {happened}", w.name()),
        detail: reading.map(|r| W::detail(r).to_owned()),
        link: state
            .config
            .account_settings
            .public_url
            .as_deref()
            .map(|u| format!("{}/app#monitors", u.trim_end_matches('/'))),
        subject,
        phase,
        data: w.data(group, condition, reading),
    }
}

/// Fold one reading for each group into a monitor's latches.
///
/// Public to the module so a backtest applies the same rule.
pub(super) fn fold_groups(
    m: &Monitor,
    s: &mut AlertState<Reading>,
    found: &[(String, Reading)],
) -> Vec<(String, Moved)> {
    let mut moves = Vec::new();
    let mut standing = s.latches.values().filter(|l| l.standing()).count();
    let mut unheard = 0;
    for (group, reading) in found {
        let mut reading = reading.clone();
        let held = s.latches.get(group).is_some_and(latch::Latch::standing);
        if held && reading.condition == Condition::Nominal && measure::holds(m, reading.value) {
            reading.condition = Condition::Tripped;
        }
        if !held && reading.condition == Condition::Tripped {
            if standing >= MAX_STANDING {
                unheard += 1;
                continue;
            }
            standing += 1;
        }
        let latch = s.latches.entry(group.clone()).or_default();
        if let Some(moved) = latch.apply(reading) {
            moves.push((group.clone(), moved));
        }
    }
    if unheard > 0 {
        tracing::warn!(monitor = %m.id, project = %m.project,
            "{MAX_STANDING} groups are alerting, so {unheard} more were not announced");
    }
    // A group nobody hears from is dropped once nobody waits for it: when it
    // has no alert, or when its alert was acknowledged.
    let heard: HashSet<&str> = found
        .iter()
        .filter(|(_, r)| r.condition != Condition::Insufficient || r.samples > 0)
        .map(|(k, _)| k.as_str())
        .collect();
    s.latches.retain(|k, l| {
        k.is_empty() || heard.contains(k.as_str()) || l.condition == Condition::Tripped
    });
    moves
}
