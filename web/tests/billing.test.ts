/** What the billing screen says about a plan's numbers. */
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { cents, cryptoLine, dayOf, eventsLine, isSubscribed, overageLine, priceLine } from '../src/components/app/billing-text.ts'

const wire = JSON.parse(
  readFileSync(new URL('../../crates/mcpd-server/src/billing/plans.json', import.meta.url), 'utf8'),
  // The daemon leaves an absent limit out; the file writes it as null.
  (_, v) => (v === null ? undefined : v),
).plans
const plan = (id: string) => wire.find((p: { id: string }) => p.id === id)
const billing = (over: object) =>
  ({ events_used: 1234, period_end: '2027-02-01T00:00:00Z', plan: plan('pro'), ...over }) as never

test('money shows cents only when there are any', () => {
  assert.deepEqual([cents(4900), cents(562), cents(123456700)], ['$49', '$5.62', '$1,234,567'])
})

test('each plan says its price and what happens past its events', () => {
  assert.deepEqual(wire.map(priceLine), ['no charge', '$49 a month', '$399 a month', 'by contract'])
  assert.deepEqual(wire.map(overageLine), ['storing stops', '$50 a million', '$40 a million', 'by contract'])
})

test('usage is read against the limit where one stops it, else against what is included', () => {
  assert.equal(eventsLine(billing({ event_limit: 2000 })), '1,234 of 2,000 events used. The count starts again on 1 February.')
  assert.equal(eventsLine(billing({})), '1,234 events used, 500,000 included. The count starts again on 1 February.')
  assert.equal(eventsLine(billing({ plan: plan('enterprise') })), '1,234 events this period, which ends on 1 February.')
})

test('a cancelled subscription that has ended leaves room for another payment', () => {
  const states = [undefined, 'canceled', 'incomplete_expired', 'active', 'trialing', 'past_due']
  assert.deepEqual(states.map((status) => isSubscribed(billing({ status }))), [false, false, false, true, true, true])
})

test('a crypto payment says when its days start and where storing stops', () => {
  const paid = billing({ paid_until: '2027-02-05T10:00:00Z' })
  assert.equal(dayOf('2027-02-05T23:59:00Z'), '5 February 2027')
  assert.match(cryptoLine(billing({}), plan('pro')), /^One payment, with no subscription\. .* 500,000 events/)
  assert.match(cryptoLine(paid, plan('pro')), /^The days are added after 5 February 2027\./)
  assert.match(cryptoLine(paid, plan('scale')), /^Scale starts when .* days left of Pro are credited/)
})
