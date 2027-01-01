/**
 * An organisation's plan: what it is, what it has used, and buying another.
 *
 * Drawn only on a daemon that sells plans. Any other answers 404 to the first
 * read, and the section leaves itself out. Paying happens on the pages of the
 * payment services, so no card number ever reaches this one.
 */

import { useCallback, useEffect, useState, type FormEvent } from 'react'
import { accountCall, DaemonError } from '@/lib/api'
import { countStep } from '@/lib/steps'
import { webAddress } from '@/lib/web-address'
import type { BillingLink, BillingPlan, OrgBilling, PlanId } from '@/generated/types'
import { Alert, failureText } from './AccountAuth'
import { cents, count, cryptoLine, dayOf, eventsLine, isSubscribed, overageLine, priceLine } from './billing-text'

const btn = 'legend panel-raised px-3 py-2 text-ink transition-colors hover:bg-panel-3 disabled:opacity-60'

/** Whether a payment page has just sent the reader back from a purchase. */
function returning(): boolean {
  return new URLSearchParams(location.search).get('billing') === 'done'
}

/** Take the mark of that return out of the address, so a reload is not another one. */
function forgetReturn(): void {
  const url = new URL(location.href)
  url.searchParams.delete('billing')
  history.replaceState(history.state, '', url)
}

export function Billing({ endpoint, base, owner, onChanged, onRead }: {
  endpoint: string
  base: string
  owner: boolean
  onChanged: () => void
  /** Told what was read, so the rest of the page can show what the plan opens. */
  onRead: (b: OrgBilling) => void
}) {
  const [b, setB] = useState<OrgBilling | null>(null)
  const [sold, setSold] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const [busy, setBusy] = useState(false)
  const [waiting, setWaiting] = useState(returning)
  const [changing, setChanging] = useState<BillingPlan | null>(null)

  const load = useCallback(async () => {
    try {
      const read = await accountCall<OrgBilling>('GET', `${base}/billing`, { endpoint })
      setB(read)
      onRead(read)
      return read
    } catch (e) {
      if (e instanceof DaemonError && e.status === 404) setSold(false)
      else setError(failureText(e))
      return null
    }
  }, [endpoint, base, onRead])

  useEffect(() => {
    void load()
  }, [load])

  // The plan starts when the payment service tells the daemon, a moment after the
  // browser is back. Asked for a while rather than for ever: a payment that needs a second
  // step from the bank can take longer than anybody watches a page.
  useEffect(() => {
    if (!waiting) return
    let tries = 0
    const t = setInterval(() => {
      tries += 1
      void load().then((read) => {
        const paid = read && (isSubscribed(read) || read.paid_until)
        if (!paid && tries < 20) return
        if (paid) {
          countStep('plan_started', { plan: read.plan.id, payment: read.paid_until ? 'crypto' : 'card' })
          forgetReturn()
        }
        setWaiting(false)
        onChanged()
      })
    }, 1500)
    return () => clearInterval(t)
  }, [waiting, load, onChanged])

  if (!sold || (!b && !error)) return null

  const act = async (work: () => Promise<unknown>) => {
    setBusy(true)
    setError(null)
    try {
      await work()
    } catch (e) {
      setError(failureText(e))
    } finally {
      setBusy(false)
    }
  }
  const open = (path: string, body?: unknown) =>
    act(async () => {
      const { url } = await accountCall<BillingLink>('POST', `${base}/billing/${path}`, { endpoint }, body)
      location.assign(webAddress(url))
    })
  const change = (plan: PlanId) =>
    act(async () => {
      setB(await accountCall<OrgBilling>('PUT', `${base}/billing/plan`, { endpoint }, { plan }))
      setChanging(null)
      onChanged()
    })
  const update = (body: { event_limit?: number; usage_mail?: boolean }) =>
    act(async () => setB(await accountCall<OrgBilling>('PATCH', `${base}/billing`, { endpoint }, body)))

  return (
    <section className="mt-9">
      <h3 className="legend text-ink-3">Plan</h3>
      {b && (
        <>
          <p className="display mt-2 text-[1.25rem]">
            {b.plan.name}, {priceLine(b.plan)}
          </p>
          <Usage b={b} />
          {waiting && (
            <p role="status" className="mt-3 text-[0.875rem] text-ink-2">
              The payment is being confirmed. The plan changes here when it is.
            </p>
          )}
          {b.status === 'past_due' && (
            <p role="alert" className="mt-3 max-w-[62ch] text-[0.875rem] leading-relaxed text-oxide">
              The last payment failed. Check the card in the billing portal: Stripe tries it again, and the
              organisation goes to the Free plan if it keeps failing.
            </p>
          )}
          {b.cancel_at_period_end && (
            <p className="mt-3 text-[0.875rem] text-ink-2">
              Cancelled. The plan ends on {new Date(b.period_end).toLocaleDateString()}, and data older than{' '}
              {b.plans[0]?.retention_days} days is then removed.
            </p>
          )}
          {b.paid_until && (
            <p className="mt-3 max-w-[62ch] text-[0.875rem] leading-relaxed text-ink-2">
              Paid in crypto until {dayOf(b.paid_until)}. Nothing renews it. After that day the organisation is on the{' '}
              {b.plans[0]?.name} plan, and data older than {b.plans[0]?.retention_days} days is removed.
            </p>
          )}
          <Plans b={b} owner={owner} busy={busy} onBuy={(plan) => void open('checkout', { plan })} onChange={setChanging} />
          {changing && (
            <div className="mt-4 max-w-[62ch]">
              <p className="text-[0.875rem] leading-relaxed text-ink">
                Move to {changing.name} now, {priceLine(changing)}? This period is invoiced with its usage today, the
                unused part of {b.plan.name} is credited, and a new period starts.
              </p>
              <div className="mt-3 flex gap-2">
                <button type="button" disabled={busy} className={btn} onClick={() => void change(changing.id)}>
                  Move to {changing.name}
                </button>
                <button type="button" className={btn} onClick={() => setChanging(null)}>
                  Stay on {b.plan.name}
                </button>
              </div>
            </div>
          )}
          {owner && b.crypto && !b.granted && !isSubscribed(b) && (
            <Crypto b={b} busy={busy} onPay={(plan, months) => void open('crypto', { plan, months })} />
          )}
          {owner && <Settings key={String(b.event_limit)} b={b} busy={busy} onSave={update} onPortal={() => void open('portal')} />}
        </>
      )}
      <Alert text={error} />
    </section>
  )
}

function Usage({ b }: { b: OrgBilling }) {
  const of = b.event_limit ?? b.plan.events_included
  const share = of ? Math.min(1, b.events_used / of) : 0
  return (
    <div className="mt-3 max-w-[40rem]">
      <p className="text-[0.875rem] text-ink-2">{eventsLine(b)}</p>
      {of ? (
        <div
          className="well mt-2 h-2 w-full overflow-hidden"
          role="meter"
          aria-label="Events used"
          aria-valuemin={0}
          aria-valuemax={of}
          aria-valuenow={Math.min(b.events_used, of)}
        >
          <div
            className="h-full"
            style={{ width: `${share * 100}%`, background: share >= 1 ? 'var(--color-oxide)' : 'var(--color-ink-2)' }}
          />
        </div>
      ) : null}
      {b.overage_cents > 0 && (
        <p className="mt-2 text-[0.875rem] text-ink-2">
          {cents(b.overage_cents)} so far for the events past the {count(b.plan.events_included ?? 0)} included.
        </p>
      )}
    </div>
  )
}

function Plans({ b, owner, busy, onBuy, onChange }: {
  b: OrgBilling
  owner: boolean
  busy: boolean
  onBuy: (plan: PlanId) => void
  onChange: (plan: BillingPlan) => void
}) {
  const paid = !b.granted && !!b.plan.monthly_cents
  const action = (p: BillingPlan) => {
    if (p.id === b.plan.id) return 'Your plan'
    if (p.monthly_cents === undefined) return <a className="underline" href="mailto:hi@mcpd.sh?subject=Enterprise%20plan">Write to us</a>
    if (!p.monthly_cents || b.granted) return ''
    if (!owner) return 'An owner can choose it'
    if (b.paid_until) return ''
    return (
      <button type="button" disabled={busy} className={btn} onClick={() => (paid ? onChange(p) : onBuy(p.id))}>
        Choose {p.name}
      </button>
    )
  }
  const head = ['Plan', 'A month', 'Events', 'More events', 'Data kept', 'Members', 'Projects', '']
  const some = (n: number | undefined, none: string) => (n === undefined ? none : count(n))
  return (
    <div className="scroll-x mt-5">
      <table className="w-full text-left text-[0.875rem]">
        <thead>
          <tr className="border-b border-scribe">
            {head.map((h) => (
              <th key={h} className="legend py-2 pr-4 font-normal text-ink-3">{h}</th>
            ))}
          </tr>
        </thead>
        <tbody>
          {b.plans.map((p) => (
            <tr key={p.id} className="border-b border-scribe-2">
              <td className="py-2.5 pr-4 text-ink">{p.name}</td>
              <td className="data py-2.5 pr-4 text-ink-2">{p.monthly_cents === undefined ? 'by contract' : cents(p.monthly_cents)}</td>
              <td className="data py-2.5 pr-4 text-ink-2">{some(p.events_included, 'by contract')}</td>
              <td className="py-2.5 pr-4 text-ink-2">{overageLine(p)}</td>
              <td className="py-2.5 pr-4 text-ink-2">{p.retention_days ? `${p.retention_days} days` : 'by contract'}</td>
              <td className="py-2.5 pr-4 text-ink-2">{some(p.seats, 'no limit')}</td>
              <td className="py-2.5 pr-4 text-ink-2">{some(p.projects, 'no limit')}</td>
              <td className="py-2.5 text-right text-ink-3">{action(p)}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  )
}

/** The months one payment can buy, as the daemon allows them. */
const MONTHS = [1, 3, 6, 12]

function Crypto({ b, busy, onPay }: {
  b: OrgBilling
  busy: boolean
  onPay: (plan: PlanId, months: number) => void
}) {
  const sold = b.plans.filter((p) => p.monthly_cents)
  const [id, setId] = useState(b.paid_until ? b.plan.id : sold[0]?.id)
  const [months, setMonths] = useState(1)
  const plan = sold.find((p) => p.id === id)
  if (!plan) return null
  const pay = (e: FormEvent) => {
    e.preventDefault()
    onPay(plan.id, months)
  }
  return (
    <form onSubmit={pay} className="mt-6">
      <h4 className="text-[0.9375rem] font-semibold text-ink">Pay with crypto</h4>
      <p className="mt-1.5 max-w-[62ch] text-[0.875rem] leading-relaxed text-ink-2">{cryptoLine(b, plan)}</p>
      <div className="mt-3 flex flex-wrap items-center gap-2">
        <select className="field" aria-label="Plan to pay for" value={plan.id} onChange={(e) => setId(e.target.value as PlanId)}>
          {sold.map((p) => (
            <option key={p.id} value={p.id}>{p.name}</option>
          ))}
        </select>
        <select className="field" aria-label="Time to pay for" value={months} onChange={(e) => setMonths(Number(e.target.value))}>
          {MONTHS.map((n) => (
            <option key={n} value={n}>{n * 30} days</option>
          ))}
        </select>
        <button type="submit" disabled={busy} className={btn}>
          Pay {cents((plan.monthly_cents ?? 0) * months)}
        </button>
      </div>
    </form>
  )
}

function Settings({ b, busy, onSave, onPortal }: {
  b: OrgBilling
  busy: boolean
  onSave: (body: { event_limit?: number; usage_mail?: boolean }) => Promise<void>
  onPortal: () => void
}) {
  const metered = b.plan.overage_cents_per_million !== undefined && !b.paid_until
  const [limit, setLimit] = useState(metered && b.event_limit ? String(b.event_limit) : '')
  const save = (e: FormEvent) => {
    e.preventDefault()
    void onSave({ event_limit: Number(limit || 0) })
  }
  return (
    <div className="mt-6 space-y-4">
      {metered && (
        <form onSubmit={save} className="flex flex-wrap items-end gap-2">
          <label>
            <span className="legend mb-1.5 block text-ink-3">Stop storing events after</span>
            <input
              value={limit}
              inputMode="numeric"
              onChange={(e) => setLimit(e.target.value.replace(/\D/g, ''))}
              placeholder="never"
              className="well px-3 py-2 text-[0.875rem] text-ink outline-none"
            />
          </label>
          <button type="submit" disabled={busy || Number(limit || 0) === (b.event_limit ?? 0)} className={btn}>
            Save
          </button>
          <p className="w-full max-w-[62ch] text-[0.875rem] leading-relaxed text-ink-2">
            A number of events in one period, so the bill cannot pass an amount you chose. Your agents are not affected
            when it is reached.
          </p>
        </form>
      )}
      <label className="flex items-center gap-2 text-[0.875rem] text-ink-2">
        <input type="checkbox" checked={b.usage_mail} disabled={busy} onChange={(e) => void onSave({ usage_mail: e.target.checked })} />
        Send owners mail about usage
      </label>
      {b.status && (
        <button type="button" disabled={busy} className={btn} onClick={onPortal}>
          Card, invoices and cancelling
        </button>
      )}
    </div>
  )
}
