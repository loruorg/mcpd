import { expect, it } from 'vitest'
import { Mcpd, Worker, workflow } from '../src/index.js'
import type { StepHandler, StepOutcome } from '../src/index.js'
import { fakeFetch } from './helpers.js'

const lease = (more: object = {}) => ({
  lease_id: 'lease-1', run_id: 'run-1', project: 'test', definition_id: 'pay', definition_version: 1,
  step_key: 'pay', kind: 'task', attempt: 0, effect: 'at_least_once', expires_at: '2026-09-01T10:00:00Z',
  idempotency_key: 'k', input: { amount: 9 }, prior: {}, state: {}, correlation: { project: 'test' },
  trace_id: 'a1'.repeat(16), span_id: 'b2'.repeat(8), parent_span_id: 'c3'.repeat(8), ...more,
})

/** Serve one lease with `body` and answer what was posted to complete it. */
async function serve(body: StepHandler, more?: object) {
  const fake = fakeFetch([
    { status: 200, body: { leases: [lease(more)] } },
    { status: 200, body: { expires_at: '2026-09-01T10:00:30Z', reclaimed: false } },
    { status: 200, body: { run_status: 'running', next: 'idle' } },
  ])
  const mcpd = new Mcpd({ endpoint: 'http://daemon.test', project: 'test', fetch: fake.fetch, flushOnExit: false })
  const outcomes: StepOutcome[] = []
  const worker = new Worker(mcpd, { waitMs: 0, onStepEnd: (_ctx, outcome) => outcomes.push(outcome) })
  worker.register(workflow({ id: 'pay' }).step('pay', body))
  await worker.claim(1)
  await worker.drain()
  await mcpd.shutdown()
  return { url: fake.calls[2]?.url, posted: fake.calls[2]?.body, outcomes, stats: worker.stats() }
}

it('suspends a step with what it asks, what it keeps and what it had collected', async () => {
  const { url, posted, outcomes, stats } = await serve((ctx) => {
    ctx.setState({ asked: true })
    ctx.suspend({
      message: 'Pay 9?', timeoutMs: 60_000, payloadSchema: { required: ['byWhom'], minLength: 1 },
      keep: { quoteId: 'q1' }, event: 'paid', key: 'o1', acceptParked: false, onTimeout: 'continue',
    })
  })
  expect(url).toContain('/lease-1/complete')
  expect(posted).toEqual({
    output: { quoteId: 'q1' },
    state: { asked: true },
    wait: {
      message: 'Pay 9?', timeout_ms: 60_000, payload_schema: { required: ['byWhom'], minLength: 1 },
      event: 'paid', key: 'o1', accept_parked: false, on_timeout: 'continue',
    },
  })
  expect(outcomes).toEqual([{ status: 'suspended' }])
  expect([stats.completed, stats.failed]).toEqual([0, {}])
})

it('goes on with the answer, and ends the run when it says so', async () => {
  const resume = { payload: { byWhom: 'ann' }, event_id: 'e1', timed_out: false, output: { quoteId: 'q1' } }
  const { posted } = await serve((ctx) => {
    const answer = ctx.resume ?? ctx.suspend({ timeoutMs: 1 })
    ctx.endRun()
    return { payload: answer.payload, kept: answer.output, timedOut: answer.timedOut }
  }, { attempt: 1, resume })
  expect(posted).toEqual({
    output: { payload: { byWhom: 'ann' }, kept: { quoteId: 'q1' }, timedOut: false },
    end_run: true,
  })
})

it('writes a child run and a wait as branches and a child run as a body', () => {
  const doc = workflow({ id: 'w' })
    .parallel('all', (b) =>
      b.subworkflow('legal', { definition: 'review', version: 2, input: '${input}' }).waitFor('sign', { event: 'signed', key: 'k', timeoutMs: 5 }),
    )
    .foreach('each', { over: 'input.items', maxItems: 9 }, (b) => b.subworkflow('one', { definition: 'item' }))
    .loop('poll', { maxIterations: 3 }, (b) => b.subworkflow('ask', { definition: 'ask' }))
    .document()
  expect((doc.body as { steps: unknown[] }).steps).toEqual([
    { kind: 'parallel', id: 'all', branches: [
      { kind: 'subworkflow', id: 'legal', definition: 'review', version: 2, input: '${input}' },
      { kind: 'wait_event', id: 'sign', event: 'signed', key: 'k', timeout_ms: 5 },
    ] },
    { kind: 'foreach', id: 'each', over: 'input.items', max_items: 9, body: { kind: 'subworkflow', id: 'one', definition: 'item' } },
    { kind: 'loop', id: 'poll', max_iterations: 3, body: { kind: 'subworkflow', id: 'ask', definition: 'ask' } },
  ])
})
