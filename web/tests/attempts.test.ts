/** The failed tries of a model call, grouped under the one that settled it. */
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { buildTree, flatten, stepFailed } from '../src/components/app/trace-tree.ts'

const at = (s: number) => new Date(Date.UTC(2026, 2, 1, 0, 0, s)).toISOString()
let n = 0
const step = (from: number, to: number, more: Record<string, unknown> = {}) => ({
  trace_id: 't',
  span_id: String(++n),
  parent_span_id: 'root',
  name: 'answer',
  kind: 'model_generation',
  status: 'ok',
  start_time: at(from),
  end_time: at(to),
  input: { q: 1 },
  ...more,
})
const root = { ...step(0, 60), span_id: 'root', parent_span_id: undefined, kind: 'agent_run', name: 'run' }
const rows = (...steps: unknown[]) =>
  flatten(buildTree([root, ...steps] as never), new Set()).map((r) => [r.span.span_id, r.depth, r.attempt?.n, r.attempt?.of])

test('a retry and a fallback are one call', () => {
  const [a, b, c, d] = [
    step(0, 1, { status: 'error', model: 'x' }),
    step(2, 3, { status: 'error', model: 'x' }),
    step(4, 5, { model: 'y' }),
    step(6, 7, { input: { q: 2 } }),
  ]
  const inner = step(4, 5, { parent_span_id: c.span_id, kind: 'model_step' })
  assert.deepEqual(rows(a, b, c, inner, d), [
    ['root', 0, undefined, undefined],
    [c.span_id, 1, 3, 3],
    [a.span_id, 2, 1, 3],
    [b.span_id, 2, 2, 3],
    [inner.span_id, 2, undefined, undefined],
    [d.span_id, 1, undefined, undefined],
  ])
  const last = flatten(buildTree([root, a, b, c] as never), new Set()).find((r) => r.span.span_id === c.span_id)
  assert.equal(last?.attempt?.after, 'x', 'the model before the fallback')
})

test('calls that only look alike stay apart', () => {
  const failed = { status: 'error' }
  for (const [why, a, b] of [
    ['the first one answered', step(0, 1), step(2, 3)],
    ['they were asked different things', step(0, 1, failed), step(2, 3, { input: { q: 2 } })],
    ['they ran at the same time', step(0, 4, failed), step(1, 3)],
    ['a tool is not a model call', step(0, 1, { ...failed, kind: 'tool_call' }), step(2, 3, { kind: 'tool_call' })],
    ['nothing was recorded but two names', step(0, 1, { ...failed, input: undefined }), step(2, 3, { input: undefined, name: 'other' })],
  ] as const) {
    assert.ok(rows(a, b).every((r) => r[2] === undefined), why)
  }
})

test('a failure that the agent handled still marks the step', () => {
  const failed = (more: Record<string, unknown>) => stepFailed(step(1, 2, more) as never)
  assert.equal(failed({ outcome: 'succeeded' }), false)
  assert.equal(failed({ outcome: 'failed', error: { message: 'Exit code 1' } }), true)
  assert.equal(failed({ status: 'error' }), true)
})
