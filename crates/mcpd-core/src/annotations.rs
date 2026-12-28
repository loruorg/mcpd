//! Annotation fields: the questions a project asks its reviewers, and whether
//! an answer fits one.

use crate::{AnnotationField, AnnotationFieldKind};
use serde_json::Value;
use std::collections::HashSet;

/// The most fields a project may have.
pub const MAX_FIELDS: usize = 50;
/// The most answers one choice may offer.
const MAX_OPTIONS: usize = 100;
/// The longest option, in characters.
const MAX_OPTION: usize = 200;
/// The longest text answer, in characters.
const MAX_TEXT: usize = 10_000;

fn is_name(s: &str) -> bool {
    (1..=64).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_'))
}

fn check_field(f: &AnnotationField) -> Result<(), String> {
    if f.kind == AnnotationFieldKind::Choice {
        if !(1..=MAX_OPTIONS).contains(&f.options.len()) {
            return Err(format!("a choice needs 1 to {MAX_OPTIONS} options"));
        }
        let mut seen = HashSet::new();
        for o in &f.options {
            if o.trim().is_empty() || o.chars().count() > MAX_OPTION {
                return Err(format!("an option is 1 to {MAX_OPTION} characters"));
            }
            if !seen.insert(o) {
                return Err(format!("the option {o:?} is there twice"));
            }
        }
    } else if !f.options.is_empty() {
        return Err(format!("options belong to a choice, and this is a {}", f.kind.as_str()));
    }
    if f.kind != AnnotationFieldKind::Number && (f.min.is_some() || f.max.is_some()) {
        return Err(format!("min and max belong to a number, and this is a {}", f.kind.as_str()));
    }
    if [f.min, f.max].into_iter().flatten().any(|n| !n.is_finite()) {
        return Err("min and max have to be numbers".to_owned());
    }
    match (f.min, f.max) {
        (Some(min), Some(max)) if min > max => Err(format!("min {min} is above max {max}")),
        _ => Ok(()),
    }
}

/// Whether a project may ask these.
///
/// # Errors
/// What is wrong, naming the field.
pub fn check_fields(fields: &[AnnotationField]) -> Result<(), String> {
    if fields.len() > MAX_FIELDS {
        return Err(format!(
            "a project has at most {MAX_FIELDS} fields, and this is {}",
            fields.len()
        ));
    }
    let mut names = HashSet::new();
    for f in fields {
        if !is_name(&f.name) {
            return Err(format!(
                "{:?} is not a field name; use 1 to 64 lower-case letters, digits, - and _",
                f.name
            ));
        }
        if !names.insert(&f.name) {
            return Err(format!("the field {:?} is there twice", f.name));
        }
        check_field(f).map_err(|why| format!("{}: {why}", f.name))?;
    }
    Ok(())
}

/// Whether `value` answers the field called `name`.
///
/// # Errors
/// What the field takes instead, naming it.
pub fn check_answer(fields: &[AnnotationField], name: &str, value: &Value) -> Result<(), String> {
    let Some(f) = fields.iter().find(|f| f.name == name) else {
        let known: Vec<&str> = fields.iter().map(|f| f.name.as_str()).collect();
        return Err(if known.is_empty() {
            format!("{name}: this project has no annotation fields")
        } else {
            format!("{name}: no such annotation field; the project has {}", known.join(", "))
        });
    };
    let fits = match f.kind {
        AnnotationFieldKind::Text => {
            value.as_str().is_some_and(|s| !s.trim().is_empty() && s.chars().count() <= MAX_TEXT)
        }
        AnnotationFieldKind::Boolean => value.is_boolean(),
        AnnotationFieldKind::Choice => {
            value.as_str().is_some_and(|s| f.options.iter().any(|o| o == s))
        }
        AnnotationFieldKind::Number => value
            .as_f64()
            .is_some_and(|n| f.min.is_none_or(|min| n >= min) && f.max.is_none_or(|max| n <= max)),
    };
    if fits {
        return Ok(());
    }
    let wanted = match f.kind {
        AnnotationFieldKind::Text => format!("text of 1 to {MAX_TEXT} characters"),
        AnnotationFieldKind::Boolean => "true or false".to_owned(),
        AnnotationFieldKind::Choice => format!("one of {}", f.options.join(", ")),
        AnnotationFieldKind::Number => match (f.min, f.max) {
            (Some(min), Some(max)) => format!("a number from {min} to {max}"),
            (Some(min), None) => format!("a number of at least {min}"),
            (None, Some(max)) => format!("a number of at most {max}"),
            (None, None) => "a number".to_owned(),
        },
    };
    Err(format!("{name}: takes {wanted}"))
}

/// Whether a feedback record's value, `{"field": name, "value": answer}`, is
/// an answer to one of the fields.
///
/// # Errors
/// What is wrong with it.
pub fn check_feedback(fields: &[AnnotationField], value: &Value) -> Result<(), String> {
    let shape = || "an annotation is {\"field\": name, \"value\": answer}".to_owned();
    let object = value.as_object().filter(|o| o.len() == 2).ok_or_else(shape)?;
    let name = object.get("field").and_then(Value::as_str).ok_or_else(shape)?;
    check_answer(fields, name, object.get("value").ok_or_else(shape)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn field(name: &str, kind: AnnotationFieldKind) -> AnnotationField {
        AnnotationField {
            name: name.into(),
            kind,
            description: None,
            options: Vec::new(),
            min: None,
            max: None,
            required: false,
        }
    }

    fn fields() -> Vec<AnnotationField> {
        vec![
            AnnotationField {
                options: vec!["warm".into(), "curt".into()],
                ..field("tone", AnnotationFieldKind::Choice)
            },
            AnnotationField {
                min: Some(1.0),
                max: Some(5.0),
                ..field("quality", AnnotationFieldKind::Number)
            },
            field("grounded", AnnotationFieldKind::Boolean),
            field("notes", AnnotationFieldKind::Text),
        ]
    }

    #[test]
    fn a_field_that_could_not_be_filled_in_is_refused() {
        assert_eq!(check_fields(&fields()), Ok(()));
        assert_eq!(check_fields(&[]), Ok(()), "a project may ask nothing");
        let with = |change: fn(&mut AnnotationField), at: usize| {
            let mut f = fields();
            change(&mut f[at]);
            check_fields(&f).unwrap_err()
        };
        assert!(with(|f| f.name = "Tone of voice".into(), 0).contains("Tone of voice"));
        assert!(with(|f| f.name = "quality".into(), 0).contains("twice"));
        assert!(with(|f| f.options.clear(), 0).starts_with("tone: "));
        assert!(with(|f| f.options.push("warm".into()), 0).contains("twice"));
        assert!(with(|f| f.options.push(" ".into()), 0).contains("characters"));
        assert!(with(|f| f.options.push("x".into()), 1).contains("choice"));
        assert!(with(|f| f.min = Some(9.0), 1).contains("above"));
        assert!(with(|f| f.max = Some(f64::NAN), 1).contains("numbers"));
        assert!(with(|f| f.max = Some(1.0), 2).contains("number"));
        let many: Vec<_> =
            (0..=MAX_FIELDS).map(|n| field(&format!("f{n}"), AnnotationFieldKind::Text)).collect();
        assert!(check_fields(&many).unwrap_err().contains("at most"));
    }

    #[test]
    fn an_answer_has_to_fit_its_field() {
        let f = fields();
        for (name, good, bad) in [
            ("tone", json!("curt"), json!("rude")),
            ("quality", json!(4.5), json!(6)),
            ("quality", json!(1), json!("4")),
            ("grounded", json!(false), json!("no")),
            ("notes", json!("left out the date"), json!("  ")),
            ("notes", json!("x"), json!(null)),
        ] {
            assert_eq!(check_answer(&f, name, &good), Ok(()), "{name} {good}");
            let why = check_answer(&f, name, &bad).unwrap_err();
            assert!(why.starts_with(&format!("{name}: takes ")), "{why}");
        }
        assert!(check_answer(&f, "tone", &json!("rude")).unwrap_err().contains("warm, curt"));
        assert!(check_answer(&f, "colour", &json!("red")).unwrap_err().contains("tone, quality"));
        assert!(check_answer(&[], "tone", &json!("curt")).unwrap_err().contains("no annotation"));

        assert_eq!(check_feedback(&f, &json!({"field": "tone", "value": "warm"})), Ok(()));
        for bad in [
            json!("warm"),
            json!({"field": "tone"}),
            json!({"field": 1, "value": "warm"}),
            json!({"field": "tone", "value": "warm", "and": 1}),
            json!({"field": "tone", "value": "rude"}),
        ] {
            assert!(check_feedback(&f, &bad).is_err(), "{bad}");
        }
    }
}
