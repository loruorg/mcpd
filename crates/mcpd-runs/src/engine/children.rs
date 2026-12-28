//! Child runs: starting one for a step of its parent, and what its end does to
//! that step. The step is a whole position, a branch, an item or an iteration,
//! and it makes no difference here which.

use super::*;

/// Start the child run a slot of `parent` names, unless it is there already.
pub(super) fn start_child(
    tx: &Connection,
    parent: &Run,
    step_key: &str,
    spec: &ChildRef,
    cfg: &Walk,
    now: OffsetDateTime,
) -> Result<usize> {
    let already: Option<String> = tx
        .query_row("SELECT run_id FROM runs WHERE run_id = ?1", params![spec.child_run_id], |r| {
            r.get(0)
        })
        .optional()
        .map_err(be)?;
    if already.is_some() {
        return Ok(0);
    }
    let parent_graph = load_graph(tx, parent)?;
    let journal = load_journal(tx, &parent.run_id)?;
    let scope = parent_graph.scope_for(parent, &journal, step_key);
    let input = match parent_graph.at_key(step_key).map(|placed| placed.node) {
        Some(Node::Subworkflow { input: Some(template), .. }) => {
            Some(render(template, &context_for(parent, &journal, &scope)))
        }
        _ => None,
    };

    let depth = parent.depth + 1;
    let definition =
        load_definition(tx, &parent.project, &spec.definition_id, spec.definition_version)?;
    let graph = Graph::parse(&definition.body)?;

    // What stops the child before it starts. Each one is a child row that
    // ends `failed` at once rather than a parent transaction that errors, so
    // the parent step fails through its own `on_error` and a worker's
    // `complete` is never refused for a document it did not write.
    let refusal = if depth > cfg.max_depth {
        Some((
            format!(
                "run tree is deeper than max_depth {}: step \"{}\" of run {} would be depth {depth}",
                cfg.max_depth, step_key, parent.run_id
            ),
            StepErrorClass::Fatal,
        ))
    } else {
        input_violation(&graph, input.as_ref()).map(|m| (m, StepErrorClass::InvalidInput))
    };

    let mut child = Run {
        run_id: spec.child_run_id.clone(),
        project: parent.project.clone(),
        definition_id: spec.definition_id.clone(),
        definition_version: spec.definition_version,
        status: RunStatus::Running,
        cursor: Cursor { index: 0, at: Construct::end(RunStatus::Succeeded), skipped: false },
        input,
        output: None,
        error: None,
        error_class: None,
        trace_id: parent.trace_id.clone(),
        root_span_id: new_span_id(),
        state: Value::Object(Map::new()),
        correlation: correlation_with(&parent.correlation, &parent.project, &spec.child_run_id),
        idempotency_key: None,
        schedule_id: None,
        rerun_of: None,
        rerun_from: None,
        priority: parent.priority,
        concurrency: None,
        slot_at: None,
        on_end: None,
        bindings: pin_bindings(tx, &parent.project, &graph)?,
        version: 0,
        steps_used: 0,
        max_steps: graph.limits.max_steps,
        cost_usd: 0.0,
        max_cost_usd: graph.limits.max_cost_usd,
        deadline_at: graph.limits.run_timeout_ms.map(|ms| after_ms(now, ms)),
        root_run_id: parent.root_run_id.clone(),
        parent_run_id: Some(parent.run_id.clone()),
        parent_step_key: Some(step_key.to_string()),
        depth,
        created_at: now,
        updated_at: now,
    };

    child.concurrency = queue::rule_of(tx, &graph, &child)?;

    let first = graph.start(&child, &Journal::default(), now);
    if let Ok(cursor) = &first {
        child.cursor = cursor.clone();
    }
    insert_run(tx, &child)?;
    emit(
        tx,
        &spec.child_run_id,
        RunEventKind::RunStarted,
        json!({ "definition_id": spec.definition_id, "definition_version": spec.definition_version }),
        now,
    )?;
    sub_span(tx, parent, step_key, &spec.span_id, &child, "open", now, now)?;
    open_root_span(tx, &child, Some(&spec.span_id), now)?;

    let child_rows = match (refusal, first) {
        (Some((message, class)), _) => {
            fail_run(tx, &spec.child_run_id, &message, class, cfg, now)?;
            0
        }
        (None, Err(Refusal(message))) => {
            fail_run(tx, &spec.child_run_id, &message, StepErrorClass::Fatal, cfg, now)?;
            0
        }
        (None, Ok(cursor)) => materialise(tx, &spec.child_run_id, cursor, Move::Repair, cfg, now)?,
    };
    Ok(1 + child_rows)
}

/// The slot of `parent` that `child` fills, when the parent is still there.
fn slot_of<'a>(parent: &'a Run, child_run_id: &str) -> Option<(Cow<'a, Slot>, String)> {
    parent.cursor.at.slots().into_iter().find_map(|slot| match &slot.body {
        Body::Child(c) if c.child_run_id == child_run_id => {
            let span_id = c.span_id.clone();
            Some((slot, span_id))
        }
        Body::Child(_) | Body::Claim | Body::Wait(_) => None,
    })
}

/// The parent step's span a child's root span nests under.
pub(super) fn parent_step_span(tx: &Connection, run: &Run) -> Result<Option<String>> {
    let Some(parent_id) = &run.parent_run_id else {
        return Ok(None);
    };
    let parent = load_run(tx, parent_id)?;
    let own = slot_of(&parent, &run.run_id).map(|(_, span_id)| span_id);
    Ok(Some(own.unwrap_or(parent.root_span_id)))
}

/// A child has ended: move its parent on, or fail the step the child was,
/// which then follows that step's own `on_error`.
pub(super) fn child_ended(
    tx: &Connection,
    child: &Run,
    cfg: &Walk,
    now: OffsetDateTime,
) -> Result<usize> {
    let Some(parent_id) = &child.parent_run_id else { return Ok(0) };
    let parent = load_run(tx, parent_id)?;
    if parent.status.is_terminal() {
        return Ok(0);
    }
    let Some((slot, span_id)) = slot_of(&parent, &child.run_id) else { return Ok(0) };
    let step_key = slot.step_key.as_str();
    sub_span(tx, &parent, step_key, &span_id, child, "close", child.created_at, now)?;
    match child.status {
        RunStatus::Running | RunStatus::Succeeded => {}
        RunStatus::Failed | RunStatus::TimedOut | RunStatus::Cancelled => {
            let class = child.error_class.unwrap_or(if child.status == RunStatus::Cancelled {
                StepErrorClass::Cancelled
            } else {
                StepErrorClass::Fatal
            });
            let message = format!(
                "step \"{step_key}\" failed: child run {} {}: {}",
                child.run_id,
                child.status.as_str(),
                child.error.clone().unwrap_or_default()
            );
            emit(
                tx,
                parent_id,
                RunEventKind::StepFailed,
                json!({
                    "step_key": step_key, "attempt": 0, "class": class.as_str(),
                    "message": message, "attempts_left": 0,
                }),
                now,
            )?;
            let graph = load_graph(tx, &parent)?;
            let on_error = graph.at_key(step_key).map(|p| p.node.on_error()).unwrap_or_default();
            if on_error == OnError::FailRun {
                fail_run(tx, parent_id, &message, class, cfg, now)?;
                return Ok(0);
            }
        }
    }
    if cfg.is_filling(parent_id) {
        return Ok(0);
    }
    // The same call as the reconciler's: it starts the next child of a fan-out
    // that holds some back, and moves the parent when nothing is left.
    materialise(tx, parent_id, parent.cursor.clone(), Move::Repair, cfg, now)
}
