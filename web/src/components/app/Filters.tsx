/**
 * The property filters on the run list.
 *
 * Every dimension below is a query parameter of `GET /v1/api/traces`: nothing here filters in the browser, so what the list shows is
 * always what the daemon matched, and a count is a count of the whole projection
 * rather than of the page that happened to be loaded.
 *
 * Where a dimension has a discovery facet, the field offers the values the
 * daemon has actually seen in this project. Where it has none, the field is a
 * plain text field, which is the honest form: `session_id` takes any string the
 * producer sent, and pretending otherwise by offering a list built from the rows
 * on screen would teach that a session missing from that list does not exist.
 */

import { useMemo, useState } from 'react'
import type { Facet } from '@/generated/types'
import { ALL_SPAN_KIND, ALL_SPAN_OUTCOME } from '@/generated/types'
import { CrossMark, FieldGroup, Menu, useDiscovery, ValueField } from './list-ui'
import type { Discovered, MenuItem } from './list-ui'

/** One filterable dimension, and how its value is asked for. */
export interface FilterDef {
  /** The query parameter it sets, which is also its key in the filter map. */
  id: string
  label: string
  /** What it matches, exactly, on the control's title. */
  help: string
  /** The discovery facet that lists its values, where the daemon keeps one. */
  facet?: Facet
  /** A closed set the daemon defines, offered instead of discovery. */
  options?: readonly string[]
  numeric?: boolean
  /**
   * What the number is in, shown beside the field.
   *
   * A bare `100` in a box labelled `slower than` is a figure whose unit the
   * reader has to guess, and guessing wrong by a factor of a thousand is the
   * easy mistake here.
   */
  unit?: string
  /** Several values at once, sent comma separated, as the daemon reads them. */
  multi?: boolean
  /** What stands between them in the filter map, where a value may hold a comma. */
  separator?: string
  placeholder?: string
  width?: string
}

/** One dimension that stands for many parameters: `metadata.<key>`, one per key. */
const METADATA = 'metadata'

/** `key=value` as the daemon's own parameter, or null until it is both. */
function metadataParam(entry: string): [string, string] | null {
  const at = entry.indexOf('=')
  const key = entry.slice(0, at).trim()
  const value = entry.slice(at + 1).trim()
  return at > 0 && key && value ? [`${METADATA}.${key}`, value] : null
}

/**
 * The dimensions, in the order they appear in the add menu.
 */
export const FILTERS: FilterDef[] = [
  {
    id: 'status',
    label: 'status',
    help: 'The run’s status. A run is an error when any step in it failed.',
    options: ['ok', 'error', 'unset', 'cancelled'],
    width: 'w-[5rem]',
  },
  {
    id: 'outcome',
    label: 'outcome',
    help: 'How the run ended. blocked is a run in which a guardrail tripped and nothing failed.',
    options: ALL_SPAN_OUTCOME,
    width: 'w-[6rem]',
  },
  {
    id: 'finish_reason',
    label: 'model stopped for',
    help: 'Runs in which a model call ended for this reason, such as length for an answer that was cut off.',
    placeholder: 'length',
    width: 'w-[7rem]',
  },
  {
    id: 'name',
    label: 'run name',
    help: 'The root step’s name, matched exactly. The values offered are the entity names this project has recorded, which is what a root step is usually named after.',
    facet: 'entity_name',
    width: 'w-[9rem]',
  },
  {
    id: 'kind',
    label: 'kind',
    help: 'The root step’s kind, matched exactly. The list is every kind the spec declares.',
    options: ALL_SPAN_KIND,
    width: 'w-[8rem]',
  },
  {
    id: 'tags',
    label: 'tags',
    help: 'Runs carrying every one of these tags.',
    facet: 'tag',
    multi: true,
    width: 'w-[6rem]',
  },
  {
    id: 'environment',
    label: 'environment',
    help: 'Runs from one deployment environment.',
    facet: 'environment',
    width: 'w-[7rem]',
  },
  {
    id: 'service_name',
    label: 'service',
    help: 'Runs reported by one service.',
    facet: 'service_name',
    width: 'w-[8rem]',
  },
  {
    id: 'service_version',
    label: 'service version',
    help: 'Runs reported by one version of a service.',
    width: 'w-[6rem]',
  },
  {
    id: 'release',
    label: 'release',
    help: 'Runs from one release.',
    width: 'w-[6rem]',
  },
  {
    id: METADATA,
    label: 'metadata',
    help: 'A key of the root step’s metadata and its value, written key=value. Several must all match.',
    multi: true,
    separator: '\n',
    placeholder: 'key=value',
    width: 'w-[9rem]',
  },
  {
    id: 'model',
    label: 'model',
    help: 'Runs in which a step called this model.',
    width: 'w-[9rem]',
  },
  {
    id: 'session_id',
    label: 'session',
    help: 'Every run in one conversation.',
    width: 'w-[9rem]',
  },
  {
    id: 'thread_id',
    label: 'thread',
    help: 'Every run in one thread.',
    width: 'w-[9rem]',
  },
  {
    id: 'user_id',
    label: 'user',
    help: 'Every run for one end user. Stored ids are hashed and your value is hashed the same way before matching, so pass the plain id you sent.',
    width: 'w-[9rem]',
  },
  {
    id: 'resource_id',
    label: 'resource',
    help: 'Every run for one resource, the owner a memory thread belongs to.',
    width: 'w-[9rem]',
  },
  {
    id: 'run_id',
    label: 'workflow run',
    help: 'The runs recorded under one workflow run.',
    width: 'w-[9rem]',
  },
  {
    id: 'request_id',
    label: 'request',
    help: 'The runs for one request.',
    width: 'w-[9rem]',
  },
  {
    id: 'min_duration_ms',
    label: 'slower than',
    help: 'Only runs at least this slow, in milliseconds.',
    numeric: true,
    unit: 'ms',
    placeholder: '250',
    width: 'w-[4rem]',
  },
  {
    id: 'min_cost',
    label: 'dearer than',
    help: 'Only runs that cost at least this much.',
    numeric: true,
    unit: 'in the run’s own currency',
    placeholder: '0.01',
    width: 'w-[4rem]',
  },
  {
    id: 'max_duration_ms',
    label: 'faster than',
    help: 'Only runs at most this slow, in milliseconds.',
    numeric: true,
    unit: 'ms',
    placeholder: '2000',
    width: 'w-[4rem]',
  },
  {
    id: 'max_cost',
    label: 'cheaper than',
    help: 'Only runs that cost at most this much.',
    numeric: true,
    unit: 'in the run’s own currency',
    placeholder: '0.10',
    width: 'w-[4rem]',
  },
  {
    id: 'min_tokens',
    label: 'tokens over',
    help: 'Only runs that used at least this many tokens, input and output together.',
    numeric: true,
    unit: 'tokens',
    placeholder: '10000',
    width: 'w-[5rem]',
  },
  {
    id: 'has_feedback',
    label: 'feedback',
    help: 'true for only runs a person gave feedback on, false for only runs with none.',
    options: ['true', 'false'],
    width: 'w-[4.5rem]',
  },
  {
    id: 'has_score',
    label: 'scored by',
    help: 'Only runs carrying a score from this scorer. Add a floor or a ceiling to find the bad answers.',
    width: 'w-[8rem]',
  },
]

export const FILTER_BY_ID = new Map(FILTERS.map((f) => [f.id, f]))

/** The applied filters: a dimension id to the value it is set to. */
export type FilterValues = Record<string, string>

/**
 * `score_below` has no control of its own.
 *
 * The daemon reads it only alongside `has_score`, so it is the second field
 * inside that filter rather than a thirteenth dimension that silently does
 * nothing on its own.
 */
const CEILING = 'score_below'
/** The same for `score_above`. */
const FLOOR = 'score_above'
/** Every filter the address bar may set: the dimensions, and the two bounds of `has_score`. */
export const FILTER_NAMES: ReadonlySet<string> = new Set([...FILTER_BY_ID.keys(), CEILING, FLOOR])
const NUMERIC = new Set(['min_duration_ms', 'max_duration_ms', 'min_cost', 'max_cost', 'min_tokens', CEILING, FLOOR])

/** The filters as query parameters, dropping every empty one. */
export function toParams(v: FilterValues): Record<string, string | number | undefined> {
  const out: Record<string, string | number | undefined> = {}
  for (const [k, raw] of Object.entries(v)) {
    const value = raw.trim()
    if (!value) continue
    if (k === METADATA) {
      for (const entry of value.split('\n')) {
        const p = metadataParam(entry)
        if (p) out[p[0]] = p[1]
      }
      continue
    }
    if (NUMERIC.has(k)) {
      const n = Number(value)
      if (Number.isFinite(n)) out[k] = n
      continue
    }
    out[k] = value
  }
  // A ceiling with no scorer matches nothing the daemon can reason about, so it
  // is not sent on its own.
  if (out[CEILING] !== undefined && !out.has_score) delete out[CEILING]
  if (out[FLOOR] !== undefined && !out.has_score) delete out[FLOOR]
  return out
}

/**
 * Which dimensions are on the bar.
 *
 * A dimension is on the bar as soon as it is added, before it has a value: that
 * is what puts the empty field on screen with the cursor in it. Whether it is
 * actually FILTERING is a different question, and `applied` answers that one.
 */
export function onBar(v: FilterValues): string[] {
  return FILTERS.filter((f) => v[f.id] !== undefined).map((f) => f.id)
}

/** Which dimensions are narrowing the list. `score_below` belongs to `has_score`. */
export function applied(v: FilterValues): string[] {
  return FILTERS.filter((f) => (v[f.id] ?? '').trim()).map((f) => f.id)
}

export function anyApplied(v: FilterValues): boolean {
  return applied(v).length > 0
}

/** The filters as a phrase, for saying what came back empty. */
export function filterPhrase(v: FilterValues): string {
  const parts = applied(v).map((id) => `${FILTER_BY_ID.get(id)?.label ?? id} ${v[id].trim().replaceAll('\n', ', ')}`)
  if (!parts.length) return ''
  if (parts.length === 1) return parts[0]
  return `${parts.slice(0, -1).join(', ')} and ${parts[parts.length - 1]}`
}

/* ------------------------------------------------------------------ bar --- */

/**
 * The applied filters, each editable where it stands and each removable on its
 * own, with the dimensions not yet applied behind one menu.
 *
 * The bar holds only what is set. A rail of twelve empty fields is a rail nobody
 * reads; a row of three settings is a sentence about what you are looking at.
 */
export function FilterBar({
  values,
  onChange,
  endpoint,
  project,
  only,
  advanced,
  children,
}: {
  values: FilterValues
  onChange: (v: FilterValues) => void
  endpoint: string
  project: string
  /** The dimensions this list takes, where it does not take them all. */
  only?: readonly string[]
  /** The combined filter, where the list takes one. */
  advanced?: React.ReactNode
  /** The time range and anything else that belongs on this band. */
  children?: React.ReactNode
}) {
  const on = onBar(values)
  const off = FILTERS.filter((f) => !on.includes(f.id) && (!only || only.includes(f.id)))

  const set = (id: string, value: string) => onChange({ ...values, [id]: value })
  const remove = (id: string) => {
    const next = { ...values }
    delete next[id]
    if (id === 'has_score') {
      delete next[CEILING]
      delete next[FLOOR]
    }
    onChange(next)
  }

  const add: MenuItem[] = off.map((f) => ({
    id: f.id,
    label: f.label,
    title: f.help,
    // An empty string applies the filter and leaves it unset, which is what puts
    // the field on the bar with the cursor in it.
    onSelect: () => onChange({ ...values, [f.id]: '' }),
  }))

  return (
    <div className="flex flex-wrap items-center gap-2 border-b border-scribe-2 bg-panel-1 px-4 py-2">
      {children}

      {on.map((id) => (
        <Applied
          key={id}
          def={FILTER_BY_ID.get(id)!}
          values={values}
          onSet={set}
          onRemove={() => remove(id)}
          endpoint={endpoint}
          project={project}
        />
      ))}

      <Menu
        label="Add a filter"
        items={add}
        empty="Every dimension the daemon filters on is already on the bar."
        trigger={
          <button
            type="button"
            title="Filter on another dimension"
            className="legend panel-raised shrink-0 px-2 py-1 text-[0.75rem] text-ink-3 transition-colors hover:bg-panel-3 hover:text-ink data-[state=open]:bg-panel-3 data-[state=open]:text-ink"
          >
            + filter
          </button>
        }
      />

      {advanced}

      {on.length > 0 && (
        <button
          type="button"
          onClick={() => onChange({})}
          title="Remove every filter"
          className="legend shrink-0 px-1 py-1 text-[0.75rem] text-ink-3 transition-colors hover:text-oxide"
        >
          clear all
        </button>
      )}
    </div>
  )
}

function Applied({
  def,
  values,
  onSet,
  onRemove,
  endpoint,
  project,
}: {
  def: FilterDef
  values: FilterValues
  onSet: (id: string, v: string) => void
  onRemove: () => void
  endpoint: string
  project: string
}) {
  const value = values[def.id] ?? ''
  const [typed, setTyped] = useState('')

  // Only a field with a facet asks the daemon, and only while it is on the bar.
  // The prefix is what has been typed since the field was last committed, so
  // the offered values narrow as you type and go back to the full list when the
  // field is emptied.
  const found = useDiscovery(endpoint, project, def.facet, typed, !!def.facet)
  const options: Discovered | undefined = def.options
    ? { values: [...def.options], state: 'ready', note: null }
    : undefined
  const source = def.facet ? found : options

  if (def.multi) {
    const between = def.separator ?? ','
    const chosen = value.split(between).map((s) => s.trim()).filter(Boolean)
    return (
      <FieldGroup label={def.label} title={def.help} onRemove={onRemove}>
        {chosen.map((tag) => (
          <span key={tag} className="flex shrink-0 items-center gap-1">
            <span className="data text-[0.8125rem] text-ink">{tag}</span>
            <button
              type="button"
              onClick={() => onSet(def.id, chosen.filter((t) => t !== tag).join(between))}
              aria-label={`Remove ${tag}`}
              title={`Remove ${tag}`}
              className="grid h-4 w-4 place-items-center text-ink-3 transition-colors hover:text-oxide"
            >
              <CrossMark size={7} />
            </button>
          </span>
        ))}
        <ValueField
          value=""
          clearAfter
          onCommit={(v) => {
            const t = v.trim()
            if (!t || chosen.includes(t) || (def.id === METADATA && !metadataParam(t))) return
            onSet(def.id, [...chosen, t].join(between))
            setTyped('')
          }}
          onTyping={setTyped}
          label={`Add a ${def.label} value`}
          placeholder={chosen.length ? 'and' : (def.placeholder ?? 'tag')}
          discovery={source}
          width={def.width ?? 'w-[6rem]'}
          autoFocus={!chosen.length}
        />
      </FieldGroup>
    )
  }

  return (
    <FieldGroup label={def.label} title={def.help} onRemove={onRemove}>
      <ValueField
        value={value}
        onCommit={(v) => onSet(def.id, v)}
        onTyping={setTyped}
        label={def.label}
        placeholder={def.placeholder ?? 'any'}
        discovery={source}
        width={def.width}
        numeric={def.numeric}
        autoFocus={!value}
      />
      {def.unit && (
        <span
          className="shrink-0 text-[0.75rem] text-ink-3"
          title={def.id === 'min_cost' || def.id === 'max_cost' ? 'The currency each run was priced in' : undefined}
        >
          {def.id === 'min_cost' ? 'or more' : def.id === 'max_cost' ? 'or less' : def.unit}
        </span>
      )}
      {def.id === 'has_score' && (
        <>
          <span className="legend shrink-0 text-[0.75rem] text-ink-3">over</span>
          <ValueField
            value={values[FLOOR] ?? ''}
            onCommit={(v) => onSet(FLOOR, v)}
            label="Score floor"
            placeholder="0"
            numeric
            width="w-[3.25rem]"
          />
          <span className="legend shrink-0 text-[0.75rem] text-ink-3">under</span>
          <ValueField
            value={values[CEILING] ?? ''}
            onCommit={(v) => onSet(CEILING, v)}
            label="Score ceiling"
            placeholder="0.5"
            numeric
            width="w-[3.25rem]"
          />
        </>
      )}
    </FieldGroup>
  )
}
