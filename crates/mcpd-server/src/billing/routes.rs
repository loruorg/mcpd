//! The billing endpoints: an organisation's plan, and the events of the
//! services that take the money.

use super::plans::{Plan, PlanId};
use super::stripe::{subscription_of, StripeError};
use super::turmite::{Finished, Turmite, TurmiteError};
use super::Billing;
use crate::accounts::{blocking, Credential};
use crate::auth::authorize_session;
use crate::error::{ApiError, ApiResult};
use crate::operator::api_base;
use crate::orgs::{member_of, need_owner, Member};
use crate::query::{audited_as, Peer};
use crate::state::AppState;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::response::Redirect;
use axum::routing::{get, patch, post, put};
use axum::{Json, Router};
use mcpd_core::{
    BillingLink, BillingPlan, CheckoutRequest, CryptoCheckoutRequest, OrgBilling,
    UpdateBillingRequest,
};
use serde_json::{json, Value};
use std::sync::Arc;
use time::OffsetDateTime;

/// The most months one payment buys.
const MOST_MONTHS: u32 = 12;

fn billing(state: &AppState) -> ApiResult<&Billing> {
    state.billing.as_deref().ok_or_else(|| {
        ApiError::NotFound("this daemon sells no plans, so it has no limits from one".to_owned())
    })
}

pub(super) fn stripe_error(e: StripeError) -> ApiError {
    match e {
        StripeError::Unreachable(_) => ApiError::Unavailable(format!("{e}; try again in a minute")),
        StripeError::Refused(_) => ApiError::Internal(e.to_string()),
    }
}

fn turmite(b: &Billing) -> ApiResult<&Turmite> {
    b.turmite
        .as_ref()
        .ok_or_else(|| ApiError::NotFound("this daemon takes no payment in crypto".to_owned()))
}

/// What the payment server said is for us: it can name our key and our setup.
fn turmite_error(e: TurmiteError) -> ApiError {
    tracing::error!("no crypto payment could be opened: {e}");
    ApiError::Unavailable(match e {
        TurmiteError::Unreachable(_) => {
            "the crypto payment server did not answer; try again in a minute".to_owned()
        }
        TurmiteError::Refused(_) => {
            "the crypto payment could not be opened; pay by card, or write to us".to_owned()
        }
    })
}

fn plan_to_wire(p: &Plan) -> BillingPlan {
    BillingPlan {
        id: p.id,
        name: p.name.clone(),
        monthly_cents: p.monthly_cents,
        events_included: p.events_included,
        overage_cents_per_million: p.overage_cents_per_million,
        retention_days: p.retention_days,
        seats: p.seats,
        projects: p.projects,
        project_roles: p.project_roles,
        sso: p.sso,
        scim: p.scim,
        audit_log: p.audit_log,
        support: p.support.clone(),
    }
}

async fn read(b: &Billing, org_id: String) -> ApiResult<Json<OrgBilling>> {
    let gone = || ApiError::NotFound("the organisation is gone".to_owned());
    let u = b.meters.of_org(&org_id).ok_or_else(gone)?;
    let accounts = Arc::clone(&b.accounts);
    let id = org_id.clone();
    let (row, seats) =
        blocking(move || Ok((accounts.org_row(&id)?, accounts.seats_taken(&id)?))).await?;
    let row = row.ok_or_else(gone)?;
    let at = |s: i64| OffsetDateTime::from_unix_timestamp(s).unwrap_or(OffsetDateTime::UNIX_EPOCH);
    let plan = u.row.billing.plan();
    let billed = !u.row.billing.granted && u.row.billing.overage_rate().is_some();
    Ok(Json(OrgBilling {
        org_id,
        plan: plan_to_wire(plan),
        plans: Plan::all().iter().map(plan_to_wire).collect(),
        granted: u.row.billing.granted,
        status: u.row.billing.status.clone(),
        cancel_at_period_end: u.row.billing.cancel_at_period_end,
        period_start: at(u.row.period.0),
        period_end: at(u.row.period.1),
        events_used: u.used,
        event_limit: u.row.billing.limit(),
        overage_cents: if billed { plan.overage_cents(u.used) } else { 0 },
        members: seats,
        projects: row.projects,
        usage_mail: !u.row.billing.mail_off,
        crypto: b.turmite.is_some(),
        paid_until: u.row.billing.prepaid_in_force().map(|p| at(p.until)),
    }))
}

/// The caller as an owner, with the decision written to the audit log.
async fn owner(
    state: &AppState,
    headers: &HeaderMap,
    peer: Peer,
    credential: &Credential,
    org_id: &str,
    action: &'static str,
    checked: impl FnOnce(&Member) -> ApiResult<()>,
) -> ApiResult<Member> {
    let m = member_of(state, credential, org_id).await?;
    let decision = need_owner(&m).and_then(|()| checked(&m));
    audited_as(state, headers, peer.0, decision, action, org_id, None, &m.email).await?;
    Ok(m)
}

fn sold(id: PlanId) -> ApiResult<&'static Plan> {
    let plan = Plan::of(id);
    if plan.is_sold() {
        return Ok(plan);
    }
    Err(ApiError::BadParam {
        field: "plan".to_owned(),
        message: match id {
            PlanId::Free => "the free plan is not bought; cancel the subscription to go back to it",
            _ => "that plan is agreed by contract; write to hi@mcpd.sh",
        }
        .to_owned(),
    })
}

/// `GET /v1/api/orgs/{org_id}/billing`
pub async fn get_billing(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(org_id): Path<String>,
) -> ApiResult<Json<OrgBilling>> {
    let (credential, _) = authorize_session(&state, &headers)?;
    member_of(&state, &credential, &org_id).await?;
    read(billing(&state)?, org_id).await
}

/// `PATCH /v1/api/orgs/{org_id}/billing`
pub async fn update_billing(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Path(org_id): Path<String>,
    Json(req): Json<UpdateBillingRequest>,
) -> ApiResult<Json<OrgBilling>> {
    let (credential, _) = authorize_session(&state, &headers)?;
    let b = billing(&state)?;
    let limit = req.event_limit.map(|n| (n > 0).then_some(n));
    let rate = b.meters.of_org(&org_id).and_then(|u| u.row.billing.overage_rate());
    owner(&state, &headers, peer, &credential, &org_id, "billing_update", |_| {
        if limit.is_some() && rate.is_none() {
            return Err(ApiError::PlanLimit(
                "this plan stops at its included events, so there is no bill to limit".to_owned(),
            ));
        }
        Ok(())
    })
    .await?;
    let (accounts, id) = (Arc::clone(&b.accounts), org_id.clone());
    blocking(move || accounts.update_billing(&id, limit, req.usage_mail.map(|on| !on))).await?;
    b.sync();
    read(b, org_id).await
}

/// `POST /v1/api/orgs/{org_id}/billing/checkout`
pub async fn checkout(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Path(org_id): Path<String>,
    Json(req): Json<CheckoutRequest>,
) -> ApiResult<Json<BillingLink>> {
    let (credential, _) = authorize_session(&state, &headers)?;
    let b = billing(&state)?;
    let plan = sold(req.plan)?;
    let (accounts, id) = (Arc::clone(&b.accounts), org_id.clone());
    let row = blocking(move || accounts.billing(&id)).await?;
    let m = owner(&state, &headers, peer, &credential, &org_id, "billing_checkout", |_| {
        if let Some(p) = row.prepaid_in_force() {
            return Err(ApiError::Conflict(format!(
                "the organisation is paid until {}; a subscription can start after that day",
                super::day(p.until)
            )));
        }
        if row.granted || row.is_subscribed() {
            return Err(ApiError::Conflict(
                "the organisation has a plan already; change it instead of buying a second"
                    .to_owned(),
            ));
        }
        Ok(())
    })
    .await?;
    let url = b
        .stripe
        .checkout(plan, &org_id, row.customer.as_deref(), &m.email, &super::screen(&state, &org_id))
        .await
        .map_err(stripe_error)?;
    Ok(Json(BillingLink { url }))
}

/// `POST /v1/api/orgs/{org_id}/billing/crypto`
pub async fn crypto_checkout(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Path(org_id): Path<String>,
    Json(req): Json<CryptoCheckoutRequest>,
) -> ApiResult<Json<BillingLink>> {
    let (credential, _) = authorize_session(&state, &headers)?;
    let b = billing(&state)?;
    let server = turmite(b)?;
    let plan = sold(req.plan)?;
    let months = req.months;
    if !(1..=MOST_MONTHS).contains(&months) {
        return Err(ApiError::BadParam {
            field: "months".to_owned(),
            message: format!("one payment buys 1 to {MOST_MONTHS} months, not {months}"),
        });
    }
    let (accounts, id) = (Arc::clone(&b.accounts), org_id.clone());
    let row = blocking(move || accounts.billing(&id)).await?;
    owner(&state, &headers, peer, &credential, &org_id, "billing_checkout", |_| {
        if row.granted || row.is_subscribed() {
            return Err(ApiError::Conflict(
                "the organisation has a subscription; cancel it, and pay in crypto when it has \
                 ended"
                    .to_owned(),
            ));
        }
        Ok(())
    })
    .await?;
    let (accounts, id) = (Arc::clone(&b.accounts), org_id.clone());
    let order = blocking(move || accounts.open_order(&id, plan, months)).await?;
    let what = format!("mcpd {}, {} days", plan.name, months * 30);
    let webhook = format!("{}/v1/billing/turmite", api_base(&headers));
    let url = server
        .invoice(&order, &what, &webhook, &super::screen(&state, &org_id))
        .await
        .map_err(turmite_error)?;
    Ok(Json(BillingLink { url }))
}

/// `PUT /v1/api/orgs/{org_id}/billing/plan`
pub async fn change_plan(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Path(org_id): Path<String>,
    Json(req): Json<CheckoutRequest>,
) -> ApiResult<Json<OrgBilling>> {
    let (credential, _) = authorize_session(&state, &headers)?;
    let b = billing(&state)?;
    let plan = sold(req.plan)?;
    let (accounts, id) = (Arc::clone(&b.accounts), org_id.clone());
    let row = blocking(move || accounts.billing(&id)).await?;
    owner(&state, &headers, peer, &credential, &org_id, "billing_plan_change", |_| {
        if !row.is_subscribed() {
            return Err(ApiError::Conflict(
                "the organisation has no subscription to change; buy a plan first".to_owned(),
            ));
        }
        if row.plan().id == plan.id {
            return Err(ApiError::Conflict(format!(
                "the organisation is on {} already",
                plan.name
            )));
        }
        Ok(())
    })
    .await?;
    let id = row.subscription.unwrap_or_default();
    // The hours of the old plan have to reach Stripe before it closes the
    // period that prices them.
    b.save();
    b.report().await;
    let current = b.stripe.subscription(&id).await.map_err(stripe_error)?;
    let current = current.ok_or_else(|| {
        ApiError::Conflict("the subscription in Stripe is not to one of these plans".to_owned())
    })?;
    let changed = b.stripe.change(&current, plan).await.map_err(stripe_error)?;
    match super::Subscription::read(&changed) {
        Some(sub) => b.mirror(sub).await?,
        None => return Err(ApiError::Internal("Stripe returned another subscription".to_owned())),
    };
    read(b, org_id).await
}

/// `POST /v1/api/orgs/{org_id}/billing/portal`
pub async fn portal(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    peer: Peer,
    Path(org_id): Path<String>,
) -> ApiResult<Json<BillingLink>> {
    let (credential, _) = authorize_session(&state, &headers)?;
    let b = billing(&state)?;
    let (accounts, id) = (Arc::clone(&b.accounts), org_id.clone());
    let customer = blocking(move || accounts.billing(&id)).await?.customer;
    owner(&state, &headers, peer, &credential, &org_id, "billing_portal", |_| {
        customer.as_ref().map(|_| ()).ok_or_else(|| {
            ApiError::Conflict("the organisation has never bought a plan".to_owned())
        })
    })
    .await?;
    let url = b
        .stripe
        .portal(&customer.unwrap_or_default(), &super::screen(&state, &org_id))
        .await
        .map_err(stripe_error)?;
    Ok(Json(BillingLink { url }))
}

/// `POST /v1/billing/stripe`
pub async fn webhook(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> ApiResult<Json<Value>> {
    let b = billing(&state)?;
    let signature = headers.get("stripe-signature").and_then(|v| v.to_str().ok()).unwrap_or("");
    if !b.stripe.signed(&body, signature, super::now()) {
        return Err(ApiError::BadRequest("the Stripe-Signature header does not match".to_owned()));
    }
    let event: Value = serde_json::from_slice(&body)
        .map_err(|_| ApiError::BadRequest("the body is not a Stripe event".to_owned()))?;
    let applied = match subscription_of(&event) {
        None => false,
        Some(id) => match b.stripe.subscription(&id).await.map_err(stripe_error)? {
            Some(sub) => b.mirror(sub).await?,
            None => false,
        },
    };
    Ok(Json(json!({ "received": true, "applied": applied })))
}

/// `POST /v1/billing/turmite`
pub async fn turmite_webhook(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> ApiResult<Json<Value>> {
    let b = billing(&state)?;
    let header = |name: &str| headers.get(name).and_then(|v| v.to_str().ok()).unwrap_or("");
    let (at, signature) = (header("x-turmite-timestamp"), header("x-turmite-signature"));
    if !turmite(b)?.signed(&body, at, signature, super::now()) {
        return Err(ApiError::BadRequest("the x-turmite-signature does not match".to_owned()));
    }
    let event: Value = serde_json::from_slice(&body)
        .map_err(|_| ApiError::BadRequest("the body is not a Turmite payment".to_owned()))?;
    let applied = match Finished::read(&event) {
        Some(finished) => b.paid(finished).await?,
        None => false,
    };
    Ok(Json(json!({ "received": true, "applied": applied })))
}

/// `POST /v1/billing/mail-off/{token}`
pub async fn mail_off(
    State(state): State<Arc<AppState>>,
    Path(token): Path<String>,
) -> ApiResult<Json<Value>> {
    let b = billing(&state)?;
    let accounts = Arc::clone(&b.accounts);
    if !blocking(move || accounts.turn_mail_off(&token)).await? {
        return Err(ApiError::NotFound("this address turns no mail off".to_owned()));
    }
    b.sync();
    Ok(Json(json!({ "usage_mail": false })))
}

/// `GET /v1/billing/mail-off/{token}`: a person's click. Nothing is turned off,
/// because programs that check links in mails open them too.
pub async fn mail_settings(State(state): State<Arc<AppState>>) -> ApiResult<Redirect> {
    billing(&state)?;
    Ok(Redirect::to(&format!("{}?screen=account", state.config.account_settings.base_url())))
}

/// The billing routes of an organisation, for the query API's router.
pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/v1/api/orgs/{org_id}/billing", get(get_billing))
        .route("/v1/api/orgs/{org_id}/billing", patch(update_billing))
        .route("/v1/api/orgs/{org_id}/billing/checkout", post(checkout))
        .route("/v1/api/orgs/{org_id}/billing/crypto", post(crypto_checkout))
        .route("/v1/api/orgs/{org_id}/billing/plan", put(change_plan))
        .route("/v1/api/orgs/{org_id}/billing/portal", post(portal))
}

/// Where Stripe, Turmite and mail programs post. Apart from the query API, because no
/// page calls it and so it takes no origin policy.
pub fn webhook_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/v1/billing/stripe", post(webhook))
        .route("/v1/billing/turmite", post(turmite_webhook))
        .route("/v1/billing/mail-off/{token}", post(mail_off).get(mail_settings))
}
