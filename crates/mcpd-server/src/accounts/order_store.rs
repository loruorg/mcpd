//! Plans bought with a single payment, in the account store.
//!
//! An order is written before its invoice is opened and is paid at most once,
//! so a webhook that comes twice adds no second month.

use super::{identifier, now_secs, AccountError, AccountStore};
use crate::billing::plans::{Plan, PlanId};
use rusqlite::{params, OptionalExtension};

/// The month that a single payment buys, in seconds.
pub const MONTH: i64 = 30 * 86_400;

/// A plan paid in advance, until a day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Prepaid {
    /// The plan.
    pub plan: PlanId,
    /// When its first month began, in Unix seconds.
    pub from: i64,
    /// When it ends.
    pub until: i64,
}

impl Prepaid {
    /// What an organisation has after it buys `months` of `plan`.
    ///
    /// More of the same plan is added at the end. Another plan starts now, and
    /// what is left of the old one is worth the same money on it.
    fn bought(held: Option<Self>, plan: PlanId, months: u32, now: i64) -> Self {
        let bought = i64::from(months) * MONTH;
        match held.filter(|h| h.until > now) {
            Some(h) if h.plan == plan => Self { until: h.until + bought, ..h },
            left => {
                let price = |id| i64::from(Plan::of(id).monthly_cents.unwrap_or(0));
                let credit =
                    left.map_or(0, |h| (h.until - now) * price(h.plan) / price(plan).max(1));
                Self { plan, from: now, until: now + credit + bought }
            }
        }
    }

    /// The month that holds `now`, as the period events are counted over.
    #[must_use]
    pub fn month_at(&self, now: i64) -> (i64, i64) {
        let start = self.from + (now - self.from).div_euclid(MONTH) * MONTH;
        (start, (start + MONTH).min(self.until))
    }
}

/// A plan to be paid for with one payment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    /// Its id, which the payment names.
    pub id: String,
    /// What it costs, in US cents.
    pub cents: u32,
}

/// What came of a payment for an order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Payment {
    /// The order is paid now, and the organisation has the plan.
    Applied {
        /// The organisation.
        org_id: String,
        /// Its plan.
        prepaid: Prepaid,
    },
    /// The order was paid before.
    Repeated,
    /// No order has this id and this price.
    Unknown,
}

impl AccountStore {
    /// Write an order for `months` of a plan at its current price.
    ///
    /// # Errors
    /// Returns an [`AccountError`] when the file cannot be written.
    pub fn open_order(
        &self,
        org_id: &str,
        plan: &Plan,
        months: u32,
    ) -> Result<Order, AccountError> {
        let order = Order {
            id: identifier("ord_", 12),
            cents: plan.monthly_cents.unwrap_or(0).saturating_mul(months),
        };
        self.conn()?.execute(
            "INSERT INTO org_orders (id, org_id, plan, months, cents, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![order.id, org_id, plan.id.as_str(), months, order.cents, now_secs()],
        )?;
        Ok(order)
    }

    /// Mark an order as paid and give the organisation its plan, both or
    /// neither.
    ///
    /// # Errors
    /// Returns an [`AccountError`] when the file cannot be written.
    pub fn pay_order(&self, id: &str, cents: i64, now: i64) -> Result<Payment, AccountError> {
        let mut conn = self.conn()?;
        let tx = conn.transaction()?;
        let order = tx
            .query_row(
                "SELECT org_id, plan, months, paid_at IS NOT NULL FROM org_orders
                 WHERE id = ?1 AND cents = ?2",
                params![id, cents],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, u32>(2)?,
                        r.get::<_, bool>(3)?,
                    ))
                },
            )
            .optional()?;
        let Some((org_id, plan, months, paid)) = order else { return Ok(Payment::Unknown) };
        if paid {
            return Ok(Payment::Repeated);
        }
        let Ok(plan) = plan.parse() else { return Ok(Payment::Unknown) };
        let held = tx
            .query_row(
                "SELECT prepaid_plan, prepaid_from, prepaid_until FROM org_billing
                 WHERE org_id = ?1",
                [&org_id],
                |r| prepaid_from(r, 0),
            )
            .optional()?
            .flatten();
        let prepaid = Prepaid::bought(held, plan, months, now);
        tx.execute("UPDATE org_orders SET paid_at = ?2 WHERE id = ?1", params![id, now])?;
        tx.execute(
            "INSERT INTO org_billing (org_id, prepaid_plan, prepaid_from, prepaid_until, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT (org_id) DO UPDATE SET
                prepaid_plan = excluded.prepaid_plan, prepaid_from = excluded.prepaid_from,
                prepaid_until = excluded.prepaid_until, prepaid_mailed = NULL,
                updated_at = excluded.updated_at",
            params![org_id, prepaid.plan.as_str(), prepaid.from, prepaid.until, now],
        )?;
        tx.commit()?;
        Ok(Payment::Applied { org_id, prepaid })
    }

    /// Claim the mail that says a prepaid plan ends in `days` days: true once
    /// for each number of days and each end.
    ///
    /// # Errors
    /// Returns an [`AccountError`] when the file cannot be written.
    pub fn claim_end_mail(
        &self,
        org_id: &str,
        until: i64,
        days: i64,
    ) -> Result<bool, AccountError> {
        let n = self.conn()?.execute(
            "UPDATE org_billing SET prepaid_mailed = ?3
             WHERE org_id = ?1 AND prepaid_until = ?2
               AND (prepaid_mailed IS NULL OR prepaid_mailed > ?3)",
            params![org_id, until, days],
        )?;
        Ok(n > 0)
    }
}

/// Read the three columns of a prepaid plan, starting at `at`.
pub(super) fn prepaid_from(r: &rusqlite::Row<'_>, at: usize) -> rusqlite::Result<Option<Prepaid>> {
    let plan: Option<String> = r.get(at)?;
    let (from, until): (Option<i64>, Option<i64>) = (r.get(at + 1)?, r.get(at + 2)?);
    let plan = plan.and_then(|p| p.parse().ok());
    Ok(plan.zip(from.zip(until)).map(|(plan, (from, until))| Prepaid { plan, from, until }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_767_225_600;

    fn store() -> (AccountStore, String) {
        let s = AccountStore::open(":memory:").unwrap();
        let account = s.create_account("owner@example.com", "x").unwrap().unwrap();
        let org = s.orgs_of(&account).unwrap()[0].id.clone();
        (s, org)
    }

    fn buy(s: &AccountStore, org: &str, plan: PlanId, months: u32, now: i64) -> Prepaid {
        let order = s.open_order(org, Plan::of(plan), months).unwrap();
        match s.pay_order(&order.id, order.cents.into(), now).unwrap() {
            Payment::Applied { prepaid, .. } => prepaid,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn an_order_is_paid_once_and_only_at_its_price() {
        let (s, org) = store();
        let order = s.open_order(&org, Plan::of(PlanId::Pro), 3).unwrap();
        assert_eq!(order.cents, 14_700);
        assert_eq!(s.pay_order(&order.id, 100, NOW).unwrap(), Payment::Unknown);
        assert_eq!(s.pay_order("ord_other", 14_700, NOW).unwrap(), Payment::Unknown);
        let prepaid = Prepaid { plan: PlanId::Pro, from: NOW, until: NOW + 3 * MONTH };
        assert_eq!(
            s.pay_order(&order.id, 14_700, NOW).unwrap(),
            Payment::Applied { org_id: org, prepaid }
        );
        assert_eq!(s.pay_order(&order.id, 14_700, NOW + 60).unwrap(), Payment::Repeated);
    }

    #[test]
    fn more_of_a_plan_is_added_at_its_end_and_an_ended_one_starts_again() {
        let (s, org) = store();
        buy(&s, &org, PlanId::Pro, 1, NOW);
        let p = buy(&s, &org, PlanId::Pro, 1, NOW + 5);
        assert_eq!((p.from, p.until), (NOW, NOW + 2 * MONTH));
        let late = NOW + 3 * MONTH;
        let p = buy(&s, &org, PlanId::Pro, 1, late);
        assert_eq!((p.from, p.until), (late, late + MONTH));
    }

    #[test]
    fn another_plan_starts_now_with_the_money_that_is_left() {
        let (s, org) = store();
        buy(&s, &org, PlanId::Scale, 1, NOW);
        let half = NOW + MONTH / 2;
        let p = buy(&s, &org, PlanId::Pro, 1, half);
        assert_eq!((p.plan, p.from), (PlanId::Pro, half));
        assert_eq!(p.until, half + MONTH + MONTH / 2 * 39_900 / 4_900);
    }

    #[test]
    fn events_are_counted_by_the_month_and_the_last_one_ends_with_the_plan() {
        let p = Prepaid { plan: PlanId::Pro, from: NOW, until: NOW + MONTH + 10 };
        assert_eq!(p.month_at(NOW), (NOW, NOW + MONTH));
        assert_eq!(p.month_at(NOW + MONTH - 1), (NOW, NOW + MONTH));
        assert_eq!(p.month_at(NOW + MONTH), (NOW + MONTH, NOW + MONTH + 10));
    }

    #[test]
    fn the_end_is_mailed_once_for_each_warning_and_again_after_more_is_bought() {
        let (s, org) = store();
        let until = buy(&s, &org, PlanId::Pro, 1, NOW).until;
        assert!(s.claim_end_mail(&org, until, 7).unwrap());
        assert!(!s.claim_end_mail(&org, until, 7).unwrap());
        assert!(s.claim_end_mail(&org, until, 1).unwrap());
        assert!(!s.claim_end_mail(&org, until, 7).unwrap());
        let until = buy(&s, &org, PlanId::Pro, 1, NOW).until;
        assert!(s.claim_end_mail(&org, until, 7).unwrap());
    }
}
