//! Plans, subscriptions and event counts in the account store.

use super::order_store::{prepaid_from, Prepaid};
use super::{now_secs, AccountError, AccountStore};
use crate::billing::plans::{Plan, PlanId};
use crate::billing::stripe::Subscription;
use rusqlite::{params, OptionalExtension};
use time::{Month, OffsetDateTime};

/// How long hourly counts are kept, in days. Longer than any billing period
/// and than Stripe accepts a late meter event, so nothing unreported goes.
const USAGE_KEPT_DAYS: i64 = 400;

/// What the store holds about an organisation's plan.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BillingRow {
    /// The plan the subscription or the operator gave it.
    pub plan: Option<PlanId>,
    /// Set by the operator, so Stripe does not change it.
    pub granted: bool,
    /// The Stripe customer, once it has one.
    pub customer: Option<String>,
    /// The Stripe subscription, while there is one.
    pub subscription: Option<String>,
    /// The subscription's status, in Stripe's words.
    pub status: Option<String>,
    /// The subscription's current period, in Unix seconds.
    pub period: Option<(i64, i64)>,
    /// The subscription ends with this period.
    pub cancel_at_period_end: bool,
    /// Where an owner said ingest must stop.
    pub event_limit: Option<u64>,
    /// Owners asked for no usage mail.
    pub mail_off: bool,
    /// The plan a single payment bought, while it lasts. A subscription and
    /// the operator's plan come before it.
    pub prepaid: Option<Prepaid>,
}

impl BillingRow {
    /// The plan in force.
    ///
    /// A subscription Stripe is still collecting on keeps its plan: `past_due`
    /// is a card that failed once, and cutting ingest on the first failure
    /// would lose a customer's data over an expired card. Stripe ends the
    /// subscription itself when collection fails for good.
    #[must_use]
    pub fn plan(&self) -> &'static Plan {
        match (self.plan, self.prepaid) {
            (Some(id), _) if self.granted || self.is_subscribed() => Plan::of(id),
            (_, Some(p)) => Plan::of(p.plan),
            _ => Plan::of(PlanId::Free),
        }
    }

    /// Whether a subscription in Stripe pays for the plan.
    #[must_use]
    pub fn is_subscribed(&self) -> bool {
        !self.granted
            && self.plan.is_some()
            && matches!(self.status.as_deref(), Some("active" | "trialing" | "past_due"))
    }

    /// The prepaid plan, when it is the one in force.
    #[must_use]
    pub fn prepaid_in_force(&self) -> Option<Prepaid> {
        self.prepaid.filter(|_| !self.granted && !self.is_subscribed())
    }

    /// What a million events past the included ones cost. `None` when nobody
    /// can be billed for them, and ingest stops at the included number.
    #[must_use]
    pub fn overage_rate(&self) -> Option<u32> {
        match self.prepaid_in_force() {
            Some(_) => None,
            None => self.plan().overage_cents_per_million,
        }
    }

    /// The period usage is counted over: the subscription's or the prepaid
    /// plan's, else the calendar month in UTC.
    #[must_use]
    pub fn period_at(&self, now: i64) -> (i64, i64) {
        if let Some(p) = self.prepaid_in_force() {
            return p.month_at(now);
        }
        if self.is_subscribed() {
            if let Some((start, end)) = self.period {
                if now < end {
                    return (start, end);
                }
                // Stripe has renewed and its event is still on the way.
                return (end, end + (end - start).max(28 * 86_400));
            }
        }
        month_of(now)
    }

    /// Where ingest stops: the included events of a plan that sells none past
    /// them, else what an owner chose.
    #[must_use]
    pub fn limit(&self) -> Option<u64> {
        if self.overage_rate().is_none() {
            self.plan().events_included
        } else {
            self.event_limit
        }
    }
}

/// The calendar month in UTC that holds `now`, as Unix seconds.
fn month_of(now: i64) -> (i64, i64) {
    let at = OffsetDateTime::from_unix_timestamp(now).unwrap_or(OffsetDateTime::UNIX_EPOCH);
    let first = |year: i32, month: Month| {
        time::Date::from_calendar_date(year, month, 1)
            .map_or(now, |d| d.midnight().assume_utc().unix_timestamp())
    };
    let next_year = if at.month() == Month::December { at.year() + 1 } else { at.year() };
    (first(at.year(), at.month()), first(next_year, at.month().next()))
}

/// An organisation as the ingest meter needs it.
#[derive(Debug, Clone)]
pub struct MeterRow {
    /// The organisation.
    pub org_id: String,
    /// Its projects.
    pub projects: Vec<String>,
    /// Its plan and limit.
    pub billing: BillingRow,
    /// The period being counted.
    pub period: (i64, i64),
    /// Events stored in it so far.
    pub used: u64,
}

/// One hour of events that Stripe has not been told about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnreportedHour {
    /// The organisation.
    pub org_id: String,
    /// Its Stripe customer.
    pub customer: String,
    /// The hour, counted from the epoch.
    pub hour: i64,
    /// Events stored in it.
    pub events: u64,
}

const COLUMNS: &str = "plan, granted, customer_id, subscription_id, status, period_start, \
                       period_end, cancel_at_period_end, event_limit, mail_off, prepaid_plan, \
                       prepaid_from, prepaid_until";

/// Read [`COLUMNS`], starting at `at`. A prepaid plan that has ended by `now`
/// is not among them.
fn row_from(r: &rusqlite::Row<'_>, at: usize, now: i64) -> rusqlite::Result<BillingRow> {
    let plan: Option<String> = r.get(at)?;
    let (start, end): (Option<i64>, Option<i64>) = (r.get(at + 5)?, r.get(at + 6)?);
    Ok(BillingRow {
        plan: plan.and_then(|p| p.parse().ok()),
        granted: r.get::<_, Option<bool>>(at + 1)?.unwrap_or(false),
        customer: r.get(at + 2)?,
        subscription: r.get(at + 3)?,
        status: r.get(at + 4)?,
        period: start.zip(end),
        cancel_at_period_end: r.get::<_, Option<bool>>(at + 7)?.unwrap_or(false),
        event_limit: r.get::<_, Option<i64>>(at + 8)?.and_then(|n| u64::try_from(n).ok()),
        mail_off: r.get::<_, Option<bool>>(at + 9)?.unwrap_or(false),
        prepaid: prepaid_from(r, at + 10)?.filter(|p| now < p.until),
    })
}

const HOUR: i64 = 3600;

impl AccountStore {
    /// An organisation's plan. One that never bought anything has the default.
    ///
    /// # Errors
    /// Returns an [`AccountError`] when the file cannot be read.
    pub fn billing(&self, org_id: &str) -> Result<BillingRow, AccountError> {
        Ok(self
            .conn()?
            .query_row(
                &format!("SELECT {COLUMNS} FROM org_billing WHERE org_id = ?1"),
                [org_id],
                |r| row_from(r, 0, now_secs()),
            )
            .optional()?
            .unwrap_or_default())
    }

    /// The organisation a Stripe customer belongs to.
    ///
    /// # Errors
    /// Returns an [`AccountError`] when the file cannot be read.
    pub fn org_of_customer(&self, customer: &str) -> Result<Option<String>, AccountError> {
        Ok(self
            .conn()?
            .query_row("SELECT org_id FROM org_billing WHERE customer_id = ?1", [customer], |r| {
                r.get(0)
            })
            .optional()?)
    }

    /// Write what Stripe says about an organisation's subscription. Returns
    /// whether the organisation still exists.
    ///
    /// A plan the operator granted is left alone, and only the customer and the
    /// subscription are remembered.
    ///
    /// # Errors
    /// Returns an [`AccountError`] when the file cannot be written.
    pub fn mirror_subscription(
        &self,
        org_id: &str,
        sub: &Subscription,
    ) -> Result<bool, AccountError> {
        let conn = self.conn()?;
        let there: bool =
            conn.query_row("SELECT EXISTS (SELECT 1 FROM orgs WHERE id = ?1)", [org_id], |r| {
                r.get(0)
            })?;
        if !there {
            return Ok(false);
        }
        // A subscription that has ended does not overwrite a newer one: events
        // arrive in any order, and the old one's `deleted` may come last.
        let ended = matches!(sub.status.as_str(), "canceled" | "incomplete_expired");
        conn.execute(
            "INSERT INTO org_billing (org_id, plan, customer_id, subscription_id, status,
                                      period_start, period_end, cancel_at_period_end, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT (org_id) DO UPDATE SET
                plan = CASE WHEN granted THEN plan ELSE excluded.plan END,
                customer_id = excluded.customer_id,
                subscription_id = excluded.subscription_id,
                status = excluded.status,
                period_start = excluded.period_start,
                period_end = excluded.period_end,
                cancel_at_period_end = excluded.cancel_at_period_end,
                updated_at = excluded.updated_at
             WHERE NOT ?10 OR subscription_id IS NULL OR subscription_id = excluded.subscription_id",
            params![
                org_id,
                sub.plan.as_str(),
                sub.customer,
                sub.id,
                sub.status,
                sub.period.0,
                sub.period.1,
                sub.cancel_at_period_end,
                now_secs(),
                ended
            ],
        )?;
        Ok(true)
    }

    /// Set a plan by hand, or hand the organisation back to its subscription
    /// with `None`. Returns whether the organisation exists.
    ///
    /// # Errors
    /// Returns an [`AccountError`] when the file cannot be written.
    pub fn grant_plan(&self, org_id: &str, plan: Option<PlanId>) -> Result<bool, AccountError> {
        let n = self.conn()?.execute(
            "INSERT INTO org_billing (org_id, plan, granted, updated_at)
             SELECT id, ?2, ?3, ?4 FROM orgs WHERE id = ?1
             ON CONFLICT (org_id) DO UPDATE SET
                plan = COALESCE(excluded.plan, org_billing.plan),
                granted = excluded.granted, updated_at = excluded.updated_at",
            params![org_id, plan.map(|p| p.as_str()), plan.is_some(), now_secs()],
        )?;
        Ok(n > 0)
    }

    /// Change what an owner may change. An outer `None` leaves the field.
    ///
    /// # Errors
    /// Returns an [`AccountError`] when the file cannot be written.
    pub fn update_billing(
        &self,
        org_id: &str,
        event_limit: Option<Option<u64>>,
        mail_off: Option<bool>,
    ) -> Result<(), AccountError> {
        let conn = self.conn()?;
        conn.execute(
            "INSERT OR IGNORE INTO org_billing (org_id, updated_at) VALUES (?1, ?2)",
            params![org_id, now_secs()],
        )?;
        if let Some(limit) = event_limit {
            let limit = limit.map(|n| i64::try_from(n).unwrap_or(i64::MAX));
            conn.execute(
                "UPDATE org_billing SET event_limit = ?2, updated_at = ?3 WHERE org_id = ?1",
                params![org_id, limit, now_secs()],
            )?;
        }
        if let Some(off) = mail_off {
            conn.execute(
                "UPDATE org_billing SET mail_off = ?2, updated_at = ?3 WHERE org_id = ?1",
                params![org_id, off, now_secs()],
            )?;
        }
        Ok(())
    }

    /// Add events to the current hour of each organisation.
    ///
    /// # Errors
    /// Returns an [`AccountError`] when the file cannot be written, and then
    /// nothing was added.
    pub fn add_usage(&self, counts: &[(String, u64)], now: i64) -> Result<(), AccountError> {
        if counts.is_empty() {
            return Ok(());
        }
        let mut conn = self.conn()?;
        let tx = conn.transaction()?;
        for (org, n) in counts {
            // Selected from `orgs`, so an organisation deleted since the count
            // was taken is skipped and does not fail the others.
            tx.execute(
                "INSERT INTO org_usage_hours (org_id, hour, events)
                 SELECT id, ?2, ?3 FROM orgs WHERE id = ?1
                 ON CONFLICT (org_id, hour) DO UPDATE SET events = events + excluded.events",
                params![org, now.div_euclid(HOUR), i64::try_from(*n).unwrap_or(i64::MAX)],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Every organisation with its projects, its plan and its usage, for the
    /// ingest meter.
    ///
    /// # Errors
    /// Returns an [`AccountError`] when the file cannot be read.
    pub fn meter_rows(&self, now: i64) -> Result<Vec<MeterRow>, AccountError> {
        let conn = self.conn()?;
        let mut orgs = conn.prepare(&format!(
            "SELECT o.id, {COLUMNS} FROM orgs o LEFT JOIN org_billing b ON b.org_id = o.id"
        ))?;
        let mut projects = conn.prepare("SELECT project FROM org_projects WHERE org_id = ?1")?;
        let mut used = conn.prepare(
            "SELECT COALESCE(SUM(events), 0) FROM org_usage_hours WHERE org_id = ?1 AND hour >= ?2",
        )?;
        let rows = orgs.query_map([], |r| Ok((r.get::<_, String>(0)?, row_from(r, 1, now)?)))?;
        let mut out = Vec::new();
        for row in rows {
            let (org_id, billing) = row?;
            let period = billing.period_at(now);
            let names = projects
                .query_map([&org_id], |r| r.get::<_, String>(0))?
                .collect::<Result<Vec<_>, _>>()?;
            let n: i64 =
                used.query_row(params![org_id, period.0.div_euclid(HOUR)], |r| r.get(0))?;
            out.push(MeterRow {
                org_id,
                projects: names,
                billing,
                period,
                used: u64::try_from(n).unwrap_or(0),
            });
        }
        Ok(out)
    }

    /// Finished hours of organisations with a subscription that Stripe has not
    /// been told about, oldest first. Hours from before the subscription are
    /// not among them: they were stored on the free plan.
    ///
    /// # Errors
    /// Returns an [`AccountError`] when the file cannot be read.
    pub fn unreported_usage(&self, now: i64) -> Result<Vec<UnreportedHour>, AccountError> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare(
            "SELECT u.org_id, b.customer_id, u.hour, u.events
             FROM org_usage_hours u JOIN org_billing b ON b.org_id = u.org_id
             WHERE u.reported_at IS NULL AND u.hour < ?1 AND u.events > 0
               AND NOT b.granted AND b.customer_id IS NOT NULL
               AND b.status IN ('active', 'trialing', 'past_due')
               AND u.hour >= COALESCE(b.subscribed_hour, ?1)
             ORDER BY u.hour LIMIT 500",
        )?;
        let rows = stmt.query_map([now.div_euclid(HOUR)], |r| {
            Ok(UnreportedHour {
                org_id: r.get(0)?,
                customer: r.get(1)?,
                hour: r.get(2)?,
                events: u64::try_from(r.get::<_, i64>(3)?).unwrap_or(0),
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Record from when an organisation's usage is billed. The first call for a
    /// subscription wins.
    ///
    /// # Errors
    /// Returns an [`AccountError`] when the file cannot be written.
    pub fn bill_from(&self, org_id: &str, subscription: &str, at: i64) -> Result<(), AccountError> {
        self.conn()?.execute(
            "UPDATE org_billing SET billed_subscription = ?2, subscribed_hour = ?3
             WHERE org_id = ?1 AND billed_subscription IS NOT ?2",
            params![org_id, subscription, at.div_euclid(HOUR)],
        )?;
        Ok(())
    }

    /// Mark an hour as reported.
    ///
    /// # Errors
    /// Returns an [`AccountError`] when the file cannot be written.
    pub fn usage_reported(&self, h: &UnreportedHour) -> Result<(), AccountError> {
        self.conn()?.execute(
            "UPDATE org_usage_hours SET reported_at = ?3 WHERE org_id = ?1 AND hour = ?2",
            params![h.org_id, h.hour, now_secs()],
        )?;
        Ok(())
    }

    /// Drop hourly counts past their keep.
    ///
    /// # Errors
    /// Returns an [`AccountError`] when the file cannot be written.
    pub fn trim_usage(&self, now: i64) -> Result<(), AccountError> {
        self.conn()?.execute(
            "DELETE FROM org_usage_hours WHERE hour < ?1",
            [(now - USAGE_KEPT_DAYS * 86_400).div_euclid(HOUR)],
        )?;
        Ok(())
    }

    /// Claim one usage mail for a period: true once for each level and period.
    ///
    /// # Errors
    /// Returns an [`AccountError`] when the file cannot be written.
    pub fn claim_usage_mail(
        &self,
        org_id: &str,
        period_start: i64,
        level: u8,
    ) -> Result<bool, AccountError> {
        let conn = self.conn()?;
        conn.execute(
            "INSERT OR IGNORE INTO org_billing (org_id, updated_at) VALUES (?1, ?2)",
            params![org_id, now_secs()],
        )?;
        let n = conn.execute(
            "UPDATE org_billing SET mailed_period = ?2, mailed_level = ?3
             WHERE org_id = ?1
               AND (mailed_period IS NOT ?2 OR COALESCE(mailed_level, 0) < ?3)",
            params![org_id, period_start, level],
        )?;
        Ok(n > 0)
    }

    /// The addresses of an organisation's owners.
    ///
    /// # Errors
    /// Returns an [`AccountError`] when the file cannot be read.
    pub fn owner_emails(&self, org_id: &str) -> Result<Vec<String>, AccountError> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare(
            "SELECT a.email FROM org_members m JOIN accounts a ON a.id = m.account_id
             WHERE m.org_id = ?1 AND m.role = 'owner' AND a.disabled_at IS NULL ORDER BY a.email",
        )?;
        let rows = stmt.query_map([org_id], |r| r.get::<_, String>(0))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Members and waiting invitations of an organisation: what fills a seat.
    ///
    /// # Errors
    /// Returns an [`AccountError`] when the file cannot be read.
    pub fn seats_taken(&self, org_id: &str) -> Result<u32, AccountError> {
        let n: i64 = self.conn()?.query_row(
            "SELECT (SELECT COUNT(*) FROM org_members WHERE org_id = ?1)
                  + (SELECT COUNT(*) FROM org_invites WHERE org_id = ?1 AND expires_at > ?2)",
            params![org_id, now_secs()],
            |r| r.get(0),
        )?;
        Ok(u32::try_from(n).unwrap_or(u32::MAX))
    }

    /// How many organisations on the free plan an account owns.
    ///
    /// # Errors
    /// Returns an [`AccountError`] when the file cannot be read.
    pub fn free_orgs_owned(&self, account_id: &str) -> Result<usize, AccountError> {
        let owned: Vec<String> = {
            let conn = self.conn()?;
            let mut stmt = conn.prepare(
                "SELECT org_id FROM org_members WHERE account_id = ?1 AND role = 'owner'",
            )?;
            let rows = stmt.query_map([account_id], |r| r.get::<_, String>(0))?;
            rows.collect::<Result<_, _>>()?
        };
        let mut n = 0;
        for org in owned {
            n += usize::from(self.billing(&org)?.plan().id == PlanId::Free);
        }
        Ok(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> (AccountStore, String) {
        let s = AccountStore::open(":memory:").unwrap();
        let account = s.create_account("owner@example.com", "x").unwrap().unwrap();
        let org = s.orgs_of(&account).unwrap()[0].id.clone();
        (s, org)
    }

    fn sub(plan: PlanId, id: &str, status: &str, period: (i64, i64)) -> Subscription {
        Subscription {
            id: id.to_owned(),
            org_id: None,
            customer: "cus_1".to_owned(),
            plan,
            status: status.to_owned(),
            period,
            started: period.0,
            cancel_at_period_end: false,
            items: vec![],
        }
    }

    const JAN: i64 = 1_767_225_600; // 2026-01-01T00:00:00Z
    const FEB: i64 = 1_769_904_000;

    #[test]
    fn a_month_begins_and_ends_on_the_first_in_utc_and_december_rolls_the_year() {
        assert_eq!(month_of(JAN), (JAN, FEB));
        assert_eq!(month_of(FEB - 1), (JAN, FEB));
        assert_eq!(month_of(JAN - 1).1, JAN);
    }

    #[test]
    fn an_organisation_that_bought_nothing_is_free_and_stops_at_its_included_events() {
        let (s, org) = store();
        let b = s.billing(&org).unwrap();
        assert_eq!(b.plan().id, PlanId::Free);
        assert_eq!(b.limit(), Plan::of(PlanId::Free).events_included);
        assert_eq!(b.period_at(JAN + 5), (JAN, FEB));
    }

    #[test]
    fn a_subscription_sets_the_plan_and_ending_it_gives_the_free_plan_back() {
        let (s, org) = store();
        let period = (JAN + 100, FEB + 100);
        assert!(s.mirror_subscription(&org, &sub(PlanId::Pro, "sub_1", "active", period)).unwrap());
        let b = s.billing(&org).unwrap();
        assert_eq!((b.plan().id, b.limit()), (PlanId::Pro, None));
        assert_eq!(b.period_at(JAN + 200), period);
        s.mirror_subscription(&org, &sub(PlanId::Pro, "sub_1", "past_due", period)).unwrap();
        assert_eq!(s.billing(&org).unwrap().plan().id, PlanId::Pro, "one failed card keeps it");
        s.mirror_subscription(&org, &sub(PlanId::Pro, "sub_1", "canceled", period)).unwrap();
        assert_eq!(s.billing(&org).unwrap().plan().id, PlanId::Free);
    }

    #[test]
    fn the_end_of_an_old_subscription_does_not_end_the_new_one() {
        let (s, org) = store();
        let p = (JAN, FEB);
        s.mirror_subscription(&org, &sub(PlanId::Scale, "sub_new", "active", p)).unwrap();
        s.mirror_subscription(&org, &sub(PlanId::Pro, "sub_old", "canceled", p)).unwrap();
        let b = s.billing(&org).unwrap();
        assert_eq!((b.plan().id, b.subscription.as_deref()), (PlanId::Scale, Some("sub_new")));
    }

    #[test]
    fn a_granted_plan_is_not_changed_by_stripe_until_the_grant_is_taken_back() {
        let (s, org) = store();
        assert!(s.grant_plan(&org, Some(PlanId::Enterprise)).unwrap());
        s.mirror_subscription(&org, &sub(PlanId::Pro, "sub", "active", (JAN, FEB))).unwrap();
        assert_eq!(s.billing(&org).unwrap().plan().id, PlanId::Enterprise);
        assert!(!s.grant_plan("org_nobody", Some(PlanId::Pro)).unwrap());
        s.mirror_subscription(&org, &sub(PlanId::Pro, "sub", "canceled", (JAN, FEB))).unwrap();
        s.grant_plan(&org, None).unwrap();
        assert_eq!(s.billing(&org).unwrap().plan().id, PlanId::Free);
    }

    #[test]
    fn usage_is_counted_in_the_period_and_reported_once_and_never_from_before_the_plan() {
        let (s, org) = store();
        let one = |n| vec![(org.clone(), n)];
        s.add_usage(&one(7), JAN - 10).unwrap();
        s.add_usage(&one(5), JAN + 10).unwrap();
        s.add_usage(&one(6), JAN + 20).unwrap();
        s.add_usage(&[("org_gone".to_owned(), 9)], JAN + 20).unwrap();
        assert_eq!(s.meter_rows(JAN + 30).unwrap()[0].used, 11, "last month is not counted");

        assert!(s.unreported_usage(JAN + 9000).unwrap().is_empty(), "nothing to bill on free");
        s.mirror_subscription(&org, &sub(PlanId::Pro, "sub_1", "active", (JAN, FEB))).unwrap();
        s.bill_from(&org, "sub_1", JAN + HOUR).unwrap();
        s.bill_from(&org, "sub_1", JAN + 40 * HOUR).unwrap();
        s.add_usage(&one(100), JAN + HOUR + 1).unwrap();
        assert!(s.unreported_usage(JAN + HOUR + 2).unwrap().is_empty(), "the hour is not over");
        let due = s.unreported_usage(JAN + 2 * HOUR).unwrap();
        assert_eq!(due.iter().map(|h| h.events).collect::<Vec<_>>(), [100]);
        s.usage_reported(&due[0]).unwrap();
        assert!(s.unreported_usage(JAN + 3 * HOUR).unwrap().is_empty());
    }

    #[test]
    fn a_usage_mail_goes_once_for_each_level_in_each_period() {
        let (s, org) = store();
        assert!(s.claim_usage_mail(&org, JAN, 80).unwrap());
        assert!(!s.claim_usage_mail(&org, JAN, 80).unwrap());
        assert!(s.claim_usage_mail(&org, JAN, 100).unwrap());
        assert!(!s.claim_usage_mail(&org, JAN, 80).unwrap());
        assert!(s.claim_usage_mail(&org, FEB, 80).unwrap());
    }
}
