/** The dashboard calls, and the queries a widget becomes. */

import type { AnalyticsQuery, Dashboard, DeleteResult, Measure, PutDashboardRequest, Widget } from '@/generated/types'
import { duration, money, request } from '@/lib/api'
import type { ClientOptions } from '@/lib/api'

const at = (project: string, id = '') =>
  `/v1/api/dashboards${id && `/${encodeURIComponent(id)}`}?${new URLSearchParams({ project })}`

export const dashboards = {
  list: (project: string, o?: ClientOptions) => request<Dashboard[]>(at(project), o),
  create: (project: string, body: PutDashboardRequest, o?: ClientOptions) =>
    request<Dashboard>(at(project), o, body),
  update: (project: string, id: string, body: PutDashboardRequest, o?: ClientOptions) =>
    request<Dashboard>(at(project, id), o, body, 'PUT'),
  remove: (project: string, id: string, o?: ClientOptions) =>
    request<DeleteResult>(at(project, id), o, undefined, 'DELETE'),
}

/** The query one widget asks, over the dashboard's project and window. */
export function queryOf(w: Widget, project: string, window: string): AnalyticsQuery {
  return {
    project,
    from: window,
    source: w.source,
    measures: w.measures,
    filter: w.filter,
    group_by: w.group_by,
    bucket: w.kind === 'series' ? (w.bucket ?? 'auto') : undefined,
    compare_previous: w.compare_previous,
    order: w.order,
    limit: w.limit ?? 10,
  }
}

/** What the daemon calls a measure when it is given no label. */
export const labelOf = (m: Measure) => m.label || (m.field ? `${m.agg}_${m.field}` : m.agg)

const COUNTS: string[] = ['count', 'count_distinct']

/** How a measure's figures read: a share in percent, a time in its unit, money as money. */
export function formatOf(m: Measure): (v: number) => string {
  if (m.agg === 'share') return (v) => `${(v * 100).toFixed(v > 0 && v < 0.01 ? 2 : 1)}%`
  if (COUNTS.includes(m.agg)) return (v) => Math.round(v).toLocaleString()
  if (m.field?.endsWith('_ms')) return (v) => duration(v * 1e6)
  if (m.field === 'cost') return (v) => money(v)
  return (v) => (Number.isInteger(v) ? v.toLocaleString() : v.toLocaleString(undefined, { maximumSignificantDigits: 4 }))
}

/** Whether a bucket with nothing in it is a zero, rather than no reading. */
export const isTotal = (m: Measure) => COUNTS.includes(m.agg) || m.agg === 'sum'

export const WINDOWS: [string, string][] = [
  ['-1h', 'last hour'],
  ['-6h', 'last 6 hours'],
  ['-24h', 'last 24 hours'],
  ['-7d', 'last 7 days'],
  ['-30d', 'last 30 days'],
  ['-90d', 'last 90 days'],
]

/** What a new dashboard starts with: the questions every agent gets asked. */
export const STARTER: Widget[] = [
  { title: 'Runs', kind: 'number', source: 'traces', measures: [{ agg: 'count' }], compare_previous: true },
  {
    title: 'Runs that failed',
    kind: 'number',
    source: 'traces',
    measures: [{ agg: 'share', label: 'failed', filter: { field: 'outcome', op: 'eq', value: 'failed' } }],
    compare_previous: true,
  },
  {
    title: 'Runs over time, by outcome',
    kind: 'series',
    source: 'traces',
    measures: [{ agg: 'count' }],
    group_by: ['outcome'],
    wide: true,
  },
  {
    title: 'Run duration, 95th percentile',
    kind: 'series',
    source: 'traces',
    measures: [{ agg: 'p95', field: 'duration_ms' }],
    compare_previous: true,
  },
  {
    title: 'Spend by model',
    kind: 'breakdown',
    source: 'spans',
    measures: [{ agg: 'sum', field: 'cost' }],
    group_by: ['model'],
    filter: { field: 'model', op: 'exists', value: true },
  },
  {
    title: 'Tools',
    kind: 'table',
    source: 'spans',
    measures: [
      { agg: 'count', label: 'calls' },
      { agg: 'share', label: 'failed', filter: { field: 'outcome', op: 'eq', value: 'failed' } },
      { agg: 'p95', field: 'duration_ms', label: 'p95' },
    ],
    group_by: ['entity_name'],
    filter: { field: 'kind', op: 'in', value: ['tool_call', 'mcp_tool_call'] },
    wide: true,
  },
]
