/**
 * The combined filter, as the daemon reads it and as a person edits it.
 *
 * `Filter` is the document of `POST /v1/api/traces/query` and of everything else
 * that takes a filter. `Group` is the same thing as a form: a list of rules
 * under all, any or none. Every filter converts to a group and back, so a link
 * written by hand opens in the editor.
 */

import {
  ALL_ENTITY_KIND,
  ALL_FEEDBACK_KIND,
  ALL_METRIC_KIND,
  ALL_SCORE_SOURCE,
  ALL_SPAN_KIND,
  ALL_SPAN_OUTCOME,
  ALL_SPAN_STATUS,
} from '../generated/types.ts'
import type { Facet, FilterOp, QuerySource } from '../generated/types.ts'

export type Filter =
  | { field: string; op?: FilterOp; value?: unknown }
  | { and: Filter[] }
  | { or: Filter[] }
  | { not: Filter }
  | { some_span: Filter }
  | { in_trace: Filter }

/* --------------------------------------------------------------- fields --- */

/** What a field holds, which decides the operators it takes. */
export type FieldKind = 'text' | 'hashed' | 'choice' | 'number' | 'time' | 'flag' | 'tags' | 'json' | 'words'

export interface FieldDef {
  /** The daemon's name. A `json` one is followed by a dot and a key. */
  name: string
  kind: FieldKind
  options?: readonly string[]
  /** The discovery facet that lists its values, where the daemon keeps one. */
  facet?: Facet
}

const field = (name: string, kind: FieldKind = 'text', more: Partial<FieldDef> = {}): FieldDef => ({ name, kind, ...more })
const choice = (name: string, options: readonly string[]) => field(name, 'choice', { options })

const CORRELATION: FieldDef[] = [
  field('project'),
  field('environment', 'text', { facet: 'environment' }),
  field('service_name', 'text', { facet: 'service_name' }),
  field('service_version'),
  field('session_id'),
  field('thread_id'),
  field('user_id', 'hashed'),
  field('resource_id'),
  field('run_id'),
  field('request_id'),
  field('experiment_id'),
  field('release'),
]

/**
 * Every field of every signal, in the order of `mcpd_core::filter`.
 * `tools/check-consistency.mjs` holds the two lists together.
 */
export const FIELDS: Record<QuerySource, FieldDef[]> = {
  traces: [
    field('trace_id'),
    field('name'),
    choice('kind', ALL_SPAN_KIND),
    choice('status', ALL_SPAN_STATUS),
    choice('outcome', ALL_SPAN_OUTCOME),
    field('start_time', 'time'),
    field('duration_ms', 'number'),
    field('cost', 'number'),
    field('input_tokens', 'number'),
    field('output_tokens', 'number'),
    field('total_tokens', 'number'),
    field('span_count', 'number'),
    field('error_count', 'number'),
    field('blocked_count', 'number'),
    field('model_count', 'number'),
    field('tool_count', 'number'),
    field('min_score', 'number'),
    field('is_complete', 'flag'),
    field('tag', 'tags', { facet: 'tag' }),
    field('metadata', 'json'),
    field('text', 'words'),
    ...CORRELATION,
  ],
  spans: [
    field('trace_id'),
    field('span_id'),
    field('parent_span_id'),
    field('name'),
    choice('kind', ALL_SPAN_KIND),
    choice('status', ALL_SPAN_STATUS),
    choice('outcome', ALL_SPAN_OUTCOME),
    field('finish_reason'),
    field('start_time', 'time'),
    field('duration_ms', 'number'),
    field('time_to_first_token_ms', 'number'),
    field('cost', 'number'),
    field('input_tokens', 'number'),
    field('output_tokens', 'number'),
    field('total_tokens', 'number'),
    choice('entity_kind', ALL_ENTITY_KIND),
    field('entity_id'),
    field('entity_name', 'text', { facet: 'entity_name' }),
    field('tool_version'),
    field('mcp_server'),
    field('model'),
    field('provider'),
    field('is_root', 'flag'),
    field('is_event', 'flag'),
    field('tag', 'tags', { facet: 'tag' }),
    field('metadata', 'json'),
    field('attributes', 'json'),
    field('text', 'words'),
    ...CORRELATION,
  ],
  scores: [
    field('score_id'),
    field('trace_id'),
    field('span_id'),
    field('scorer_id'),
    field('scorer_version'),
    choice('source', ALL_SCORE_SOURCE),
    field('value', 'number'),
    field('label'),
    field('timestamp', 'time'),
    field('project'),
    field('environment', 'text', { facet: 'environment' }),
    field('experiment_id'),
    field('metadata', 'json'),
  ],
  feedback: [
    field('feedback_id'),
    field('trace_id'),
    field('span_id'),
    choice('kind', ALL_FEEDBACK_KIND),
    field('value'),
    field('rating', 'number'),
    field('comment'),
    field('author_id', 'hashed'),
    field('author_kind'),
    field('timestamp', 'time'),
    field('project'),
    field('environment', 'text', { facet: 'environment' }),
    field('metadata', 'json'),
  ],
  metrics: [
    field('metric_id'),
    field('name', 'text', { facet: 'metric_name' }),
    choice('kind', ALL_METRIC_KIND),
    field('unit'),
    field('value', 'number'),
    field('timestamp', 'time'),
    field('trace_id'),
    field('span_id'),
    field('project'),
    field('environment', 'text', { facet: 'environment' }),
    field('labels', 'json'),
  ],
}

export function fieldOf(source: QuerySource, name: string): FieldDef | undefined {
  return FIELDS[source].find((f) => f.name === name)
}

/** The operators each kind of field takes, the usual one first. */
export const OPERATORS: Record<FieldKind, readonly FilterOp[]> = {
  text: ['eq', 'ne', 'in', 'not_in', 'contains', 'starts_with', 'exists'],
  hashed: ['eq', 'ne', 'in', 'not_in', 'exists'],
  choice: ['eq', 'ne', 'in', 'not_in', 'exists'],
  number: ['gt', 'gte', 'lt', 'lte', 'eq', 'ne', 'exists'],
  time: ['gte', 'lt', 'gt', 'lte', 'exists'],
  flag: ['eq', 'exists'],
  tags: ['eq', 'ne', 'in', 'not_in', 'exists'],
  json: ['eq', 'ne', 'in', 'not_in', 'contains', 'starts_with', 'gt', 'gte', 'lt', 'lte', 'exists'],
  words: ['eq'],
}

const OP_LABEL: Record<FilterOp, string> = {
  eq: 'is',
  ne: 'is not',
  in: 'is one of',
  not_in: 'is none of',
  gt: 'over',
  gte: 'at least',
  lt: 'under',
  lte: 'at most',
  contains: 'contains',
  starts_with: 'starts with',
  exists: 'has a value',
}

export function opLabel(op: FilterOp, kind: FieldKind): string {
  if (kind === 'words') return 'holds the words'
  if (kind === 'time') return op === 'gt' || op === 'gte' ? 'since' : 'before'
  return OP_LABEL[op]
}

/* ----------------------------------------------------------------- form --- */

/** One row of the editor. `values` holds one entry unless the operator takes a list. */
export interface Rule {
  type: 'rule'
  id: number
  field: string
  /** The key of a `json` field, empty on every other. */
  key: string
  op: FilterOp
  values: string[]
}

export interface Group {
  type: 'group'
  id: number
  match: 'all' | 'any' | 'none'
  /** What its rules are about. It differs from its parent's when it asks about a run's steps, or a step's run. */
  source: QuerySource
  items: (Rule | Group)[]
}

let made = 0
export const newGroup = (source: QuerySource, items: Group['items'] = [], match: Group['match'] = 'all'): Group => ({
  type: 'group',
  id: ++made,
  match,
  source,
  items,
})
export const newRule = (source: QuerySource, name = FIELDS[source][0].name): Rule => ({
  type: 'rule',
  id: ++made,
  field: name,
  key: '',
  op: OPERATORS[fieldOf(source, name)?.kind ?? 'text'][0],
  values: [],
})

export const takesList = (op: FilterOp) => op === 'in' || op === 'not_in'

/** Whether a row says enough to be sent. */
export function complete(rule: Rule, source: QuerySource): boolean {
  const def = fieldOf(source, rule.field)
  if (!def || (def.kind === 'json' && !rule.key.trim())) return false
  if (rule.op === 'exists') return true
  const given = rule.values.filter((v) => v.trim())
  return given.length > 0 && (!numeric(def.kind, rule.op) || given.every((v) => Number.isFinite(Number(v))))
}

/** Whether the value is a number: always on a number, and on a metadata key when it is compared. */
export const numeric = (kind: FieldKind, op: FilterOp) =>
  kind === 'number' || (kind === 'json' && ['gt', 'gte', 'lt', 'lte'].includes(op))

/** The filter a group spells, or null when nothing in it is complete. */
export function toFilter(group: Group): Filter | null {
  const parts = group.items.flatMap((item): Filter[] => {
    if (item.type === 'rule') return complete(item, group.source) ? [ruleFilter(item, group.source)] : []
    const inner = toFilter(item)
    if (!inner) return []
    if (item.source === group.source) return [inner]
    return [item.source === 'spans' ? { some_span: inner } : { in_trace: inner }]
  })
  if (!parts.length) return null
  if (group.match === 'none') return { not: parts.length === 1 ? parts[0] : { or: parts } }
  if (parts.length === 1) return parts[0]
  return group.match === 'any' ? { or: parts } : { and: parts }
}

function ruleFilter(rule: Rule, source: QuerySource): Filter {
  const kind = fieldOf(source, rule.field)?.kind ?? 'text'
  const typed = (v: string): unknown =>
    numeric(kind, rule.op) ? Number(v) : kind === 'flag' ? v.trim() === 'true' : v.trim()
  const values = rule.values.filter((v) => v.trim()).map(typed)
  return {
    field: kind === 'json' ? `${rule.field}.${rule.key.trim()}` : rule.field,
    op: rule.op,
    value: rule.op === 'exists' ? true : takesList(rule.op) ? values : values[0],
  }
}

/** A filter as a form. A document that is not a filter gives an empty one. */
export function toGroup(filter: Filter | null, source: QuerySource): Group {
  if (!filter) return newGroup(source)
  const node = read(filter, source)
  // The outermost group is always the source's own, so a filter that is one
  // rule or one question about a step sits inside it.
  return node.type === 'group' && node.source === source ? node : newGroup(source, [node])
}

function read(filter: Filter, source: QuerySource): Rule | Group {
  if ('and' in filter) return newGroup(source, filter.and.map((f) => read(f, source)))
  if ('or' in filter) return newGroup(source, filter.or.map((f) => read(f, source)), 'any')
  if ('not' in filter) {
    const inner = filter.not
    return newGroup(source, 'or' in inner ? inner.or.map((f) => read(f, source)) : [read(inner, source)], 'none')
  }
  if ('some_span' in filter) return toGroup(filter.some_span, 'spans')
  if ('in_trace' in filter) return toGroup(filter.in_trace, 'traces')
  const dot = filter.field.indexOf('.')
  const { op = 'eq', value } = filter
  const rule: Rule = {
    ...newRule(source),
    field: dot > 0 ? filter.field.slice(0, dot) : filter.field,
    key: dot > 0 ? filter.field.slice(dot + 1) : '',
    op,
    values: op === 'exists' || value == null ? [] : (Array.isArray(value) ? value : [value]).map(String),
  }
  return op === 'exists' && value === false ? newGroup(source, [rule], 'none') : rule
}

/** Read a filter from a link. Null when the text is not one. */
export function parseFilter(text: string | null): Filter | null {
  if (!text) return null
  try {
    const v: unknown = JSON.parse(text)
    return isFilter(v) ? v : null
  } catch {
    return null
  }
}

function isFilter(v: unknown): v is Filter {
  if (typeof v !== 'object' || v === null) return false
  const o = v as Record<string, unknown>
  const list = (x: unknown) => Array.isArray(x) && x.length > 0 && x.every(isFilter)
  return (
    typeof o.field === 'string' ||
    list(o.and) ||
    list(o.or) ||
    isFilter(o.not) ||
    isFilter(o.some_span) ||
    isFilter(o.in_trace)
  )
}

/** The filter as a phrase, for the bar and for saying what came back empty. */
export function describeFilter(filter: Filter, source: QuerySource): string {
  const join = (all: Filter[], word: string) =>
    all.map((f) => ('and' in f || 'or' in f ? `(${describeFilter(f, source)})` : describeFilter(f, source))).join(` ${word} `)
  if ('and' in filter) return join(filter.and, 'and')
  if ('or' in filter) return join(filter.or, 'or')
  if ('not' in filter) return `not (${describeFilter(filter.not, source)})`
  if ('some_span' in filter) return `a step with ${describeFilter(filter.some_span, 'spans')}`
  if ('in_trace' in filter) return `a run with ${describeFilter(filter.in_trace, 'traces')}`
  const { op = 'eq', value } = filter
  const kind = fieldOf(source, filter.field.split('.')[0])?.kind ?? 'text'
  const label = opLabel(op, kind)
  if (op === 'exists') return `${filter.field} ${value === false ? 'has no value' : label}`
  return `${filter.field} ${label} ${Array.isArray(value) ? value.join(', ') : String(value)}`
}
