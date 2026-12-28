//! Starting a new run from one that has ended. Section 5.3 of the contract.
//!
//! The ended run is read and never written. What the new run needs of its
//! journal is copied into the new run, so the walk, the templates and the
//! cause of a failure read one run's rows and nothing has to follow a link.

use super::*;
use crate::store::Rerun;

/// Where the walk of the new run starts, and the source it starts from.
struct Origin {
    source: Run,
    position: usize,
}

/// The top-level steps of a definition body, as they were stored.
fn steps_of(body: &Value) -> &[Value] {
    body.get("steps").and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

/// The position of the top-level step `from_step` names, checked against the
/// source: a step the source never reached has no journal before it to copy.
fn position_of(graph: &Graph, source: &Run, from_step: &str) -> Result<usize> {
    let Some(position) = graph.steps.iter().position(|n| n.id() == from_step) else {
        let container = graph.nodes().get(from_step).map(|p| p.container.id().to_string());
        return Err(Error::Invalid(match container {
            Some(id) => format!(
                "from_step: \"{from_step}\" is inside \"{id}\"; name \"{id}\", which runs again whole"
            ),
            None => format!("from_step: the definition has no step \"{from_step}\""),
        }));
    };
    if position > source.cursor.index {
        return Err(Error::Invalid(format!(
            "from_step: run {} ended before it reached \"{from_step}\"",
            source.run_id
        )));
    }
    Ok(position)
}

/// Refuse a version whose steps before `position` are not the source's. The
/// outputs copied for them would be answers to a graph that did not ask.
fn same_before(held: &Definition, wanted: &Definition, position: usize) -> Result<()> {
    let (old, new) = (steps_of(&held.body), steps_of(&wanted.body));
    for (i, step) in old.iter().take(position).enumerate() {
        let same = new
            .get(i)
            .is_some_and(|n| crate::canonical::to_string(n) == crate::canonical::to_string(step));
        if !same {
            let id = step.get("id").and_then(Value::as_str).unwrap_or_default();
            return Err(Error::Invalid(format!(
                "version: step \"{id}\" is not the same in version {} and version {}, so what it \
                 answered cannot be carried over; run again from \"{id}\" or from the start",
                held.version, wanted.version
            )));
        }
    }
    Ok(())
}

/// The top-level position a step key sits at.
fn position_in(graph: &Graph, step_key: &str) -> Option<usize> {
    let root = parse_key(step_key).root;
    graph.steps.iter().position(|n| n.id() == root)
}

/// The `at_most_once` steps the new run would reach whose body already started
/// once, in the source or in a child run of it.
fn started_once(
    tx: &Connection,
    run: &Run,
    from: &dyn Fn(&str) -> bool,
    out: &mut Vec<String>,
) -> Result<()> {
    for a in attempts_of(tx, &run.run_id)? {
        if a.effect == Effect::AtMostOnce && a.started_at.is_some() && from(&a.step_key) {
            out.push(a.step_key);
        }
    }
    for child_id in child_run_ids(tx, &run.run_id, false)? {
        let child = load_run(tx, &child_id)?;
        let Some(step) = &child.parent_step_key else { continue };
        if from(step) {
            let mut inside = Vec::new();
            started_once(tx, &child, &|_| true, &mut inside)?;
            out.extend(inside.into_iter().map(|key| format!("{step} > {key}")));
        }
    }
    Ok(())
}

/// The state the new run starts with: what the copied attempts sent, in the
/// order they landed.
fn state_after(source: &Run, attempts: &[Attempt], copied: &[Attempt]) -> Value {
    // A source from before attempts recorded what they sent.
    if attempts.iter().all(|a| a.state.is_none()) {
        return source.state.clone();
    }
    let mut landed: Vec<&Attempt> = copied.iter().filter(|a| a.state.is_some()).collect();
    landed.sort_by_key(|a| a.ended_at);
    landed.into_iter().fold(Value::Object(Map::new()), |state, a| merged(&state, a.state.as_ref()))
}

/// A child run as the one attempt that stands for it in a copied journal.
fn stand_in(child: &Run, run_id: &str) -> Option<Attempt> {
    let status = match child.status {
        RunStatus::Running => return None,
        RunStatus::Succeeded => AttemptStatus::Succeeded,
        RunStatus::TimedOut => AttemptStatus::TimedOut,
        RunStatus::Failed | RunStatus::Cancelled => AttemptStatus::Failed,
    };
    Some(Attempt {
        run_id: run_id.to_string(),
        step_key: child.parent_step_key.clone()?,
        attempt: 0,
        kind: StepKind::Subworkflow,
        effect: Effect::AtLeastOnce,
        status,
        input: child.input.clone(),
        output: child.output.clone(),
        error: child.error.clone(),
        error_class: child.error_class,
        error_details: None,
        usage: None,
        cost_usd: Some(child.cost_usd),
        state: None,
        span_id: child.root_span_id.clone(),
        deadline_ms: None,
        budget_spent: false,
        lease_id: None,
        lease_owner: None,
        lease_until: None,
        leased_at: None,
        started_at: None,
        orphaned_at: None,
        reclaim_until: None,
        ended_at: Some(child.updated_at),
        ended_by_lease_id: None,
        created_at: child.created_at,
        copied_from: Some(child.run_id.clone()),
    })
}

/// The attempts of the source that come before the new run's first step.
fn copied(
    tx: &Connection,
    graph: &Graph,
    origin: &Origin,
    attempts: &[Attempt],
) -> Result<Vec<Attempt>> {
    let before = |key: &str| position_in(graph, key).is_some_and(|p| p < origin.position);
    let mut out: Vec<Attempt> = attempts
        .iter()
        .filter(|a| a.status.is_terminal() && before(&a.step_key))
        .map(|a| Attempt {
            // A lease addresses one row, and this one was never leased.
            lease_id: None,
            ended_by_lease_id: None,
            // A source that was itself copied into names where the row began.
            copied_from: a.copied_from.clone().or_else(|| Some(a.run_id.clone())),
            ..a.clone()
        })
        .collect();
    for child_id in child_run_ids(tx, &origin.source.run_id, false)? {
        let child = load_run(tx, &child_id)?;
        if child.parent_step_key.as_deref().is_some_and(before) {
            out.extend(stand_in(&child, &origin.source.run_id));
        }
    }
    Ok(out)
}

pub(super) fn rerun(
    tx: &Connection,
    req: &Rerun,
    cfg: &RunConfig,
    now: OffsetDateTime,
) -> Result<Run> {
    let source = load_run(tx, &req.run_id)?;
    if let Some(run) = held_run(tx, &source.project, req.idempotency_key.as_deref())? {
        return Ok(run);
    }
    if !source.status.is_terminal() {
        return Err(Error::Invalid(format!(
            "run {} is still running; cancel it first, or let it end",
            source.run_id
        )));
    }

    let id = &source.definition_id;
    let held = load_definition(tx, &source.project, id, source.definition_version)?;
    let version = req.version.unwrap_or(source.definition_version);
    let wanted = load_definition(tx, &source.project, id, version)?;
    let graph = Graph::parse(&wanted.body)?;
    let position = match &req.from_step {
        None => 0,
        Some(step) => position_of(&graph, &source, step)?,
    };
    same_before(&held, &wanted, position)?;

    let old_graph = Graph::parse(&held.body)?;
    if !req.repeat_at_most_once {
        let mut steps = Vec::new();
        let again = |key: &str| position_in(&old_graph, key).is_none_or(|p| p >= position);
        started_once(tx, &source, &again, &mut steps)?;
        steps.sort();
        steps.dedup();
        if !steps.is_empty() {
            return Err(Error::WouldRepeat { steps });
        }
    }

    let origin = Origin { source, position };
    let attempts = attempts_of(tx, &origin.source.run_id)?;
    let kept = copied(tx, &old_graph, &origin, &attempts)?;
    let source = &origin.source;
    let start = StartRun {
        project: source.project.clone(),
        definition_id: source.definition_id.clone(),
        definition_version: Some(version),
        input: req.input.clone().or_else(|| source.input.clone()),
        correlation: Some(source.correlation.clone()),
        idempotency_key: req.idempotency_key.clone(),
        schedule_id: None,
        priority: Some(source.priority),
        on_end: source.on_end.clone(),
    };
    let lineage = Lineage {
        rerun_of: source.run_id.clone(),
        rerun_from: req.from_step.clone(),
        position,
        state: if position == 0 {
            Value::Object(Map::new())
        } else {
            state_after(source, &attempts, &kept)
        },
        attempts: kept,
    };
    begin(tx, &start, Some(lineage), cfg, now)
}
