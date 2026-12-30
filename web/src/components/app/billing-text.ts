/** The words around a plan's numbers, apart from the screen so a test can read them. */

import type { BillingPlan, OrgBilling } from '@/generated/types'

export const count = (n: number) => n.toLocaleString('en-US')

/** US cents as dollars, with the cents only when there are any. */
export function cents(n: number): string {
  return `$${(n / 100).toLocaleString('en-US', { minimumFractionDigits: n % 100 ? 2 : 0, maximumFractionDigits: 2 })}`
}

export function priceLine(p: BillingPlan): string {
  if (p.monthly_cents === undefined) return 'by contract'
  return p.monthly_cents === 0 ? 'no charge' : `${cents(p.monthly_cents)} a month`
}

/** Whether a card subscription pays for the plan. One that ended stays on record as `canceled`. */
export function isSubscribed(b: OrgBilling): boolean {
  return ['active', 'trialing', 'past_due'].includes(b.status ?? '')
}

/** What happens past the included events. */
export function overageLine(p: BillingPlan): string {
  if (p.overage_cents_per_million !== undefined) return `${cents(p.overage_cents_per_million)} a million`
  return p.events_included === undefined ? 'by contract' : 'storing stops'
}

/** A day in UTC, as the daemon counts them. */
export function dayOf(at: string): string {
  return new Date(at).toLocaleDateString('en-GB', { day: 'numeric', month: 'long', year: 'numeric', timeZone: 'UTC' })
}

/** What one crypto payment for `plan` does for an organisation. */
export function cryptoLine(b: OrgBilling, plan: BillingPlan): string {
  const stops = `Storing stops at ${count(plan.events_included ?? 0)} events in each 30 days.`
  if (!b.paid_until) return `One payment, with no subscription. ${stops}`
  if (plan.id === b.plan.id) return `The days are added after ${dayOf(b.paid_until)}. ${stops}`
  return `${plan.name} starts when the payment is confirmed. The days left of ${b.plan.name} are credited at their price. ${stops}`
}

export function eventsLine(b: OrgBilling): string {
  const until = new Date(b.period_end).toLocaleDateString('en-GB', { day: 'numeric', month: 'long', timeZone: 'UTC' })
  const used = count(b.events_used)
  if (b.event_limit !== undefined) return `${used} of ${count(b.event_limit)} events used. The count starts again on ${until}.`
  if (b.plan.events_included === undefined) return `${used} events this period, which ends on ${until}.`
  return `${used} events used, ${count(b.plan.events_included)} included. The count starts again on ${until}.`
}
