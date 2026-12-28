/**
 * `POST /v1/api/analytics/query`, and its answer in the shape a chart takes.
 */

import type { AnalyticsQuery, AnalyticsResult, AnalyticsRow } from '@/generated/types'
import { request } from '@/lib/api'
import type { ClientOptions } from '@/lib/api'
import { slots } from '@/components/app/charts'
import type { Series } from '@/components/app/charts'

export const queryAnalytics = (q: AnalyticsQuery, o?: ClientOptions) =>
  request<AnalyticsResult>('/v1/api/analytics/query', o, q)

/** One measure of a row, or null where there was nothing to measure. */
export function value(row: AnalyticsRow | undefined, label: string): number | null {
  const v = (row?.values as Record<string, number | null> | undefined)?.[label]
  return v ?? null
}

/** The same measure one window earlier. */
export function before(row: AnalyticsRow | undefined, label: string): number | null {
  const v = (row?.previous as Record<string, number | null> | undefined)?.[label]
  return v ?? null
}

/** A group's name: its values joined, with "(none)" for a missing one. */
export function groupName(row: AnalyticsRow): string {
  const g = row.group as Record<string, string | null> | undefined
  return g ? Object.values(g).map((v) => v ?? '(none)').join(', ') : 'all'
}

export interface Trend {
  at: number[]
  series: Series[]
}

/**
 * One line per group, in the order the daemon ranked them.
 *
 * The daemon leaves out a bucket nothing fell in. For a count that is a zero,
 * and `empty` says so. For a mean it is no reading, and the line has a gap.
 */
export function trend(r: AnalyticsResult, label: string, empty: number | null): Trend {
  const width = r.bucket_seconds ?? 0
  if (!width || !r.series) return { at: [], series: [] }
  const at = slots(r.from, r.to, width)
  const place = new Map(at.map((t, i) => [t, i]))
  const by = new Map(
    r.groups.map((g) => [groupName(g), { id: groupName(g), values: at.map(() => empty), previous: at.map(() => empty) }]),
  )
  let compared = false
  for (const p of r.series) {
    const line = by.get(groupName(p))
    const i = place.get(new Date(p.timestamp!).getTime())
    if (!line || i === undefined) continue
    line.values[i] = value(p, label) ?? empty
    if (p.previous) {
      compared = true
      line.previous[i] = before(p, label) ?? empty
    }
  }
  return { at, series: [...by.values()].map((s) => (compared ? s : { id: s.id, values: s.values })) }
}
