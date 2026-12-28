//! A list of timestamps on the wire: RFC 3339 strings, as a single one is.
//!
//! `time` has a serde module for one instant and for an optional one and none
//! for a list, so the generated types name this one.

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use time::OffsetDateTime;

#[derive(Serialize, Deserialize)]
struct Instant(#[serde(with = "time::serde::rfc3339")] OffsetDateTime);

/// Write each instant as RFC 3339.
///
/// # Errors
/// Fails on an instant whose year RFC 3339 cannot write.
pub fn serialize<S: Serializer>(list: &[OffsetDateTime], s: S) -> Result<S::Ok, S::Error> {
    s.collect_seq(list.iter().map(|t| Instant(*t)))
}

/// Read a list of RFC 3339 strings.
///
/// # Errors
/// Fails on a value that is not one.
pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<OffsetDateTime>, D::Error> {
    Ok(Vec::<Instant>::deserialize(d)?.into_iter().map(|i| i.0).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Holder {
        #[serde(with = "super")]
        times: Vec<OffsetDateTime>,
    }

    #[test]
    fn a_list_reads_back_as_it_was_written() {
        let text = r#"{"times":["2027-01-01T01:00:00Z","2027-01-01T02:00:00Z"]}"#;
        let held: Holder = serde_json::from_str(text).expect("read");
        assert_eq!(held.times.len(), 2);
        assert_eq!(serde_json::to_string(&held).expect("write"), text);
        assert!(serde_json::from_str::<Holder>(r#"{"times":["yesterday"]}"#).is_err());
    }
}
