---
title: "Billing"
description: "The billing endpoints of the mcpd HTTP API."
order: 23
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
| `409` | · | The organisation already has a subscription; change its plan instead. Or its plan is paid for in crypto and has not ended. |
| `503` | · | Stripe did not answer. |

**Authentication:** an account session token from `POST /v1/api/account/login`. An API key is not accepted.

---

## Buy a plan with crypto

<div class="endpoint"><span class="method method--post">POST</span><code>/v1/api/orgs/{org_id}/billing/crypto</code></div>

Opens a page that takes one crypto payment for a plan. The plan is in force when the payment is confirmed, and ends on its day, because nothing renews it. More of the same plan is added at its end. Another plan starts at once, and what is left of the old one is credited to it. Owner. Audited as `billing_checkout`. Answers 404 when the daemon takes no crypto, or the organisation is not one you belong to.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `org_id` | `string` | The organisation's `id`. |

**Request body:** `CryptoCheckoutRequest`

**Response:** `BillingLink`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `403` | · | Only an owner may change billing. |
| `409` | · | The organisation has a subscription. Cancel it, and pay in crypto when it has ended. |
| `503` | · | The payment server did not answer, or opened no payment. |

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

## Receive a crypto payment

<div class="endpoint"><span class="method method--post">POST</span><code>/v1/billing/turmite</code></div>

Where the crypto payment server reports a payment. The `x-turmite-signature` header is checked against the project's IPN secret. A finished payment gives the organisation its plan once, so a report that arrives twice changes nothing. Answers 404 when the daemon takes no crypto.

**Request body:** `Json`

**Response:** `Json`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `400` | · | The signature does not match, or the body is not a payment. |

**Authentication:** none; this endpoint is public.

---

## Turn usage mail off

<div class="endpoint"><span class="method method--post">POST</span><code>/v1/billing/mail-off/{token}</code></div>

The unsubscribe address of a usage mail, in its `List-Unsubscribe` header. A mail program posts here when its reader presses the unsubscribe button. The owners of that organisation then get no more mail about usage. The Account screen turns it on again.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `token` | `string` | From the mail. It turns this mail off and opens nothing else. |

**Response:** `Json`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | The token names no organisation. |

**Authentication:** none; this endpoint is public.

---

## Open the mail setting

<div class="endpoint"><span class="method method--get">GET</span><code>/v1/billing/mail-off/{token}</code></div>

The same address, opened in a browser. Redirects to the Account screen, where an owner turns usage mail on or off. It changes nothing, because programs that check links open it too.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `token` | `string` | From the mail. |

**Response:** `Json`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `303` | · | The Account screen. |

**Authentication:** none; this endpoint is public.

---
