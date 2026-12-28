#!/usr/bin/env node
/**
 * Makes the Stripe side of the plans in `crates/mcpd-server/src/billing/plans.json`:
 * the meter that counts events, a product for each sold plan with its monthly
 * price and its metered price, the customer portal and the webhook endpoint.
 *
 *   STRIPE_KEY=... node tools/stripe-plans.mjs            says what it would do
 *   STRIPE_KEY=... node tools/stripe-plans.mjs --apply    does it
 *
 * Safe to run again. A price cannot be changed in Stripe, so a new amount makes
 * a new price and moves the lookup key to it; subscriptions keep the price they
 * were sold at. The signing secret of a new webhook endpoint is answered once,
 * and is written to the file `--webhook-secret-to` names, never printed.
 */
import fs from 'node:fs'

const KEY = process.env.STRIPE_KEY
const APPLY = process.argv.includes('--apply')
const SECRET_FILE = process.argv[process.argv.indexOf('--webhook-secret-to') + 1]
const WEBHOOK = 'https://api.mcpd.sh/v1/billing/stripe'
const EVENTS = [
  'checkout.session.completed',
  'customer.subscription.created',
  'customer.subscription.updated',
  'customer.subscription.deleted',
  'invoice.payment_failed',
]
const METER = 'mcpd_events'

if (!KEY) {
  console.error('stripe-plans: set STRIPE_KEY to a key that may write products, prices, meters and webhook endpoints')
  process.exit(1)
}

const { plans } = JSON.parse(
  fs.readFileSync(new URL('../crates/mcpd-server/src/billing/plans.json', import.meta.url), 'utf8'),
)

/** Stripe's form encoding: nested keys in brackets. */
function flatten(value, name, into) {
  if (value === undefined || value === null) return into
  if (typeof value !== 'object') into.append(name, String(value))
  else for (const [k, v] of Object.entries(value)) flatten(v, name ? `${name}[${k}]` : k, into)
  return into
}

async function stripe(method, path, fields = {}) {
  const body = flatten(fields, '', new URLSearchParams())
  const get = method === 'GET'
  const res = await fetch(`https://api.stripe.com/v1/${path}${get && body.size ? `?${body}` : ''}`, {
    method,
    headers: { authorization: `Bearer ${KEY}` },
    body: get ? undefined : body,
  })
  const answer = await res.json()
  if (!res.ok) throw new Error(`${method} ${path}: ${answer.error?.message ?? res.status}`)
  return answer
}

/** Do a write, or say it. */
async function write(what, method, path, fields) {
  if (!APPLY) {
    console.log(`would ${what}`)
    return { id: '(new)' }
  }
  const made = await stripe(method, path, fields)
  console.log(`${what}: ${made.id}`)
  return made
}

const list = async (path, fields) => (await stripe('GET', path, { limit: 100, ...fields })).data

const meter =
  (await list('billing/meters', { status: 'active' })).find((m) => m.event_name === METER) ??
  (await write('make the meter', 'POST', 'billing/meters', {
    display_name: 'Events',
    event_name: METER,
    default_aggregation: { formula: 'sum' },
    customer_mapping: { type: 'by_id', event_payload_key: 'stripe_customer_id' },
    value_settings: { event_payload_key: 'value' },
  }))

const products = await list('products', { active: true })
const sold = plans.filter((p) => p.monthly_cents > 0)
const keys = sold.flatMap((p) => [`mcpd_${p.id}_base`, `mcpd_${p.id}_events`])
const prices = await list('prices', { active: true, lookup_keys: keys, expand: ['data.tiers'] })

for (const plan of sold) {
  const product =
    products.find((p) => p.metadata.mcpd_plan === plan.id) ??
    (await write(`make the product ${plan.name}`, 'POST', 'products', {
      name: `mcpd ${plan.name}`,
      metadata: { mcpd_plan: plan.id },
    }))
  const common = { product: product.id, currency: 'usd', transfer_lookup_key: true, metadata: { mcpd_plan: plan.id } }

  const base = prices.find((p) => p.lookup_key === `mcpd_${plan.id}_base`)
  if (base?.unit_amount !== plan.monthly_cents) {
    await write(`price ${plan.name} at ${plan.monthly_cents} cents a month`, 'POST', 'prices', {
      ...common,
      lookup_key: `mcpd_${plan.id}_base`,
      nickname: `${plan.name}, a month`,
      unit_amount: plan.monthly_cents,
      recurring: { interval: 'month' },
    })
  }

  // Cents for one event, as the decimal string Stripe wants.
  const rate = String(plan.overage_cents_per_million / 1_000_000)
  const events = prices.find((p) => p.lookup_key === `mcpd_${plan.id}_events`)
  const same =
    events?.tiers?.length === 2 &&
    events.tiers[0].up_to === plan.events_included &&
    Number(events.tiers[1].unit_amount_decimal) === Number(rate)
  if (!same) {
    await write(`price events on ${plan.name}: ${plan.events_included} included, then ${rate} cents each`, 'POST', 'prices', {
      ...common,
      lookup_key: `mcpd_${plan.id}_events`,
      nickname: `${plan.name}, events`,
      billing_scheme: 'tiered',
      tiers_mode: 'graduated',
      recurring: { interval: 'month', usage_type: 'metered', meter: meter.id },
      tiers: [
        { up_to: plan.events_included, unit_amount: 0 },
        { up_to: 'inf', unit_amount_decimal: rate },
      ],
      expand: ['tiers'],
    })
  }
}

// The portal does the card, the invoices, the tax details and cancelling. It
// cannot move a subscription with a metered price to another plan, so mcpd's
// own screen does that.
const portal = {
  business_profile: {
    headline: 'mcpd',
    privacy_policy_url: 'https://mcpd.sh/privacy',
    terms_of_service_url: 'https://mcpd.sh/terms',
  },
  default_return_url: 'https://mcpd.sh/app?screen=account',
  features: {
    customer_update: { enabled: true, allowed_updates: ['email', 'name', 'address', 'tax_id'] },
    invoice_history: { enabled: true },
    payment_method_update: { enabled: true },
    subscription_cancel: { enabled: true, mode: 'at_period_end' },
  },
}
const held = (await list('billing_portal/configurations', { active: true })).find((c) => c.is_default)
if (held) await write('set the customer portal', 'POST', `billing_portal/configurations/${held.id}`, portal)
else await write('make the customer portal', 'POST', 'billing_portal/configurations', portal)

const endpoint = (await list('webhook_endpoints')).find((e) => e.url === WEBHOOK)
if (endpoint) {
  await write('set the webhook events', 'POST', `webhook_endpoints/${endpoint.id}`, { enabled_events: EVENTS })
} else if (APPLY && !process.argv.includes('--webhook-secret-to')) {
  throw new Error('a new webhook endpoint answers its signing secret once; name a file for it with --webhook-secret-to')
} else {
  const made = await write('make the webhook endpoint', 'POST', 'webhook_endpoints', { url: WEBHOOK, enabled_events: EVENTS })
  if (made.secret) fs.writeFileSync(SECRET_FILE, made.secret, { mode: 0o600 })
}
