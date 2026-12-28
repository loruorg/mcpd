/** The drawing of a definition and the difference between two versions. */

import assert from 'node:assert/strict'
import test from 'node:test'
import { diffDefinitions } from '../src/lib/definition-diff.ts'
import { addDelta } from '../src/lib/live-output.ts'
import { boxOf, layout, statesOf } from '../src/lib/workflow-graph.ts'

const task = (id, more = {}) => ({ kind: 'task', id, ...more })
const steps = [
  task('fetch'),
  { kind: 'parallel', id: 'checks', branches: [task('fraud'), task('stock')] },
  { kind: 'foreach', id: 'each', body: task('one') },
  { kind: 'loop', id: 'poll', body: task('check') },
  { kind: 'wait_event', id: 'approval' },
  task('send'),
]

test('a container is drawn over what it holds and branches side by side', () => {
  const g = layout(steps)
  const at = Object.fromEntries(g.nodes.map((n) => [n.key, n]))
  assert.deepEqual(
    g.nodes.map((n) => n.key),
    ['fetch', 'checks', 'checks/fraud', 'checks/stock', 'each', 'each/one', 'poll', 'poll/check', 'approval', 'send'],
  )
  assert.equal(at['checks/fraud'].y, at['checks/stock'].y)
  assert.ok(at['checks/fraud'].x < at['checks/stock'].x)
  assert.ok(at['checks'].y < at['checks/fraud'].y)
  // One line into each branch and one out of each, one between single steps.
  assert.equal(g.edges.length, 10)
  assert.deepEqual(layout([]), { nodes: [], edges: [], width: 156, height: 0 })
})

test('a step key names its box', () => {
  assert.deepEqual(
    ['fetch', 'checks/fraud', 'each[3]', 'poll[2]/check'].map((k) => boxOf(k, steps)),
    ['fetch', 'checks/fraud', 'each/one', 'poll/check'],
  )
})

const detail = (index, attempts, more = {}) => ({
  run: { status: 'running', cursor: { index } },
  attempts: attempts.map(([step_key, status, attempt = 0]) => ({ step_key, status, attempt })),
  waits: [],
  timers: [],
  ...more,
})
const words = (d) => Object.fromEntries([...statesOf(steps, d)].map(([k, s]) => [k, s.word]))

test('each box says how far it has got', () => {
  const mid = words(
    detail(2, [
      ['fetch', 'failed'],
      ['fetch', 'succeeded', 1],
      ['checks/fraud', 'succeeded'],
      ['checks/stock', 'skipped'],
      ['each[0]', 'succeeded'],
      ['each[1]', 'started'],
      ['each[2]', 'failed'],
    ]),
  )
  assert.deepEqual(mid, {
    fetch: 'succeeded',
    checks: 'done',
    'checks/fraud': 'succeeded',
    'checks/stock': 'skipped',
    each: 'running',
    'each/one': '1 done, 1 running, 1 failed',
    poll: 'not reached',
    'poll/check': 'not reached',
    approval: 'not reached',
    send: 'not reached',
  })
  const nested = [{ kind: 'foreach', id: 'each', body: { kind: 'subworkflow', id: 'one' } }]
  const kids = [
    { parent_step_key: 'each[0]', status: 'succeeded' },
    { parent_step_key: 'each[1]', status: 'running' },
  ]
  assert.equal(statesOf(nested, detail(0, []), kids).get('each/one').word, '1 done, 1 running')
  const asks = detail(1, [['checks/fraud', 'suspended']], { waits: [{ step_key: 'checks/fraud' }] })
  assert.equal(words(asks)['checks/fraud'], 'waiting')
  assert.equal(words(detail(4, [], { waits: [{ step_key: 'approval' }] })).approval, 'waiting')
  const ended = detail(3, [['poll[0]/check', 'failed']])
  ended.run.status = 'failed'
  assert.equal(words(ended).poll, 'failed')
})

test('a difference names the step and the field', () => {
  const before = { steps: [task('a', { input: { n: 1 } }), task('b'), task('c')], limits: { max_steps: 3 } }
  const after = {
    steps: [task('c'), task('a', { input: { n: 2 } }), { kind: 'parallel', id: 'p', branches: [task('b')] }],
    limits: { max_steps: 5 },
  }
  const d = diffDefinitions(before, after)
  assert.deepEqual(
    d.steps.map((s) => [s.id, s.change]),
    [
      ['c', 'moved'],
      ['a', 'changed'],
      ['p', 'added'],
      ['b', 'moved'],
    ],
  )
  assert.deepEqual(d.steps[1].fields, [{ path: 'input.n', before: 1, after: 2 }])
  assert.deepEqual(d.rest, [{ path: 'limits.max_steps', before: 3, after: 5 }])
  assert.deepEqual(diffDefinitions(before, before), { steps: [], rest: [] })
})

test('a step put in between moves nothing', () => {
  const d = diffDefinitions({ steps: [task('a'), task('b')] }, { steps: [task('a'), task('x'), task('b')] })
  assert.deepEqual(d.steps, [{ id: 'x', change: 'added', fields: [] }])
})

test('what an attempt said is joined, and another attempt starts over', () => {
  const delta = (attempt, ...items) => ({ n: 1, step_key: 'draft', attempt, index: 0, items, at: '' })
  const said = [delta(0, 'Hel', 'lo'), delta(0, { tool: 'search' }, 'more'), delta(1, 'again')].reduce(addDelta, {})
  assert.deepEqual(said, { 'draft/0': 'Hello\n{"tool":"search"}\nmore', 'draft/1': 'again' })
})
