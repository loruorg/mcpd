//! The JSON Schemas a dataset puts on its cases.

use crate::error::{ApiError, ApiResult};
use jsonschema::Validator;
use mcpd_core::{Dataset, DatasetItem};
use serde_json::Value;

/// A dataset's schemas, compiled.
pub struct Schemas {
    input: Option<Validator>,
    expected: Option<Validator>,
}

fn compile(field: &str, schema: Option<&Value>) -> ApiResult<Option<Validator>> {
    schema
        .map(|s| {
            jsonschema::validator_for(s).map_err(|e| ApiError::BadParam {
                field: field.to_owned(),
                message: format!("{field} is not a valid JSON Schema: {e}"),
            })
        })
        .transpose()
}

fn fails(v: Option<&Validator>, value: Option<&Value>, what: &str) -> Option<String> {
    let (v, value) = (v?, value?);
    v.iter_errors(value).next().map(|e| {
        let at = e.instance_path().to_string();
        if at.is_empty() {
            format!("{what} does not satisfy the dataset's schema: {e}")
        } else {
            format!("{what} does not satisfy the dataset's schema at {at}: {e}")
        }
    })
}

impl Schemas {
    /// Compile what a dataset declares.
    ///
    /// # Errors
    /// [`ApiError::BadParam`] naming the schema that is not one.
    pub fn of(d: &Dataset) -> ApiResult<Self> {
        Ok(Self {
            input: compile("input_schema", d.input_schema.as_ref())?,
            expected: compile("expected_schema", d.expected_schema.as_ref())?,
        })
    }

    /// Whether there is anything to check.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.input.is_none() && self.expected.is_none()
    }

    /// Why a case does not satisfy them, or `None` when it does. Each turn of
    /// a multi-turn case is checked as the input and the answer it is.
    #[must_use]
    pub fn violation(&self, item: &DatasetItem) -> Option<String> {
        let (i, e) = (self.input.as_ref(), self.expected.as_ref());
        match item.turns.as_deref() {
            None | Some([]) => fails(i, Some(&item.input), "input"),
            Some(turns) => turns.iter().enumerate().find_map(|(n, t)| {
                let n = n + 1;
                fails(i, Some(&t.input), &format!("the input of turn {n}")).or_else(|| {
                    fails(e, t.expected.as_ref(), &format!("the expected answer of turn {n}"))
                })
            }),
        }
        .or_else(|| fails(e, item.expected.as_ref(), "expected"))
    }
}
