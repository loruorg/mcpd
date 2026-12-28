//! Schedules in the database: storing them, and claiming a fire in the
//! transaction that starts its run. Section 5.2 of the contract.

use super::*;
use crate::schedule::timing::settle;
use crate::schedule::{
    Fire, FireCursor, FirePage, Missed, Outcome, Overlap, Schedule, ScheduleDocument, SchedulePage,
    ScheduleReport, ScheduleStore, Trigger, When, HISTORY,
};
use crate::template;

/// How many due schedules one pass handles. The next pass is a second away.
const DUE_BATCH: usize = 256;

const SCHEDULE_COLUMNS: &str = "project, schedule_id, definition_id, definition_version, input,
        correlation, cron, timezone, run_at, end_at, overlap, missed, paused, next_fire_at,
        created_at, updated_at, on_end";

const FIRE_COLUMNS: &str =
    "fire_id, schedule_id, fire_time, until_time, trigger_kind, outcome, run_id, message, at";

fn row_to_schedule(r: &Row) -> DbResult<Schedule> {
    let cron: Option<String> = r.get(6)?;
    let timezone: Option<String> = r.get(7)?;
    let run_at: Option<i64> = r.get(8)?;
    let overlap: String = r.get(10)?;
    let missed: String = r.get(11)?;
    let when = match (cron, run_at) {
        (Some(expression), _) => When::cron(&expression, timezone.as_deref())
            .map_err(|e| bad_column(6, format!("unreadable schedule: {e}")))?,
        (None, Some(instant)) => When::once(at(instant)),
        (None, None) => return Err(bad_column(6, "a schedule with no time".into())),
    };
    Ok(Schedule {
        document: ScheduleDocument {
            project: r.get(0)?,
            schedule_id: r.get(1)?,
            definition_id: r.get(2)?,
            definition_version: r.get::<_, Option<i64>>(3)?.map(|v| v as u32),
            input: unjson(r.get(4)?),
            correlation: unjson(r.get(5)?),
            when,
            end_at: r.get::<_, Option<i64>>(9)?.map(at),
            overlap: Overlap::parse(&overlap)
                .ok_or_else(|| bad_column(10, format!("unknown overlap {overlap}")))?,
            missed: Missed::parse(&missed)
                .ok_or_else(|| bad_column(11, format!("unknown missed rule {missed}")))?,
            on_end: unjson(r.get(16)?),
        },
        paused: r.get::<_, i64>(12)? != 0,
        next_fire_at: r.get::<_, Option<i64>>(13)?.map(at),
        last_fire: None,
        created_at: at(r.get(14)?),
        updated_at: at(r.get(15)?),
    })
}

fn row_to_fire(r: &Row) -> DbResult<Fire> {
    let trigger: String = r.get(4)?;
    let outcome: String = r.get(5)?;
    Ok(Fire {
        fire_id: r.get(0)?,
        schedule_id: r.get(1)?,
        fire_time: at(r.get(2)?),
        until: r.get::<_, Option<i64>>(3)?.map(at),
        trigger: Trigger::parse(&trigger)
            .ok_or_else(|| bad_column(4, format!("unknown trigger {trigger}")))?,
        outcome: Outcome::parse(&outcome)
            .ok_or_else(|| bad_column(5, format!("unknown outcome {outcome}")))?,
        run_id: r.get(6)?,
        message: r.get(7)?,
        at: at(r.get(8)?),
    })
}

fn history(
    c: &Connection,
    project: &str,
    schedule_id: &str,
    limit: usize,
    cursor: Option<&FireCursor>,
) -> Result<Vec<Fire>> {
    let mut stmt = c
        .prepare(&format!(
            "SELECT {FIRE_COLUMNS} FROM schedule_fires
              WHERE project = ?1 AND schedule_id = ?2
                AND (CAST(?3 AS BIGINT) IS NULL OR at < ?3 OR (at = ?3 AND fire_id < ?4))
              ORDER BY at DESC, fire_id DESC LIMIT ?5"
        ))
        .map_err(be)?;
    let rows = stmt
        .query_map(
            params![
                project,
                schedule_id,
                cursor.map(|c| c.at),
                cursor.map(|c| c.fire_id.as_str()),
                limit as i64
            ],
            row_to_fire,
        )
        .map_err(be)?;
    rows.collect::<DbResult<_>>().map_err(be)
}

fn find(c: &Connection, project: &str, schedule_id: &str) -> Result<Option<Schedule>> {
    c.query_row(
        &format!(
            "SELECT {SCHEDULE_COLUMNS} FROM schedules WHERE project = ?1 AND schedule_id = ?2"
        ),
        params![project, schedule_id],
        row_to_schedule,
    )
    .optional()
    .map_err(be)
}

fn load(c: &Connection, project: &str, schedule_id: &str) -> Result<Schedule> {
    let mut s = find(c, project, schedule_id)?
        .ok_or_else(|| Error::NotFound { kind: "schedule", id: schedule_id.to_string() })?;
    s.last_fire = history(c, project, schedule_id, 1, None)?.pop();
    Ok(s)
}

/// The input one fire starts its run with.
fn input_at(doc: &ScheduleDocument, fire_time: OffsetDateTime) -> Option<Value> {
    let ctx = json!({ "fire_time": rfc3339(fire_time), "schedule_id": doc.schedule_id });
    doc.input.as_ref().map(|template| render(template, &ctx))
}

/// The rules a stored schedule has to hold, checked against the definition as
/// it is now. A definition that changes later is judged at each fire.
fn check(tx: &Connection, doc: &ScheduleDocument, sample: OffsetDateTime) -> Result<()> {
    if let Some(input) = &doc.input {
        template::check(input).map_err(|e| Error::Invalid(format!("input: {e}")))?;
        for path in template::find_paths(input) {
            if path != "fire_time" && path != "schedule_id" {
                return Err(Error::Invalid(format!(
                    "input: \"{path}\" is not something a schedule can read; it can read \
                     fire_time and schedule_id"
                )));
            }
        }
    }
    let version = resolve_version(tx, &doc.project, &doc.definition_id, doc.definition_version)?;
    let definition = load_definition(tx, &doc.project, &doc.definition_id, version)?;
    let graph = Graph::parse(&definition.body)?;
    match input_violation(&graph, input_at(doc, sample).as_ref()) {
        Some(m) => Err(Error::Invalid(format!("input does not satisfy input_schema: {m}"))),
        None => Ok(()),
    }
}

/// The fire a replaced schedule waits for. Unchanged timing keeps the one it
/// had: a deploy that stores the same document again after an outage must not
/// step over the fires the outage missed, nor run a one-time schedule twice.
fn next_after_put(
    doc: &ScheduleDocument,
    held: Option<&Schedule>,
    now: OffsetDateTime,
) -> Result<Option<OffsetDateTime>> {
    let fresh = doc.when.next(now, doc.end_at);
    if let Some(held) = held.filter(|h| h.document.when == doc.when) {
        let kept = held.next_fire_at.filter(|t| doc.end_at.is_none_or(|end| *t <= end));
        // A cron schedule that had run out may have been given a later end.
        return Ok(if doc.when.run_at().is_some() { kept } else { kept.or(fresh) });
    }
    if let (Some(run_at), None) = (doc.when.run_at(), fresh) {
        return Err(Error::Invalid(if run_at <= now {
            format!("run_at: {} has passed", rfc3339(run_at))
        } else {
            format!("end_at: is before run_at {}", rfc3339(run_at))
        }));
    }
    if fresh.is_none() {
        return Err(Error::Invalid("end_at: is before the first time this fires".into()));
    }
    Ok(fresh)
}

fn put(tx: &Connection, doc: &ScheduleDocument, now: OffsetDateTime) -> Result<Schedule> {
    let held = find(tx, &doc.project, &doc.schedule_id)?;
    let next = next_after_put(doc, held.as_ref(), now)?;
    check(tx, doc, next.unwrap_or(now))?;
    let paused = held.is_some_and(|h| h.paused);
    tx.execute(
        "INSERT INTO schedules (project, schedule_id, definition_id, definition_version, input,
                                correlation, cron, timezone, run_at, end_at, overlap, missed,
                                paused, next_fire_at, created_at, updated_at, on_end)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?15,?16)
           ON CONFLICT (project, schedule_id) DO UPDATE
             SET definition_id = ?3, definition_version = ?4, input = ?5, correlation = ?6,
                 cron = ?7, timezone = ?8, run_at = ?9, end_at = ?10, overlap = ?11, missed = ?12,
                 next_fire_at = ?14, updated_at = ?15, on_end = ?16",
        params![
            doc.project,
            doc.schedule_id,
            doc.definition_id,
            doc.definition_version.map(i64::from),
            json(&doc.input),
            json(&doc.correlation),
            doc.when.expression(),
            doc.when.timezone(),
            doc.when.run_at().map(ns),
            doc.end_at.map(ns),
            doc.overlap.as_str(),
            doc.missed.as_str(),
            i64::from(paused),
            next.filter(|_| !paused).map(ns),
            ns(now),
            json(&doc.on_end)
        ],
    )
    .map_err(be)?;
    load(tx, &doc.project, &doc.schedule_id)
}

fn set_paused(
    tx: &Connection,
    project: &str,
    schedule_id: &str,
    paused: bool,
    now: OffsetDateTime,
) -> Result<Schedule> {
    let s = load(tx, project, schedule_id)?;
    if s.paused == paused {
        return Ok(s);
    }
    let next = if paused { None } else { s.document.when.next(now, s.document.end_at) };
    if let (false, None, Some(run_at)) = (paused, next, s.document.when.run_at()) {
        return Err(Error::Invalid(format!(
            "run_at {} passed while the schedule was paused; store it again with a later one",
            rfc3339(run_at)
        )));
    }
    tx.execute(
        "UPDATE schedules SET paused = ?1, next_fire_at = ?2, updated_at = ?3
          WHERE project = ?4 AND schedule_id = ?5",
        params![i64::from(paused), next.map(ns), ns(now), project, schedule_id],
    )
    .map_err(be)?;
    load(tx, project, schedule_id)
}

fn record(tx: &Connection, project: &str, f: &Fire) -> Result<()> {
    tx.execute(
        "INSERT INTO schedule_fires (fire_id, project, schedule_id, fire_time, until_time,
                                     trigger_kind, outcome, run_id, message, at)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
        params![
            f.fire_id,
            project,
            f.schedule_id,
            ns(f.fire_time),
            f.until.map(ns),
            f.trigger.as_str(),
            f.outcome.as_str(),
            f.run_id,
            f.message,
            ns(f.at)
        ],
    )
    .map_err(be)?;
    Ok(())
}

/// The runs a schedule started that have not ended.
fn running(tx: &Connection, project: &str, schedule_id: &str) -> Result<Vec<String>> {
    let mut stmt = tx
        .prepare(
            "SELECT run_id FROM runs
              WHERE project = ?1 AND schedule_id = ?2 AND status = 'running'
              ORDER BY created_at, run_id",
        )
        .map_err(be)?;
    let rows = stmt.query_map(params![project, schedule_id], |r| r.get(0)).map_err(be)?;
    rows.collect::<DbResult<_>>().map_err(be)
}

fn start_for(
    tx: &Connection,
    doc: &ScheduleDocument,
    fire_time: OffsetDateTime,
    idempotency_key: Option<String>,
    cfg: &Walk,
    now: OffsetDateTime,
) -> Result<Run> {
    let req = StartRun {
        project: doc.project.clone(),
        definition_id: doc.definition_id.clone(),
        definition_version: doc.definition_version,
        input: input_at(doc, fire_time),
        correlation: doc.correlation.clone(),
        idempotency_key,
        schedule_id: Some(doc.schedule_id.clone()),
        priority: None,
        on_end: doc.on_end.clone(),
    };
    start_in(tx, &req, cfg, now)
}

/// Claim one schedule's due fires and settle them, in the caller's
/// transaction. Answers nothing when another daemon already has.
fn fire(
    tx: &Connection,
    project: &str,
    schedule_id: &str,
    cfg: &Walk,
    now: OffsetDateTime,
) -> Result<ScheduleReport> {
    let mut report = ScheduleReport::default();
    let Some(s) = find(tx, project, schedule_id)? else { return Ok(report) };
    let Some(due) = s.next_fire_at.filter(|t| *t <= now) else { return Ok(report) };
    let doc = &s.document;
    // The claim. Conditional on the fire that was read, so of two daemons that
    // both read it one changes nothing and stops here.
    let claimed = tx
        .execute(
            "UPDATE schedules SET next_fire_at = ?1
              WHERE project = ?2 AND schedule_id = ?3 AND next_fire_at = ?4",
            params![doc.when.next(now, doc.end_at).map(ns), project, schedule_id, ns(due)],
        )
        .map_err(be)?;
    if claimed == 0 {
        return Ok(report);
    }

    let row = |fire_time: OffsetDateTime, outcome: Outcome| Fire {
        fire_id: new_id("fire"),
        schedule_id: schedule_id.to_string(),
        fire_time,
        until: None,
        trigger: Trigger::Schedule,
        outcome,
        run_id: None,
        message: None,
        at: now,
    };
    let settled = settle(&doc.when, due, now, doc.end_at, doc.missed == Missed::RunOnce);
    if let Some((first, last)) = settled.missed {
        report.missed += 1;
        let message = Some("no daemon was running".to_string());
        let missed = Fire { until: Some(last), message, ..row(first, Outcome::Missed) };
        record(tx, project, &missed)?;
    }
    let Some(fire_time) = settled.fire else { return Ok(report) };

    match doc.overlap {
        Overlap::Allow => {}
        Overlap::Skip => {
            if let Some(run_id) = running(tx, project, schedule_id)?.into_iter().next() {
                report.skipped += 1;
                let message = Some(format!("run {run_id} is still running"));
                record(tx, project, &Fire { message, ..row(fire_time, Outcome::Skipped) })?;
                return Ok(report);
            }
        }
        Overlap::CancelPrevious => {
            for run_id in running(tx, project, schedule_id)? {
                cancel_tree(tx, &run_id, cfg, now)?;
            }
        }
    }

    let key = format!("{schedule_id}:{}", rfc3339(fire_time));
    match start_for(tx, doc, fire_time, Some(key), cfg, now) {
        Ok(run) => {
            report.started += 1;
            let run_id = Some(run.run_id);
            record(tx, project, &Fire { run_id, ..row(fire_time, Outcome::Started) })?;
        }
        // Refused before anything was written: the definition is gone, or the
        // version stored since does not take this input.
        Err(e @ (Error::Invalid(_) | Error::NotFound { .. })) => {
            report.failed += 1;
            let message = Some(e.to_string());
            record(tx, project, &Fire { message, ..row(fire_time, Outcome::Failed) })?;
        }
        Err(e) => return Err(e),
    }
    Ok(report)
}

/// Delete schedules, and the history that names them.
fn delete_where(tx: &Connection, condition: &str, p: &[Arg<'_>]) -> Result<usize> {
    tx.execute(
        &format!(
            "DELETE FROM schedule_fires WHERE EXISTS
                (SELECT 1 FROM schedules s
                  WHERE s.project = schedule_fires.project
                    AND s.schedule_id = schedule_fires.schedule_id AND {condition})"
        ),
        p,
    )
    .map_err(be)?;
    tx.execute(&format!("DELETE FROM schedules AS s WHERE {condition}"), p).map_err(be)
}

/// Delete the schedules whose runs are attributed to one person.
pub(super) fn erase_subject(tx: &Connection, project: &str, user_id: &str) -> Result<usize> {
    let user = correlation_field(tx.dialect(), "s.correlation", "user_id");
    delete_where(tx, &format!("s.project = ?1 AND {user} = ?2"), params![project, user_id])
}

/// Delete the history of a project's schedules from before `cutoff`.
pub(super) fn trim(tx: &Connection, project: &str, cutoff: OffsetDateTime) -> Result<usize> {
    tx.execute(
        "DELETE FROM schedule_fires WHERE project = ?1 AND at < ?2",
        params![project, ns(cutoff)],
    )
    .map_err(be)
}

#[async_trait]
impl<B: Backend> ScheduleStore for Engine<B> {
    async fn put(&self, document: ScheduleDocument, now: OffsetDateTime) -> Result<Schedule> {
        self.with_write(move |conn| in_tx(conn, |tx| put(tx, &document, now))).await
    }

    async fn get(&self, project: &str, schedule_id: &str) -> Result<Schedule> {
        let (project, id) = (project.to_string(), schedule_id.to_string());
        self.with_write(move |conn| load(conn, &project, &id)).await
    }

    async fn list(
        &self,
        project: &str,
        definition_id: Option<&str>,
        limit: usize,
        cursor: Option<&str>,
    ) -> Result<SchedulePage> {
        let (project, definition_id) = (project.to_string(), definition_id.map(str::to_string));
        let cursor = cursor.map(str::to_string);
        let limit = limit.max(1);
        self.with_write(move |conn| {
            let mut stmt = conn
                .prepare(&format!(
                    "SELECT {SCHEDULE_COLUMNS} FROM schedules
                      WHERE project = ?1 AND (CAST(?2 AS TEXT) IS NULL OR definition_id = ?2)
                        AND (CAST(?3 AS TEXT) IS NULL OR schedule_id > ?3)
                      ORDER BY schedule_id LIMIT ?4"
                ))
                .map_err(be)?;
            let rows = stmt
                .query_map(
                    params![project, definition_id, cursor, (limit + 1) as i64],
                    row_to_schedule,
                )
                .map_err(be)?;
            let mut schedules: Vec<Schedule> = rows.collect::<DbResult<_>>().map_err(be)?;
            let more = schedules.len() > limit;
            schedules.truncate(limit);
            for s in &mut schedules {
                let id = &s.document.schedule_id;
                s.last_fire = history(conn, &project, id, 1, None)?.pop();
            }
            let next_cursor =
                schedules.last().filter(|_| more).map(|s| s.document.schedule_id.clone());
            Ok(SchedulePage { schedules, next_cursor })
        })
        .await
    }

    async fn delete(&self, project: &str, schedule_id: &str) -> Result<()> {
        let (project, id) = (project.to_string(), schedule_id.to_string());
        self.with_write(move |conn| {
            in_tx(conn, |tx| {
                match delete_where(
                    tx,
                    "s.project = ?1 AND s.schedule_id = ?2",
                    params![project, id],
                )? {
                    0 => Err(Error::NotFound { kind: "schedule", id: id.clone() }),
                    _ => Ok(()),
                }
            })
        })
        .await
    }

    async fn pause(
        &self,
        project: &str,
        schedule_id: &str,
        now: OffsetDateTime,
    ) -> Result<Schedule> {
        let (project, id) = (project.to_string(), schedule_id.to_string());
        self.with_write(move |conn| in_tx(conn, |tx| set_paused(tx, &project, &id, true, now)))
            .await
    }

    async fn resume(
        &self,
        project: &str,
        schedule_id: &str,
        now: OffsetDateTime,
    ) -> Result<Schedule> {
        let (project, id) = (project.to_string(), schedule_id.to_string());
        self.with_write(move |conn| in_tx(conn, |tx| set_paused(tx, &project, &id, false, now)))
            .await
    }

    async fn run_now(
        &self,
        project: &str,
        schedule_id: &str,
        idempotency_key: Option<String>,
        now: OffsetDateTime,
    ) -> Result<Run> {
        let (project, id) = (project.to_string(), schedule_id.to_string());
        let cfg = self.config;
        self.with_write_waking(Wake::Workers, move |conn| {
            in_tx(conn, |tx| {
                let s = load(tx, &project, &id)?;
                let run =
                    start_for(tx, &s.document, now, idempotency_key.clone(), &Walk::new(cfg), now)?;
                // A repost of the caller's key answers the run it started, and
                // the history already has that fire.
                if run.created_at == now {
                    let fire = Fire {
                        fire_id: new_id("fire"),
                        schedule_id: id.clone(),
                        fire_time: now,
                        until: None,
                        trigger: Trigger::Manual,
                        outcome: Outcome::Started,
                        run_id: Some(run.run_id.clone()),
                        message: None,
                        at: now,
                    };
                    record(tx, &project, &fire)?;
                }
                Ok(run)
            })
        })
        .await
    }

    async fn fires(
        &self,
        project: &str,
        schedule_id: &str,
        limit: usize,
        cursor: Option<FireCursor>,
    ) -> Result<FirePage> {
        let (project, id) = (project.to_string(), schedule_id.to_string());
        let limit = limit.max(1);
        self.with_write(move |conn| {
            if find(conn, &project, &id)?.is_none() {
                return Err(Error::NotFound { kind: "schedule", id: id.clone() });
            }
            let mut fires = history(conn, &project, &id, limit + 1, cursor.as_ref())?;
            let more = fires.len() > limit;
            fires.truncate(limit);
            let next_cursor = fires
                .last()
                .filter(|_| more)
                .map(|f| FireCursor { at: ns(f.at), fire_id: f.fire_id.clone() }.to_string());
            Ok(FirePage { fires, next_cursor })
        })
        .await
    }

    async fn run_due(&self, now: OffsetDateTime) -> Result<ScheduleReport> {
        let cfg = self.config;
        let report = self
            .with_write(move |conn| {
                let due: Vec<(String, String)> = {
                    let mut stmt = conn
                        .prepare(
                            "SELECT project, schedule_id FROM schedules
                              WHERE next_fire_at <= ?1 ORDER BY next_fire_at LIMIT ?2",
                        )
                        .map_err(be)?;
                    let rows = stmt
                        .query_map(params![ns(now), DUE_BATCH as i64], |r| {
                            Ok((r.get(0)?, r.get(1)?))
                        })
                        .map_err(be)?;
                    rows.collect::<DbResult<_>>().map_err(be)?
                };
                let mut total = ScheduleReport::default();
                for (project, id) in due {
                    match in_tx(conn, |tx| fire(tx, &project, &id, &Walk::new(cfg), now)) {
                        Ok(r) => {
                            total.started += r.started;
                            total.skipped += r.skipped;
                            total.missed += r.missed;
                            total.failed += r.failed;
                        }
                        // Rolled back whole, so the fire is still due and the
                        // next pass tries it again.
                        Err(e) => tracing::error!(
                            project, schedule_id = %id, error = %e,
                            "a due schedule could not be handled"
                        ),
                    }
                }
                conn.execute(
                    "DELETE FROM schedule_fires WHERE at < ?1",
                    params![ns(now - HISTORY)],
                )
                .map_err(be)?;
                Ok(total)
            })
            .await?;
        if report.started > 0 {
            self.wake(Wake::Workers);
        }
        Ok(report)
    }

    async fn erase_project(&self, project: &str) -> Result<usize> {
        let project = project.to_string();
        self.with_write(move |conn| {
            in_tx(conn, |tx| delete_where(tx, "s.project = ?1", params![project]))
        })
        .await
    }
}
