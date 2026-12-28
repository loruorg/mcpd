//! Suspensions: opening a wait, routing an event to it, and settling it.
//!
//! Section 6 of the contract. Everything that reads or writes the `waits` and
//! `parked_events` tables on the way to resuming a run is here.

use super::*;

/// One row of `waits`, without the run it belongs to.
pub(super) struct WaitRow {
    pub(super) step_key: String,
    pub(super) event: String,
    pub(super) correlation_key: String,
    pub(super) expires_at: OffsetDateTime,
    pub(super) span_id: String,
    pub(super) created_at: OffsetDateTime,
    pub(super) message: Option<String>,
    pub(super) payload_schema: Option<Value>,
    /// What the deadline does, for a wait a body asked for.
    pub(super) on_timeout: Option<WaitTimeout>,
}

pub(super) fn load_wait(tx: &Connection, run_id: &str, step_key: &str) -> Result<Option<WaitRow>> {
    tx.query_row(
        "SELECT step_key, event, correlation_key, expires_at, span_id, created_at, message,
                payload_schema, on_timeout
           FROM waits WHERE run_id = ?1 AND step_key = ?2",
        params![run_id, step_key],
        |r| {
            Ok(WaitRow {
                step_key: r.get(0)?,
                event: r.get(1)?,
                correlation_key: r.get(2)?,
                expires_at: at(r.get(3)?),
                span_id: r.get(4)?,
                created_at: at(r.get(5)?),
                message: r.get(6)?,
                payload_schema: unjson(r.get(7)?),
                on_timeout: r.get::<_, Option<String>>(8)?.as_deref().and_then(WaitTimeout::parse),
            })
        },
    )
    .optional()
    .map_err(be)
}

/// Write a wait, its event row and its open span, unless it is already there.
/// Answers how many rows were written.
pub(super) fn open_wait(
    tx: &Connection,
    run: &Run,
    w: &WaitRow,
    now: OffsetDateTime,
) -> Result<usize> {
    let changed = tx
        .execute(
            "INSERT INTO waits (run_id, step_key, project, event, correlation_key, expires_at,
                                span_id, created_at, message, payload_schema, on_timeout)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)
               ON CONFLICT (run_id, step_key) DO NOTHING",
            params![
                run.run_id,
                w.step_key,
                run.project,
                w.event,
                w.correlation_key,
                ns(w.expires_at),
                w.span_id,
                ns(w.created_at),
                w.message,
                json(&w.payload_schema),
                w.on_timeout.map(WaitTimeout::as_str)
            ],
        )
        .map_err(be)?;
    if changed == 0 {
        return Ok(0);
    }
    let mut payload = json!({
        "step_key": w.step_key, "event": w.event, "key": w.correlation_key,
        "expires_at": rfc3339(w.expires_at),
    });
    if let Some(message) = &w.message {
        payload["message"] = json!(message);
    }
    emit(tx, &run.run_id, RunEventKind::RunWaiting, payload, now)?;
    wait_span(tx, run, w, "open", "unset", None, json!({}), now)?;
    Ok(changed)
}

/// Take the oldest parked event a wait accepts: its id and what it carried.
pub(super) fn take_parked(
    tx: &Connection,
    run: &Run,
    event: &str,
    correlation_key: &str,
    payload_schema: Option<&Value>,
    now: OffsetDateTime,
) -> Result<Option<(String, Option<Value>)>> {
    let mut stmt = tx
        .prepare(
            "SELECT event_id, payload FROM parked_events
              WHERE project = ?1 AND event = ?2 AND correlation_key = ?3
                AND consumed_by_run_id IS NULL AND expires_at > ?4
              ORDER BY received_at, event_id",
        )
        .map_err(be)?;
    let shelf = stmt
        .query_map(params![run.project, event, correlation_key, ns(now)], |r| {
            Ok((r.get::<_, String>(0)?, unjson(r.get(1)?)))
        })
        .map_err(be)?;
    for row in shelf {
        let (event_id, payload) = row.map_err(be)?;
        let refused = payload_schema
            .is_some_and(|s| schema_violation(s, payload.as_ref(), "payload").is_some());
        if refused {
            continue;
        }
        tx.execute(
            "UPDATE parked_events SET consumed_by_run_id = ?1 WHERE project = ?2 AND event_id = ?3",
            params![run.run_id, run.project, event_id],
        )
        .map_err(be)?;
        return Ok(Some((event_id, payload)));
    }
    Ok(None)
}

/// Write the attempt row a wait leaves behind, close its span, and remove the
/// wait and its deadline together. A deadline that outlives the state it
/// guards is the next stale row somebody has to reason about.
///
/// The wait's row is attempt 0, like every other first attempt in the
/// journal.
#[allow(clippy::too_many_arguments)]
pub(super) fn settle_wait(
    tx: &Connection,
    run: &Run,
    step_key: &str,
    status: AttemptStatus,
    output: Option<Value>,
    error: Option<&str>,
    event_id: Option<&str>,
    now: OffsetDateTime,
) -> Result<()> {
    let wait = load_wait(tx, &run.run_id, step_key)?;
    let span_id = wait.as_ref().map_or_else(new_span_id, |w| w.span_id.clone());
    tx.execute(
        "INSERT INTO step_attempts
             (run_id, step_key, attempt, kind, effect, status, output, error, span_id, ended_at,
              created_at)
         VALUES (?1, ?2, 0, 'wait', 'at_least_once', ?3, ?4, ?5, ?6, ?7, ?7)
           ON CONFLICT (run_id, step_key, attempt)
           DO UPDATE SET status = ?3, output = ?4, error = ?5, ended_at = ?7",
        params![run.run_id, step_key, status.as_str(), json(&output), error, span_id, ns(now)],
    )
    .map_err(be)?;
    close_wait(tx, run, step_key, wait.as_ref(), status, event_id, now)
}

/// Close a wait's span, say what resumed it, and remove it and its deadline.
fn close_wait(
    tx: &Connection,
    run: &Run,
    step_key: &str,
    wait: Option<&WaitRow>,
    status: AttemptStatus,
    event_id: Option<&str>,
    now: OffsetDateTime,
) -> Result<()> {
    if let Some(w) = wait {
        let (span_status, extra) = match status {
            AttemptStatus::Succeeded => ("ok", json!({ "event_id": event_id })),
            AttemptStatus::TimedOut => ("error", json!({})),
            AttemptStatus::Failed | AttemptStatus::Skipped => ("cancelled", json!({})),
            AttemptStatus::Pending
            | AttemptStatus::Leased
            | AttemptStatus::Started
            | AttemptStatus::Orphaned
            | AttemptStatus::Suspended => ("unset", json!({})),
        };
        wait_span(tx, run, w, "close", span_status, Some(now), extra, now)?;
    }
    if let Some(id) = event_id {
        emit(
            tx,
            &run.run_id,
            RunEventKind::RunResumed,
            json!({ "step_key": step_key, "event_id": id }),
            now,
        )?;
    }
    tx.execute(
        "DELETE FROM waits WHERE run_id = ?1 AND step_key = ?2",
        params![run.run_id, step_key],
    )
    .map_err(be)?;
    tx.execute(
        "DELETE FROM timers WHERE run_id = ?1 AND step_key = ?2 AND kind = 'wait_timeout'",
        params![run.run_id, step_key],
    )
    .map_err(be)?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Suspended steps. Section 7.9.
// ---------------------------------------------------------------------------

/// Open the wait a body asked for, under its step's own key. `asked` is the
/// attempt that asked. An event that is already here answers it at once.
pub(super) fn suspend(
    tx: &Connection,
    run: &Run,
    asked: &Attempt,
    s: &Suspension,
    now: OffsetDateTime,
) -> Result<()> {
    let wait = WaitRow {
        step_key: asked.step_key.clone(),
        event: s.event.clone().unwrap_or_else(|| "resume".into()),
        correlation_key: s
            .key
            .clone()
            .unwrap_or_else(|| format!("{}:{}", run.run_id, asked.step_key)),
        expires_at: after_ms(now, s.timeout_ms),
        span_id: new_span_id(),
        created_at: now,
        message: s.message.clone(),
        payload_schema: s.payload_schema.clone(),
        on_timeout: Some(s.on_timeout),
    };
    open_wait(tx, run, &wait, now)?;
    tx.execute(
        "INSERT INTO timers (run_id, step_key, kind, due_at, created_at)
         VALUES (?1,?2,'wait_timeout',?3,?4)
           ON CONFLICT (run_id, step_key, kind) DO UPDATE SET due_at = ?3, created_at = ?4",
        params![run.run_id, wait.step_key, ns(wait.expires_at), ns(now)],
    )
    .map_err(be)?;
    if s.accept_parked {
        let schema = wait.payload_schema.as_ref();
        let found = take_parked(tx, run, &wait.event, &wait.correlation_key, schema, now)?;
        if let Some((event_id, payload)) = found {
            resume_step(tx, run, &wait, asked, Some(event_id), payload, now)?;
        }
    }
    Ok(())
}

/// The attempt that asked for a wait, or none for a wait of the graph.
fn suspended_at(tx: &Connection, run_id: &str, step_key: &str) -> Result<Option<Attempt>> {
    let last = attempts_of_step(tx, run_id, step_key)?.pop();
    Ok(last.filter(|a| a.status == AttemptStatus::Suspended))
}

/// Offer a suspended step again, with the answer, or with none when its
/// deadline passed.
fn resume_step(
    tx: &Connection,
    run: &Run,
    wait: &WaitRow,
    asked: &Attempt,
    event_id: Option<String>,
    payload: Option<Value>,
    now: OffsetDateTime,
) -> Result<()> {
    let status =
        if event_id.is_some() { AttemptStatus::Succeeded } else { AttemptStatus::TimedOut };
    close_wait(tx, run, &asked.step_key, Some(wait), status, event_id.as_deref(), now)?;
    let resume =
        Resume { timed_out: event_id.is_none(), payload, event_id, output: asked.output.clone() };
    let graph = load_graph(tx, run)?;
    requeue(tx, run, &graph, &asked.step_key, asked.attempt + 1, Some(&resume), now)
}

/// A wait's deadline has passed with no answer.
pub(super) fn expire(
    tx: &Connection,
    run: &Run,
    wait: &WaitRow,
    cfg: &Walk,
    now: OffsetDateTime,
) -> Result<()> {
    let step_key = wait.step_key.as_str();
    let message = format!("step \"{step_key}\" timed out waiting for its event");
    let asked = suspended_at(tx, &run.run_id, step_key)?;
    let on_timeout = wait.on_timeout.or_else(|| {
        run.cursor.at.slots().into_iter().find_map(|slot| match &slot.body {
            Body::Wait(w) if slot.step_key == step_key => Some(w.on_timeout),
            Body::Wait(_) | Body::Claim | Body::Child(_) => None,
        })
    });
    match (asked, on_timeout.unwrap_or(WaitTimeout::Continue)) {
        (Some(asked), WaitTimeout::Continue) => resume_step(tx, run, wait, &asked, None, None, now),
        (Some(asked), WaitTimeout::Fail) => {
            close_wait(tx, run, step_key, Some(wait), AttemptStatus::TimedOut, None, now)?;
            let class = StepErrorClass::Fatal;
            tx.execute(
                "UPDATE step_attempts SET status = 'timed_out', error = ?1, error_class = ?2
                  WHERE run_id = ?3 AND step_key = ?4 AND attempt = ?5",
                params![message, class.as_str(), run.run_id, step_key, asked.attempt],
            )
            .map_err(be)?;
            emit(
                tx,
                &run.run_id,
                RunEventKind::StepFailed,
                json!({
                    "step_key": step_key, "attempt": asked.attempt, "class": class.as_str(),
                    "message": message, "attempts_left": 0,
                }),
                now,
            )?;
            let graph = load_graph(tx, run)?;
            match graph.policy(step_key).map(|p| p.on_error).unwrap_or_default() {
                OnError::FailRun => fail_run(tx, &run.run_id, &message, class, cfg, now),
                OnError::Continue => advance_if_settled(tx, &run.run_id, cfg, now),
            }
        }
        (None, on_timeout) => {
            let status = AttemptStatus::TimedOut;
            settle_wait(tx, run, step_key, status, None, Some("wait expired"), None, now)?;
            match on_timeout {
                WaitTimeout::Fail => {
                    fail_run(tx, &run.run_id, &message, StepErrorClass::Fatal, cfg, now)
                }
                WaitTimeout::Continue => advance_if_settled(tx, &run.run_id, cfg, now),
            }
        }
    }
}

/// Which waits an event may resume.
#[derive(Debug, Clone, Copy)]
pub(super) enum Target<'a> {
    /// Any run waiting on the event's key.
    Key,
    /// One wait of one run, which the caller has already found.
    Wait { run_id: &'a str, step_key: &'a str },
}

/// A wait an event could resume.
struct Candidate {
    run_id: String,
    step_key: String,
    payload_schema: Option<Value>,
}

/// The live waits an event could resume, the one expiring soonest first.
///
/// The lookup joins `runs` and matches only a non-terminal one, so a row a
/// cancelled run left behind cannot eat a live run's approval, and it matches
/// only a wait still inside its window: the nearest expiry is the stalest wait
/// once the deadline has passed, and a `wait_timeout` fires on a tick, so there
/// is always a gap between a wait expiring and its row being settled.
fn candidates(
    tx: &Connection,
    event: &InboundEvent,
    target: Target<'_>,
    now: OffsetDateTime,
) -> Result<Vec<Candidate>> {
    let (run_id, step_key) = match target {
        Target::Key => (None, None),
        Target::Wait { run_id, step_key } => (Some(run_id), Some(step_key)),
    };
    let mut stmt = tx
        .prepare(
            "SELECT w.run_id, w.step_key, w.payload_schema FROM waits w
               JOIN runs r ON r.run_id = w.run_id
              WHERE w.project = ?1 AND w.event = ?2 AND w.correlation_key = ?3
                AND r.status = 'running' AND w.expires_at > ?4
                AND (CAST(?5 AS TEXT) IS NULL OR (w.run_id = ?5 AND w.step_key = ?6))
              ORDER BY w.expires_at, w.run_id, w.step_key",
        )
        .map_err(be)?;
    let rows = stmt
        .query_map(
            params![event.project, event.event, event.correlation_key, ns(now), run_id, step_key],
            |r| {
                Ok(Candidate {
                    run_id: r.get(0)?,
                    step_key: r.get(1)?,
                    payload_schema: unjson(r.get(2)?),
                })
            },
        )
        .map_err(be)?;
    rows.collect::<DbResult<_>>().map_err(be)
}

/// Route one inbound event to a wait that accepts it, or park it when nothing
/// is waiting. Sections 6 and 6.1.
pub(super) fn route_event(
    tx: &Connection,
    event: &InboundEvent,
    target: Target<'_>,
    cfg: &Walk,
    now: OffsetDateTime,
) -> Result<Delivery> {
    let duplicate =
        || Delivery { outcome: EventOutcome::Duplicate, event_id: event.event_id.clone() };
    let seen: Option<i64> = tx
        .query_row(
            "SELECT 1 FROM parked_events WHERE project = ?1 AND event_id = ?2",
            params![event.project, event.event_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(be)?;
    // A supplied id is a promise about identity and is honoured on both
    // paths. A derived id is a guess made from bytes: good enough to stop a
    // spare event parking, not good enough to swallow a delivery.
    if seen.is_some() && !event.id_is_derived {
        return Ok(duplicate());
    }

    let mut refusal = None;
    let mut taker = None;
    for c in candidates(tx, event, target, now)? {
        let why = c
            .payload_schema
            .as_ref()
            .and_then(|s| schema_violation(s, event.payload.as_ref(), "payload"));
        match why {
            None => {
                taker = Some(c);
                break;
            }
            Some(why) => {
                refusal.get_or_insert_with(|| {
                    format!("step \"{}\" does not accept this payload: {why}", c.step_key)
                });
            }
        }
    }

    let outcome = match (taker, refusal) {
        (Some(Candidate { run_id, step_key, .. }), _) => {
            record_delivery(tx, event, &run_id, seen.is_some(), cfg, now)?;
            let run = load_run(tx, &run_id)?;
            let payload = event.payload.clone();
            let wait = load_wait(tx, &run_id, &step_key)?;
            match (suspended_at(tx, &run_id, &step_key)?, wait) {
                (Some(asked), Some(wait)) => {
                    let event_id = Some(event.event_id.clone());
                    resume_step(tx, &run, &wait, &asked, event_id, payload, now)?;
                }
                (None, _) | (_, None) => {
                    let (status, id) = (AttemptStatus::Succeeded, Some(event.event_id.as_str()));
                    settle_wait(tx, &run, &step_key, status, payload, None, id, now)?;
                    advance_if_settled(tx, &run_id, cfg, now)?;
                }
            }
            EventOutcome::Delivered
        }
        (None, Some(message)) => return Err(Error::Invalid(message)),
        (None, None) if seen.is_some() => return Ok(duplicate()),
        (None, None) => {
            tx.execute(
                "INSERT INTO parked_events (project, event, correlation_key, event_id,
                                            id_is_derived, payload, received_at, expires_at)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
                params![
                    event.project,
                    event.event,
                    event.correlation_key,
                    event.event_id,
                    i64::from(event.id_is_derived),
                    json(&event.payload),
                    ns(now),
                    ns(now + cfg.park_ttl)
                ],
            )
            .map_err(be)?;
            EventOutcome::Parked
        }
    };
    Ok(Delivery { outcome, event_id: event.event_id.clone() })
}

/// Remember that an event was delivered.
///
/// The row holds no payload, and it exists so the provider's fifth retry is a
/// no-op rather than a spare event that jumps the next run's approval.
fn record_delivery(
    tx: &Connection,
    event: &InboundEvent,
    run_id: &str,
    seen: bool,
    cfg: &Walk,
    now: OffsetDateTime,
) -> Result<()> {
    let expires_at = ns(now + cfg.park_ttl);
    if seen {
        tx.execute(
            "UPDATE parked_events
                SET consumed_by_run_id = ?1, received_at = ?2, expires_at = ?3
              WHERE project = ?4 AND event_id = ?5",
            params![run_id, ns(now), expires_at, event.project, event.event_id],
        )
        .map_err(be)?;
        return Ok(());
    }
    tx.execute(
        "INSERT INTO parked_events (project, event, correlation_key, event_id, id_is_derived,
                                    payload, received_at, expires_at, consumed_by_run_id)
         VALUES (?1,?2,?3,?4,?5,NULL,?6,?7,?8)",
        params![
            event.project,
            event.event,
            event.correlation_key,
            event.event_id,
            i64::from(event.id_is_derived),
            ns(now),
            expires_at,
            run_id
        ],
    )
    .map_err(be)?;
    Ok(())
}

/// Deliver an event to one run through its own open wait.
pub(super) fn signal(
    tx: &Connection,
    signal: &Signal,
    cfg: &Walk,
    now: OffsetDateTime,
) -> Result<Delivery> {
    let run = load_run(tx, &signal.run_id)?;
    let (step_key, key): (String, String) = tx
        .query_row(
            "SELECT step_key, correlation_key FROM waits
              WHERE run_id = ?1 AND event = ?2
                AND (CAST(?3 AS TEXT) IS NULL OR step_key = ?3)
              ORDER BY expires_at, step_key LIMIT 1",
            params![signal.run_id, signal.event, signal.step_key],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(be)?
        .ok_or_else(|| Error::NotFound {
            kind: "wait",
            id: match &signal.step_key {
                Some(step) => format!("{}:{}:{step}", signal.run_id, signal.event),
                None => format!("{}:{}", signal.run_id, signal.event),
            },
        })?;
    let payload = signal.payload.clone();
    let (event_id, id_is_derived) = match &signal.event_id {
        Some(id) => (id.clone(), false),
        None => {
            (InboundEvent::derived_id(&run.project, &signal.event, &key, payload.as_ref()), true)
        }
    };
    let inbound = InboundEvent {
        project: run.project.clone(),
        event: signal.event.clone(),
        correlation_key: key,
        event_id,
        id_is_derived,
        payload,
    };
    let target = Target::Wait { run_id: &signal.run_id, step_key: &step_key };
    route_event(tx, &inbound, target, cfg, now)
}

const WAIT_COLUMNS: &str = "w.run_id, r.definition_id, w.step_key, w.project, w.event,
        w.correlation_key, w.expires_at, w.span_id, w.created_at, w.message, w.payload_schema";

fn row_to_wait(r: &Row) -> DbResult<Wait> {
    Ok(Wait {
        run_id: r.get(0)?,
        definition_id: r.get(1)?,
        step_key: r.get(2)?,
        project: r.get(3)?,
        event: r.get(4)?,
        correlation_key: r.get(5)?,
        expires_at: at(r.get(6)?),
        span_id: r.get(7)?,
        created_at: at(r.get(8)?),
        message: r.get(9)?,
        payload_schema: unjson(r.get(10)?),
    })
}

/// Every wait one run holds.
pub(super) fn of_run(c: &Connection, run_id: &str) -> Result<Vec<Wait>> {
    let mut stmt = c
        .prepare(&format!(
            "SELECT {WAIT_COLUMNS} FROM waits w JOIN runs r ON r.run_id = w.run_id
              WHERE w.run_id = ?1 ORDER BY w.step_key"
        ))
        .map_err(be)?;
    let rows = stmt.query_map(params![run_id], row_to_wait).map_err(be)?;
    rows.collect::<DbResult<_>>().map_err(be)
}

/// One page of a project's open waits, the one expiring soonest first.
/// Section 6.2.
pub(super) fn open(
    c: &Connection,
    filter: &WaitFilter,
    limit: usize,
    cursor: Option<&str>,
    now: OffsetDateTime,
) -> Result<WaitPage> {
    let after = cursor.map(WaitCursor::parse).transpose()?;
    let limit = limit.max(1);
    let mut stmt = c
        .prepare(&format!(
            "SELECT {WAIT_COLUMNS} FROM waits w JOIN runs r ON r.run_id = w.run_id
              WHERE w.project = ?1 AND r.status = 'running' AND w.expires_at > ?2
                AND (CAST(?3 AS TEXT) IS NULL OR w.event = ?3)
                AND (CAST(?4 AS BIGINT) IS NULL OR w.expires_at > ?4
                     OR (w.expires_at = ?4 AND (w.run_id > ?5
                         OR (w.run_id = ?5 AND w.step_key > ?6))))
              ORDER BY w.expires_at, w.run_id, w.step_key
              LIMIT ?7"
        ))
        .map_err(be)?;
    let rows = stmt
        .query_map(
            params![
                filter.project,
                ns(now),
                filter.event,
                after.as_ref().map(|a| a.expires_at),
                after.as_ref().map(|a| a.run_id.as_str()),
                after.as_ref().map(|a| a.step_key.as_str()),
                (limit + 1) as i64
            ],
            row_to_wait,
        )
        .map_err(be)?;
    let mut waits: Vec<Wait> = rows.collect::<DbResult<_>>().map_err(be)?;
    let more = waits.len() > limit;
    waits.truncate(limit);
    let next_cursor = waits.last().filter(|_| more).map(|w| {
        WaitCursor {
            expires_at: ns(w.expires_at),
            run_id: w.run_id.clone(),
            step_key: w.step_key.clone(),
        }
        .to_string()
    });
    Ok(WaitPage { waits, next_cursor })
}
