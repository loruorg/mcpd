//! Dataset cases: the rules every backend applies when one is written, deleted
//! or erased, kept here so three implementations cannot drift apart.

use crate::ERASED_ITEM;
use mcpd_core::{DatasetItem, DatasetItemChange, DatasetItemChangeKind};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use time::OffsetDateTime;

/// The case as a store returns it: a JSON `null` in an optional field is not
/// stored, so it must not count as a difference either.
fn settled(item: &DatasetItem, dataset_id: &str) -> DatasetItem {
    let keep = |v: &Option<Value>| v.clone().filter(|v| !v.is_null());
    DatasetItem {
        dataset_id: dataset_id.to_owned(),
        expected: keep(&item.expected),
        metadata: keep(&item.metadata),
        ..item.clone()
    }
}

/// The history rows for writing `items` over what the dataset `held`.
///
/// A case written again with the same content makes no row, so an import that
/// is repeated does not fill the history with copies.
pub(crate) fn changes_for(
    dataset_id: &str,
    items: &[DatasetItem],
    held: &[DatasetItem],
    by: Option<&str>,
    now: OffsetDateTime,
) -> Vec<DatasetItemChange> {
    let mut current: HashMap<&str, DatasetItem> =
        held.iter().map(|i| (i.item_id.as_str(), i.clone())).collect();
    let mut out = Vec::new();
    for item in items {
        let next = settled(item, dataset_id);
        let change = match current.get(item.item_id.as_str()) {
            Some(before) if *before == next => continue,
            Some(_) => DatasetItemChangeKind::Updated,
            None => DatasetItemChangeKind::Created,
        };
        current.insert(item.item_id.as_str(), next.clone());
        out.push(change_row(change, next, by, now));
    }
    out
}

/// One history row.
pub(crate) fn change_row(
    change: DatasetItemChangeKind,
    item: DatasetItem,
    by: Option<&str>,
    now: OffsetDateTime,
) -> DatasetItemChange {
    DatasetItemChange {
        change_id: mcpd_core::ids::new_trace_id(),
        dataset_id: item.dataset_id.clone(),
        item_id: item.item_id.clone(),
        change,
        item,
        changed_by: by.map(str::to_owned),
        changed_at: now,
    }
}

/// The case with its content gone: the same id, and [`ERASED_ITEM`] where the
/// payload was.
pub(crate) fn emptied(item: &DatasetItem) -> DatasetItem {
    let mark: Value = serde_json::from_str(ERASED_ITEM).unwrap_or(Value::Null);
    DatasetItem {
        item_id: item.item_id.clone(),
        dataset_id: item.dataset_id.clone(),
        input: mark.clone(),
        expected: None,
        turns: None,
        tool_mocks: None,
        scorers: item.scorers.clone(),
        metadata: Some(mark),
        source_trace_id: None,
    }
}

/// Which stored copies of a case to empty.
pub(crate) enum Reach<'a> {
    /// Every copy captured from one of these runs.
    CapturedFrom(&'a HashSet<String>),
    /// Every copy of one case.
    Case(&'a str),
}

impl Reach<'_> {
    pub(crate) fn covers(&self, item: &DatasetItem) -> bool {
        match self {
            Self::CapturedFrom(runs) => {
                item.source_trace_id.as_ref().is_some_and(|t| runs.contains(t))
            }
            Self::Case(id) => item.item_id == *id,
        }
    }
}

/// Empty the cases `reach` covers inside a frozen version's body. True when
/// the body changed.
///
/// A version is otherwise never changed. This is the exception, because a copy
/// of somebody's words that no erasure reaches is worse than a version that
/// reads differently from the day it was frozen.
pub(crate) fn empty_version(body: &mut Value, reach: &Reach<'_>) -> bool {
    let Some(items) = body.get_mut("items").and_then(Value::as_array_mut) else { return false };
    let mut changed = false;
    for slot in items {
        let Ok(item) = serde_json::from_value::<DatasetItem>(slot.clone()) else { continue };
        if !reach.covers(&item) {
            continue;
        }
        if let Ok(v) = serde_json::to_value(emptied(&item)) {
            changed |= *slot != v;
            *slot = v;
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn item(id: &str, input: Value, from: Option<&str>) -> DatasetItem {
        DatasetItem {
            item_id: id.into(),
            dataset_id: "d".into(),
            input,
            expected: None,
            turns: None,
            tool_mocks: None,
            scorers: None,
            metadata: None,
            source_trace_id: from.map(str::to_owned),
        }
    }

    #[test]
    fn a_repeat_makes_no_history_and_an_edit_does() {
        let now = OffsetDateTime::UNIX_EPOCH;
        let held = [item("a", json!(1), None)];
        let same = DatasetItem { expected: Some(Value::Null), ..item("a", json!(1), None) };
        assert!(changes_for("d", &[same], &held, None, now).is_empty());
        let rows = changes_for(
            "d",
            &[item("a", json!(2), None), item("b", json!(1), None), item("b", json!(1), None)],
            &held,
            Some("k"),
            now,
        );
        let kinds: Vec<_> = rows.iter().map(|r| (r.item_id.as_str(), r.change)).collect();
        assert_eq!(
            kinds,
            [("a", DatasetItemChangeKind::Updated), ("b", DatasetItemChangeKind::Created)]
        );
    }

    #[test]
    fn a_frozen_version_loses_only_the_cases_it_must() {
        let mut body =
            json!({"items": [item("a", json!("x"), Some("t1")), item("b", json!("y"), None)]});
        let runs = HashSet::from(["t1".to_owned()]);
        assert!(empty_version(&mut body, &Reach::CapturedFrom(&runs)));
        assert_eq!(body["items"][0]["input"], json!({"erased": true}));
        assert_eq!(body["items"][1]["input"], json!("y"));
        assert!(!empty_version(&mut body, &Reach::CapturedFrom(&runs)), "a repeat changes nothing");
        assert!(empty_version(&mut body, &Reach::Case("b")));
    }
}
