//! How far an import has come, kept in a file so a stopped one can go on.
//!
//! It holds no key: a resumed import reads them from where the first one did.

use super::shape::Tally;
use super::Window;
use anyhow::{bail, Context, Result};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct Saved<P> {
    pub from: String,
    pub into: String,
    pub window: Window,
    /// The page to read next. Everything before it is stored.
    pub position: P,
    pub tally: Tally,
}

pub(super) fn load<P: DeserializeOwned>(path: &Path, from: &str, into: &str) -> Result<Saved<P>> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            bail!("there is no import to resume: {} does not exist", path.display())
        }
        Err(e) => return Err(e).with_context(|| format!("reading {}", path.display())),
    };
    let saved: Saved<P> = serde_json::from_str(&text)
        .with_context(|| format!("{} is not the state of an import", path.display()))?;
    if saved.from != from || saved.into != into {
        bail!(
            "{} belongs to an import of {} into {}, not of {from} into {into}",
            path.display(),
            saved.from,
            saved.into
        );
    }
    Ok(saved)
}

/// Written beside the file and moved over it, so a crash leaves the old state
/// or the new one.
pub(super) fn save<P: Serialize>(path: &Path, saved: &Saved<P>) -> Result<()> {
    let beside = path.with_extension("json.new");
    std::fs::write(&beside, serde_json::to_vec_pretty(saved)?)
        .and_then(|()| std::fs::rename(&beside, path))
        .with_context(|| format!("writing {}", path.display()))
}

pub(super) fn remove(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(e).with_context(|| format!("removing {}", path.display()))
        }
        _ => Ok(()),
    }
}
