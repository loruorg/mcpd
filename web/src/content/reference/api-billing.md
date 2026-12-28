---
title: "Billing"
description: "The billing endpoints of the mcpd HTTP API."
order: 21
generated: true
---

<!-- GENERATED FILE. DO NOT EDIT.  Produced from spec/mcpd.spec.json by tools/codegen. Edit the spec and run `make gen`. `make check` fails if this file drifts. -->


## Read the plan and usage

<div class="endpoint"><span class="method method--get">GET</span><code>/v1/api/orgs/{org_id}/billing</code></div>

The organisation's plan, what it has used in the current period and every plan on sale. Answers 404 when the daemon has no accounts, sells no plans, or the organisation is not one you belong to.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `org_id` | `string` | The organisation's `id`. |

**Response:** `OrgBilling`

**Authentication:** an account session token from `POST /v1/api/account/login`. An API key is not accepted.

---

## Set the event limit

<div class="endpoint"><span class="method method--patch">PATCH</span><code>/v1/api/orgs/{org_id}/billing</code></div>

Sets the number of events at which ingest stops, and whether usage mail is sent. Owner. Audited as `billing_update`. Answers 404 when the daemon has no accounts, sells no plans, or the organisation is not one you belong to.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `org_id` | `string` | The organisation's `id`. |

**Request body:** `UpdateBillingRequest`

**Response:** `OrgBilling`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `402` | · | The free plan already stops at its included events. |
| `403` | · | Only an owner may change billing. |

**Authentication:** an account session token from `POST /v1/api/account/login`. An API key is not accepted.

---

## Buy a plan

<div class="endpoint"><span class="method method--post">POST</span><code>/v1/api/orgs/{org_id}/billing/checkout</code></div>

Opens a Stripe Checkout page for a plan. The plan is in force when Stripe confirms the subscription. Owner. Audited as `billing_checkout`. Answers 404 when the daemon has no accounts, sells no plans, or the organisation is not one you belong to.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `org_id` | `string` | The organisation's `id`. |

**Request body:** `CheckoutRequest`

**Response:** `BillingLink`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `403` | · | Only an owner may change billing. |
| `409` | · | The organisation already has a subscription; change its plan instead. |
| `503` | · | Stripe did not answer. |

**Authentication:** an account session token from `POST /v1/api/account/login`. An API key is not accepted.

---

## Change the plan

<div class="endpoint"><span class="method method--put">PUT</span><code>/v1/api/orgs/{org_id}/billing/plan</code></div>

Moves the subscription to another paid plan now. The period ends and is invoiced with its usage, the unused part of the old price is credited, and a new period starts. To go back to the free plan, cancel in the portal. Owner. Audited as `billing_plan_change`. Answers 404 when the daemon has no accounts, sells no plans, or the organisation is not one you belong to.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `org_id` | `string` | The organisation's `id`. |

**Request body:** `CheckoutRequest`

**Response:** `OrgBilling`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `403` | · | Only an owner may change billing. |
| `409` | · | The organisation has no subscription, or is on that plan already. |
| `503` | · | Stripe did not answer. |

**Authentication:** an account session token from `POST /v1/api/account/login`. An API key is not accepted.

---

## Open the billing portal

<div class="endpoint"><span class="method method--post">POST</span><code>/v1/api/orgs/{org_id}/billing/portal</code></div>

Opens Stripe's page for the card, the invoices, the tax details and cancelling. Owner. Audited as `billing_portal`. Answers 404 when the daemon has no accounts, sells no plans, or the organisation is not one you belong to.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `org_id` | `string` | The organisation's `id`. |

**Response:** `BillingLink`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `403` | · | Only an owner may change billing. |
| `409` | · | The organisation has never bought a plan. |
| `503` | · | Stripe did not answer. |

**Authentication:** an account session token from `POST /v1/api/account/login`. An API key is not accepted.

---

## Receive a Stripe event

<div class="endpoint"><span class="method method--post">POST</span><code>/v1/billing/stripe</code></div>

Where Stripe reports a subscription. The `Stripe-Signature` header is checked against the endpoint's signing secret, and the subscription is then read back from Stripe, so an event that arrives late or twice changes nothing. Answers 404 when the daemon sells no plans.

**Request body:** `Json`

**Response:** `Json`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `400` | · | The signature does not match, or the body is not a Stripe event. |
| `503` | · | Stripe did not answer when the subscription was read back; Stripe sends the event again. |

**Authentication:** none; this endpoint is public.

---
