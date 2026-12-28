//! Which step a claim is offered next: the runnable set, in order, and the
//! concurrency rule each run is held to. Section 5.4 of the contract.

use super::*;
use crate::template::render_string;

/// How many candidates the first page of a claim reads, and the most a later
/// one does. A page past the first is read only when a whole one was refused.
const PAGE_MAX: usize = 200;

/// Whether run `r` may have one more step offered under its concurrency rule.
///
/// It stands in the candidate query, so a run without room hides no other, and
/// is asked again before each lease, because the lease before it may have
/// taken the last place.
const HAS_ROOM: &str = "(r.concurrency_limit IS NULL
    OR (r.concurrency_per = 'run' AND r.slot_at IS NOT NULL)
    OR CASE r.concurrency_per WHEN 'run' THEN
          (SELECT COUNT(*) FROM runs h
            WHERE h.project = r.project AND h.definition_id = r.definition_id
              AND h.concurrency_key = r.concurrency_key
              AND h.status = 'running' AND h.slot_at IS NOT NULL)
       ELSE
          (SELECT COUNT(*) FROM runs h JOIN step_attempts s ON s.run_id = h.run_id
            WHERE h.project = r.project AND h.definition_id = r.definition_id
              AND h.concurrency_key = r.concurrency_key
              AND h.status = 'running' AND s.status IN ('leased','started','orphaned'))
       END < r.concurrency_limit)";

/// A step a claim may offer, and its place in the order.
pub(super) struct Candidate {
    pub(super) run_id: String,
    pub(super) step_key: String,
    pub(super) attempt: i64,
    rank: i64,
    created_at: i64,
}

/// The runnable steps of a project, a page at a time, the highest priority and
/// then the oldest run first.
///
/// Runnable is a slot on disk, a live run under a live root, no other attempt
/// of the same step held or inside its reclaim window, room under the
/// concurrency rule, and no retry timer still counting down. `orphaned` is in
/// the exclusion list on purpose, which is what makes the reclaim window a
/// safety property of one `WHERE` clause rather than a promise. The ceilings
/// and a fan-out's own bound are decided by the claim, because a ceiling that
/// refuses a lease also ends the run.
pub(super) struct Queue<'a> {
    project: &'a str,
    /// Only this run.
    run_id: Option<&'a str>,
    page: usize,
    after: Option<Candidate>,
    done: bool,
}

impl<'a> Queue<'a> {
    pub(super) fn new(project: &'a str, run_id: Option<&'a str>, wanted: usize) -> Self {
        Self { project, run_id, page: wanted.clamp(1, PAGE_MAX), after: None, done: false }
    }

    /// The next page. Empty when nothing is left to look at.
    pub(super) fn next(&mut self, tx: &Connection) -> Result<Vec<Candidate>> {
        if self.done {
            return Ok(Vec::new());
        }
        let (rank, created_at, run_id, step_key) = match &self.after {
            Some(c) => (c.rank, c.created_at, c.run_id.as_str(), c.step_key.as_str()),
            None => (i64::MIN, i64::MIN, "", ""),
        };
        let mut stmt = tx
            .prepare(&format!(
                "SELECT a.run_id, a.step_key, a.attempt, -COALESCE(r.priority, 0), r.created_at
                   FROM step_attempts a
                   JOIN runs r    ON r.run_id = a.run_id
                   JOIN runs root ON root.run_id = r.root_run_id
                  WHERE a.status = 'pending'
                    AND a.kind IN ('task','agent')
                    AND r.status = 'running'
                    AND root.status = 'running'
                    AND r.project = ?1
                    AND (CAST(?2 AS TEXT) IS NULL OR a.run_id = ?2)
                    AND NOT EXISTS (SELECT 1 FROM step_attempts b
                                     WHERE b.run_id = a.run_id
                                       AND b.step_key = a.step_key
                                       AND b.status IN ('leased','started','orphaned'))
                    AND NOT EXISTS (SELECT 1 FROM timers t
                                     WHERE t.run_id = a.run_id AND t.step_key = a.step_key
                                       AND t.kind = 'retry')
                    AND {HAS_ROOM}
                    AND (-COALESCE(r.priority, 0), r.created_at, a.run_id, a.step_key)
                        > (CAST(?3 AS BIGINT), CAST(?4 AS BIGINT), CAST(?5 AS TEXT),
                           CAST(?6 AS TEXT))
                  ORDER BY -COALESCE(r.priority, 0), r.created_at, a.run_id, a.step_key
                  LIMIT ?7"
            ))
            .map_err(be)?;
        let size = self.page as i64;
        let page = stmt
            .query_map(
                params![self.project, self.run_id, rank, created_at, run_id, step_key, size],
                |r| {
                    Ok(Candidate {
                        run_id: r.get(0)?,
                        step_key: r.get(1)?,
                        attempt: r.get(2)?,
                        rank: r.get(3)?,
                        created_at: r.get(4)?,
                    })
                },
            )
            .map_err(be)?
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(be)?;
        self.done = page.len() < self.page;
        self.page = (self.page * 4).min(PAGE_MAX);
        self.after = page.last().map(|c| Candidate {
            run_id: c.run_id.clone(),
            step_key: c.step_key.clone(),
            ..*c
        });
        Ok(page)
    }
}

/// Take a place for one more step of `run`, or say there is none.
pub(super) fn take_place(tx: &Connection, run: &Run, now: OffsetDateTime) -> Result<bool> {
    let Some(rule) = &run.concurrency else { return Ok(true) };
    let room = tx
        .query_row(
            &format!("SELECT 1 FROM runs r WHERE r.run_id = ?1 AND {HAS_ROOM}"),
            params![run.run_id],
            |r| r.get::<_, i64>(0),
        )
        .optional()
        .map_err(be)?;
    if room.is_none() {
        return Ok(false);
    }
    if rule.per == Per::Run {
        tx.execute(
            "UPDATE runs SET slot_at = ?2 WHERE run_id = ?1 AND slot_at IS NULL",
            params![run.run_id, ns(now)],
        )
        .map_err(be)?;
    }
    Ok(true)
}

/// The rule a new run is held to. Its key is rendered here, once.
///
/// A child of a run with the same definition and key is held to none. It works
/// in that ancestor's slot: an ancestor waiting for a child waiting for the
/// ancestor's slot would never end.
pub(super) fn rule_of(tx: &Connection, graph: &Graph, run: &Run) -> Result<Option<HeldTo>> {
    let Some(rule) = &graph.concurrency else { return Ok(None) };
    let context = context_for(run, &Journal::default(), &Scope::top());
    let key = rule.key.as_ref().map_or_else(String::new, |k| render_string(k, &context));
    let mut parent = run.parent_run_id.clone();
    while let Some(id) = parent {
        let above = load_run(tx, &id)?;
        let same = above.definition_id == run.definition_id
            && above.concurrency.as_ref().is_some_and(|held| held.key == key);
        if same {
            return Ok(None);
        }
        parent = above.parent_run_id;
    }
    Ok(Some(HeldTo { key, limit: rule.limit, per: rule.per }))
}
