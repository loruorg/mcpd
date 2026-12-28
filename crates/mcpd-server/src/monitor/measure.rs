//! What each watch reads, and the value it finds.
//!
//! Every watch over stored signals is one aggregate query: a filter, a number
//! and perhaps a field to split on. The two that judge the shape of durable
//! runs read the run store instead, and live in [`super::shape`].

use super::shape::{evaluate_divergence, evaluate_repetition};
use super::{Compare, Condition, GroupBy, Monitor, Reading, Watch};
use crate::error::ApiError;
use crate::state::AppState;
use mcpd_core::filter::{Field, Filter, FilterError};
use mcpd_core::{FilterOp, QuerySource};
use mcpd_store::{AggregateQuery, Counted, Error, Fold, Measure, Order, Projects};
use serde_json::json;
use time::{Duration, OffsetDateTime};

/// The most values of `group_by` one evaluation judges, the ones with the
/// most data first. Each has its own alert, and a model name or an agent name
/// is whatever a sender wrote, so without a bound one bad deploy could page
/// for every request id it put in a name.
pub const MAX_GROUPS: u32 = 50;

/// What a watch asks the store.
#[derive(Debug)]
struct Question {
    filter: Filter,
    value: Counted,
    /// What the value counts, when that is less than the filter lets through.
    only: Option<Filter>,
    group: Option<Field>,
    /// What one sample is, for the sentence a person reads.
    of: String,
    unit: &'static str,
}

fn fold_named(name: Option<&str>) -> Result<Option<Fold>, FilterError> {
    Ok(Some(match name.unwrap_or("mean") {
        "count" => return Ok(None),
        "sum" => Fold::Sum,
        "mean" => Fold::Mean,
        "min" => Fold::Min,
        "max" => Fold::Max,
        "p50" => Fold::Quantile(0.5),
        "p90" => Fold::Quantile(0.9),
        "p95" => Fold::Quantile(0.95),
        "p99" => Fold::Quantile(0.99),
        other => {
            return Err(FilterError {
                path: "aggregation".to_owned(),
                message: format!(
                    "{other:?} is not one of sum, count, mean, min, max, p50, p90, p95, p99"
                ),
            })
        }
    }))
}

/// Which signal a watch reads. A run has no one agent, tool or model, so a
/// monitor grouped by one counts steps rather than runs.
fn source_of(m: &Monitor) -> QuerySource {
    match (m.watch, m.group_by) {
        (Watch::Measure, _) => m.query_source.unwrap_or(QuerySource::Traces),
        (Watch::ScoreMean, _) => QuerySource::Scores,
        (Watch::Metric, _) => QuerySource::Metrics,
        (_, Some(_)) => QuerySource::Spans,
        (_, None) => QuerySource::Traces,
    }
}

/// The steps a group is made of, and the field that names it.
fn grouping(by: GroupBy, source: QuerySource) -> (&'static [&'static str], &'static str) {
    match (source, by) {
        (QuerySource::Metrics, GroupBy::Agent) => (&[], "labels.agent"),
        (QuerySource::Metrics, GroupBy::Tool) => (&[], "labels.tool"),
        (QuerySource::Metrics, GroupBy::Model) => (&[], "labels.model"),
        (_, GroupBy::Agent) => (&["agent_run"], "entity_name"),
        (_, GroupBy::Tool) => (&["tool_call", "mcp_tool_call"], "entity_name"),
        (_, GroupBy::Model) => (&["model_generation"], "model"),
    }
}

/// The number a `measure` watch names, read as a query reads one.
fn measured(
    state: &AppState,
    source: QuerySource,
    m: &mcpd_core::Measure,
    now: OffsetDateTime,
) -> Result<(Counted, Option<Filter>, &'static str), FilterError> {
    let only = match &m.filter {
        Some(json) if !json.is_null() => {
            let mut only = Filter::parse(source, json, now).map_err(|e| FilterError {
                path: format!("measure.{}", e.path),
                message: e.message,
            })?;
            hash_identifiers(state, &mut only);
            Some(only)
        }
        _ => None,
    };
    let field = m.field.as_deref();
    let (value, only) =
        crate::analytics::counted(source, m.agg, field, only, "measure").map_err(|e| match e {
            ApiError::BadParam { field, message } => FilterError { path: field, message },
            other => FilterError { path: "measure".to_owned(), message: other.to_string() },
        })?;
    let unit = match (&value, field) {
        (Counted::Number(..), Some("cost")) => " USD",
        (Counted::Number(..), Some(f)) if f.ends_with("_ms") => " ms",
        _ => "",
    };
    Ok((value, only, unit))
}

/// A stored user id is a digest unless the operator turned that off, so a
/// filter on one has to be digested the same way.
fn hash_identifiers(state: &AppState, filter: &mut Filter) {
    filter.hash_identifiers(&|raw| {
        state.redactor.hash_identifier(Some(raw)).unwrap_or_else(|| raw.to_owned())
    });
}

/// Build the question, or say which setting makes it impossible to ask.
fn question(state: &AppState, m: &Monitor, now: OffsetDateTime) -> Result<Question, FilterError> {
    let source = source_of(m);
    let mut filter = match &m.filter {
        Some(json) => Filter::parse(source, json, now)?,
        None => Filter::new(source),
    };
    hash_identifiers(state, &mut filter);
    let mut only = None;
    let number = |fold, field: &str| {
        Ok::<_, FilterError>(Counted::Number(fold, Field::parse(source, field, "watch")?))
    };
    let failed = || Filter::new(source).and("status", FilterOp::Eq, &json!("error"), now);
    let (value, unit) = match m.watch {
        Watch::ErrorRate => (Counted::Share(failed()?), ""),
        Watch::LatencyP95 => (number(Fold::Quantile(0.95), "duration_ms")?, " ms"),
        Watch::Cost => (number(Fold::Sum, "cost")?, " USD"),
        Watch::TraceCount => (Counted::Rows, ""),
        Watch::ScoreMean => {
            let scorer = json!(m.scorer_id.as_deref().unwrap_or_default());
            filter = filter.and("scorer_id", FilterOp::Eq, &scorer, now)?;
            (number(Fold::Mean, "value")?, "")
        }
        Watch::Metric => {
            let name = json!(m.metric.as_deref().unwrap_or_default());
            filter = filter.and("name", FilterOp::Eq, &name, now)?;
            let fold = fold_named(m.aggregation.as_deref())?;
            (fold.map_or(Ok(Counted::Rows), |f| number(f, "value"))?, "")
        }
        Watch::Measure => {
            let Some(measure) = &m.measure else {
                return Err(FilterError {
                    path: "measure".to_owned(),
                    message: "say which number this watches".to_owned(),
                });
            };
            let (value, limited, unit) = measured(state, source, measure, now)?;
            only = limited;
            (value, unit)
        }
        Watch::StepCountDivergence | Watch::RunRepetition => {
            return Err(FilterError {
                path: "watch".to_owned(),
                message: format!("{} reads durable runs, not signals", m.watch.as_str()),
            })
        }
    };
    let group = match m.group_by {
        None => None,
        Some(by) => {
            let (kinds, field) = grouping(by, source);
            if !kinds.is_empty() {
                filter = filter.and("kind", FilterOp::In, &json!(kinds), now)?;
            }
            // A step that names no model is not a group of its own.
            filter = filter.and(field, FilterOp::Exists, &json!(true), now)?;
            Some(Field::parse(source, field, "group_by")?)
        }
    };
    let named = |name: &Option<String>, what: &str| match name {
        Some(name) => format!("{name} {what}"),
        None => what.to_owned(),
    };
    let of = match source {
        QuerySource::Scores => named(&m.scorer_id, "score(s)"),
        QuerySource::Metrics => named(&m.metric, "point(s)"),
        QuerySource::Feedback => "piece(s) of feedback".to_owned(),
        QuerySource::Spans => "step(s)".to_owned(),
        _ => "run(s)".to_owned(),
    };
    Ok(Question { filter, value, only, group, of, unit })
}

/// Refuse a monitor that could be stored and never evaluated, or that says
/// one thing and would measure another.
///
/// # Errors
/// The setting at fault, and what would be right.
pub fn check(state: &AppState, m: &Monitor, now: OffsetDateTime) -> Result<(), FilterError> {
    let bad = |path: &str, message: String| Err(FilterError { path: path.to_owned(), message });
    let unused = |path: &str, watch: &str| {
        bad(path, format!("only a monitor that watches {watch} takes it; leave it out"))
    };
    let of_runs = matches!(m.watch, Watch::StepCountDivergence | Watch::RunRepetition);
    let blank = |v: &Option<String>| v.as_deref().is_none_or(|v| v.trim().is_empty());
    if m.watch == Watch::ScoreMean && blank(&m.scorer_id) {
        return bad("scorer_id", "name the scorer whose mean this watches".to_owned());
    }
    if m.watch != Watch::ScoreMean && m.scorer_id.is_some() {
        return unused("scorer_id", "score_mean");
    }
    if m.watch == Watch::Metric && blank(&m.metric) {
        return bad("metric", "name the metric this watches".to_owned());
    }
    if m.watch != Watch::Metric && m.metric.is_some() {
        return unused("metric", "metric");
    }
    if m.watch != Watch::Metric && m.aggregation.is_some() {
        return unused("aggregation", "metric");
    }
    if m.watch == Watch::Measure {
        let Some(source) = m.query_source else {
            return bad("query_source", "say which signal the measure reads".to_owned());
        };
        if m.group_by.is_some() && !matches!(source, QuerySource::Spans | QuerySource::Metrics) {
            return bad(
                "group_by",
                format!("{source} have no one agent, tool or model; measure spans or metrics"),
            );
        }
    } else if m.query_source.is_some() {
        return unused("query_source", "measure");
    } else if m.measure.is_some() {
        return unused("measure", "measure");
    }
    if of_runs && m.filter.is_some() {
        return bad("filter", format!("{} reads every durable run", m.watch.as_str()));
    }
    if m.group_by.is_some() && (of_runs || m.watch == Watch::ScoreMean) {
        return bad("group_by", format!("{} cannot be grouped", m.watch.as_str()));
    }
    for (field, value) in [
        ("threshold", Some(m.threshold)),
        ("recovery_threshold", m.recovery_threshold),
        ("z_bound", Some(m.z_bound)),
    ] {
        if value.is_some_and(|v| !v.is_finite()) {
            return bad(field, "must be a finite number".to_owned());
        }
    }
    if m.z_bound <= 0.0 {
        return bad("z_bound", format!("must be above 0, got {}", m.z_bound));
    }
    if let Some(r) = m.recovery_threshold {
        let (wrong, side) = match m.compare {
            Compare::Above => (r > m.threshold, "at or below"),
            Compare::Below => (r < m.threshold, "at or above"),
        };
        if wrong {
            return bad(
                "recovery_threshold",
                format!(
                    "must be {side} the threshold of {} on a monitor that trips {}, got {r}",
                    m.threshold,
                    m.compare.as_str()
                ),
            );
        }
    }
    if of_runs {
        Ok(())
    } else {
        question(state, m, now).map(|_| ())
    }
}

/// Whether a value is past a level in the direction that trips.
fn past(m: &Monitor, value: f64, level: f64) -> bool {
    match m.compare {
        Compare::Above => value > level,
        Compare::Below => value < level,
    }
}

/// Whether a value keeps a standing alert up although it no longer breaches
/// the threshold: it has not reached the recovery level yet.
pub(super) fn holds(m: &Monitor, value: Option<f64>) -> bool {
    matches!((value, m.recovery_threshold), (Some(v), Some(level)) if past(m, v, level))
}

fn insufficient(m: &Monitor, now: OffsetDateTime, samples: u64, detail: String) -> Reading {
    Reading {
        monitor_id: m.id.clone(),
        at: now,
        value: None,
        samples,
        condition: Condition::Insufficient,
        detail,
    }
}

/// Evaluate a monitor: one reading for each group, or one under the empty key
/// when it is not grouped.
///
/// `standing` are the groups with an alert up. One that is not in the answer
/// gets a reading that says so, because an agent that stopped answering has
/// not recovered.
///
/// # Errors
/// A storage error if the underlying queries fail.
pub async fn evaluate_groups(
    state: &AppState,
    m: &Monitor,
    standing: &[String],
    now: OffsetDateTime,
) -> Result<Vec<(String, Reading)>, Error> {
    match m.watch {
        Watch::StepCountDivergence => {
            return Ok(vec![(String::new(), evaluate_divergence(state, m, now).await?)])
        }
        Watch::RunRepetition => {
            return Ok(vec![(String::new(), evaluate_repetition(state, m, now).await?)])
        }
        _ => {}
    }
    let q = question(state, m, now).map_err(|e| Error::InvalidQuery(e.to_string()))?;
    let found = state
        .store
        .aggregate(&AggregateQuery {
            projects: Projects::one(&m.project),
            source: q.filter.source(),
            filter: Some(q.filter),
            from: now - Duration::seconds(i64::from(m.window_seconds)),
            to: now,
            measures: vec![
                Measure { name: "samples".to_owned(), of: Counted::Rows, only: q.only.clone() },
                Measure { name: "value".to_owned(), of: q.value, only: q.only },
            ],
            group_by: q.group.into_iter().collect(),
            bucket_seconds: None,
            rank: (0, Order::Desc),
            limit: MAX_GROUPS,
            compare: false,
        })
        .await?;

    let grouped = m.group_by.is_some();
    let window = m.window_seconds;
    let mut out: Vec<(String, Reading)> = Vec::with_capacity(found.groups.len());
    for row in &found.groups {
        let key = row.group.first().cloned().flatten().unwrap_or_default();
        let samples = row.values.first().copied().flatten().unwrap_or(0.0).max(0.0) as u64;
        let value = row.values.get(1).copied().flatten().filter(|v| v.is_finite());
        let of = &q.of;
        let reading = match value {
            _ if samples < m.min_samples => insufficient(
                m,
                now,
                samples,
                format!("{samples} {of} in the last {window}s; needs at least {}", m.min_samples),
            ),
            None => insufficient(m, now, samples, format!("no {of} in the last {window}s")),
            Some(value) => {
                let tripped = past(m, value, m.threshold);
                let name = if grouped { format!("{} for {key}", m.name) } else { m.name.clone() };
                Reading {
                    monitor_id: m.id.clone(),
                    at: now,
                    value: Some(value),
                    samples,
                    condition: if tripped { Condition::Tripped } else { Condition::Nominal },
                    detail: format!(
                        "{name} is {value:.4}{unit}, threshold {} {:.4}{unit}, over {samples} {of}",
                        m.compare.as_str(),
                        m.threshold,
                        unit = q.unit,
                    ),
                }
            }
        };
        out.push((key, reading));
    }
    if grouped {
        for key in standing {
            if !out.iter().any(|(k, _)| k == key) {
                let detail = format!("nothing from {key} in the last {window}s");
                out.push((key.clone(), insufficient(m, now, 0, detail)));
            }
        }
    }
    Ok(out)
}

/// Evaluate a monitor that is not grouped.
///
/// # Errors
/// A storage error if the underlying queries fail.
pub async fn evaluate(
    state: &AppState,
    m: &Monitor,
    now: OffsetDateTime,
) -> Result<Reading, Error> {
    let found = evaluate_groups(state, m, &[], now).await?;
    Ok(found
        .into_iter()
        .next()
        .map_or_else(|| insufficient(m, now, 0, "nothing in the window".to_owned()), |(_, r)| r))
}
