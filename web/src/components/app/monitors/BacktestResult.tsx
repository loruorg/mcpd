/** What a monitor would have done over stored data: the count, then the line it judged. */

import type { Backtest, BacktestSeries, MonitorCompare } from '@/generated/types'
import { when } from '../screen-kit'
import { span } from './describe'

const W = 720
const H = 120
/** Series drawn. The ones with the most alerts come first. */
const SHOWN = 6

export default function BacktestResult({
  result,
  compare,
  threshold,
}: {
  result: Backtest
  compare: MonitorCompare
  threshold: number
}) {
  const judged = result.series.some((s) => s.readings.some((r) => r.value != null))
  const alerts = result.alerts === 1 ? '1 alert' : `${result.alerts} alerts`
  return (
    <div className="space-y-4">
      <p className="text-[0.875rem] text-ink">
        {judged
          ? `${result.alerts === 0 ? 'No alert' : alerts} between ${when(result.from)} and ${when(result.to)}.`
          : 'No window in this range held enough data to judge.'}{' '}
        <span className="text-ink-3">Checked every {span(result.step_seconds)}.</span>
      </p>
      {judged && result.series.slice(0, SHOWN).map((s) => (
        <Line key={s.key ?? ''} series={s} compare={compare} threshold={threshold} />
      ))}
      {result.series.length > SHOWN && (
        <p className="text-[0.8125rem] text-ink-3">{result.series.length - SHOWN} more with fewer alerts.</p>
      )}
    </div>
  )
}

function Line({ series, compare, threshold }: { series: BacktestSeries; compare: MonitorCompare; threshold: number }) {
  const values = series.readings.flatMap((r) => (r.value == null ? [] : [r.value]))
  if (values.length === 0) return null
  const top = Math.max(threshold, ...values)
  const low = Math.min(0, threshold, ...values)
  const y = (v: number) => H - ((v - low) / (top - low || 1)) * (H - 8) - 4
  const step = W / Math.max(1, series.readings.length - 1)
  // A gap where the window held too little, not a line through it.
  const paths: string[] = []
  let open = false
  series.readings.forEach((r, i) => {
    if (r.value == null) {
      open = false
      return
    }
    paths.push(`${open ? 'L' : 'M'}${(i * step).toFixed(1)} ${y(r.value).toFixed(1)}`)
    open = true
  })
  const label = `${series.key ? `${series.key}: ` : ''}${series.alerts} ${series.alerts === 1 ? 'alert' : 'alerts'}`
  return (
    <figure>
      <figcaption className="text-[0.8125rem] text-ink-2">{label}</figcaption>
      <svg viewBox={`0 0 ${W} ${H}`} className="mt-1 h-28 w-full" preserveAspectRatio="none" role="img" aria-label={label}>
        {series.readings.map((r, i) =>
          r.condition === 'tripped' ? (
            <rect
              key={r.at}
              x={Math.max(0, i * step - step / 2)}
              y={0}
              width={step}
              height={H}
              className="fill-oxide"
              opacity={0.14}
            />
          ) : null,
        )}
        <line x1={0} x2={W} y1={y(threshold)} y2={y(threshold)} className="stroke-oxide" vectorEffect="non-scaling-stroke" />
        <path d={paths.join('')} className="fill-none stroke-ink-2" strokeWidth={1.5} vectorEffect="non-scaling-stroke" />
      </svg>
      <p className="data text-[0.75rem] text-ink-3">
        alerts {compare} {threshold}; highest {Number(Math.max(...values).toPrecision(4))}, lowest{' '}
        {Number(Math.min(...values).toPrecision(4))}
      </p>
    </figure>
  )
}
