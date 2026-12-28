/**
 * The charts the evaluation, metric and dashboard screens draw.
 *
 * One time chart and one ranked list. Both are computed from the rows they
 * show, both carry their values in a table a reader can open, and a figure that
 * is not in the data is not drawn: a bucket nothing fell in is a gap in the
 * line, except where the measure is a count and the honest reading is zero.
 */

import { useEffect, useMemo, useRef, useState } from 'react'
import type { KeyboardEvent, PointerEvent, ReactNode } from 'react'

/** The series tones, in fixed order. A fifth series is not given a fifth hue. */
export const TONES = ['var(--chart-1)', 'var(--chart-2)', 'var(--chart-3)', 'var(--chart-4)']

export interface Series {
  id: string
  /** One value per slot. Null where nothing was measured. */
  values: (number | null)[]
  /** The same slots one window earlier. */
  previous?: (number | null)[]
}

/** The starts of every bucket in a window, as the daemon cuts it: from the epoch. */
export function slots(from: string, to: string, bucketSeconds: number): number[] {
  const width = bucketSeconds * 1000
  const out: number[] = []
  const end = new Date(to).getTime()
  for (let t = Math.floor(new Date(from).getTime() / width) * width; t < end && out.length < 2000; t += width) {
    out.push(t)
  }
  return out
}

/** A bucket's start as a reader names it: the hour inside a day, the day past one. */
export function slotLabel(t: number, bucketSeconds: number): string {
  const d = new Date(t)
  return bucketSeconds >= 86_400
    ? d.toLocaleDateString(undefined, { day: 'numeric', month: 'short' })
    : d.toLocaleString(undefined, {
        day: 'numeric',
        month: 'short',
        hour: '2-digit',
        minute: '2-digit',
        hour12: false,
      })
}

/** The top of the scale: the next number at or over `v` that reads as round. */
function roundUp(v: number): number {
  if (!(v > 0)) return 1
  const unit = 10 ** Math.floor(Math.log10(v))
  return ([1, 2, 2.5, 5, 10].find((m) => m * unit >= v * 0.999) ?? 10) * unit
}

function useWidth() {
  const ref = useRef<HTMLDivElement>(null)
  const [width, setWidth] = useState(0)
  useEffect(() => {
    if (!ref.current) return
    const seen = new ResizeObserver(([e]) => setWidth(e.contentRect.width))
    seen.observe(ref.current)
    return () => seen.disconnect()
  }, [])
  return [ref, width] as const
}

/** An SVG path through the values, lifted wherever one is missing. */
function path(values: (number | null)[], x: (i: number) => number, y: (v: number) => number): string {
  let d = ''
  let drawing = false
  values.forEach((v, i) => {
    if (v == null) {
      drawing = false
      return
    }
    d += `${drawing ? 'L' : 'M'}${x(i).toFixed(1)} ${y(v).toFixed(1)}`
    drawing = true
  })
  return d
}

/**
 * Values over time, one line per series.
 *
 * Hover or arrow keys move one crosshair that reads every series at that time.
 * The earlier window is a thinner line in the axis tone, for one series only:
 * two of them over two others is four lines nobody can tell apart.
 */
export function TimeChart({
  series,
  at,
  bucketSeconds,
  format,
  max,
  height = 160,
  label,
}: {
  series: Series[]
  at: number[]
  bucketSeconds: number
  format: (v: number) => string
  /** The top of the scale where the measure has one, such as 1 for a share. */
  max?: number
  height?: number
  /** What the chart shows, for a reader who cannot see it. */
  label: string
}) {
  const [box, width] = useWidth()
  const [on, setOn] = useState<number | null>(null)
  const drawn = series.slice(0, TONES.length)
  const compared = drawn.length === 1 ? drawn[0].previous : undefined

  const all = [...drawn.flatMap((s) => s.values), ...(compared ?? [])].filter((v): v is number => v != null)
  const low = Math.min(0, ...all)
  const top = max ?? roundUp(Math.max(0, ...all))
  const pad = 6
  const inner = Math.max(0, width - pad * 2)
  const x = (i: number) => pad + (at.length > 1 ? (i / (at.length - 1)) * inner : inner / 2)
  const y = (v: number) => pad + (1 - (v - low) / (top - low || 1)) * (height - pad * 2)

  const move = (e: PointerEvent) => {
    const left = e.currentTarget.getBoundingClientRect().left
    const i = Math.round(((e.clientX - left - pad) / (inner || 1)) * (at.length - 1))
    setOn(Math.max(0, Math.min(at.length - 1, i)))
  }
  const key = (e: KeyboardEvent) => {
    const step = { ArrowLeft: -1, ArrowRight: 1 }[e.key]
    if (!step) return
    e.preventDefault()
    setOn((i) => Math.max(0, Math.min(at.length - 1, (i ?? (step > 0 ? -1 : at.length)) + step)))
  }

  if (!all.length) return <p className="text-[0.875rem] text-ink-3">Nothing to plot in this window.</p>

  return (
    <div>
      <div className="flex justify-between">
        <span className="data text-[0.6875rem] text-ink-3">{format(top)}</span>
        {drawn.length > 1 && <Legend names={drawn.map((s) => s.id)} />}
      </div>
      <div
        ref={box}
        className="relative mt-1 touch-pan-y outline-offset-2"
        style={{ height }}
        tabIndex={0}
        role="img"
        aria-label={label}
        onPointerMove={move}
        onPointerLeave={() => setOn(null)}
        onKeyDown={key}
        onBlur={() => setOn(null)}
      >
        {width > 0 && (
          <svg width={width} height={height} aria-hidden="true" className="block">
            {[top, (top + low) / 2, low].map((v) => (
              <line key={v} x1={0} x2={width} y1={y(v)} y2={y(v)} stroke="var(--color-scribe-2)" />
            ))}
            {on != null && <line x1={x(on)} x2={x(on)} y1={0} y2={height} stroke="var(--color-ink-4)" />}
            {compared && (
              <path d={path(compared, x, y)} fill="none" stroke="var(--color-ink-4)" strokeWidth={1.5} strokeLinejoin="round" />
            )}
            {drawn.map((s, n) => (
              <g key={s.id}>
                <path d={path(s.values, x, y)} fill="none" stroke={TONES[n]} strokeWidth={2} strokeLinejoin="round" strokeLinecap="round" />
                {/* A value with a gap on both sides has no line to be on. */}
                {s.values.map((v, i) =>
                  v != null && (i === on || (s.values[i - 1] == null && s.values[i + 1] == null)) ? (
                    <circle key={i} cx={x(i)} cy={y(v)} r={4} fill={TONES[n]} stroke="var(--color-chart)" strokeWidth={2} />
                  ) : null,
                )}
              </g>
            ))}
          </svg>
        )}
        {on != null && (
          <div
            role="status"
            className="panel-raised pointer-events-none absolute top-0 z-10 px-2.5 py-2"
            style={{
              boxShadow: 'var(--shadow-float)',
              ...(x(on) > width / 2 ? { right: width - x(on) + 8 } : { left: x(on) + 8 }),
            }}
          >
            <p className="data text-[0.6875rem] whitespace-nowrap text-ink-3">{slotLabel(at[on], bucketSeconds)}</p>
            {drawn.map((s, n) => (
              <p key={s.id} className="mt-1 flex items-center gap-2 text-[0.75rem] whitespace-nowrap">
                <span className="inline-block h-[2px] w-3" style={{ background: TONES[n] }} />
                <span className="data text-ink">{s.values[on] == null ? 'none' : format(s.values[on]!)}</span>
                {drawn.length > 1 && <span className="max-w-[14rem] truncate text-ink-3">{s.id}</span>}
              </p>
            ))}
            {compared && (
              <p className="mt-1 flex items-center gap-2 text-[0.75rem] whitespace-nowrap text-ink-3">
                <span className="inline-block h-[2px] w-3 bg-ink-4" />
                <span className="data">{compared[on] == null ? 'none' : format(compared[on]!)}</span> the window before
              </p>
            )}
          </div>
        )}
      </div>
      <div className="mt-1 flex justify-between">
        <span className="data text-[0.6875rem] text-ink-3">{slotLabel(at[0], bucketSeconds)}</span>
        <span className="data text-[0.6875rem] text-ink-3">{slotLabel(at[at.length - 1], bucketSeconds)}</span>
      </div>
      <AsTable
        head={['Time', ...series.map((s) => s.id)]}
        rows={at.map((t, i) => [
          slotLabel(t, bucketSeconds),
          ...series.map((s) => (s.values[i] == null ? '' : format(s.values[i]!))),
        ])}
        note={
          series.length > drawn.length
            ? `The chart draws the first ${drawn.length} of ${series.length}. The table has them all.`
            : undefined
        }
      />
    </div>
  )
}

function Legend({ names }: { names: string[] }) {
  return (
    <ul className="flex flex-wrap justify-end gap-x-4 gap-y-1">
      {names.map((n, i) => (
        <li key={n} className="flex items-center gap-1.5 text-[0.75rem] text-ink-2">
          <span className="inline-block h-[2px] w-3 shrink-0" style={{ background: TONES[i] }} />
          <span className="max-w-[12rem] truncate" title={n}>
            {n}
          </span>
        </li>
      ))}
    </ul>
  )
}

/** The values behind a chart, closed until asked for. */
function AsTable({ head, rows, note }: { head: string[]; rows: string[][]; note?: string }) {
  const filled = useMemo(() => rows.filter((r) => r.slice(1).some(Boolean)), [rows])
  return (
    <details className="mt-2">
      <summary className="cursor-pointer text-[0.75rem] text-ink-3 hover:text-ink">Values</summary>
      {note && <p className="mt-2 text-[0.75rem] text-ink-3">{note}</p>}
      <div className="scroll-x mt-2 max-h-[16rem] overflow-auto">
        <DataTable head={head} rows={filled} />
      </div>
    </details>
  )
}

/** A plain table of figures. The first column names the row. */
export function DataTable({ head, rows }: { head: string[]; rows: ReactNode[][] }) {
  return (
    <table className="w-full text-left text-[0.8125rem]">
      <thead className="legend text-ink-3">
        <tr>
          {head.map((h, i) => (
            <th key={i} className={`px-2 py-1.5 ${i ? 'text-right' : ''}`}>
              {h}
            </th>
          ))}
        </tr>
      </thead>
      <tbody>
        {rows.map((r, i) => (
          <tr key={i} className="border-t border-scribe-2">
            {r.map((c, j) => (
              <td key={j} className={`data px-2 py-1.5 ${j ? 'text-right whitespace-nowrap' : 'max-w-[20rem] truncate'}`}>
                {c}
              </td>
            ))}
          </tr>
        ))}
      </tbody>
    </table>
  )
}

/** Groups ranked by one number, each with a bar against the largest. */
export function RankedBars({
  rows,
  format,
}: {
  rows: { id: string; label: string; value: number | null; note?: string }[]
  format: (v: number) => string
}) {
  const max = Math.max(...rows.map((r) => r.value ?? 0), 0) || 1
  return (
    <ul className="space-y-1.5">
      {rows.map((r) => (
        <li
          key={r.id}
          className="grid grid-cols-[minmax(6rem,14rem)_1fr_auto] items-center gap-3"
          title={r.note ? `${r.label}: ${r.note}` : r.label}
        >
          <span className="truncate text-[0.8125rem] text-ink-2">{r.label}</span>
          <span className="h-3">
            <span
              className="block h-3 rounded-r-[4px]"
              style={{ width: `${(Math.max(0, r.value ?? 0) / max) * 100}%`, background: TONES[0] }}
            />
          </span>
          <span className="data text-right text-[0.8125rem] text-ink">{r.value == null ? '' : format(r.value)}</span>
        </li>
      ))}
    </ul>
  )
}
