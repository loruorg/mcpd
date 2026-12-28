//! Datasets, experiments and everything that scores them, over the real router.
//!
//! Two teams share each daemon, `a` and `b`, each with a read and a write key
//! that reach one project. Every route that takes an id is tried with the
//! other team's key as well, because an id is not a secret.

mod annotations;
mod datasets;
mod experiments;
mod harness;
mod judges;
mod workflow;
