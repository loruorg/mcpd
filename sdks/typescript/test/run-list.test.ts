import { expect, it } from 'vitest'
import { Mcpd } from '../src/index.js'
import { fakeFetch } from './helpers.js'

it('says whom to tell when a run or a schedule ends', async () => {
  const fake = fakeFetch([{ status: 200, body: { run_id: 'run-1' } }])
  const mcpd = new Mcpd({ endpoint: 'http://daemon.test', project: 'test', fetch: fake.fetch, flushOnExit: false })
  const secret = 'sixteen characters'
  await mcpd.runs.start({ definitionId: 'order', priority: 3, onEnd: { url: 'https://x.test/h', secret, statuses: ['failed'] } })
  expect(fake.calls[0]?.body).toMatchObject({
    priority: 3,
    on_end: { url: 'https://x.test/h', secret, statuses: ['failed'] },
  })
  await mcpd.schedules.put('nightly', { definitionId: 'order', cron: '@daily', onEnd: { destinationId: 'dst_1' } })
  expect(fake.calls[1]?.body).toMatchObject({ on_end: { destination_id: 'dst_1' } })
  await mcpd.shutdown()
})

it('narrows the run list by every filter the daemon takes', async () => {
  const fake = fakeFetch([{ status: 200, body: { runs: [], page: { has_more: false } } }])
  const mcpd = new Mcpd({ endpoint: 'http://daemon.test', project: 'test', fetch: fake.fetch, flushOnExit: false })
  await mcpd.runs.list({
    status: 'failed',
    definitionId: 'order',
    userId: 'u 1',
    sessionId: 's-1',
    resourceId: 'acme',
    from: new Date('2027-01-01T00:00:00Z'),
    to: '2027-01-02T00:00:00Z',
    parentRunId: 'run-0',
    scheduleId: 'nightly',
    rerunOf: 'run-1',
    limit: 5,
    cursor: '1:run-9',
  })
  expect(Object.fromEntries(new URL(fake.calls[0]!.url).searchParams)).toEqual({
    project: 'test',
    status: 'failed',
    definition_id: 'order',
    user_id: 'u 1',
    session_id: 's-1',
    resource_id: 'acme',
    from: '2027-01-01T00:00:00.000Z',
    to: '2027-01-02T00:00:00Z',
    parent_run_id: 'run-0',
    schedule_id: 'nightly',
    rerun_of: 'run-1',
    limit: '5',
    cursor: '1:run-9',
  })
  await mcpd.shutdown()
})
