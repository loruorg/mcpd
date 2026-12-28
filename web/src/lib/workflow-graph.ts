/**
 * A definition as a picture: where each step goes, what joins them, and, for a
 * run, how far each one has got. All of it is computed from the stored
 * document and the run's own rows. Nothing about it is stored.
 */

import type { Run, RunDetail, StepAttempt } from '@/generated/types'

/** A node of a definition's body, as far as a drawing reads it. */
export interface StepNode {
  id: string
  kind: string
  when?: unknown
  branches?: StepNode[]
  body?: StepNode
}

/** The top-level steps of a definition's body. */
export const stepsOf = (body: unknown): StepNode[] =>
  (body as { steps?: StepNode[] } | null | undefined)?.steps ?? []

/** What a node holds: the branches of a `parallel`, the body of a fan-out or a loop. */
export const insideOf = (node: StepNode): StepNode[] => node.branches ?? (node.body ? [node.body] : [])

export interface Placed {
  /** `charge`, or `checks/fraud` for a step inside `checks`. */
  key: string
  node: StepNode
  /** The step it is inside, when it is inside one. */
  within?: StepNode
  x: number
  y: number
}

export interface Graph {
  nodes: Placed[]
  /** SVG paths, from the foot of one box to the head of the next. */
  edges: string[]
  width: number
  height: number
}

export const BOX = { width: 156, height: 46 }
const GAP = { x: 12, y: 26 }

/** One step under another, a container above what it holds, branches side by side. */
export function layout(steps: StepNode[]): Graph {
  const rows: { node: StepNode; within?: StepNode }[][] = steps.flatMap((node) => {
    const inside = insideOf(node).map((n) => ({ node: n, within: node }))
    return inside.length ? [[{ node }], inside] : [[{ node }]]
  })
  const widest = Math.max(1, ...rows.map((r) => r.length))
  const width = widest * BOX.width + (widest - 1) * GAP.x
  const placed = rows.map((row, r) => {
    const left = (width - (row.length * BOX.width + (row.length - 1) * GAP.x)) / 2
    return row.map(
      ({ node, within }, i): Placed => ({
        key: within ? `${within.id}/${node.id}` : node.id,
        node,
        within,
        x: left + i * (BOX.width + GAP.x),
        y: r * (BOX.height + GAP.y),
      }),
    )
  })
  const edges = placed.slice(1).flatMap((row, r) => placed[r].flatMap((from) => row.map((to) => edge(from, to))))
  const height = rows.length ? rows.length * BOX.height + (rows.length - 1) * GAP.y : 0
  return { nodes: placed.flat(), edges, width, height }
}

function edge(from: Placed, to: Placed): string {
  const [x1, y1] = [from.x + BOX.width / 2, from.y + BOX.height]
  const [x2, y2] = [to.x + BOX.width / 2, to.y]
  const mid = (y1 + y2) / 2
  return `M${x1} ${y1}C${x1} ${mid} ${x2} ${mid} ${x2} ${y2}`
}

/** The box a step key belongs to: `each[3]` and `poll[2]/check` are one body each. */
export function boxOf(stepKey: string, steps: StepNode[]): string {
  const [, root, index, inner] = /^([^[/]+)(\[\d+\])?(?:\/(.+))?$/.exec(stepKey) ?? []
  if (!root || (!index && !inner)) return stepKey
  return `${root}/${inner ?? steps.find((s) => s.id === root)?.body?.id ?? ''}`
}

export type Tone = 'none' | 'live' | 'done' | 'bad' | 'off'
export interface NodeState {
  word: string
  tone: Tone
}

const TONE: Record<StepAttempt['status'], Tone> = {
  pending: 'live',
  leased: 'live',
  started: 'live',
  orphaned: 'bad',
  suspended: 'live',
  succeeded: 'done',
  failed: 'bad',
  timed_out: 'bad',
  skipped: 'off',
}
/** A child run's status as that of the step it stands for. */
const CHILD: Record<Run['status'], StepAttempt['status']> = {
  running: 'started',
  succeeded: 'succeeded',
  failed: 'failed',
  cancelled: 'failed',
  timed_out: 'timed_out',
}
const words = (v: string) => v.replace(/_/g, ' ')

/**
 * How far each box has got, by box key. A child run stands where its step's
 * attempt would, so `children` are read as the attempts they are in place of.
 */
export function statesOf(steps: StepNode[], detail: RunDetail, children: Run[] = []): Map<string, NodeState> {
  const { run } = detail
  const latest = new Map<string, StepAttempt>()
  for (const a of detail.attempts) {
    if (a.attempt >= (latest.get(a.step_key)?.attempt ?? -1)) latest.set(a.step_key, a)
  }
  const byBox = new Map<string, StepAttempt['status'][]>()
  const put = (stepKey: string, status: StepAttempt['status']) => {
    const box = boxOf(stepKey, steps)
    byBox.set(box, [...(byBox.get(box) ?? []), status])
  }
  for (const a of latest.values()) put(a.step_key, a.status)
  for (const c of children) if (c.parent_step_key) put(c.parent_step_key, CHILD[c.status])
  const waiting = new Set(detail.waits.map((w) => boxOf(w.step_key, steps)))
  const states = new Map<string, NodeState>()

  steps.forEach((step, index) => {
    const reached = placeState(step, index, detail)
    const own = byBox.get(step.id)
    states.set(
      step.id,
      waiting.has(step.id) ? { word: 'waiting', tone: 'live' } : own ? stateOf(own) : reached,
    )
    for (const inner of insideOf(step)) {
      const key = `${step.id}/${inner.id}`
      const rows = byBox.get(key)
      states.set(
        key,
        waiting.has(key)
          ? { word: 'waiting', tone: 'live' }
          : rows
            ? stateOf(rows)
            : skippedOrUnreached(states.get(step.id)!),
      )
    }
  })
  return states

  /** What the cursor says of a step that keeps no attempt of its own. */
  function placeState(step: StepNode, index: number, d: RunDetail): NodeState {
    if (index > run.cursor.index) return { word: 'not reached', tone: 'none' }
    if (index < run.cursor.index) return { word: 'done', tone: 'done' }
    if (run.status !== 'running') return { word: words(run.status), tone: run.status === 'cancelled' ? 'off' : 'bad' }
    const asleep = step.kind.startsWith('sleep') && d.timers.some((t) => t.step_key === step.id)
    return { word: asleep ? 'sleeping' : 'running', tone: 'live' }
  }
}

const skippedOrUnreached = (container: NodeState): NodeState =>
  container.tone === 'off' ? container : { word: 'not reached', tone: 'none' }

/** One box over the rows it stands for: one step, or each item and iteration of a body. */
function stateOf(rows: StepAttempt['status'][]): NodeState {
  if (rows.length === 1) return { word: words(rows[0]), tone: TONE[rows[0]] }
  const count = (tone: Tone) => rows.filter((status) => TONE[status] === tone).length
  const [live, bad, done] = [count('live'), count('bad'), count('done')]
  const word = [
    [done, 'done'],
    [live, 'running'],
    [bad, 'failed'],
  ]
    .filter(([n]) => n)
    .map(([n, w]) => `${n} ${w}`)
    .join(', ')
  if (!word) return { word: 'skipped', tone: 'off' }
  return { word, tone: live ? 'live' : bad ? 'bad' : 'done' }
}
