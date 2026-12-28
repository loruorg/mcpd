import { describe, expect, it } from 'vitest'
import { Mcpd, WouldRepeatError } from '../src/index.js'
import { fakeFetch } from './helpers.js'

function client(status: number, body: unknown) {
  const fake = fakeFetch([{ status, body }])
  const mcpd = new Mcpd({ endpoint: 'http://daemon.test', project: 'test', fetch: fake.fetch, flushOnExit: false })
  return { fake, mcpd }
}

describe('runs.rerun', () => {
  it('sends what it was given and nothing else', async () => {
    const { fake, mcpd } = client(200, { run_id: 'run-2', rerun_of: 'run-1', rerun_from: 'draft' })
    const run = await mcpd.runs.rerun('run-1', {
      fromStep: 'draft',
      input: { orderId: 7 },
      version: 3,
      repeatAtMostOnce: true,
      idempotencyKey: 'click-1',
    })
    await mcpd.runs.rerun('run-1')
    expect(fake.calls[0]?.url).toBe('http://daemon.test/v1/api/runs/run-1/rerun')
    expect(fake.calls[0]?.body).toEqual({
      from_step: 'draft',
      input: { orderId: 7 },
      version: 3,
      repeat_at_most_once: true,
      idempotency_key: 'click-1',
    })
    expect(fake.calls[1]?.body).toEqual({})
    expect([run.rerunOf, run.rerunFrom]).toEqual(['run-1', 'draft'])
    await mcpd.runs.list({ rerunOf: 'run-1' })
    expect(fake.calls[2]?.url).toContain('rerun_of=run-1')
    await mcpd.shutdown()
  })

  it('names the steps that would run twice', async () => {
    const { mcpd } = client(409, { error: 'would_repeat', message: 'would repeat charge', steps: ['charge'] })
    const error = await mcpd.runs.rerun('run-1').catch((e: unknown) => e)
    expect(error).toBeInstanceOf(WouldRepeatError)
    expect((error as WouldRepeatError).steps).toEqual(['charge'])
    await mcpd.shutdown()
  })
})
