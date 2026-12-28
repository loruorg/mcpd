//! Counting stored events against each organisation's plan.
//!
//! The count that decides is in memory, because it is read on every ingest.
//! Every ten seconds what was added since goes to the account store, one row
//! for each organisation and hour, and Stripe is told about each finished hour
//! from those rows. A crash loses at most ten seconds of counting, in the
//! customer's favour.

use crate::accounts::billing_store::MeterRow;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};

/// One organisation's count.
#[derive(Debug, Default)]
struct Meter {
    /// Events in the period, those not yet written included.
    used: AtomicU64,
    /// Events not yet written.
    unsaved: AtomicU64,
}

/// An organisation as it stood at the last [`Meters::replace`].
#[derive(Debug, Clone)]
struct Entry {
    meter: Arc<Meter>,
    row: Arc<MeterRow>,
}

#[derive(Debug, Default)]
struct Index {
    by_org: HashMap<String, Entry>,
    /// Project to organisation.
    by_project: HashMap<String, String>,
}

impl Index {
    fn of_project(&self, project: &str) -> Option<&Entry> {
        self.by_org.get(self.by_project.get(project)?)
    }
}

/// An organisation's usage, for a screen or a mail.
#[derive(Debug, Clone)]
pub struct Usage {
    /// Its plan and period.
    pub row: Arc<MeterRow>,
    /// Events in the period.
    pub used: u64,
}

/// Every organisation's count.
#[derive(Debug, Default)]
pub struct Meters {
    index: RwLock<Index>,
    /// Held while counts move between memory and the file, so a re-read cannot
    /// miss events that have left one and not reached the other.
    moving: Mutex<()>,
}

impl Meters {
    /// How many more events a project may store in this period. `None` when
    /// nothing limits it.
    #[must_use]
    pub fn remaining(&self, project: &str) -> Option<u64> {
        let index = self.index.read().ok()?;
        let e = index.of_project(project)?;
        Some(e.row.billing.limit()?.saturating_sub(e.meter.used.load(Ordering::Relaxed)))
    }

    /// Count events that were stored.
    pub fn add(&self, project: &str, events: u64) {
        let Ok(index) = self.index.read() else { return };
        if let Some(e) = index.of_project(project) {
            e.meter.used.fetch_add(events, Ordering::Relaxed);
            e.meter.unsaved.fetch_add(events, Ordering::Relaxed);
        }
    }

    /// The organisation that owns a project, with its usage.
    #[must_use]
    pub fn of_project(&self, project: &str) -> Option<Usage> {
        self.index.read().ok()?.of_project(project).map(usage)
    }

    /// One organisation's usage.
    #[must_use]
    pub fn of_org(&self, org_id: &str) -> Option<Usage> {
        self.index.read().ok()?.by_org.get(org_id).map(usage)
    }

    /// Every organisation's usage.
    #[must_use]
    pub fn all(&self) -> Vec<Usage> {
        self.index.read().map(|i| i.by_org.values().map(usage).collect()).unwrap_or_default()
    }

    /// Take what `read` says the file holds, keeping what is not in it yet.
    ///
    /// # Errors
    /// Whatever `read` returns, and then nothing changes.
    pub fn replace<E>(&self, read: impl FnOnce() -> Result<Vec<MeterRow>, E>) -> Result<(), E> {
        let _moving = self.moving.lock();
        let rows = read()?;
        let Ok(mut index) = self.index.write() else { return Ok(()) };
        let mut next = Index::default();
        for row in rows {
            let meter =
                index.by_org.get(&row.org_id).map_or_else(Arc::default, |e| Arc::clone(&e.meter));
            meter.used.store(row.used + meter.unsaved.load(Ordering::Relaxed), Ordering::Relaxed);
            for p in &row.projects {
                next.by_project.insert(p.clone(), row.org_id.clone());
            }
            next.by_org.insert(row.org_id.clone(), Entry { meter, row: Arc::new(row) });
        }
        *index = next;
        Ok(())
    }

    /// Hand every unwritten count to `write`, and keep them when it fails.
    ///
    /// # Errors
    /// Whatever `write` returns.
    pub fn save<E>(&self, write: impl FnOnce(&[(String, u64)]) -> Result<(), E>) -> Result<(), E> {
        let _moving = self.moving.lock();
        let taken: Vec<(String, u64, Arc<Meter>)> = {
            let Ok(index) = self.index.read() else { return Ok(()) };
            index
                .by_org
                .iter()
                .filter_map(|(org, e)| {
                    let n = e.meter.unsaved.swap(0, Ordering::Relaxed);
                    (n > 0).then(|| (org.clone(), n, Arc::clone(&e.meter)))
                })
                .collect()
        };
        let counts: Vec<(String, u64)> = taken.iter().map(|(o, n, _)| (o.clone(), *n)).collect();
        write(&counts).inspect_err(|_| {
            for (_, n, meter) in &taken {
                meter.unsaved.fetch_add(*n, Ordering::Relaxed);
            }
        })
    }
}

fn usage(e: &Entry) -> Usage {
    Usage { row: Arc::clone(&e.row), used: e.meter.used.load(Ordering::Relaxed) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accounts::billing_store::BillingRow;
    use crate::billing::plans::{Plan, PlanId};
    use std::convert::Infallible;

    fn row(org: &str, projects: &[&str], plan: PlanId, used: u64) -> MeterRow {
        MeterRow {
            org_id: org.to_owned(),
            projects: projects.iter().map(|p| (*p).to_owned()).collect(),
            billing: BillingRow { plan: Some(plan), granted: true, ..BillingRow::default() },
            period: (0, 100),
            used,
        }
    }

    fn holding(rows: Vec<MeterRow>) -> Meters {
        let m = Meters::default();
        m.replace(|| Ok::<_, Infallible>(rows)).unwrap();
        m
    }

    #[test]
    fn projects_of_one_organisation_share_its_events() {
        let free = Plan::of(PlanId::Free).events_included.unwrap();
        let m = holding(vec![row("a", &["p", "q"], PlanId::Free, free - 10)]);
        m.add("p", 4);
        m.add("q", 5);
        assert_eq!(m.remaining("p"), Some(1));
        m.add("p", 90);
        assert_eq!(m.remaining("q"), Some(0));
    }

    #[test]
    fn a_plan_that_bills_past_its_events_never_stops_and_an_unknown_project_is_not_limited() {
        let m = holding(vec![row("a", &["p"], PlanId::Pro, u64::MAX / 2)]);
        assert_eq!(m.remaining("p"), None);
        assert_eq!(m.remaining("nobody"), None);
    }

    #[test]
    fn reading_the_file_again_keeps_what_has_not_been_written_to_it() {
        let m = holding(vec![row("a", &["p"], PlanId::Free, 0)]);
        m.add("p", 30);
        m.replace(|| Ok::<_, Infallible>(vec![row("a", &["p"], PlanId::Free, 100)])).unwrap();
        assert_eq!(m.of_org("a").unwrap().used, 130);
    }

    #[test]
    fn a_write_that_fails_is_tried_again_with_the_same_events() {
        let m = holding(vec![row("a", &["p"], PlanId::Free, 0)]);
        m.add("p", 30);
        assert_eq!(m.save(|_| Err("disk full")), Err("disk full"));
        m.add("p", 1);
        let mut seen = Vec::new();
        m.save(|c| {
            seen = c.to_vec();
            Ok::<_, Infallible>(())
        })
        .unwrap();
        assert_eq!(seen, [("a".to_owned(), 31)]);
        m.save(|c| {
            assert!(c.is_empty(), "nothing is written twice");
            Ok::<_, Infallible>(())
        })
        .unwrap();
    }
}
