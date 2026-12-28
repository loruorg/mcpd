import { describe, expect, it } from 'vitest'
import { ExperimentNotPassedError, Mcpd, UndeclaredToolError, passMarks } from '../src/index.js'
import type { FetchLike } from '../src/index.js'
import { TestClient } from '../src/testing.js'

interface Call {
  method: string
  url: string
  body: unknown
}

/** A daemon that answers by method and path, and records every request. */
function daemon(routes: Record<string, (body: unknown) => { status?: number; body: unknown }>) {
  const calls: Call[] = []
  const fetch: FetchLike = async (url, init) => {
    const method = init.method ?? 'GET'
    const body = typeof init.body === 'string' ? JSON.parse(init.body) : undefined
    calls.push({ method, url, body })
    const path = new URL(url).pathname
    const route = routes[`${method} ${path}`]
    if (route === undefined) return new Response('{"error":"no route"}', { status: 404 })
    const answer = route(body)
    return new Response(JSON.stringify(answer.body), {
      status: answer.status ?? 200,
      headers: { 'content-type': 'application/json' },
    })
  }
  return { fetch, calls }
}

const RESULTS = {
  experiment_id: 'exp1',
  items: [{ trace_id: 't1', item_id: 'a', status: 'ok', scores: { exact_match: 1 } }],
  scorers: [{ scorer_id: 'exact_match', n: 2, mean: 0.5, min: 0, max: 1, direction: 'higher_is_better' }],
  runs: 3,
  failed: 1,
}

function experimentRoutes(items: unknown[]) {
  return {
    'POST /v1/api/experiments': (body: unknown) => ({
      body: { ...(body as object), experiment_id: 'exp1' },
    }),
    'GET /v1/api/datasets/ds1/items': () => ({ body: items }),
    'POST /v1/api/experiments/exp1/score': () => ({
      body: { traces_scored: 3, scores_written: 3, skipped: [], scores: [] },
    }),
    'GET /v1/api/experiments/exp1/results': () => ({ body: RESULTS }),
  }
}

const ITEMS = [
  { item_id: 'a', dataset_id: 'ds1', input: { question: 'capital of France', userName: 'ada' } },
  { item_id: 'b', dataset_id: 'ds1', input: { question: 'boom' } },
  { item_id: 'c', dataset_id: 'ds1', input: { question: 'capital of Spain' } },
]

describe('experiment reads and writes', () => {
  it('sends each on its path with its body', async () => {
    const fake = daemon({
      'GET /v1/api/traces/t1/trajectory': () => ({
        body: { trace_id: 't1', steps: [], tool_sequence: ['search'], step_count: 1, tool_count: 1, error_count: 0, goal_reached: true },
      }),
      ...experimentRoutes(ITEMS),
      'GET /v1/api/traces': () => ({ body: { traces: [], page: { has_more: false } } }),
    })
    const mcpd = new Mcpd({ endpoint: 'http://daemon.test', project: 'p', fetch: fake.fetch, flushOnExit: false })

    const trajectory = await mcpd.getTrajectory('t1')
    expect(trajectory.toolSequence).toEqual(['search'])
    const items = await mcpd.listDatasetItems('ds1', { limit: 10 })
    expect(items[0]?.input).toEqual({ question: 'capital of France', userName: 'ada' })
    await mcpd.createExperiment({
      experimentId: '', name: 'n', datasetId: 'ds1', status: 'pending', itemCount: 0,
      correlation: { project: '' }, metadata: { promptVersion: 3 },
    })
    await mcpd.scoreExperiment('exp1', ['json_schema'], { jsonSchema: { required: ['userName'] } })
    const results = await mcpd.experimentResults('exp1')
    expect(results.items[0]?.scores).toEqual({ exact_match: 1 })
    expect(results.scorers[0]?.scorerId).toBe('exact_match')
    await mcpd.listTraces({ experimentId: 'exp1', preview: true })

    expect(fake.calls.map((c) => `${c.method} ${c.url}`)).toEqual([
      'GET http://daemon.test/v1/api/traces/t1/trajectory?project=p',
      'GET http://daemon.test/v1/api/datasets/ds1/items?limit=10',
      'POST http://daemon.test/v1/api/experiments',
      'POST http://daemon.test/v1/api/experiments/exp1/score?project=p',
      'GET http://daemon.test/v1/api/experiments/exp1/results?project=p',
      'GET http://daemon.test/v1/api/traces?project=p&experiment_id=exp1&preview=true',
    ])
    expect(fake.calls[2]?.body).toEqual({
      experiment_id: '', name: 'n', dataset_id: 'ds1', status: 'pending', item_count: 0,
      correlation: { project: 'p' }, metadata: { promptVersion: 3 },
    })
    expect(fake.calls[3]?.body).toEqual({
      scorers: ['json_schema'],
      config: { json_schema: { required: ['userName'] } },
    })
    await mcpd.shutdown()
  })
})

describe('runExperiment', () => {
  it('runs every case in its own span, records an error and carries on, then scores', async () => {
    const fake = daemon(experimentRoutes(ITEMS))
    const mcpd = new TestClient({ endpoint: 'http://daemon.test', project: 'p', fetch: fake.fetch, sample: 0 })

    const results = await mcpd.runExperiment(
      'ds1',
      async (input) => {
        const question = (input as { question: string }).question
        if (question === 'boom') throw new Error('the model refused')
        await mcpd.withSpan('lookup', () => undefined)
        return question.endsWith('France') ? 'Paris' : 'Madrid'
      },
      { name: 'capitals-v2', scorers: ['exact_match'], metadata: { prompt: 'v2' } },
    )
    expect(results.runs).toBe(3)

    const roots = await mcpd.spans({ name: 'capitals-v2' })
    expect(roots).toHaveLength(3)
    const byItem = new Map(roots.map((s) => [(s.attributes as Record<string, string>)['mcpd.dataset_item_id'], s]))
    for (const span of roots) {
      expect(span.kind).toBe('agent_run')
      expect(span.correlation.experimentId).toBe('exp1')
      expect(span.parentSpanId).toBeUndefined()
    }
    expect(byItem.get('a')?.input).toEqual({ question: 'capital of France', userName: 'ada' })
    expect(byItem.get('a')?.output).toBe('Paris')
    expect(byItem.get('a')?.status).toBe('ok')
    expect(byItem.get('b')?.status).toBe('error')
    expect(byItem.get('b')?.error?.message).toBe('the model refused')
    expect(byItem.get('c')?.output).toBe('Madrid')
    // A span the target opens is a child of its case's run.
    const lookups = await mcpd.spans({ name: 'lookup' })
    expect(lookups.map((s) => s.parentSpanId).sort()).toEqual(
      [byItem.get('a')?.spanId, byItem.get('c')?.spanId].sort(),
    )

    const posts = fake.calls.filter((c) => c.url === 'http://daemon.test/v1/api/experiments')
    expect(posts).toHaveLength(2)
    expect(posts[0]?.body).toMatchObject({
      experiment_id: '', name: 'capitals-v2', dataset_id: 'ds1', status: 'running',
      correlation: { project: 'p' }, metadata: { prompt: 'v2' },
    })
    expect((posts[0]?.body as { started_at?: string }).started_at).toMatch(/^\d{4}-/)
    expect(posts[1]?.body).toMatchObject({
      experiment_id: 'exp1', status: 'succeeded', item_count: 3, summary: { exact_match: 0.5 },
    })
    expect((posts[1]?.body as { finished_at?: string }).finished_at).toMatch(/^\d{4}-/)
    const score = fake.calls.find((c) => c.url.includes('/score'))
    expect(score?.body).toEqual({ scorers: ['exact_match'] })
    expect(fake.calls.find((c) => c.url.includes('/items'))?.url).toBe(
      'http://daemon.test/v1/api/datasets/ds1/items?limit=5000',
    )
    await mcpd.shutdown()
  })

  it('never has more than `concurrency` targets in flight', async () => {
    const many = Array.from({ length: 12 }, (_, i) => ({ item_id: `i${i}`, dataset_id: 'ds1', input: i }))
    const fake = daemon(experimentRoutes(many))
    const mcpd = new TestClient({ endpoint: 'http://daemon.test', project: 'p', fetch: fake.fetch })
    let inFlight = 0
    let most = 0
    await mcpd.runExperiment(
      'ds1',
      async (input) => {
        inFlight++
        most = Math.max(most, inFlight)
        await new Promise((r) => setTimeout(r, 5))
        inFlight--
        return input
      },
      { concurrency: 3 },
    )
    expect(most).toBe(3)
    expect(await mcpd.spans({ name: 'ds1' })).toHaveLength(12)
    await mcpd.shutdown()
  })

  it('marks the experiment failed and throws when a read fails', async () => {
    const routes = experimentRoutes(ITEMS) as Record<string, (body: unknown) => { status?: number; body: unknown }>
    routes['GET /v1/api/datasets/ds1/items'] = () => ({ status: 403, body: { error: 'dataset belongs to another project' } })
    const fake = daemon(routes)
    const mcpd = new TestClient({ endpoint: 'http://daemon.test', project: 'p', fetch: fake.fetch })
    let called = false
    await expect(
      mcpd.runExperiment('ds1', () => {
        called = true
      }),
    ).rejects.toThrow(/403/)
    expect(called).toBe(false)
    const posts = fake.calls.filter((c) => c.url === 'http://daemon.test/v1/api/experiments')
    expect(posts.map((p) => (p.body as { status: string }).status)).toEqual(['running', 'failed'])
    expect((posts[1]?.body as { error?: string }).error).toMatch(/403/)
    await mcpd.shutdown()
  })

  it('refuses a concurrency below 1 and a disabled client before any request', async () => {
    const fake = daemon(experimentRoutes(ITEMS))
    const mcpd = new TestClient({ endpoint: 'http://daemon.test', project: 'p', fetch: fake.fetch })
    await expect(mcpd.runExperiment('ds1', () => 1, { concurrency: 0 })).rejects.toThrow(/at least 1/)
    const off = new Mcpd({ endpoint: 'http://daemon.test', project: 'p', fetch: fake.fetch, enabled: false, flushOnExit: false })
    await expect(off.runExperiment('ds1', () => 1)).rejects.toThrow(/enabled/)
    expect(fake.calls).toHaveLength(0)
    await mcpd.shutdown()
  })
})

describe('conversations, versions and paging', () => {
  it('runs the pinned version, sends turns in order on one thread and stops at a failed turn', async () => {
    const turns = (...inputs: string[]) => inputs.map((input) => ({ input }))
    const items = [
      { item_id: 'talk', dataset_id: 'ds1', input: null, turns: turns('one', 'two', 'three') },
      { item_id: 'cut', dataset_id: 'ds1', input: null, turns: turns('boom', 'never') },
    ]
    const routes = {
      ...experimentRoutes(items),
      'POST /v1/api/experiments': (body: unknown) => ({
        body: { ...(body as object), experiment_id: 'exp1', dataset_version: 7 },
      }),
    }
    const fake = daemon(routes)
    const mcpd = new TestClient({ endpoint: 'http://daemon.test', project: 'p', fetch: fake.fetch })
    const seen: string[] = []
    await mcpd.runExperiment(
      'ds1',
      async (input) => {
        const now = mcpd.currentCase()
        seen.push(`${now?.item.itemId}/${now?.turn}/${String(input)}`)
        await new Promise((r) => setTimeout(r, 1))
        if (input === 'boom') throw new Error('no')
        return input
      },
      { passMarks: passMarks({ gates: ['no_errors'] }), baselineId: 'exp0' },
    )
    expect(seen.filter((s) => s.startsWith('talk'))).toEqual(['talk/1/one', 'talk/2/two', 'talk/3/three'])
    expect(seen.filter((s) => s.startsWith('cut'))).toEqual(['cut/1/boom'])
    expect(mcpd.currentCase()).toBeUndefined()
    const spans = (await mcpd.spans({ name: 'ds1' })).filter((s) => s.correlation.threadId === 'exp1:talk')
    expect(spans.map((s) => (s.attributes as Record<string, unknown>)['mcpd.dataset_turn'])).toEqual([1, 2, 3])
    expect(new Set(spans.map((s) => s.traceId)).size).toBe(3)
    expect(fake.calls.find((c) => c.url.includes('/items'))?.url).toContain('version=7')
    const created = fake.calls.find((c) => c.url.endsWith('/v1/api/experiments'))
    expect(created?.body).toMatchObject({
      pass_marks: { gates: ['no_errors'], thresholds: [] }, baseline_id: 'exp0',
    })
    await mcpd.shutdown()
  })

  it('follows a cursor until every run is scored', async () => {
    const pages = [
      { traces_scored: 2, scores_written: 2, next_cursor: 't2', skipped: [], scores: [] },
      { traces_scored: 1, scores_written: 0, skipped: [{ scorer_id: 'x', trace_id: 't3', reason: 'r' }], scores: [] },
    ]
    const fake = daemon({ 'POST /v1/api/experiments/exp1/score': () => ({ body: pages.shift() }) })
    const mcpd = new TestClient({ endpoint: 'http://daemon.test', project: 'p', fetch: fake.fetch })
    const total = await mcpd.scoreExperiment('exp1', ['x'])
    expect([total.tracesScored, total.scoresWritten, total.skipped.length]).toEqual([3, 2, 1])
    expect(fake.calls.map((c) => c.body)).toEqual([{ scorers: ['x'] }, { scorers: ['x'], cursor: 't2' }])
    await mcpd.shutdown()
  })
})

describe('assertPassed', () => {
  const verdict = (status: string, marks: unknown[]) => ({ status, marks, decided_at: '2026-01-01T00:00:00Z' })
  const mark = (scorer_id: string, passed: boolean, reason: string) => ({
    scorer_id, kind: 'gate', passed, n: 3, missing: 0, reason,
  })

  it('sends the marks, resolves on a pass and names each mark that fails', async () => {
    const answers = [
      verdict('passed', [mark('no_errors', true, 'all 3 scores are 1')]),
      verdict('failed', [mark('no_errors', true, 'fine'), mark('contains', false, 'the worst of 3 scores is 0')]),
      verdict('scored', []),
    ]
    const fake = daemon({ 'POST /v1/api/experiments/exp1/verdict': () => ({ body: answers.shift() }) })
    const mcpd = new TestClient({ endpoint: 'http://daemon.test', project: 'p', fetch: fake.fetch })
    const marks = passMarks({ gates: ['no_errors'], min: { faithfulness: 0.7 }, max: { faithfulness: 0.9, toxicity: 0.1 } })
    expect((await mcpd.assertPassed('exp1', marks)).status).toBe('passed')
    expect(fake.calls[0]).toMatchObject({
      url: 'http://daemon.test/v1/api/experiments/exp1/verdict?project=p',
      body: {
        pass_marks: {
          gates: ['no_errors'],
          thresholds: [{ scorer_id: 'faithfulness', min: 0.7, max: 0.9 }, { scorer_id: 'toxicity', max: 0.1 }],
        },
      },
    })
    const failed = await mcpd.assertPassed('exp1').catch((e: unknown) => e)
    expect(failed).toBeInstanceOf(ExperimentNotPassedError)
    expect((failed as Error).name).toBe('AssertionError')
    expect((failed as Error).message).toContain('contains (gate): the worst of 3 scores is 0')
    expect((failed as Error).message).not.toContain('no_errors')
    expect(fake.calls[1]?.body).toEqual({})
    await expect(mcpd.assertPassed('exp1')).rejects.toThrow(/no pass marks/)
    await mcpd.shutdown()
  })
})

describe('callTool', () => {
  it('answers from the mocks of a case and refuses what they do not declare', async () => {
    const mocks = [
      { tool: 'find', output: { city: 'anywhere' } },
      { tool: 'find', input: { id: 1, by: 'x' }, output: { city: 'Leeds' } },
      { tool: 'refund', error: 'card expired' },
    ]
    const items = [
      { item_id: 'mocked', dataset_id: 'ds1', input: 'mocked', tool_mocks: mocks },
      { item_id: 'none', dataset_id: 'ds1', input: 'none', tool_mocks: [] },
      { item_id: 'real', dataset_id: 'ds1', input: 'real' },
    ]
    const fake = daemon(experimentRoutes(items))
    const mcpd = new TestClient({ endpoint: 'http://daemon.test', project: 'p', fetch: fake.fetch })
    const real: unknown[] = []
    const call = (name: string, input: unknown) =>
      mcpd.callTool(name, input, (i) => {
        real.push([name, i])
        return 'real'
      })
    const told: Record<string, unknown[]> = {}
    await mcpd.runExperiment('ds1', async (input) => {
      const outcomes: unknown[] = []
      for (const [name, args] of [['find', { by: 'x', id: 1 }], ['find', { id: 2 }], ['refund', {}], ['delete', {}]] as const) {
        // Through a span and a task of the target's own: the case is still the case.
        outcomes.push(await mcpd.withSpan('plan', () => call(name, args)).catch((e: unknown) => e))
      }
      told[String(input)] = outcomes
      return 'done'
    })
    expect(told['mocked']?.slice(0, 2)).toEqual([{ city: 'Leeds' }, { city: 'anywhere' }])
    expect((told['mocked']?.[2] as Error).message).toBe('card expired')
    expect(told['mocked']?.[3]).toBeInstanceOf(UndeclaredToolError)
    expect((told['mocked']?.[3] as Error).message).toMatch(/"delete".*find, refund/)
    expect(told['none']?.every((o) => o instanceof UndeclaredToolError)).toBe(true)
    expect(told['real']).toEqual(['real', 'real', 'real', 'real'])
    expect(real).toHaveLength(4)

    const finds = (await mcpd.spans({ name: 'find' })).filter((s) => (s.attributes as Record<string, unknown> | undefined)?.['mcpd.tool_mocked'])
    expect(finds.map((s) => [s.kind, s.output])).toEqual([
      ['tool_call', { city: 'Leeds' }], ['tool_call', { city: 'anywhere' }],
    ])
    const refused = (await mcpd.spans({ name: 'delete' })).filter((s) => s.status === 'error')
    expect(refused).toHaveLength(2)
    expect(await call('find', { id: 1 })).toBe('real')
    await mcpd.shutdown()
  })
})
