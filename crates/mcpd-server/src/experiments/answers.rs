//! Which case, and which turn of it, each run of an experiment answered.

use super::runs_of;
use crate::error::ApiResult;
use crate::state::AppState;
use mcpd_core::{DatasetItem, DatasetTurn, Experiment, Span, Trace};
use mcpd_store::Include;
use serde_json::Value;
use std::collections::HashMap;

/// The attribute an SDK writes the dataset case a run answered under.
pub const ITEM_ATTRIBUTE: &str = "mcpd.dataset_item_id";

/// The attribute an SDK writes the turn of that case under, from 1.
pub const TURN_ATTRIBUTE: &str = "mcpd.dataset_turn";

/// One run of an experiment and what it answered.
pub struct Answer {
    /// The run.
    pub run: Trace,
    /// The case it names, whether or not the dataset still holds it.
    pub item_id: Option<String>,
    /// Which turn, from 1, for a run that is one turn of several.
    pub turn: Option<u32>,
}

impl Answer {
    /// The case it answered, when the dataset version holds it.
    pub fn item<'a>(&self, items: &'a HashMap<String, DatasetItem>) -> Option<&'a DatasetItem> {
        items.get(self.item_id.as_ref()?)
    }

    /// The turn it answered.
    pub fn turn_of<'a>(&self, item: &'a DatasetItem) -> Option<&'a DatasetTurn> {
        let n = usize::try_from(self.turn?).ok()?.checked_sub(1)?;
        item.turns.as_ref()?.get(n)
    }

    /// Whether it is the last turn of a multi-turn case, which is when the
    /// whole conversation can be judged.
    pub fn ends_conversation(&self, item: &DatasetItem) -> bool {
        item.turns.as_ref().is_some_and(|t| self.turn == u32::try_from(t.len()).ok())
    }

    /// What the answer should be: the turn's own reference for a turn, the
    /// case's for a case with one input.
    pub fn expected<'a>(&self, item: &'a DatasetItem) -> Option<&'a Value> {
        if item.turns.is_some() {
            self.turn_of(item)?.expected.as_ref()
        } else {
            item.expected.as_ref()
        }
    }
}

/// What a run's root span says it answered.
fn named_by(spans: &[Span]) -> (Option<String>, Option<u32>) {
    let root = spans.iter().find(|s| s.is_root).or_else(|| spans.first());
    let Some(a) = root.and_then(|r| r.attributes.as_ref()) else { return (None, None) };
    // An SDK may send every attribute as text, so a number in quotes counts.
    let turn = a.get(TURN_ATTRIBUTE).and_then(|v| match v {
        Value::Number(n) => n.as_u64(),
        Value::String(s) => s.parse().ok(),
        _ => None,
    });
    (
        a.get(ITEM_ATTRIBUTE).and_then(Value::as_str).map(str::to_owned),
        turn.and_then(|t| u32::try_from(t).ok()).filter(|t| *t > 0),
    )
}

/// Every run of an experiment, oldest first, with what it answered.
///
/// For an experiment the daemon runs, its own record says so. For one an SDK
/// ran, the run's root span does.
pub async fn answers(state: &AppState, project: &str, e: &Experiment) -> ApiResult<Vec<Answer>> {
    let mut known: HashMap<String, (String, u32)> = if e.workflow.is_some() {
        state
            .store
            .list_experiment_cases(project, &e.experiment_id)
            .await?
            .into_iter()
            .map(|c| (c.trace_id, (c.item_id, c.turn)))
            .collect()
    } else {
        HashMap::new()
    };
    let runs = runs_of(state, project, &e.experiment_id).await?;
    let mut out = Vec::with_capacity(runs.len());
    for run in runs {
        let (item_id, turn) = match known.remove(&run.trace_id) {
            Some((item, turn)) => (Some(item), Some(turn)),
            None => {
                let detail =
                    state.store.get_trace(project, &run.trace_id, &Include::default()).await?;
                named_by(&detail.spans)
            }
        };
        out.push(Answer { run, item_id, turn });
    }
    Ok(out)
}
