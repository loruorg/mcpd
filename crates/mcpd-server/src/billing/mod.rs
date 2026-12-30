//! Plans, for the hosted daemon.
//!
//! Off unless the operator gives the two Stripe secrets, and off means there
//! are no plans, no limits from one and nothing in this module runs: a daemon
//! somebody runs for themselves never meets it.
//!
//! ## What is counted
//!
//! One event is one signal the daemon stored for a customer: a span, a log
//! line, a metric point, a score, a feedback record or an aspect note. A
//! durable run and each attempt of a step write one span each, so they need no
//! count of their own. The metrics mcpd derives for itself are free.
//!
//! ## What a spent plan does
//!
//! It refuses new signals and new runs, and nothing else. Reads work, and a run
//! that has started is carried to its end and recorded, because stopping a
//! customer's work halfway would cost more than the events it saves.

pub mod meter;
mod notices;
pub mod plans;
mod routes;
mod signature;
pub mod stripe;
pub mod turmite;

pub use routes::{routes, webhook_routes};

use crate::accounts::order_store::{Payment, Prepaid};
use crate::accounts::{self, blocking, AccountStore};
use crate::error::{ApiError, ApiResult, QuotaRefusal};
use crate::state::AppState;
use meter::{Meters, Usage};
use plans::{Plan, PlanId};
use std::sync::Arc;
use std::time::Duration;
use stripe::{Stripe, StripeSettings, Subscription};
use time::OffsetDateTime;
use turmite::{Finished, Turmite, TurmiteSettings};

/// How often counts are written.
const SAVE_EVERY: Duration = Duration::from_secs(10);

/// How often Stripe is told about finished hours.
const REPORT_EVERY: Duration = Duration::from_secs(300);

/// Organisations on the free plan one account may own.
const FREE_ORGS_PER_ACCOUNT: usize = 2;

/// Billing, when this daemon sells plans.
pub struct Billing {
    /// The Stripe account.
    pub stripe: Stripe,
    /// The Turmite project, when crypto is taken too.
    pub turmite: Option<Turmite>,
    /// What each organisation has stored.
    pub meters: Meters,
    accounts: Arc<AccountStore>,
}

fn now() -> i64 {
    OffsetDateTime::now_utc().unix_timestamp()
}

impl Billing {
    /// Turn billing on over an account store.
    #[must_use]
    pub fn new(
        settings: StripeSettings,
        turmite: Option<TurmiteSettings>,
        accounts: Arc<AccountStore>,
    ) -> Self {
        let b = Self {
            stripe: Stripe::new(settings),
            turmite: turmite.map(Turmite::new),
            meters: Meters::default(),
            accounts,
        };
        b.sync();
        b
    }

    /// Read plans, projects and counts again, after any of them changed.
    pub fn sync(&self) {
        if let Err(e) = self.meters.replace(|| self.accounts.meter_rows(now())) {
            tracing::error!("plans could not be read, so the last ones stand: {e}");
        }
    }

    /// Write the counts taken since the last call.
    pub fn save(&self) {
        if let Err(e) = self.meters.save(|counts| self.accounts.add_usage(counts, now())) {
            tracing::error!("usage could not be written and is kept for the next try: {e}");
        }
    }

    fn plan_of(&self, org_id: &str) -> &'static Plan {
        self.meters.of_org(org_id).map_or_else(|| Plan::of(PlanId::Free), |u| u.row.billing.plan())
    }

    /// Store what Stripe says about a subscription.
    async fn mirror(&self, sub: Subscription) -> ApiResult<bool> {
        let accounts = Arc::clone(&self.accounts);
        let there = blocking(move || {
            // The organisation Checkout was opened for; a subscription made by
            // hand in Stripe is matched by its customer instead.
            let org = match &sub.org_id {
                Some(o) => Some(o.clone()),
                None => accounts.org_of_customer(&sub.customer)?,
            };
            let Some(org) = org else { return Ok(false) };
            let there = accounts.mirror_subscription(&org, &sub)?;
            if there {
                accounts.bill_from(&org, &sub.id, sub.started)?;
            }
            Ok(there)
        })
        .await?;
        self.sync();
        Ok(there)
    }

    /// Give an organisation the plan that a finished payment bought.
    async fn paid(&self, f: Finished) -> ApiResult<bool> {
        let accounts = Arc::clone(&self.accounts);
        let id = f.order_id.clone();
        match blocking(move || accounts.pay_order(&f.order_id, f.cents, now())).await? {
            Payment::Applied { org_id, prepaid } => {
                tracing::info!(org = org_id, order = id, plan = %prepaid.plan.as_str(), "order paid");
                self.sync();
                Ok(true)
            }
            Payment::Repeated => Ok(false),
            Payment::Unknown => {
                // Asked again, the answer would be the same, so this is not an
                // error to the sender. Somebody has to look at the payment.
                tracing::error!(order = id, "a finished payment matches no order and its price");
                Ok(false)
            }
        }
    }

    /// Tell Stripe about every finished hour it has not heard of.
    async fn report(&self) {
        let accounts = Arc::clone(&self.accounts);
        let due = match blocking(move || accounts.unreported_usage(now())).await {
            Ok(due) => due,
            Err(e) => return tracing::error!("unreported usage could not be read: {e}"),
        };
        for h in due {
            let id = format!("{}-{}", h.org_id, h.hour);
            // The last second of the hour, so the events fall in the period
            // they were stored in.
            if let Err(e) =
                self.stripe.report(&h.customer, h.events, h.hour * 3600 + 3599, &id).await
            {
                tracing::error!(org = h.org_id, "usage was not reported and is tried again: {e}");
                continue;
            }
            let accounts = Arc::clone(&self.accounts);
            if let Err(e) = blocking(move || accounts.usage_reported(&h)).await {
                // Sent again next time, and Stripe drops the repeat.
                tracing::error!("reported usage could not be marked: {e}");
            }
        }
    }
}

/// How many of `wanted` events a project's plan still allows.
#[must_use]
pub fn allowed(state: &AppState, project: &str, wanted: u32) -> u32 {
    state
        .billing
        .as_ref()
        .and_then(|b| b.meters.remaining(project))
        .map_or(wanted, |left| wanted.min(u32::try_from(left).unwrap_or(u32::MAX)))
}

/// Count events stored for a project.
pub fn count(state: &AppState, project: &str, events: u32) {
    if let Some(b) = &state.billing {
        b.meters.add(project, u64::from(events));
    }
}

/// What a sender is told when a plan's events are spent.
#[must_use]
pub fn spent(state: &AppState, project: &str, refused: u32) -> QuotaRefusal {
    let usage = state.billing.as_ref().and_then(|b| b.meters.of_project(project));
    let (what, until) = usage.map_or_else(
        || ("its events".to_owned(), now()),
        |u| {
            let limit = u.row.billing.limit().unwrap_or(u.used);
            let what = if u.row.billing.overage_rate().is_none() {
                format!("the {limit} events its {} plan includes", u.row.billing.plan().name)
            } else {
                format!("the limit of {limit} events its owner set")
            };
            (what, u.row.period.1)
        },
    );
    QuotaRefusal {
        message: format!(
            "{refused} signal(s) were not stored: the organisation that owns project {project} has \
             used {what} for this period, which ends on {}. An owner can change the plan or the \
             limit on the billing screen.",
            day(until)
        ),
        retry_after_seconds: u64::try_from(until - now()).unwrap_or(0).max(1),
    }
}

/// Refuse to start work that would only be refused storage later.
///
/// # Errors
/// [`ApiError::PlanLimit`] when the project's plan is spent.
pub fn need_events(state: &AppState, project: &str) -> ApiResult<()> {
    if allowed(state, project, 1) == 0 {
        return Err(ApiError::PlanLimit(spent(state, project, 1).message));
    }
    Ok(())
}

/// Something a plan may leave out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feature {
    /// Roles on one project.
    ProjectRoles,
    /// Single sign-on.
    Sso,
    /// SCIM provisioning.
    Scim,
    /// Reading the organisation's audit log.
    AuditLog,
}

impl Feature {
    const fn name(self) -> &'static str {
        match self {
            Self::ProjectRoles => "Project roles",
            Self::Sso => "Single sign-on",
            Self::Scim => "SCIM provisioning",
            Self::AuditLog => "The audit log",
        }
    }

    const fn is_in(self, plan: &Plan) -> bool {
        match self {
            Self::ProjectRoles => plan.project_roles,
            Self::Sso => plan.sso,
            Self::Scim => plan.scim,
            Self::AuditLog => plan.audit_log,
        }
    }
}

/// Refuse a feature the organisation's plan does not have.
///
/// # Errors
/// [`ApiError::PlanLimit`] naming the first plan that has it.
pub fn need(state: &AppState, org_id: &str, feature: Feature) -> ApiResult<()> {
    let Some(b) = &state.billing else { return Ok(()) };
    let plan = b.plan_of(org_id);
    if feature.is_in(plan) {
        return Ok(());
    }
    let from = Plan::all().iter().find(|p| feature.is_in(p)).map_or("a paid", |p| &p.name);
    Err(ApiError::PlanLimit(format!(
        "{} starts with the {from} plan, and this organisation is on {}",
        feature.name(),
        plan.name
    )))
}

fn room(plan: &Plan, limit: Option<u32>, taken: u32, noun: &str) -> ApiResult<()> {
    match limit {
        Some(most) if taken >= most => Err(ApiError::PlanLimit(format!(
            "the {} plan has {most} {noun}, and {taken} are taken",
            plan.name
        ))),
        _ => Ok(()),
    }
}

/// Refuse a member or an invitation past the plan's seats.
///
/// # Errors
/// [`ApiError::PlanLimit`] when every seat is taken.
pub async fn need_seat(state: &AppState, org_id: &str) -> ApiResult<()> {
    let Some(b) = &state.billing else { return Ok(()) };
    let plan = b.plan_of(org_id);
    let (accounts, org) = (Arc::clone(&b.accounts), org_id.to_owned());
    let taken = blocking(move || accounts.seats_taken(&org)).await?;
    room(plan, plan.seats, taken, "seats")
}

/// Refuse a project past the plan's number.
///
/// # Errors
/// [`ApiError::PlanLimit`] when the organisation owns that many already.
pub async fn need_project(state: &AppState, org_id: &str) -> ApiResult<()> {
    let Some(b) = &state.billing else { return Ok(()) };
    let plan = b.plan_of(org_id);
    let (accounts, org) = (Arc::clone(&b.accounts), org_id.to_owned());
    let row = blocking(move || accounts.org_row(&org)).await?;
    room(plan, plan.projects, row.map_or(0, |r| r.projects), "projects")
}

/// Refuse a new organisation to an account that owns enough free ones, so the
/// free plan's events cannot be multiplied by making organisations.
///
/// # Errors
/// [`ApiError::PlanLimit`] at the bound.
pub async fn need_free_org(state: &AppState, account_id: &str) -> ApiResult<()> {
    let Some(b) = &state.billing else { return Ok(()) };
    let (accounts, id) = (Arc::clone(&b.accounts), account_id.to_owned());
    let owned = blocking(move || accounts.free_orgs_owned(&id)).await?;
    if owned >= FREE_ORGS_PER_ACCOUNT {
        return Err(ApiError::PlanLimit(format!(
            "an account owns at most {FREE_ORGS_PER_ACCOUNT} organisations on the free plan; choose \
             a plan for one of them first"
        )));
    }
    Ok(())
}

/// How long an organisation's data is kept: what it asked for, within its plan.
///
/// `default` is the daemon's own window, for a daemon with no plans and for a
/// plan that has none of its own.
#[must_use]
pub fn retention(
    state: &AppState,
    org_id: &str,
    asked: Option<u32>,
    default: Option<u32>,
) -> Option<u32> {
    let most = state.billing.as_ref().and_then(|b| b.plan_of(org_id).retention_days);
    match (asked, most) {
        (Some(a), Some(most)) => Some(a.min(most)),
        (a, most) => a.or(most).or(default),
    }
}

/// End a deleted organisation's subscription and invoice what it owes, before
/// its rows go and nothing remembers whom to bill.
///
/// # Errors
/// When Stripe does not take it: the organisation then stays, because one that
/// was deleted and is still charged is the worse outcome.
pub async fn close(state: &AppState, org_id: &str) -> ApiResult<()> {
    let Some(b) = &state.billing else { return Ok(()) };
    let (accounts, org) = (Arc::clone(&b.accounts), org_id.to_owned());
    let row = blocking(move || accounts.billing(&org)).await?;
    let live =
        matches!(row.status.as_deref(), Some(s) if !matches!(s, "canceled" | "incomplete_expired"));
    if let (true, Some(sub)) = (live, row.subscription) {
        b.save();
        b.report().await;
        b.stripe.cancel(&sub).await.map_err(routes::stripe_error)?;
    }
    Ok(())
}

/// Start the loops: write counts, warn owners, report to Stripe.
pub fn spawn(state: &Arc<AppState>) {
    if state.billing.is_none() {
        return;
    }
    let s = Arc::clone(state);
    crate::spawn_loop(state, "usage", SAVE_EVERY, crate::FirstPass::AfterInterval, move || {
        let s = Arc::clone(&s);
        async move {
            let Some(b) = &s.billing else { return };
            b.save();
            let ended = |u: &Usage| u.row.period.1 <= now();
            if b.meters.all().iter().any(ended) {
                b.sync();
            }
            for u in b.meters.all() {
                warn_owners(&s, b, &u).await;
                warn_end(&s, b, &u).await;
            }
        }
    });
    let s = Arc::clone(state);
    crate::spawn_loop(state, "usage-report", REPORT_EVERY, crate::FirstPass::AtStart, move || {
        let s = Arc::clone(&s);
        async move {
            let Some(b) = &s.billing else { return };
            b.report().await;
            notices::help_starters(&s, b).await;
            if let Err(e) = b.accounts.trim_usage(now()) {
                tracing::error!("old usage could not be removed: {e}");
            }
        }
    });
}

/// The mail level usage has reached: 80 and 100 per cent of a limit, or 100 per
/// cent of the included events when nothing stops there.
fn level(u: &Usage) -> Option<(u8, u64)> {
    let billing = &u.row.billing;
    let (of, first) = match billing.limit() {
        Some(limit) => (limit, 80),
        None => (billing.plan().events_included?, 100),
    };
    let percent = u128::from(u.used) * 100 / u128::from(of.max(1));
    [100, 80].into_iter().find(|l| percent >= u128::from(*l) && *l >= first).map(|l| (l, of))
}

async fn warn_owners(state: &AppState, b: &Billing, u: &Usage) {
    if u.row.billing.mail_off {
        return;
    }
    let Some((level, of)) = level(u) else { return };
    let (accounts, org, period) = (Arc::clone(&b.accounts), u.row.org_id.clone(), u.row.period.0);
    let claimed = blocking(move || {
        if !accounts.claim_usage_mail(&org, period, level)? {
            return Ok(None);
        }
        Ok(accounts.org_row(&org)?.map(|r| r.name).zip(Some(accounts.owner_emails(&org)?)))
    })
    .await;
    let Ok(Some((name, owners))) = claimed else { return };
    let (subject, body) = usage_mail(u, level, of, &name, &screen(state, &u.row.org_id));
    notices::send(state, b, &u.row.org_id, &owners, &subject, &body).await;
}

/// How many days before a prepaid plan ends its owners are told, soonest first.
const END_MAILS: [i64; 2] = [1, 7];

/// Tell owners that a plan ends which nothing renews.
async fn warn_end(state: &AppState, b: &Billing, u: &Usage) {
    let Some(p) = u.row.billing.prepaid_in_force() else { return };
    let left = p.until - now();
    let Some(days) = END_MAILS.into_iter().find(|d| left <= d * 86_400) else { return };
    let (accounts, org) = (Arc::clone(&b.accounts), u.row.org_id.clone());
    let claimed = blocking(move || {
        if !accounts.claim_end_mail(&org, p.until, days)? {
            return Ok(None);
        }
        Ok(accounts.org_row(&org)?.map(|r| r.name).zip(Some(accounts.owner_emails(&org)?)))
    })
    .await;
    let Ok(Some((name, owners))) = claimed else { return };
    let (subject, body) = end_mail(p, &name, &screen(state, &u.row.org_id));
    for to in owners {
        accounts::mail(state, &to, &subject, body.clone(), None);
    }
}

fn end_mail(p: Prepaid, name: &str, link: &str) -> (String, String) {
    let (plan, free, until) = (&Plan::of(p.plan).name, Plan::of(PlanId::Free), day(p.until));
    let events = grouped(free.events_included.unwrap_or(0));
    let kept = free.retention_days.unwrap_or(0);
    let body = format!(
        "{name} is paid until {until}. It was paid in crypto, so nothing renews it.\n\nAfter that \
         day {name} is on the {} plan: {events} events a month, and data older than {kept} days is \
         removed.\n\nTo keep {plan}, pay for more months before then:\n{link}\n",
        free.name
    );
    (format!("{name}: the {plan} plan ends on {until}"), body)
}

fn usage_mail(u: &Usage, level: u8, of: u64, name: &str, link: &str) -> (String, String) {
    let plan = u.row.billing.plan();
    let stops = u.row.billing.limit().is_some();
    let (used, of, until) = (grouped(u.used), grouped(of), day(u.row.period.1));
    let subject = match (level, stops) {
        (100, true) => format!("{name}: mcpd stopped storing new events"),
        (100, false) => format!("{name}: past the {of} events in the {} plan", plan.name),
        _ => format!("{name}: {level}% of this period's events used"),
    };
    let what = match (level, stops, u.row.billing.overage_rate()) {
        (100, true, _) => format!(
            "New signals are refused until {until}. Your agents are not affected: the SDKs drop \
             what is refused and carry on. Stored data can still be read."
        ),
        (100, false, Some(rate)) => format!(
            "Events past the included ones cost ${} for each million until {until}. You can set a \
             number of events at which mcpd stops instead.",
            rate / 100
        ),
        _ => format!("At {of} events mcpd stops storing new signals until {until}."),
    };
    let body = format!(
        "{name} has stored {used} events in this period, of {of}.\n\n{what}\n\nTo see which project \
         sends them, or to change the limit or this mail:\n{link}\n"
    );
    (subject, body)
}

/// The billing screen of an organisation, as a link.
fn screen(state: &AppState, org_id: &str) -> String {
    format!("{}?screen=account&org={org_id}", state.config.account_settings.base_url())
}

fn day(at: i64) -> String {
    let d = OffsetDateTime::from_unix_timestamp(at).unwrap_or(OffsetDateTime::UNIX_EPOCH);
    format!("{} {} {}", d.day(), d.month(), d.year())
}

fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accounts::billing_store::{BillingRow, MeterRow};

    fn usage(plan: PlanId, limit: Option<u64>, used: u64) -> Usage {
        let billing = BillingRow {
            plan: Some(plan),
            granted: true,
            event_limit: limit,
            ..Default::default()
        };
        let row = MeterRow {
            org_id: "org_1".into(),
            projects: vec![],
            billing,
            period: (1_767_225_600, 1_769_904_000),
            used,
        };
        Usage { row: Arc::new(row), used }
    }

    #[test]
    fn owners_hear_at_eighty_and_a_hundred_per_cent_of_a_limit() {
        assert_eq!(level(&usage(PlanId::Free, None, 79_999)), None);
        assert_eq!(level(&usage(PlanId::Free, None, 80_000)), Some((80, 100_000)));
        assert_eq!(level(&usage(PlanId::Free, None, 100_000)), Some((100, 100_000)));
        assert_eq!(level(&usage(PlanId::Pro, Some(1_000_000), 800_000)), Some((80, 1_000_000)));
    }

    #[test]
    fn a_plan_with_no_limit_mails_once_when_the_included_events_are_used() {
        assert_eq!(level(&usage(PlanId::Pro, None, 499_999)), None);
        assert_eq!(level(&usage(PlanId::Pro, None, 500_000)), Some((100, 500_000)));
        assert_eq!(level(&usage(PlanId::Enterprise, None, u64::MAX)), None);
    }

    #[test]
    fn a_mail_says_what_happens_and_until_when() {
        let u = usage(PlanId::Free, None, 100_000);
        let (subject, body) = usage_mail(&u, 100, 100_000, "Acme", "https://x/app");
        assert_eq!(subject, "Acme: mcpd stopped storing new events");
        assert!(body.contains("100,000 events") && body.contains("1 February 2026"), "{body}");
        let u = usage(PlanId::Pro, None, 500_001);
        let (_, body) = usage_mail(&u, 100, 500_000, "Acme", "https://x/app");
        assert!(body.contains("cost $50 for each million"), "{body}");
    }

    #[test]
    fn a_prepaid_plan_stops_at_its_events_and_its_end_is_announced() {
        let prepaid = Prepaid { plan: PlanId::Pro, from: 1_767_225_600, until: 1_769_904_000 };
        let billing = BillingRow { prepaid: Some(prepaid), ..Default::default() };
        assert_eq!((billing.plan().id, billing.limit()), (PlanId::Pro, Some(500_000)));
        let (subject, body) = end_mail(prepaid, "Acme", "https://x/app");
        assert_eq!(subject, "Acme: the Pro plan ends on 1 February 2026");
        assert!(body.contains("100,000 events a month, and data older than 30 days"), "{body}");
    }
}
