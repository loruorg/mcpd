//! The dataset case a target is answering, the tools it may call there, and
//! what an experiment has to reach (SDK contract 5.2).

use crate::prompts::segment;
use crate::{context, Error, Mcpd};
use mcpd_core::{
    DatasetItem, ExperimentVerdict, PassMarks, ScoreThreshold, SpanKind, SpanStatus, ToolMock,
    VerdictStatus,
};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;
use std::future::Future;
use std::sync::{Arc, PoisonError};

/// The attribute a tool call answered from a case's `tool_mocks` carries.
pub const TOOL_MOCKED_ATTRIBUTE: &str = "mcpd.tool_mocked";

/// The dataset case an experiment's target is answering.
#[derive(Debug, Clone, PartialEq)]
pub struct CurrentCase {
    /// The case, as the daemon stores it.
    pub item: DatasetItem,
    /// Which turn is being answered, from 1, for a case with `turns`.
    pub turn: Option<u32>,
    /// The thread every turn of the case runs on, for a case with `turns`.
    pub thread_id: Option<String>,
}

/// Build what an experiment has to reach, for
/// [`RunExperiment::pass_marks`](crate::RunExperiment::pass_marks) and
/// [`Mcpd::assert_passed`].
///
/// `gates` names scorers whose every score must be perfect. `min` and `max`
/// give the lowest and highest mean per scorer.
///
/// ```
/// use mcpd_sdk::pass_marks;
///
/// let marks = pass_marks(["no_errors"], [("faithfulness", 0.7)], [("toxicity", 0.1)]);
/// assert_eq!(marks.gates, ["no_errors"]);
/// assert_eq!(marks.thresholds[1].max, Some(0.1));
/// ```
#[must_use]
pub fn pass_marks<'a>(
    gates: impl IntoIterator<Item = &'a str>,
    min: impl IntoIterator<Item = (&'a str, f64)>,
    max: impl IntoIterator<Item = (&'a str, f64)>,
) -> PassMarks {
    let mut thresholds: Vec<ScoreThreshold> = min
        .into_iter()
        .map(|(id, v)| ScoreThreshold { scorer_id: id.to_owned(), min: Some(v), max: None })
        .collect();
    for (id, v) in max {
        match thresholds.iter_mut().find(|t| t.scorer_id == id) {
            Some(t) => t.max = Some(v),
            None => thresholds.push(ScoreThreshold {
                scorer_id: id.to_owned(),
                min: None,
                max: Some(v),
            }),
        }
    }
    PassMarks { gates: gates.into_iter().map(str::to_owned).collect(), thresholds }
}

/// The mock that answers a call: one with exactly these arguments before one
/// that takes any.
fn mock_for<'a>(item: &'a DatasetItem, tool: &str, input: &Value) -> Result<&'a ToolMock, Error> {
    let mocks = item.tool_mocks.as_deref().unwrap_or_default();
    let of = || mocks.iter().filter(|m| m.tool == tool);
    let given = |m: &ToolMock| m.input.as_ref().is_some_and(|i| !i.is_null());
    of().find(|m| given(m) && m.input.as_ref() == Some(input))
        .or_else(|| of().find(|m| !given(m)))
        .ok_or_else(|| {
            let mut declared: Vec<&str> = mocks.iter().map(|m| m.tool.as_str()).collect();
            declared.sort_unstable();
            declared.dedup();
            let listed = if declared.is_empty() {
                String::new()
            } else {
                format!(" It declares: {}.", declared.join(", "))
            };
            Error::UndeclaredTool(format!(
                "case {} has no mock for this call to the tool {tool:?}, and a case with \
                 tool_mocks runs no real tool.{listed} Add a mock for it, or remove tool_mocks \
                 from the case",
                item.item_id
            ))
        })
}

/// Unbinds a case from its trace when the target is done with it, however it
/// ended.
pub(crate) struct Bound<'a> {
    client: &'a Mcpd,
    trace_id: String,
}

impl Drop for Bound<'_> {
    fn drop(&mut self) {
        self.client
            .inner
            .cases
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&self.trace_id);
    }
}

impl Mcpd {
    /// Say which case a trace answers, until the guard is dropped.
    pub(crate) fn bind_case(&self, trace_id: &str, case: CurrentCase) -> Bound<'_> {
        self.inner
            .cases
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(trace_id.to_owned(), Arc::new(case));
        Bound { client: self, trace_id: trace_id.to_owned() }
    }

    /// The dataset case an experiment's target is answering, or `None` outside
    /// one. It follows the current span.
    #[must_use]
    pub fn current_case(&self) -> Option<Arc<CurrentCase>> {
        let trace_id = context::current()?.trace_id;
        self.inner.cases.lock().unwrap_or_else(PoisonError::into_inner).get(&trace_id).cloned()
    }

    /// Call a tool inside a `tool_call` span that records its input and
    /// output.
    ///
    /// In an experiment, a case with `tool_mocks` answers from them, and a
    /// tool it does not declare is refused without calling `tool`. Anywhere
    /// else `tool` is called with the input. A mock's output is read into `T`.
    ///
    /// # Errors
    /// [`Error::UndeclaredTool`] for a tool the case declares no mock for,
    /// [`Error::Tool`] with the message of a mock's `error` or of what `tool`
    /// returned, and [`Error::Encode`] for a value that is not the JSON it has
    /// to be.
    pub async fn call_tool<I, T, E, F, Fut>(
        &self,
        name: &str,
        input: I,
        tool: F,
    ) -> Result<T, Error>
    where
        I: Serialize,
        T: Serialize + DeserializeOwned,
        E: std::fmt::Display,
        F: FnOnce(I) -> Fut,
        Fut: Future<Output = Result<T, E>>,
    {
        let span = self.span(name, SpanKind::ToolCall);
        span.set_input(&input);
        let answered = match self.current_case().filter(|c| c.item.tool_mocks.is_some()) {
            None => span.scope(tool(input)).await.map_err(|e| Error::Tool(e.to_string())),
            Some(case) => serde_json::to_value(&input).map_err(Error::from).and_then(|input| {
                let mock = mock_for(&case.item, name, &input)?;
                span.set_attributes(serde_json::json!({ TOOL_MOCKED_ATTRIBUTE: true }));
                match &mock.error {
                    Some(message) => Err(Error::Tool(message.clone())),
                    None => Ok(serde_json::from_value(mock.output.clone().unwrap_or_default())?),
                }
            }),
        };
        match &answered {
            Ok(output) => {
                span.set_output(output);
                span.end_with(SpanStatus::Ok);
            }
            Err(e) => {
                span.set_error(e.to_string());
                span.end_with(SpanStatus::Error);
            }
        }
        answered
    }

    /// Hold an experiment's scores to pass marks and store the verdict. With
    /// no marks, the ones stored on the experiment are used.
    ///
    /// # Errors
    /// As [`Mcpd::list_traces`].
    pub async fn decide_verdict(
        &self,
        experiment_id: &str,
        marks: Option<&PassMarks>,
    ) -> Result<ExperimentVerdict, Error> {
        let body = match marks {
            Some(m) => serde_json::json!({ "pass_marks": m }),
            None => serde_json::json!({}),
        };
        self.post(
            &format!("/v1/api/experiments/{}/verdict", segment(experiment_id)),
            vec![("project", self.project().to_owned())],
            &body,
        )
        .await
    }

    /// [`decide_verdict`](Self::decide_verdict) for a test: `Ok` when the
    /// experiment passes. Call it with `?` or `.unwrap()` in a `#[test]`.
    ///
    /// # Errors
    /// [`Error::NotPassed`], whose message names each mark that does not hold.
    /// Otherwise as [`Mcpd::list_traces`].
    pub async fn assert_passed(
        &self,
        experiment_id: &str,
        marks: Option<&PassMarks>,
    ) -> Result<ExperimentVerdict, Error> {
        let verdict = self.decide_verdict(experiment_id, marks).await?;
        if verdict.status == VerdictStatus::Passed {
            return Ok(verdict);
        }
        let failed: String = verdict
            .marks
            .iter()
            .filter(|m| !m.passed)
            .map(|m| format!("\n  {} ({}): {}", m.scorer_id, m.kind, m.reason))
            .collect();
        Err(Error::NotPassed(if failed.is_empty() {
            format!(
                "experiment {experiment_id} has no pass marks, so nothing says it is good \
                 enough; give assert_passed some, or create the experiment with pass_marks"
            )
        } else {
            format!("experiment {experiment_id} does not pass:{failed}")
        }))
    }
}
