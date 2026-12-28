/** Live output: what a body says while it runs, and reading it back (contract section 7.2). */

import { describe, expect, it } from 'vitest'
import { Mcpd, McpdError, Worker, workflow } from '../src/index.js'
import type { AppendDeltas } from '../src/index.js'
import { OutputSender } from '../src/output.js'
import { fakeFetch } from './helpers.js'

function client(fake: ReturnType<typeof fakeFetch>, errors: string[] = []): Mcpd {
  return new Mcpd({
    endpoint: 'http://daemon.test',
    project: 'test',
    fetch: fake.fetch,
    flushIntervalMs: 10_000,
    flushOnExit: false,
    onError: (message) => errors.push(message),
  })
}

const claimed = {
  status: 200,
  body: {
    leases: [
      {
        lease_id: 'lease-1',
        run_id: 'run-1',
        project: 'test',
        definition_id: 'support',
        definition_version: 1,
        step_key: 'draft',
        kind: 'task',
        attempt: 0,
        effect: 'at_least_once',
        expires_at: '2026-09-01T10:00:00Z',
        idempotency_key: 'run-1:draft:0',
        correlation: { project: 'test' },
        trace_id: 'a1'.repeat(16),
        span_id: 'b2'.repeat(8),
        parent_span_id: 'c3'.repeat(8),
      },
    ],
  },
}
const started = { status: 200, body: { expires_at: '2026-09-01T10:00:30Z', reclaimed: false } }
const acked = { status: 200, body: { run_status: 'running', next: 'claim' } }
const calls = (fake: ReturnType<typeof fakeFetch>) =>
  fake.calls.map((c) => c.url.replace('http://daemon.test/v1/api/', ''))

async function serve(fake: ReturnType<typeof fakeFetch>, errors: string[] = []): Promise<void> {
  const mcpd = client(fake, errors)
  const worker = new Worker(mcpd, { workerId: 'w-1', waitMs: 0 }).register(
    workflow({ id: 'support' }).step('draft', (ctx) => {
      ctx.emit('Hel')
      ctx.emit('lo')
      ctx.emit({ userName: 'ada' })
      ctx.emit(' again')
      return 'Hello again'
    }),
  )
  await worker.claim(1)
  await worker.drain()
  await mcpd.shutdown()
}

describe('emit', () => {
  it('sends what the body said, in order and joined, before the step ends', async () => {
    const fake = fakeFetch([claimed, started, { status: 200, body: { next: 3, full: false } }, acked])
    await serve(fake)
    expect(calls(fake)).toEqual([
      'steps/claim',
      'steps/lease-1/started',
      'steps/lease-1/deltas',
      'steps/lease-1/complete',
    ])
    expect(fake.calls[2]?.body).toEqual({ index: 0, items: ['Hello', { userName: 'ada' }, ' again'] })
  })

  it('does not fail the step when the daemon refuses it', async () => {
    const fake = fakeFetch([claimed, started, { status: 404, body: { error: 'not_found', message: 'no' } }, acked])
    const errors: string[] = []
    await serve(fake, errors)
    expect(calls(fake).at(-1)).toBe('steps/lease-1/complete')
    expect(errors).toEqual([])
  })

  it('sends again what did not arrive, and joins nothing to it', async () => {
    const sent: AppendDeltas[] = []
    const sender = new OutputSender(async (deltas) => {
      sent.push(structuredClone(deltas))
      if (sent.length === 1) throw new McpdError('no answer', { retryable: true })
      return { next: deltas.index + deltas.items.length, full: false }
    })
    sender.push('a')
    await expect.poll(() => sent.length).toBe(1)
    sender.push('b')
    await sender.finish()
    sender.push('too late')
    expect(sent).toEqual([
      { index: 0, items: ['a'] },
      { index: 0, items: ['a', 'b'] },
    ])
  })
})

describe('watchOutput', () => {
  it('goes on from the last delta until the run ends', async () => {
    const delta = (n: number, items: unknown[]) => ({
      n,
      step_key: 'draft',
      attempt: 0,
      index: n - 1,
      items,
      at: '2026-09-01T10:00:00Z',
    })
    const fake = fakeFetch([
      { status: 200, body: { deltas: [delta(1, ['Hel'])], next: 1, ended: false } },
      { status: 200, body: { deltas: [delta(2, ['lo', { user_name: 'ada' }])], next: 2, ended: true } },
    ])
    const mcpd = client(fake)
    const said: unknown[] = []
    for await (const d of mcpd.runs.watchOutput('run-1')) said.push(d.stepKey, ...d.items)
    expect(said).toEqual(['draft', 'Hel', 'draft', 'lo', { user_name: 'ada' }])
    expect(calls(fake)).toEqual([
      'runs/run-1/deltas?after=0&wait_ms=20000',
      'runs/run-1/deltas?after=1&wait_ms=20000',
    ])
    await mcpd.shutdown()
  })
})
