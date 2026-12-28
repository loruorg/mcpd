import { describe, expect, it } from 'vitest'
import { Mcpd } from '../src/index.js'
import { fakeFetch } from './helpers.js'

const STORED = {
  project: 'test',
  schedule_id: 'nightly',
  definition_id: 'report',
  input: { day_of: '${fire_time}' },
  cron: '30 2 * * *',
  timezone: 'Europe/Rome',
  overlap: 'allow',
  missed: 'skip',
  state: 'active',
  next_fire_at: '2027-01-01T01:30:00Z',
  upcoming: ['2027-01-01T01:30:00Z', '2027-01-02T01:30:00Z'],
  created_at: '2026-12-31T00:00:00Z',
  updated_at: '2026-12-31T00:00:00Z',
}

function client(body: unknown) {
  const fake = fakeFetch([{ status: 200, body }])
  const mcpd = new Mcpd({ endpoint: 'http://daemon.test', project: 'test', fetch: fake.fetch, flushOnExit: false })
  return { fake, mcpd }
}

describe('schedules', () => {
  it('stores a schedule whole and reads it back', async () => {
    const { fake, mcpd } = client(STORED)
    const schedule = await mcpd.schedules.put('nightly', {
      definitionId: 'report',
      cron: '30 2 * * *',
      timezone: 'Europe/Rome',
      input: { day_of: '${fire_time}' },
      correlation: { userId: 'u-1' },
      endAt: new Date('2028-01-01T00:00:00Z'),
      overlap: 'allow',
      missed: 'skip',
    })
    expect(fake.calls[0]?.method).toBe('PUT')
    expect(fake.calls[0]?.url).toBe('http://daemon.test/v1/api/schedules/nightly?project=test')
    expect(fake.calls[0]?.body).toEqual({
      definition_id: 'report',
      cron: '30 2 * * *',
      timezone: 'Europe/Rome',
      input: { day_of: '${fire_time}' },
      correlation: { project: 'test', user_id: 'u-1' },
      end_at: '2028-01-01T00:00:00.000Z',
      overlap: 'allow',
      missed: 'skip',
    })
    expect(schedule.nextFireAt).toBe('2027-01-01T01:30:00Z')
    expect(schedule.upcoming).toHaveLength(2)
    expect(schedule.input).toEqual({ day_of: '${fire_time}' })
    await mcpd.shutdown()
  })

  it('stores a schedule that fires once', async () => {
    const { fake, mcpd } = client(STORED)
    await mcpd.schedules.put('once', { definitionId: 'report', runAt: '2027-01-01T00:00:00Z' })
    expect(fake.calls[0]?.body).toEqual({ definition_id: 'report', run_at: '2027-01-01T00:00:00Z' })
    await mcpd.shutdown()
  })

  it('names each call by its path', async () => {
    const { fake, mcpd } = client({ schedules: [], fires: [], page: { has_more: false }, deleted: 1 })
    const s = mcpd.schedules
    await s.get('nightly')
    await s.list({ definitionId: 'report', limit: 5 })
    await s.pause('nightly')
    await s.resume('nightly')
    await s.run('nightly', { idempotencyKey: 'click-1' })
    await s.fires('nightly', { limit: 2 })
    await s.delete('nightly')
    expect(fake.calls.map((c) => `${c.method} ${c.url.replace('http://daemon.test/v1/api', '')}`)).toEqual([
      'GET /schedules/nightly?project=test',
      'GET /schedules?project=test&definition_id=report&limit=5',
      'POST /schedules/nightly/pause?project=test',
      'POST /schedules/nightly/resume?project=test',
      'POST /schedules/nightly/run?project=test',
      'GET /schedules/nightly/fires?project=test&limit=2',
      'DELETE /schedules/nightly?project=test',
    ])
    expect(fake.calls[4]?.body).toEqual({ idempotency_key: 'click-1' })
    await mcpd.shutdown()
  })
})
