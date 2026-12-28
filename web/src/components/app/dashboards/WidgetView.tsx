/** One widget: its question asked of the daemon, and the answer drawn. */

import { useEffect, useState } from 'react'
import type { AnalyticsResult, Widget } from '@/generated/types'
import { before, groupName, queryAnalytics, trend, value } from '@/lib/analytics'
import { DataTable, RankedBars, TimeChart } from '../charts'
import { message } from '../screen-kit'
import { formatOf, isTotal, labelOf, queryOf } from './api'

export interface Reading {
  endpoint: string
  project: string
  window: string
  /** Changes when the figures should be read again. */
  nonce: number
}

export function WidgetView({ widget, reading }: { widget: Widget; reading: Reading }) {
  const { endpoint, project, window, nonce } = reading
  const [answer, setAnswer] = useState<AnalyticsResult | null>(null)
  const [error, setError] = useState<string | null>(null)
  const asked = JSON.stringify(queryOf(widget, project, window))

  useEffect(() => {
    const ac = new AbortController()
    queryAnalytics(JSON.parse(asked), { endpoint, signal: ac.signal })
      .then((r) => {
        setAnswer(r)
        setError(null)
      })
      .catch((e) => {
        if ((e as Error).name !== 'AbortError') setError(message(e))
      })
    return () => ac.abort()
  }, [asked, endpoint, nonce])

  if (error) return <p className="text-[0.8125rem] leading-relaxed text-oxide">{error}</p>
  if (!answer) return <p className="text-[0.8125rem] text-ink-3">Reading</p>
  return <Drawn widget={widget} answer={answer} />
}

function Drawn({ widget, answer }: { widget: Widget; answer: AnalyticsResult }) {
  const [first] = widget.measures
  const label = labelOf(first)
  const show = formatOf(first)
  const text = (v: number | null, f = show) => (v == null ? 'none' : f(v))

  if (widget.kind === 'number') {
    const row = answer.groups[0]
    const now = value(row, label)
    const was = before(row, label)
    return (
      <p className="flex flex-wrap items-baseline gap-x-3">
        <span className="data text-[2rem] leading-tight text-ink">{text(now)}</span>
        {widget.compare_previous && (
          <span className="text-[0.8125rem] text-ink-3">{text(was)} in the window before</span>
        )}
      </p>
    )
  }
  if (!answer.groups.length) return <p className="text-[0.8125rem] text-ink-3">Nothing in this window.</p>
  const more = answer.truncated && (
    <p className="mt-2 text-[0.75rem] text-ink-3">The first {answer.groups.length} groups.</p>
  )
  if (widget.kind === 'series') {
    const lines = trend(answer, label, isTotal(first) ? 0 : null)
    return (
      <>
        <TimeChart
          series={lines.series}
          at={lines.at}
          bucketSeconds={answer.bucket_seconds ?? 0}
          format={show}
          max={first.agg === 'share' ? 1 : undefined}
          label={widget.title}
        />
        {more}
      </>
    )
  }
  if (widget.kind === 'breakdown') {
    return (
      <>
        <RankedBars
          rows={answer.groups.map((g) => ({ id: groupName(g), label: groupName(g), value: value(g, label) }))}
          format={show}
        />
        {more}
      </>
    )
  }
  return (
    <div className="scroll-x overflow-x-auto">
      <DataTable
        head={[(widget.group_by ?? []).join(', '), ...widget.measures.map(labelOf)]}
        rows={answer.groups.map((g) => [
          groupName(g),
          ...widget.measures.map((m) => {
            const v = value(g, labelOf(m))
            return v == null ? '' : formatOf(m)(v)
          }),
        ])}
      />
      {more}
    </div>
  )
}
