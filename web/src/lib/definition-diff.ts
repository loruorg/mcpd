/** What changed between two versions of a definition, step by step. */

import { insideOf, stepsOf } from './workflow-graph.ts'
import type { StepNode } from './workflow-graph.ts'

export interface FieldChange {
  /** `retry.max_attempts`, or `steps[1].text` inside an array. */
  path: string
  /** `undefined` where the field was not there. */
  before: unknown
  after: unknown
}

export interface StepChange {
  id: string
  change: 'added' | 'removed' | 'changed' | 'moved'
  fields: FieldChange[]
}

export interface DefinitionDiff {
  steps: StepChange[]
  /** Everything beside the steps: the input schema, the limits, the output. */
  rest: FieldChange[]
}

interface Held {
  node: StepNode
  within?: string
}

function flatten(body: unknown): Map<string, Held> {
  const held = new Map<string, Held>()
  for (const node of stepsOf(body)) {
    held.set(node.id, { node })
    for (const inner of insideOf(node)) held.set(inner.id, { node: inner, within: node.id })
  }
  return held
}

/** A node's own fields. What it holds is compared on its own. */
function fieldsOf({ branches: _b, body: _y, ...own }: StepNode): Record<string, unknown> {
  return own as unknown as Record<string, unknown>
}

export function diffDefinitions(before: unknown, after: unknown): DefinitionDiff {
  const [old, now] = [flatten(before), flatten(after)]
  const kept = inOrder(
    [...now.keys()].filter((id) => old.has(id)),
    [...old.keys()],
  )
  const steps: StepChange[] = []
  for (const [id, { node, within }] of now) {
    const was = old.get(id)
    if (!was) {
      steps.push({ id, change: 'added', fields: [] })
      continue
    }
    const fields = diffJson(fieldsOf(was.node), fieldsOf(node))
    if (fields.length) steps.push({ id, change: 'changed', fields })
    if (was.within !== within || !kept.has(id)) steps.push({ id, change: 'moved', fields: [] })
  }
  for (const id of old.keys()) if (!now.has(id)) steps.push({ id, change: 'removed', fields: [] })

  const rest = (body: unknown) => ({ ...(body as object), steps: undefined })
  return { steps, rest: diffJson(rest(before), rest(after)) }
}

/** The ids that did not move: the longest run of `ids` that keeps the order of `order`. */
function inOrder(ids: string[], order: string[]): Set<string> {
  const at = ids.map((id) => order.indexOf(id))
  const best: number[][] = []
  at.forEach((position, i) => {
    const before = best.filter((run) => at[run[run.length - 1]] < position)
    const longest = before.reduce<number[]>((a, b) => (b.length > a.length ? b : a), [])
    best.push([...longest, i])
  })
  return new Set(best.reduce((a, b) => (b.length > a.length ? b : a), []).map((i) => ids[i]))
}

const isObject = (v: unknown): v is Record<string, unknown> =>
  v !== null && typeof v === 'object' && !Array.isArray(v)

/** The leaves that differ between two JSON values. */
export function diffJson(before: unknown, after: unknown, path = ''): FieldChange[] {
  if (isObject(before) && isObject(after)) {
    const keys = [...new Set([...Object.keys(before), ...Object.keys(after)])].sort()
    return keys.flatMap((k) => diffJson(before[k], after[k], path ? `${path}.${k}` : k))
  }
  if (Array.isArray(before) && Array.isArray(after)) {
    const length = Math.max(before.length, after.length)
    return Array.from({ length }, (_, i) => diffJson(before[i], after[i], `${path}[${i}]`)).flat()
  }
  return JSON.stringify(before) === JSON.stringify(after) ? [] : [{ path, before, after }]
}
