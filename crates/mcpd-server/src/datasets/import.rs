//! Reading a CSV or JSONL file into dataset cases.
//!
//! Nothing here touches a store. A file becomes rows, each a case or the
//! reason it cannot be one, and the handler decides what to do with them.

use mcpd_core::{DatasetItem, ImportDatasetRequest, ImportFormat, ImportMapping};
use serde_json::{Map, Value};
use std::collections::HashSet;

/// The most rows one import reads.
pub const MAX_ROWS: usize = 5000;

/// One row of the file: the line it starts on, and what it makes.
pub struct Row {
    /// The line, from 1.
    pub line: u32,
    /// The case, or why there is none.
    pub case: Result<DatasetItem, String>,
}

/// A file, read.
pub struct Parsed {
    /// Its columns, in the order they first appear.
    pub columns: Vec<String>,
    /// Its rows.
    pub rows: Vec<Row>,
}

/// Columns that fill a field of their own name when the mapping does not use
/// them, so a file of exported cases imports back whole.
const OWN_FIELDS: [&str; 4] = ["turns", "tool_mocks", "scorers", "source_trace_id"];

type Record = (u32, Result<Map<String, Value>, String>);

/// Why a file cannot be read at all: the field of the request at fault, and
/// what is wrong with it.
type Unreadable = (&'static str, String);

/// Read a file. The error is one that makes every row unreadable.
///
/// # Errors
/// The field at fault and a message: a file with no row, a file with too many,
/// or a mapping that names a column the file does not have.
pub fn read(req: &ImportDatasetRequest) -> Result<Parsed, Unreadable> {
    let (columns, records) = match req.format {
        ImportFormat::Csv => csv_records(&req.content)?,
        ImportFormat::Jsonl => jsonl_records(&req.content),
    };
    if records.is_empty() {
        return Err(("content", "the file holds no row".to_owned()));
    }
    if records.len() > MAX_ROWS {
        return Err((
            "content",
            format!(
                "the file holds {} rows and one import reads at most {MAX_ROWS}; split it",
                records.len()
            ),
        ));
    }
    let plan = Plan::new(&columns, req.mapping.as_ref())?;
    let mut seen = HashSet::new();
    let rows = records
        .into_iter()
        .map(|(line, record)| {
            let case = record.and_then(|r| plan.case(r)).and_then(|c| {
                if !c.item_id.is_empty() && !seen.insert(c.item_id.clone()) {
                    return Err(format!("the id {:?} is on an earlier row too", c.item_id));
                }
                Ok(c)
            });
            Row { line, case }
        })
        .collect();
    Ok(Parsed { columns, rows })
}

/// A CSV cell. Text unless it holds a JSON object or array: `007` and `true`
/// are as likely to be text as not, and nobody can tell from the file.
fn cell(s: &str) -> Value {
    if s.trim_start().starts_with(['{', '[']) {
        if let Ok(v) = serde_json::from_str(s) {
            return v;
        }
    }
    Value::String(s.to_owned())
}

fn csv_records(text: &str) -> Result<(Vec<String>, Vec<Record>), Unreadable> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut reader = csv::ReaderBuilder::new().flexible(true).from_reader(text.as_bytes());
    let columns: Vec<String> = reader
        .headers()
        .map_err(|e| ("content", format!("the header row cannot be read: {e}")))?
        .iter()
        .map(|h| h.trim().to_owned())
        .collect();
    if let Some(twice) = columns.iter().enumerate().find(|(i, c)| columns[..*i].contains(c)) {
        return Err(("content", format!("the header names the column {:?} twice", twice.1)));
    }
    let mut out = Vec::new();
    for record in reader.records() {
        let (line, row) = match record {
            Ok(r) => {
                let line = r.position().map_or(0, csv::Position::line);
                let row = if r.len() == columns.len() {
                    Ok(columns.iter().cloned().zip(r.iter().map(cell)).collect())
                } else {
                    Err(format!(
                        "the row has {} values and the header has {}",
                        r.len(),
                        columns.len()
                    ))
                };
                (line, row)
            }
            Err(e) => (e.position().map_or(0, csv::Position::line), Err(e.to_string())),
        };
        out.push((u32::try_from(line).unwrap_or(u32::MAX), row));
    }
    Ok((columns, out))
}

fn jsonl_records(text: &str) -> (Vec<String>, Vec<Record>) {
    let mut columns: Vec<String> = Vec::new();
    let mut known = HashSet::new();
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let row = match serde_json::from_str::<Value>(line) {
            Ok(Value::Object(map)) => {
                for k in map.keys() {
                    if known.insert(k.clone()) {
                        columns.push(k.clone());
                    }
                }
                Ok(map)
            }
            Ok(_) => Err("the line is JSON and not an object".to_owned()),
            Err(e) => Err(format!("the line is not JSON: {e}")),
        };
        out.push((u32::try_from(n + 1).unwrap_or(u32::MAX), row));
    }
    (columns, out)
}

/// Which column goes where, checked against the file once.
struct Plan {
    input: Vec<String>,
    expected: Vec<String>,
    item_id: Option<String>,
    own: Vec<&'static str>,
    /// Whether the `metadata` column is the metadata itself.
    metadata_column: bool,
    metadata: Vec<String>,
}

impl Plan {
    fn new(columns: &[String], mapping: Option<&ImportMapping>) -> Result<Self, Unreadable> {
        let m = mapping.cloned().unwrap_or_default();
        let has = |c: &str| columns.iter().any(|h| h == c);
        let named = m.input.iter().chain(&m.expected).chain(&m.metadata).chain(&m.item_id);
        for c in named {
            if !has(c) {
                return Err((
                    "mapping",
                    format!("the file has no column {c:?}; it has: {}", columns.join(", ")),
                ));
            }
        }
        let or_own = |given: Vec<String>, name: &str| {
            if given.is_empty() && has(name) {
                vec![name.to_owned()]
            } else {
                given
            }
        };
        let input = or_own(m.input, "input");
        if input.is_empty() && !has("turns") {
            return Err((
                "mapping",
                format!(
                    "the file has no column called \"input\"; say which columns make the input. \
                     It has: {}",
                    columns.join(", ")
                ),
            ));
        }
        let expected = or_own(m.expected, "expected");
        let item_id = m.item_id.or_else(|| has("item_id").then(|| "item_id".to_owned()));
        let mapped = |c: &str| {
            input.iter().chain(&expected).chain(&item_id).chain(&m.metadata).any(|u| u == c)
        };
        let own: Vec<&'static str> =
            OWN_FIELDS.into_iter().filter(|f| has(f) && !mapped(f)).collect();
        let metadata_column = m.metadata.is_empty() && has("metadata") && !mapped("metadata");
        let metadata = if m.metadata.is_empty() {
            columns
                .iter()
                .filter(|c| {
                    !mapped(c)
                        && !own.contains(&c.as_str())
                        && !matches!(c.as_str(), "metadata" | "dataset_id")
                })
                .cloned()
                .collect()
        } else {
            m.metadata.clone()
        };
        Ok(Self { input, expected, item_id, own, metadata_column, metadata })
    }

    fn case(&self, mut row: Map<String, Value>) -> Result<DatasetItem, String> {
        let filled = |v: &Value| !v.is_null() && v.as_str() != Some("");
        let mut own = Map::new();
        for f in &self.own {
            if let Some(v) = row.remove(*f).filter(filled) {
                own.insert((*f).to_owned(), v);
            }
        }
        let pick = |columns: &[String]| -> Option<Value> {
            match columns {
                [] => None,
                [one] => row.get(one).cloned().filter(filled),
                many => {
                    let map: Map<String, Value> = many
                        .iter()
                        .filter_map(|c| row.get(c).map(|v| (c.clone(), v.clone())))
                        .collect();
                    map.values().any(filled).then_some(Value::Object(map))
                }
            }
        };
        let input = match pick(&self.input) {
            Some(v) => v,
            None if own.contains_key("turns") => Value::Null,
            None => return Err(format!("the row has no {}", self.input.join(" or "))),
        };
        let item_id = match self.item_id.as_ref().and_then(|c| row.get(c)).filter(|v| filled(v)) {
            None => String::new(),
            Some(Value::String(s)) => s.trim().to_owned(),
            Some(Value::Number(n)) => n.to_string(),
            Some(_) => return Err("the item id is not text or a number".to_owned()),
        };
        let mut metadata: Map<String, Value> = self
            .metadata
            .iter()
            .filter_map(|c| row.get(c).filter(|v| filled(v)).map(|v| (c.clone(), v.clone())))
            .collect();
        let metadata = match row.get("metadata").filter(|v| self.metadata_column && filled(v)) {
            Some(Value::Object(m)) => {
                metadata.extend(m.clone());
                Some(Value::Object(metadata))
            }
            Some(v) if metadata.is_empty() => Some(v.clone()),
            Some(v) => {
                metadata.insert("metadata".to_owned(), v.clone());
                Some(Value::Object(metadata))
            }
            None => (!metadata.is_empty()).then_some(Value::Object(metadata)),
        };
        own.insert("item_id".to_owned(), Value::String(item_id));
        own.insert("dataset_id".to_owned(), Value::String(String::new()));
        own.insert("input".to_owned(), input);
        let mut item: DatasetItem = serde_json::from_value(Value::Object(own))
            .map_err(|e| format!("a column has the wrong shape: {e}"))?;
        item.expected = pick(&self.expected);
        item.metadata = metadata;
        Ok(item)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn run(format: ImportFormat, content: &str, mapping: Option<ImportMapping>) -> Parsed {
        read(&ImportDatasetRequest { format, content: content.into(), mapping, dry_run: false })
            .unwrap_or_else(|(f, m)| panic!("{f}: {m}"))
    }

    fn cases(p: Parsed) -> Vec<DatasetItem> {
        p.rows.into_iter().map(|r| r.case.unwrap()).collect()
    }

    #[test]
    fn a_csv_with_the_default_columns_needs_no_mapping() {
        let text = "\u{feff}input,expected,topic\n\"Where is\nmy order?\",Leeds,orders\n\
                    \"{\"\"q\"\": 1}\",,\n";
        let p = run(ImportFormat::Csv, text, None);
        assert_eq!(p.columns, ["input", "expected", "topic"]);
        assert_eq!(p.rows.iter().map(|r| r.line).collect::<Vec<_>>(), [2, 4]);
        let c = cases(p);
        assert_eq!(c[0].input, json!("Where is\nmy order?"));
        assert_eq!(c[0].expected, Some(json!("Leeds")));
        assert_eq!(c[0].metadata, Some(json!({"topic": "orders"})));
        assert_eq!(c[1].input, json!({"q": 1}));
        assert_eq!((&c[1].expected, &c[1].metadata), (&None, &None));
    }

    #[test]
    fn a_mapping_joins_columns_and_keeps_text_as_text() {
        let m = ImportMapping {
            input: vec!["question".into(), "code".into()],
            expected: vec!["answer".into()],
            metadata: Vec::new(),
            item_id: Some("id".into()),
        };
        let p = run(ImportFormat::Csv, "id,question,code,answer,by\n7,q,007,true,me\n", Some(m));
        let c = cases(p);
        assert_eq!(c[0].item_id, "7");
        assert_eq!(c[0].input, json!({"question": "q", "code": "007"}));
        assert_eq!(c[0].expected, Some(json!("true")));
        assert_eq!(c[0].metadata, Some(json!({"by": "me"})));
    }

    #[test]
    fn an_exported_case_imports_back_whole() {
        let item = json!({
            "item_id": "a", "dataset_id": "old", "input": {"q": 1}, "expected": 3,
            "turns": [{"input": "hi"}], "tool_mocks": [{"tool": "search", "output": []}],
            "scorers": ["answered"], "metadata": {"level": "hard"}, "source_trace_id": "t"
        });
        let c = cases(run(ImportFormat::Jsonl, &format!("\n{item}\n"), None));
        let mut back = serde_json::to_value(&c[0]).unwrap();
        back["dataset_id"] = json!("old");
        assert_eq!(back, item);
    }

    #[test]
    fn a_bad_row_names_its_line_and_the_rest_still_read() {
        let p = run(ImportFormat::Jsonl, "{\"input\":1}\nnope\n[1]\n{\"x\":1}\n", None);
        let bad: Vec<u32> = p.rows.iter().filter(|r| r.case.is_err()).map(|r| r.line).collect();
        assert_eq!(bad, [2, 3, 4]);
        let p = run(ImportFormat::Csv, "input,expected\na,b\nc\n", None);
        assert!(p.rows[1].case.as_ref().unwrap_err().contains("1 values"));
        let p = run(ImportFormat::Csv, "item_id,input\n1,a\n1,b\n", None);
        assert!(p.rows[1].case.as_ref().unwrap_err().contains("earlier row"));
    }

    #[test]
    fn a_file_that_cannot_be_mapped_says_what_it_has() {
        let req = |content: &str, mapping| ImportDatasetRequest {
            format: ImportFormat::Csv,
            content: content.into(),
            mapping,
            dry_run: false,
        };
        let (field, m) = read(&req("q,a\n1,2\n", None)).err().unwrap();
        assert!(field == "mapping" && m.contains("q, a"), "{m}");
        let wrong = ImportMapping { input: vec!["zz".into()], ..Default::default() };
        assert!(read(&req("q,a\n1,2\n", Some(wrong))).err().unwrap().1.contains("\"zz\""));
        assert!(read(&req("input\n", None)).err().unwrap().1.contains("no row"));
        assert!(read(&req("input,input\n1,2\n", None)).err().unwrap().1.contains("twice"));
    }
}
