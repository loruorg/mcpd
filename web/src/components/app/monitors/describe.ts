/** How a monitor reads in words, in the list and in the form. */

import type { DestinationChannel, Monitor, MonitorCondition, MonitorGroupBy, MonitorWatch, QuerySource } from '@/generated/types'

export const TONE: Record<MonitorCondition, string> = {
  nominal: 'text-ink-2',
  tripped: 'text-oxide',
  acknowledged: 'text-ink',
  insufficient: 'text-ink-3',
}

export const CONDITION: Record<MonitorCondition, string> = {
  nominal: 'fine',
  tripped: 'alerting',
  acknowledged: 'acknowledged',
  insufficient: 'not enough data',
}

export const WATCH: Record<MonitorWatch, { label: string; unit: string; hint: string }> = {
  error_rate: { label: 'Share of runs that failed', unit: '', hint: 'From 0 to 1. 0.05 is 5%.' },
  latency_p95: { label: 'Run duration, 95th percentile', unit: 'ms', hint: 'In milliseconds.' },
  cost: { label: 'Total cost', unit: 'USD', hint: 'In USD, over the window.' },
  trace_count: { label: 'Number of runs', unit: '', hint: 'Use “falls below” to hear about a silent agent.' },
  score_mean: { label: 'Mean of a scorer', unit: '', hint: 'On the scorer’s own scale.' },
  metric: { label: 'A stored metric', unit: '', hint: 'In the metric’s own unit.' },
  measure: { label: 'Any other number', unit: '', hint: 'In the field’s own unit. A share is from 0 to 1.' },
  step_count_divergence: {
    label: 'Workflow runs of an unusual length',
    unit: 'runs',
    hint: 'How many such runs a window may hold.',
  },
  run_repetition: {
    label: 'Workflow runs that repeat a step',
    unit: '',
    hint: 'Mean attempts at the busiest step. 1 means no step ran twice.',
  },
}

export const SOURCE: Record<QuerySource, string> = {
  traces: 'runs',
  spans: 'steps',
  scores: 'scores',
  feedback: 'feedback',
  metrics: 'metric points',
}

export const GROUP: Record<MonitorGroupBy, string> = { agent: 'agent', tool: 'tool', model: 'model' }

/** The watches that read durable runs, which take neither a filter nor a group. */
export const readsRuns = (w: MonitorWatch) => w === 'step_count_divergence' || w === 'run_repetition'

export const DESTINATION: Record<DestinationChannel, string> = {
  webhook: 'Webhook',
  slack: 'Slack',
  pagerduty: 'PagerDuty',
  email: 'Email',
}

export function span(seconds: number): string {
  for (const [size, unit] of [
    [86_400, 'day'],
    [3_600, 'hour'],
    [60, 'minute'],
  ] as const) {
    if (seconds >= size && seconds % size === 0) {
      const n = seconds / size
      return n === 1 ? `1 ${unit}` : `${n} ${unit}s`
    }
  }
  return `${seconds} seconds`
}

/** The number a `measure` watch reads, in words. */
function measured(m: Monitor): string {
  const of = SOURCE[m.query_source ?? 'traces']
  const { agg, field, label } = m.measure ?? { agg: 'count' as const }
  return label || (field ? `${agg} of ${field}, ${of}` : `${agg} of ${of}`)
}

/** A monitor's condition as one sentence. */
export function sentence(m: Monitor): string {
  const what =
    m.watch === 'score_mean'
      ? `Mean of ${m.scorer_id}`
      : m.watch === 'metric'
        ? `${m.aggregation ?? 'mean'} of ${m.metric}`
        : m.watch === 'measure'
          ? measured(m)
          : WATCH[m.watch].label
  const unit = WATCH[m.watch].unit
  const recovers = m.recovery_threshold == null ? '' : `, until ${m.recovery_threshold}`
  return `${what}${m.group_by ? ` for each ${GROUP[m.group_by]}` : ''} ${m.compare} ${m.threshold}${unit ? ` ${unit}` : ''}${recovers}, over ${span(m.window_seconds)}`
}
