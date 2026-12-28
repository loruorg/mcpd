//! The plans hosted mcpd sells.
//!
//! `plans.json` beside this file is the only place a price or a limit is
//! written. The daemon enforces it, `tools/stripe-plans.mjs` makes the Stripe
//! prices from it, and the pricing page renders it, so the three cannot
//! disagree.

use serde::Deserialize;
use std::sync::LazyLock;

/// Which plan. The wire enum, so a plan the catalogue does not hold cannot be
/// named by a request.
pub use mcpd_core::PlanId;

/// One plan, as `plans.json` writes it. A limit of `None` is no limit.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    /// Which.
    pub id: PlanId,
    /// Its name on the pricing page.
    pub name: String,
    /// The price of a month in US cents. `None` is a price agreed by contract.
    pub monthly_cents: Option<u32>,
    /// Events a period includes.
    pub events_included: Option<u64>,
    /// What a million events past those cost, in US cents. `None` means there
    /// is no past: ingest stops at the included number, or never has to.
    pub overage_cents_per_million: Option<u32>,
    /// How long data is kept.
    pub retention_days: Option<u32>,
    /// Members of the organisation, invitations included.
    pub seats: Option<u32>,
    /// Projects the organisation may own.
    pub projects: Option<u32>,
    /// Roles on one project, apart from the role in the organisation.
    pub project_roles: bool,
    /// Single sign-on.
    pub sso: bool,
    /// SCIM provisioning.
    pub scim: bool,
    /// Reading the organisation's audit log.
    pub audit_log: bool,
    /// Who answers, and how fast.
    pub support: String,
}

#[derive(Deserialize)]
struct Catalogue {
    #[serde(rename = "event")]
    _event: String,
    plans: Vec<Plan>,
}

static PLANS: LazyLock<Vec<Plan>> = LazyLock::new(|| {
    serde_json::from_str::<Catalogue>(include_str!("plans.json"))
        .expect("plans.json is checked by the tests in this file")
        .plans
});

impl Plan {
    /// Every plan, cheapest first.
    #[must_use]
    pub fn all() -> &'static [Self] {
        &PLANS
    }

    /// One plan.
    #[must_use]
    pub fn of(id: PlanId) -> &'static Self {
        PLANS.iter().find(|p| p.id == id).expect("the catalogue holds every plan id")
    }

    /// Whether Stripe sells it: a price, and more than nothing.
    #[must_use]
    pub fn is_sold(&self) -> bool {
        self.monthly_cents.is_some_and(|c| c > 0)
    }

    /// The lookup key of its monthly price in Stripe.
    #[must_use]
    pub fn base_key(&self) -> String {
        format!("mcpd_{}_base", self.id.as_str())
    }

    /// The lookup key of its metered price in Stripe.
    #[must_use]
    pub fn events_key(&self) -> String {
        format!("mcpd_{}_events", self.id.as_str())
    }

    /// The plan a Stripe price belongs to, from either lookup key.
    #[must_use]
    pub fn from_key(key: &str) -> Option<&'static Self> {
        PLANS.iter().find(|p| p.is_sold() && (p.base_key() == key || p.events_key() == key))
    }

    /// What `used` events cost past the included ones, in US cents.
    #[must_use]
    pub fn overage_cents(&self, used: u64) -> u64 {
        let (Some(included), Some(rate)) = (self.events_included, self.overage_cents_per_million)
        else {
            return 0;
        };
        let over = u128::from(used.saturating_sub(included));
        u64::try_from(over * u128::from(rate) / 1_000_000).unwrap_or(u64::MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_catalogue_holds_every_plan_id_once_in_order_of_price() {
        let ids: Vec<PlanId> = Plan::all().iter().map(|p| p.id).collect();
        assert_eq!(ids, PlanId::ALL);
        let prices: Vec<u32> = Plan::all().iter().filter_map(|p| p.monthly_cents).collect();
        assert!(prices.is_sorted(), "{prices:?}");
    }

    #[test]
    fn a_plan_with_a_price_says_what_happens_past_its_events() {
        for p in Plan::all().iter().filter(|p| p.is_sold()) {
            assert!(p.events_included.is_some(), "{} sells no number of events", p.name);
            assert!(p.overage_cents_per_million.is_some(), "{} has no overage price", p.name);
        }
        assert!(Plan::of(PlanId::Free).overage_cents_per_million.is_none(), "free cannot bill");
    }

    #[test]
    fn overage_is_charged_on_what_is_past_the_included_events_only() {
        let pro = Plan::of(PlanId::Pro);
        assert_eq!(pro.overage_cents(500_000), 0);
        assert_eq!(pro.overage_cents(1_000_000), 2_500);
        assert_eq!(Plan::of(PlanId::Scale).overage_cents(10_000_000), 20_000);
        assert_eq!(Plan::of(PlanId::Free).overage_cents(10_000_000), 0);
    }

    #[test]
    fn a_stripe_price_finds_its_plan_and_a_foreign_one_finds_none() {
        assert_eq!(Plan::from_key("mcpd_pro_base").map(|p| p.id), Some(PlanId::Pro));
        assert_eq!(Plan::from_key("mcpd_scale_events").map(|p| p.id), Some(PlanId::Scale));
        assert_eq!(Plan::from_key("mcpd_free_base"), None);
        assert_eq!(Plan::from_key("other_pro_base"), None);
    }
}
