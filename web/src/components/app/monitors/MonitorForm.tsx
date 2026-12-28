/** Create or change a monitor, and try it on stored data before it is saved. */

import { useEffect, useState } from 'react'
import type {
  AggregateFn,
  Backtest,
  Destination,
  Monitor,
  MonitorCompare,
  MonitorGroupBy,
  MonitorWatch,
  PutMonitorRequest,
  QuerySource,
  ScorerInfo,
} from '@/generated/types'
import { Action, Area, Field, useAction } from '../datasets/form'
import { more } from '../screen-kit'
import { alerts } from './api'
import BacktestResult from './BacktestResult'
import { readsRuns, SOURCE, WATCH } from './describe'
import { DestinationChoice } from './Destinations'

const WINDOWS = [300, 900, 3_600, 21_600, 86_400, 604_800]
const AGGREGATIONS = ['mean', 'sum', 'count', 'min', 'max', 'p50', 'p90', 'p95', 'p99']
const FUNCTIONS: AggregateFn[] = [
  'count',
  'count_distinct',
  'sum',
  'mean',
  'min',
  'max',
  'p50',
  'p90',
  'p95',
  'p99',
  'share',
]
const RANGES = [
  { label: 'the last day', hours: 24 },
  { label: 'the last 7 days', hours: 168 },
  { label: 'the last 30 days', hours: 720 },
]

const number = (v: string) => (v.trim() === '' ? undefined : Number(v))
const json = (v: unknown) => (v ? JSON.stringify(v, null, 2) : '')
const text = (v: number | null | undefined) => (v == null ? '' : String(v))

/** Read a filter out of its field. Empty is none. */
function parsedFilter(raw: string, what: string): unknown {
  if (!raw.trim()) return undefined
  try {
    return JSON.parse(raw)
  } catch {
    throw new Error(`${what} is not valid JSON. Write an object such as {"field": "environment", "value": "production"}.`)
  }
}

export default function MonitorForm({
  endpoint,
  project,
  base,
  draft,
  destinations,
  onSaved,
  onCancel,
}: {
  endpoint: string
  project: string
  base: Monitor | null
  /** What a new monitor starts from, such as the number another screen shows. */
  draft?: Partial<Monitor>
  destinations: Destination[]
  onSaved: () => void
  onCancel: () => void
}) {
  const from = base ?? draft
  const [name, setName] = useState(from?.name ?? '')
  const [watch, setWatch] = useState<MonitorWatch>(from?.watch ?? 'error_rate')
  const [scorer, setScorer] = useState(from?.scorer_id ?? '')
  const [metric, setMetric] = useState(from?.metric ?? '')
  const [aggregation, setAggregation] = useState(from?.aggregation ?? 'mean')
  const [source, setSource] = useState<QuerySource>(from?.query_source ?? 'traces')
  const [agg, setAgg] = useState<AggregateFn>(from?.measure?.agg ?? 'count')
  const [field, setField] = useState(from?.measure?.field ?? '')
  const [only, setOnly] = useState(json(from?.measure?.filter))
  const [compare, setCompare] = useState<MonitorCompare>(from?.compare ?? 'above')
  const [threshold, setThreshold] = useState(text(from?.threshold))
  const [recovery, setRecovery] = useState(text(from?.recovery_threshold))
  const [windowSeconds, setWindowSeconds] = useState(from?.window_seconds ?? 900)
  const [minSamples, setMinSamples] = useState(text(from?.min_samples ?? 20))
  const [zBound, setZBound] = useState(text(from?.z_bound ?? 3.5))
  const [groupBy, setGroupBy] = useState<MonitorGroupBy | ''>(from?.group_by ?? '')
  const [filter, setFilter] = useState(json(from?.filter))
  const [chosen, setChosen] = useState<string[]>(from?.destinations ?? [])
  const [enabled, setEnabled] = useState(from?.enabled ?? true)
  const [scorers, setScorers] = useState<ScorerInfo[]>([])
  const [metrics, setMetrics] = useState<string[]>([])
  const [range, setRange] = useState(24)
  const [tried, setTried] = useState<Backtest | null>(null)
  const { busy, run, failure } = useAction()

  useEffect(() => {
    const ac = new AbortController()
    const o = { endpoint, signal: ac.signal }
    // Suggestions only. A name can be typed whether or not these can be read.
    more.scorers(o, project).then(setScorers).catch(() => {})
    more
      .metricNames(project, o)
      .then((r) => setMetrics(r.values.map((v) => v.value)))
      .catch(() => {})
    return () => ac.abort()
  }, [endpoint, project])

  const ofRuns = readsRuns(watch)
  const takesField = agg !== 'count' && agg !== 'share'
  // Any other number is limited by the monitor's filter. One that came with a
  // filter of its own keeps it.
  const takesOnly = agg === 'share' || from?.measure?.filter != null
  // Only a step or a metric point has one agent, tool or model.
  const groups =
    watch === 'measure' ? source === 'spans' || source === 'metrics' : !ofRuns && watch !== 'score_mean'
  const body = (): PutMonitorRequest => {
    const limit = number(threshold)
    if (limit === undefined || Number.isNaN(limit)) throw new Error('Give the threshold as a number.')
    return {
      name,
      watch,
      scorer_id: watch === 'score_mean' ? scorer : undefined,
      metric: watch === 'metric' ? metric : undefined,
      aggregation: watch === 'metric' ? aggregation : undefined,
      query_source: watch === 'measure' ? source : undefined,
      measure:
        watch === 'measure'
          ? {
              agg,
              field: takesField ? field : undefined,
              label: agg === from?.measure?.agg && field === (from?.measure?.field ?? '') ? from.measure.label : undefined,
              filter: takesOnly ? parsedFilter(only, 'The filter of the number') : undefined,
            }
          : undefined,
      compare,
      threshold: limit,
      recovery_threshold: number(recovery),
      window_seconds: windowSeconds,
      min_samples: number(minSamples),
      z_bound: watch === 'step_count_divergence' ? number(zBound) : undefined,
      filter: ofRuns ? undefined : parsedFilter(filter, 'The filter'),
      group_by: groups ? groupBy || undefined : undefined,
      destinations: chosen,
      enabled,
      version: base?.version ?? undefined,
    }
  }

  const save = () =>
    run(async () => {
      const b = body()
      if (base) await alerts.updateMonitor(project, base.id, b, { endpoint })
      else await alerts.createMonitor(project, b, { endpoint })
      onSaved()
    })
  const tryIt = () =>
    run(async () => {
      setTried(null)
      const from = new Date(Date.now() - range * 3_600_000).toISOString()
      setTried(await alerts.backtest(project, { ...body(), name: name || 'Untitled' }, from, { endpoint }))
    })

  const windows = WINDOWS.includes(windowSeconds) ? WINDOWS : [...WINDOWS, windowSeconds].sort((a, b) => a - b)

  return (
    <form
      className="panel space-y-5 p-4"
      onSubmit={(e) => {
        e.preventDefault()
        save()
      }}
    >
      <div className="grid gap-4 sm:grid-cols-2">
        <Field label="Name">
          <input
            className="field w-full"
            value={name}
            onChange={(e) => setName(e.target.value)}
            placeholder="Checkout errors"
            required
          />
        </Field>
        <Field label="Watch">
          <select className="field w-full" value={watch} onChange={(e) => setWatch(e.target.value as MonitorWatch)}>
            {Object.entries(WATCH).map(([id, w]) => (
              <option key={id} value={id}>
                {w.label}
              </option>
            ))}
          </select>
        </Field>
        {watch === 'score_mean' && (
          <Field label="Scorer">
            <input
              className="field data w-full"
              list="monitor-scorers"
              value={scorer}
              onChange={(e) => setScorer(e.target.value)}
              placeholder="answer_relevancy"
            />
            <datalist id="monitor-scorers">
              {scorers.map((s) => (
                <option key={s.id} value={s.id} />
              ))}
            </datalist>
          </Field>
        )}
        {watch === 'metric' && (
          <>
            <Field label="Metric">
              <input
                className="field data w-full"
                list="monitor-metrics"
                value={metric}
                onChange={(e) => setMetric(e.target.value)}
                placeholder="mcpd.model.time_to_first_token"
              />
              <datalist id="monitor-metrics">
                {metrics.map((m) => (
                  <option key={m} value={m} />
                ))}
              </datalist>
            </Field>
            <Field label="Reduced to">
              <select className="field w-full" value={aggregation} onChange={(e) => setAggregation(e.target.value)}>
                {AGGREGATIONS.map((a) => (
                  <option key={a}>{a}</option>
                ))}
              </select>
            </Field>
          </>
        )}
        {watch === 'measure' && (
          <>
            <Field label="Of">
              <select className="field w-full" value={source} onChange={(e) => setSource(e.target.value as QuerySource)}>
                {Object.entries(SOURCE).map(([id, label]) => (
                  <option key={id} value={id}>
                    {label}
                  </option>
                ))}
              </select>
            </Field>
            <Field label="Reduced to">
              <select className="field w-full" value={agg} onChange={(e) => setAgg(e.target.value as AggregateFn)}>
                {FUNCTIONS.map((f) => (
                  <option key={f} value={f}>
                    {f.replace('_', ' ')}
                  </option>
                ))}
              </select>
            </Field>
            {takesField && (
              <Field label="Field">
                <input
                  className="field data w-full"
                  value={field}
                  onChange={(e) => setField(e.target.value)}
                  placeholder="duration_ms"
                  required
                />
              </Field>
            )}
          </>
        )}
      </div>
      {watch === 'measure' && takesOnly && (
        <Area
          label={agg === 'share' ? 'The share that matches' : 'Count only'}
          hint={agg === 'share' ? 'JSON. The number is how much of the rest this matches.' : 'Optional JSON.'}
          value={only}
          onChange={setOnly}
          placeholder={'{"field": "status", "value": "error"}'}
        />
      )}

      <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
        <Field label="Alert when it">
          <select className="field w-full" value={compare} onChange={(e) => setCompare(e.target.value as MonitorCompare)}>
            <option value="above">rises above</option>
            <option value="below">falls below</option>
          </select>
        </Field>
        <Field label="Threshold" hint={WATCH[watch].hint}>
          <input
            className="field data w-full"
            inputMode="decimal"
            value={threshold}
            onChange={(e) => setThreshold(e.target.value)}
            required
          />
        </Field>
        <Field label="Recovered at" hint="Empty means the threshold.">
          <input
            className="field data w-full"
            inputMode="decimal"
            value={recovery}
            onChange={(e) => setRecovery(e.target.value)}
          />
        </Field>
        <Field label="Over the last">
          <select
            className="field w-full"
            value={windowSeconds}
            onChange={(e) => setWindowSeconds(Number(e.target.value))}
          >
            {windows.map((w) => (
              <option key={w} value={w}>
                {w >= 86_400 ? `${w / 86_400} days` : w >= 3_600 ? `${w / 3_600} hours` : `${Math.round(w / 60)} minutes`}
              </option>
            ))}
          </select>
        </Field>
        <Field
          label={watch === 'measure' ? `Least ${SOURCE[source]}` : watch === 'metric' ? 'Least points' : 'Least runs'}
          hint="With fewer in the window it does not judge."
        >
          <input
            className="field data w-full"
            inputMode="numeric"
            value={minSamples}
            onChange={(e) => setMinSamples(e.target.value)}
          />
        </Field>
        {watch === 'step_count_divergence' && (
          <Field label="Unusual past" hint="Modified z-score. 3.5 is the usual value.">
            <input
              className="field data w-full"
              inputMode="decimal"
              value={zBound}
              onChange={(e) => setZBound(e.target.value)}
            />
          </Field>
        )}
        {groups && (
          <Field label="One alert for" hint={groupBy && watch !== 'measure' && watch !== 'metric' ? 'Counts steps rather than runs. At most 50 are judged.' : undefined}>
            <select
              className="field w-full"
              value={groupBy}
              onChange={(e) => setGroupBy(e.target.value as MonitorGroupBy | '')}
            >
              <option value="">the whole project</option>
              <option value="agent">each agent</option>
              <option value="tool">each tool</option>
              <option value="model">each model</option>
            </select>
          </Field>
        )}
      </div>

      {!ofRuns && (
        <Area
          label="Filter"
          hint="Optional JSON. Join conditions with and, or and not."
          value={filter}
          onChange={setFilter}
          placeholder={'{"field": "environment", "value": "production"}'}
        />
      )}

      <DestinationChoice destinations={destinations} chosen={chosen} onChange={setChosen} />

      <label className="flex items-center gap-2 text-[0.8125rem]">
        <input type="checkbox" checked={enabled} onChange={(e) => setEnabled(e.target.checked)} />
        Evaluate this monitor
      </label>

      <div className="flex flex-wrap items-center gap-3">
        <button type="submit" className="legend panel-raised px-3 py-2 text-ink hover:bg-panel-3" disabled={busy}>
          {base ? 'Save changes' : 'Create monitor'}
        </button>
        <Action onClick={onCancel}>Cancel</Action>
        <span className="ml-auto flex flex-wrap items-center gap-2 text-[0.8125rem] text-ink-2">
          <label className="flex items-center gap-2">
            On
            <select className="field" value={range} onChange={(e) => setRange(Number(e.target.value))}>
              {RANGES.map((r) => (
                <option key={r.hours} value={r.hours}>
                  {r.label}
                </option>
              ))}
            </select>
          </label>
          <Action onClick={tryIt} disabled={busy}>
            {busy ? 'Working…' : 'Try it'}
          </Action>
        </span>
      </div>
      {failure}
      {tried && <BacktestResult result={tried} compare={compare} threshold={Number(threshold)} />}
    </form>
  )
}
