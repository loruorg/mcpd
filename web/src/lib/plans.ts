/**
 * The plans, as the daemon enforces them.
 *
 * Read from the daemon's own file at build time, so the pricing page, the
 * structured data and llms.txt cannot promise something the daemon refuses.
 */
import catalogue from '../../../crates/mcpd-server/src/billing/plans.json' with { type: 'json' }

export type Plan = (typeof catalogue.plans)[number]

export const PLANS: Plan[] = catalogue.plans
export const EVENT_RULE = catalogue.event

export const number = (n: number) => n.toLocaleString('en-US')
export const dollars = (cents: number) => `$${number(cents / 100)}`

/** What a month on `plan` costs with this many events, in cents, or null when it cannot be had. */
export function monthlyCost(plan: Plan, events: number): number | null {
  if (plan.monthly_cents === null || plan.events_included === null) return null
  const over = Math.max(0, events - plan.events_included)
  if (over === 0) return plan.monthly_cents
  if (plan.overage_cents_per_million === null) return null
  return plan.monthly_cents + (over / 1_000_000) * plan.overage_cents_per_million
}
