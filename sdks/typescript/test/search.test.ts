import { describe, expect, it } from 'vitest'
import { Mcpd, allOf, anyOf, exists, inTrace, noneOf, someSpan, where } from '../src/index.js'

/** A client whose requests are kept, and answered with `body`. */
function client(body: unknown) {
  const sent: { method: string; url: URL; body: unknown }[] = []
  const mcpd = new Mcpd({
    endpoint: 'http://mcpd.test',
    project: 'support',
    fetch: async (input, init) => {
      sent.push({
        method: init.method ?? 'GET',
        url: new URL(input),
        body: init.body === undefined ? undefined : JSON.parse(String(init.body)),
      })
      return new Response(JSON.stringify(body), { status: 200, headers: { 'content-type': 'application/json' } })
    },
  })
  return { mcpd, sent }
}

const page = { has_more: false }

describe('filters', () => {
  it('build the documents the daemon reads', () => {
    expect(where('metadata.teamName', 'in', ['a', 'b'])).toEqual({ field: 'metadata.teamName', op: 'in', value: ['a', 'b'] })
    expect(exists('resource_id')).toEqual({ field: 'resource_id', op: 'exists', value: true })
    const a = where('outcome', 'eq', 'failed')
    expect(allOf(a, a)).toEqual({ and: [a, a] })
    expect(anyOf(a)).toEqual({ or: [a] })
    expect(noneOf(a)).toEqual({ not: a })
    expect(noneOf(a, exists('x'))).toEqual({ not: { or: [a, exists('x')] } })
    expect(someSpan(a)).toEqual({ some_span: a })
    expect(inTrace(a)).toEqual({ in_trace: a })
  })
})

describe('searches', () => {
  const filter = allOf(where('metadata.teamName', 'eq', 'myTeam'), someSpan(where('duration_ms', 'gt', 5)))

  it('send the filter as built, and the client project', async () => {
    const { mcpd, sent } = client({ traces: [], spans: [], page })
    await mcpd.queryTraces({ filter, from: '-7d', sort: 'cost', limit: 5 })
    await mcpd.querySpans({ filter: inTrace(filter), project: 'other' })
    expect(sent.map((s) => `${s.method} ${s.url.pathname}`)).toEqual([
      'POST /v1/api/traces/query',
      'POST /v1/api/spans/query',
    ])
    expect(sent[0]!.body).toEqual({ project: 'support', filter, from: '-7d', sort: 'cost', limit: 5 })
    expect(sent[1]!.body).toEqual({ project: 'other', filter: { in_trace: filter } })
  })

  it('read an analytics answer back with its own keys', async () => {
    const { mcpd, sent } = client({
      from: '2026-03-01T00:00:00Z',
      to: '2026-03-02T00:00:00Z',
      bucket_seconds: 3600,
      truncated: false,
      groups: [{ group: { 'metadata.team_name': 'my_team' }, values: { p95_duration_ms: 12 }, previous: { p95_duration_ms: null } }],
    })
    const r = await mcpd.queryAnalytics({
      source: 'traces',
      measures: [{ agg: 'p95', field: 'duration_ms', filter: where('outcome', 'ne', 'failed') }],
      groupBy: ['metadata.team_name'],
      comparePrevious: true,
    })
    expect(sent[0]!.url.pathname).toBe('/v1/api/analytics/query')
    expect(sent[0]!.body).toEqual({
      project: 'support',
      source: 'traces',
      measures: [{ agg: 'p95', field: 'duration_ms', filter: { field: 'outcome', op: 'ne', value: 'failed' } }],
      group_by: ['metadata.team_name'],
      compare_previous: true,
    })
    expect(r.bucketSeconds).toBe(3600)
    expect(r.groups[0]).toEqual({
      group: { 'metadata.team_name': 'my_team' },
      values: { p95_duration_ms: 12 },
      previous: { p95_duration_ms: null },
    })
  })
})

describe('lists', () => {
  it('send metadata keys as written, and nothing undocumented', async () => {
    const { mcpd, sent } = client({ traces: [], spans: [], threads: [], page })
    await mcpd.listTraces({ metadata: { teamName: 'a', seats: 3 }, outcome: 'blocked', resourceId: 'acme', finishReason: 'length' })
    await mcpd.listSpans({ toolVersion: '2.1', mcpServer: 'files', minTimeToFirstTokenMs: 500, metadata: { vip: true } })
    await mcpd.listThreads({ minRuns: 2, sort: 'cost', userId: 'ann', nonsense: 1 } as never)
    const params = sent.map((s) => Object.fromEntries(s.url.searchParams))
    expect(params[0]).toEqual({
      project: 'support', 'metadata.teamName': 'a', 'metadata.seats': '3', outcome: 'blocked',
      resource_id: 'acme', finish_reason: 'length',
    })
    expect(params[1]).toEqual({
      project: 'support', tool_version: '2.1', mcp_server: 'files', min_time_to_first_token_ms: '500', 'metadata.vip': 'true',
    })
    expect(sent[2]!.url.pathname).toBe('/v1/api/threads')
    expect(params[2]).toEqual({ project: 'support', min_runs: '2', sort: 'cost', user_id: 'ann' })
  })
})
