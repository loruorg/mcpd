//! The billing endpoints: an organisation's plan, and Stripe's events.

use super::plans::{Plan, PlanId};
use super::stripe::{subscription_of, StripeError};
use super::Billing;
use crate::accounts::{blocking, Credential};
use crate::auth::authorize_session;
use crate::error::{ApiError, ApiResult};
use crate::orgs::{member_of, need_owner, Member};
use crate::query::{audited_as, Peer};
use crate::state::AppState;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::routing::{get, patch, post, put};
use axum::{Json, Router};
use mcpd_core::{BillingLink, BillingPlan, CheckoutRequest, OrgBilling, UpdateBillingRequest};
use serde_json::{json, Value};
use std::sync::Arc;
use time::OffsetDateTime;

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
        overage_cents: if u.row.billing.granted { 0 } else { plan.overage_cents(u.used) },
        members: seats,
        projects: row.projects,
        usage_mail: !u.row.billing.mail_off,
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
    owner(&state, &headers, peer, &credential, &org_id, "billing_update", |_| {
        if limit.is_some() && b.plan_of(&org_id).overage_cents_per_million.is_none() {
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
        if row.granted || row.plan().is_sold() {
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
        if row.granted || !row.plan().is_sold() {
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

/// The billing routes of an organisation, for the query API's router.
pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/v1/api/orgs/{org_id}/billing", get(get_billing))
        .route("/v1/api/orgs/{org_id}/billing", patch(update_billing))
        .route("/v1/api/orgs/{org_id}/billing/checkout", post(checkout))
        .route("/v1/api/orgs/{org_id}/billing/plan", put(change_plan))
        .route("/v1/api/orgs/{org_id}/billing/portal", post(portal))
}

/// Where Stripe posts. Apart from the query API, because no browser calls it
/// and so it takes no origin policy.
pub fn webhook_routes() -> Router<Arc<AppState>> {
    Router::new().route("/v1/billing/stripe", post(webhook))
}
