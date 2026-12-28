/** Write one widget, with what it will show beside the form. */

import { useState } from 'react'
import type { AggregateFn, Measure, QuerySource, Widget, WidgetKind } from '@/generated/types'
import { ALL_AGGREGATE_FN, ALL_QUERY_SOURCE } from '@/generated/types'
import { FIELDS, fieldOf, toFilter, toGroup } from '@/lib/filter'
import type { Filter, Group } from '@/lib/filter'
import { Action, Field } from '../datasets/form'
import { GroupEditor } from '../FilterEditor'
import { CrossMark } from '../list-ui'
import { WidgetView } from './WidgetView'
import type { Reading } from './WidgetView'

const KINDS: Record<WidgetKind, string> = {
  number: 'one number',
  series: 'a line over time',
  breakdown: 'groups with bars',
  table: 'a table',
}
const SOURCES: Record<QuerySource, string> = {
  traces: 'runs',
  spans: 'steps',
  scores: 'scores',
  feedback: 'feedback',
  metrics: 'metric points',
}
const AGGREGATES: Record<AggregateFn, string> = {
  count: 'how many',
  share: 'the share that match',
  count_distinct: 'how many different',
  sum: 'the sum of',
  mean: 'the mean of',
  min: 'the lowest',
  max: 'the highest',
  p50: 'the median of',
  p90: 'the 90th percentile of',
  p95: 'the 95th percentile of',
  p99: 'the 99th percentile of',
}
const BUCKETS = ['auto', '1m', '5m', '15m', '1h', '6h', '1d', '7d']
const MOST_GROUPS_BY = 4

/** A field the daemon can put in a group: neither a number, a time nor free text. */
const groupable = (source: QuerySource) => FIELDS[source].filter((f) => !['number', 'time', 'words'].includes(f.kind))
/** What a function reads: numbers, or for `count_distinct` anything with values. */
const readable = (source: QuerySource, agg: AggregateFn) =>
  FIELDS[source].filter((f) =>
    agg === 'count_distinct' ? !['tags', 'time', 'words'].includes(f.kind) : ['number', 'json'].includes(f.kind),
  )

/** The form's state: a widget whose filters are held as rows, so a half-written one is not lost. */
interface Draft extends Omit<Widget, 'filter' | 'measures'> {
  where: Group
  measures: (Omit<Measure, 'filter'> & { where: Group })[]
}

const open = (w: Widget): Draft => ({
  ...w,
  where: toGroup((w.filter as Filter | undefined) ?? null, w.source),
  measures: w.measures.map((m) => ({ ...m, where: toGroup((m.filter as Filter | undefined) ?? null, w.source) })),
})

/** The widget a draft spells. A setting its kind does not take is left out. */
function close(d: Draft): Widget {
  const grouped = d.kind !== 'number'
  return {
    title: d.title,
    kind: d.kind,
    source: d.source,
    wide: d.wide || undefined,
    filter: toFilter(d.where) ?? undefined,
    measures: (d.kind === 'table' ? d.measures : d.measures.slice(0, 1)).map((m) => ({
      agg: m.agg,
      field: m.agg === 'count' || m.agg === 'share' ? undefined : m.field,
      label: m.label || undefined,
      filter: toFilter(m.where) ?? undefined,
    })),
    group_by: grouped && d.group_by?.length ? d.group_by : undefined,
    bucket: d.kind === 'series' ? d.bucket : undefined,
    compare_previous: (d.kind === 'number' || d.kind === 'series') && d.compare_previous ? true : undefined,
    order: grouped ? d.order : undefined,
    limit: grouped ? d.limit : undefined,
  }
}

/** What stops it from being asked, or null. */
function missing(w: Widget): string | null {
  if (!w.title.trim()) return 'Give it a title.'
  for (const m of w.measures) {
    if (m.agg === 'share' && !m.filter) return 'Say what the share matches.'
    if (m.agg !== 'count' && m.agg !== 'share' && (!m.field || m.field.endsWith('.'))) return 'Choose the field to read.'
  }
  if ((w.kind === 'breakdown' || w.kind === 'table') && !w.group_by?.length) return 'Choose what to group by.'
  if (w.group_by?.some((g) => g.endsWith('.'))) return 'Name the key to group by.'
  return null
}

/** A field, and the key after it when the field is an object. */
function FieldChoice({
  source,
  fields,
  value,
  onChange,
  label,
}: {
  source: QuerySource
  fields: { name: string }[]
  value: string
  onChange: (v: string) => void
  label: string
}) {
  const [name, ...key] = value.split('.')
  const keyed = fieldOf(source, name)?.kind === 'json'
  return (
    <span className="flex min-w-0 items-center gap-2">
      <select
        className="field"
        aria-label={label}
        value={name}
        onChange={(e) => onChange(fieldOf(source, e.target.value)?.kind === 'json' ? `${e.target.value}.` : e.target.value)}
      >
        <option value="" disabled>
          choose
        </option>
        {fields.map((f) => (
          <option key={f.name}>{f.name}</option>
        ))}
      </select>
      {keyed && (
        <input
          className="field data w-32"
          aria-label={`${name} key`}
          placeholder="key"
          value={key.join('.')}
          onChange={(e) => onChange(`${name}.${e.target.value}`)}
        />
      )}
    </span>
  )
}

function Drop({ label, onClick }: { label: string; onClick: () => void }) {
  return (
    <button type="button" aria-label={label} title={label} onClick={onClick} className="grid h-6 w-6 place-items-center text-ink-3 hover:text-oxide">
      <CrossMark />
    </button>
  )
}

export function WidgetForm({
  base,
  reading,
  onDone,
  onCancel,
}: {
  base: Widget
  reading: Reading
  onDone: (w: Widget) => void
  onCancel: () => void
}) {
  const [d, setDraft] = useState<Draft>(() => open(base))
  const set = (part: Partial<Draft>) => setDraft((was) => ({ ...was, ...part }))
  const { source } = d
  const widget = close(d)
  const wrong = missing(widget)
  const scope = { endpoint: reading.endpoint, project: reading.project }
  const measures = d.kind === 'table' ? d.measures : d.measures.slice(0, 1)
  const setMeasure = (i: number, part: Partial<Draft['measures'][number]>) =>
    set({ measures: d.measures.map((m, n) => (n === i ? { ...m, ...part } : m)) })
  const groups = d.group_by ?? []

  return (
    <form
      className="panel grid gap-8 p-5 lg:grid-cols-[minmax(0,1fr)_minmax(0,26rem)]"
      onSubmit={(e) => {
        e.preventDefault()
        if (!wrong) onDone(widget)
      }}
    >
      <div className="min-w-0 space-y-5">
        <div className="grid gap-4 sm:grid-cols-3">
          <Field label="Title">
            <input className="field w-full" value={d.title} onChange={(e) => set({ title: e.target.value })} placeholder="Failed checkouts" />
          </Field>
          <Field label="Shown as">
            <select className="field w-full" value={d.kind} onChange={(e) => set({ kind: e.target.value as WidgetKind })}>
              {Object.entries(KINDS).map(([id, name]) => (
                <option key={id} value={id}>
                  {name}
                </option>
              ))}
            </select>
          </Field>
          <Field label="About">
            <select
              className="field w-full"
              value={source}
              // Another signal has other fields, so what named the old ones goes.
              onChange={(e) => {
                const next = e.target.value as QuerySource
                set({ source: next, group_by: [], where: toGroup(null, next), measures: [{ agg: 'count', where: toGroup(null, next) }] })
              }}
            >
              {ALL_QUERY_SOURCE.map((s) => (
                <option key={s} value={s}>
                  {SOURCES[s]}
                </option>
              ))}
            </select>
          </Field>
        </div>

        <fieldset>
          <legend className="text-[0.8125rem] text-ink-2">Measure</legend>
          {measures.map((m, i) => (
            <div key={i} className="mt-1">
              <div className="flex flex-wrap items-center gap-2">
                <select
                  className="field"
                  aria-label="Function"
                  value={m.agg}
                  onChange={(e) => {
                    const agg = e.target.value as AggregateFn
                    const keep = m.field && readable(source, agg).some((f) => f.name === m.field?.split('.')[0])
                    setMeasure(i, { agg, field: keep ? m.field : undefined })
                  }}
                >
                  {ALL_AGGREGATE_FN.map((a) => (
                    <option key={a} value={a}>
                      {AGGREGATES[a]}
                    </option>
                  ))}
                </select>
                {m.agg !== 'count' && m.agg !== 'share' && (
                  <FieldChoice
                    source={source}
                    fields={readable(source, m.agg)}
                    value={m.field ?? ''}
                    onChange={(field) => setMeasure(i, { field })}
                    label="Field to read"
                  />
                )}
                {d.kind === 'table' && (
                  <input
                    className="field w-36"
                    aria-label="Column name"
                    placeholder="column name"
                    value={m.label ?? ''}
                    onChange={(e) => setMeasure(i, { label: e.target.value })}
                  />
                )}
                {measures.length > 1 && (
                  <Drop label="Remove this measure" onClick={() => set({ measures: d.measures.filter((_, n) => n !== i) })} />
                )}
              </div>
              {(m.agg === 'share' || m.where.items.length > 0) && (
                <GroupEditor group={m.where} scope={scope} onChange={(where) => setMeasure(i, { where })} />
              )}
            </div>
          ))}
          {d.kind === 'table' && d.measures.length < 10 && (
            <button
              type="button"
              className="link mt-2 text-[0.8125rem]"
              onClick={() => set({ measures: [...d.measures, { agg: 'count', where: toGroup(null, source) }] })}
            >
              Add a column
            </button>
          )}
        </fieldset>

        {d.kind !== 'number' && (
          <fieldset>
            <legend className="text-[0.8125rem] text-ink-2">{d.kind === 'series' ? 'One line for each' : 'One row for each'}</legend>
            <div className="mt-1 flex flex-wrap items-center gap-3">
              {groups.map((g, i) => (
                <span key={i} className="flex items-center gap-1">
                  <FieldChoice
                    source={source}
                    fields={groupable(source)}
                    value={g}
                    onChange={(v) => set({ group_by: groups.map((x, n) => (n === i ? v : x)) })}
                    label="Group by"
                  />
                  <Drop label={`Stop grouping by ${g}`} onClick={() => set({ group_by: groups.filter((_, n) => n !== i) })} />
                </span>
              ))}
              {groups.length < MOST_GROUPS_BY && (
                <button
                  type="button"
                  className="link text-[0.8125rem]"
                  onClick={() => set({ group_by: [...groups, groupable(source).find((f) => !groups.includes(f.name))?.name ?? 'name'] })}
                >
                  {groups.length ? 'and' : 'Choose a field'}
                </button>
              )}
            </div>
          </fieldset>
        )}

        <fieldset>
          <legend className="text-[0.8125rem] text-ink-2">Only the {SOURCES[source]} where</legend>
          <GroupEditor group={d.where} scope={scope} onChange={(where) => set({ where })} />
        </fieldset>

        <div className="flex flex-wrap items-end gap-4">
          {d.kind === 'series' && (
            <Field label="One point per">
              <select className="field" value={d.bucket ?? 'auto'} onChange={(e) => set({ bucket: e.target.value })}>
                {BUCKETS.map((b) => (
                  <option key={b}>{b}</option>
                ))}
              </select>
            </Field>
          )}
          {d.kind !== 'number' && groups.length > 0 && (
            <>
              <Field label="Show">
                <select className="field" value={d.order ?? 'desc'} onChange={(e) => set({ order: e.target.value })}>
                  <option value="desc">the largest</option>
                  <option value="asc">the smallest</option>
                </select>
              </Field>
              <Field label="At most">
                <select className="field" value={d.limit ?? 10} onChange={(e) => set({ limit: Number(e.target.value) })}>
                  {[4, 10, 20, 50].map((n) => (
                    <option key={n}>{n}</option>
                  ))}
                </select>
              </Field>
            </>
          )}
          {(d.kind === 'number' || d.kind === 'series') && (
            <label className="flex items-center gap-2 py-2 text-[0.8125rem] text-ink-2">
              <input type="checkbox" checked={d.compare_previous ?? false} onChange={(e) => set({ compare_previous: e.target.checked })} />
              Compare with the window before
            </label>
          )}
          <label className="flex items-center gap-2 py-2 text-[0.8125rem] text-ink-2">
            <input type="checkbox" checked={d.wide ?? false} onChange={(e) => set({ wide: e.target.checked })} />
            Full width
          </label>
        </div>

        <div className="flex flex-wrap items-center gap-3">
          <button type="submit" className="btn-primary px-4 py-2 text-[0.8125rem] disabled:opacity-50" disabled={wrong !== null}>
            Put it on the dashboard
          </button>
          <Action onClick={onCancel}>Cancel</Action>
          {wrong && <span className="text-[0.8125rem] text-ink-3">{wrong}</span>}
        </div>
      </div>

      <div className="min-w-0">
        <h3 className="mb-3 text-[0.9375rem] text-ink">{d.title || 'Preview'}</h3>
        {wrong ? <p className="text-[0.8125rem] text-ink-3">{wrong}</p> : <WidgetView widget={widget} reading={reading} />}
      </div>
    </form>
  )
}
