import { afterEach, describe, expect, it, vi } from 'vitest'
import { Mcpd } from '../src/index.js'
import { scopedKeys, scopeOf } from '../src/keys.js'
import { Transport } from '../src/transport.js'
import { fakeFetch } from './helpers.js'

const SIGNUP: Record<string, string> = {
  MCPD_API_KEY: 'ingest',
  MCPD_READ_KEY: 'read',
  MCPD_WRITE_KEY: 'write',
  MCPD_EXECUTE_KEY: 'execute',
  MCPD_WORKER_KEY: 'worker',
}
const env = (name: string): string | undefined => SIGNUP[name]

describe('one key for each scope', () => {
  afterEach(() => vi.unstubAllEnvs())

  it.each([
    ['POST', '/v1/ingest', 'ingest'],
    ['GET', '/v1/api/traces?limit=1', 'read'],
    ['POST', '/v1/api/spans/query', 'read'],
    ['POST', '/v1/api/experiments', 'write'],
    ['POST', '/v1/api/experiments/exp-1/score', 'write'],
    ['PUT', '/v1/api/prompts/a%2Fb/labels/production', 'write'],
    ['POST', '/v1/api/runs/run-1/cancel', 'execute'],
    ['DELETE', '/v1/api/schedules/nightly', 'execute'],
    ['POST', '/v1/api/steps/lease-1/complete', 'worker'],
    ['DELETE', '/v1/api/traces/abc', 'ingest'],
  ])('%s %s carries the %s key', (method, path, key) => {
    const keys: Partial<Record<string, string>> = scopedKeys('ingest', {}, env)
    expect(keys[scopeOf(method, path) ?? ''] ?? 'ingest').toBe(key)
  })

  it('sends the key of the scope from every method', async () => {
    const http = fakeFetch([{ status: 200, body: {} }])
    const transport = new Transport({
      endpoint: 'http://daemon.test',
      apiKey: 'ingest',
      scopedKeys: scopedKeys('ingest', {}, env),
      timeoutMs: 1_000,
      fetchImpl: http.fetch,
      diagnostics: { report: () => {} },
    })
    await transport.ingest({}, 'batch-1')
    await transport.get('/v1/api/traces', { limit: 1 })
    await transport.post('/v1/api/experiments', {})
    await transport.put('/v1/api/schedules/nightly', {})
    expect(http.calls.map((call) => call.headers['authorization'])).toEqual([
      'Bearer ingest',
      'Bearer read',
      'Bearer write',
      'Bearer execute',
    ])
  })

  it('lets a key in code beat the environment', () => {
    expect(scopedKeys('code', {}, env).read).toBe('code')
    expect(scopedKeys('code', { read: 'mine' }, env)).toMatchObject({ read: 'mine', write: 'code' })
    // The variable's own value, passed by hand, is still the variable's.
    expect(scopedKeys('ingest', {}, env).read).toBe('read')
  })

  it('reads with the environment of `mcpd signup`', async () => {
    for (const [name, value] of Object.entries(SIGNUP)) vi.stubEnv(name, value)
    const http = fakeFetch([{ status: 200, body: { traces: [], total: 0 } }])
    const mcpd = new Mcpd({ endpoint: 'http://daemon.test', fetch: http.fetch })
    await mcpd.listTraces()
    await mcpd.shutdown()
    expect(http.calls[0]?.headers['authorization']).toBe('Bearer read')
  })
})
