/** The project's schedules: when each fires next, and what each fire did. */

import { useCallback, useEffect, useState } from 'react'
import type { Schedule, ScheduleFire } from '@/generated/types'
import { message, when } from '../screen-kit'
import { schedulesApi } from './calls'
import { Action, Fact, Payload, Problem, words } from './parts'
import { ScheduleForm } from './ScheduleForm'

const PAGE = 100
const HISTORY = 30

const STATE_TONE: Record<string, string> = { active: 'text-ink', paused: 'text-amber', finished: 'text-ink-3' }
const FIRE_TONE: Record<string, string> = {
  started: 'text-ink',
  skipped: 'text-ink-3',
  missed: 'text-amber',
  failed: 'text-oxide',
}

/** What the panel beside the list is showing. */
type Panel = { kind: 'none' } | { kind: 'new' } | { kind: 'open'; id: string } | { kind: 'edit'; schedule: Schedule }

const timing = (s: Schedule) => (s.cron ? `${s.cron} ${s.timezone ?? ''}` : `once, ${when(s.run_at)}`)

export function Schedules({
  endpoint,
  project,
  onOpenRun,
  onRuns,
}: {
  endpoint: string
  project: string
  onOpenRun: (runId: string) => void
  /** List the runs a schedule started. */
  onRuns: (scheduleId: string) => void
}) {
  const [list, setList] = useState<Schedule[] | null>(null)
  const [cursor, setCursor] = useState<string | undefined>()
  const [panel, setPanel] = useState<Panel>({ kind: 'none' })
  const [error, setError] = useState<string | null>(null)

  const load = useCallback(
    async (signal?: AbortSignal) => {
      try {
        const page = await schedulesApi.list({ project, limit: PAGE }, { endpoint, signal })
        setList(page.schedules)
        setCursor(page.page.next_cursor)
        setError(null)
      } catch (e) {
        if ((e as Error).name !== 'AbortError') setError(message(e))
      }
    },
    [endpoint, project],
  )

  useEffect(() => {
    setList(null)
    setPanel({ kind: 'none' })
    const ac = new AbortController()
    void load(ac.signal)
    const t = setInterval(() => {
      if (!document.hidden) void load(ac.signal)
    }, 5000)
    return () => {
      ac.abort()
      clearInterval(t)
    }
  }, [load])

  const more = async () => {
    try {
      const page = await schedulesApi.list({ project, limit: PAGE, cursor }, { endpoint })
      setList((l) => [...(l ?? []), ...page.schedules])
      setCursor(page.page.next_cursor)
    } catch (e) {
      setError(message(e))
    }
  }

  const stored = (s: Schedule) => {
    setPanel({ kind: 'open', id: s.schedule_id })
    void load()
  }
  const openId = panel.kind === 'open' ? panel.id : panel.kind === 'edit' ? panel.schedule.schedule_id : undefined
  const open = list?.find((s) => s.schedule_id === openId)

  return (
    <div className="grid min-h-0 grid-rows-[minmax(0,1fr)_auto] 2xl:grid-cols-[minmax(0,1fr)_minmax(0,34rem)] 2xl:grid-rows-1">
      <div className="min-h-0 overflow-y-auto">
        <div className="px-4 py-3">
          <Action onClick={() => setPanel({ kind: 'new' })}>New schedule</Action>
          {error && <Problem>{error}</Problem>}
        </div>
        {list?.length === 0 && (
          <div className="px-4 py-8">
            <p className="display text-[1.25rem]">No schedules in this project.</p>
            <p className="mt-3 max-w-[52ch] text-[0.875rem] leading-relaxed text-ink-2">
              A schedule starts a run of one definition on a cron expression or once. The daemon starts it, so nothing
              else has to be running at that time.
            </p>
          </div>
        )}
        {list && list.length > 0 && (
          <ol aria-label="Schedules" className="divide-y divide-scribe-2 border-t border-scribe-2">
            {list.map((s) => {
              const on = s.schedule_id === openId
              return (
                <li key={s.schedule_id}>
                  <button
                    type="button"
                    onClick={() => setPanel(on ? { kind: 'none' } : { kind: 'open', id: s.schedule_id })}
                    aria-expanded={on}
                    className={`grid w-full grid-cols-[minmax(0,1fr)_auto] items-baseline gap-x-4 gap-y-1 px-4 py-3 text-left transition-colors sm:grid-cols-[minmax(9rem,14rem)_minmax(0,1fr)_auto_auto] ${
                      on ? 'bg-panel-2' : 'hover:bg-panel-2'
                    }`}
                  >
                    <span className="data truncate text-[0.8125rem] text-ink">{s.schedule_id}</span>
                    <span className="data truncate text-[0.75rem] text-ink-3">
                      {s.definition_id} · {timing(s)}
                    </span>
                    <span className={`data text-[0.75rem] ${STATE_TONE[s.state] ?? 'text-ink-2'}`}>{s.state}</span>
                    <span className="data text-[0.75rem] text-ink-3">
                      {s.next_fire_at ? `next ${when(s.next_fire_at)}` : ''}
                    </span>
                  </button>
                </li>
              )
            })}
          </ol>
        )}
        {cursor && (
          <button
            type="button"
            onClick={() => void more()}
            className="px-4 py-3 text-[0.8125rem] text-ink-2 hover:text-ink"
          >
            More schedules
          </button>
        )}
      </div>

      <aside
        aria-label="Schedule detail"
        className="min-h-0 overflow-y-auto border-t border-scribe-2 p-5 2xl:border-l 2xl:border-t-0"
      >
        {panel.kind === 'new' && (
          <ScheduleForm
            endpoint={endpoint}
            project={project}
            onStored={stored}
            onClose={() => setPanel({ kind: 'none' })}
          />
        )}
        {panel.kind === 'edit' && (
          <ScheduleForm
            key={panel.schedule.schedule_id}
            endpoint={endpoint}
            project={project}
            schedule={panel.schedule}
            onStored={stored}
            onClose={() => setPanel({ kind: 'open', id: panel.schedule.schedule_id })}
          />
        )}
        {panel.kind === 'open' && open && (
          <ScheduleDetail
            key={open.schedule_id}
            endpoint={endpoint}
            project={project}
            schedule={open}
            onOpenRun={onOpenRun}
            onRuns={onRuns}
            onEdit={() => setPanel({ kind: 'edit', schedule: open })}
            onChanged={() => void load()}
            onDeleted={() => {
              setPanel({ kind: 'none' })
              void load()
            }}
          />
        )}
        {panel.kind === 'none' && (
          <p className="max-w-[40ch] text-[0.875rem] leading-relaxed text-ink-3">
            Choose a schedule to read its next fire times and what each fire did.
          </p>
        )}
      </aside>
    </div>
  )
}

function ScheduleDetail({
  endpoint,
  project,
  schedule: s,
  onOpenRun,
  onRuns,
  onEdit,
  onChanged,
  onDeleted,
}: {
  endpoint: string
  project: string
  schedule: Schedule
  onOpenRun: (runId: string) => void
  /** List the runs a schedule started. */
  onRuns: (scheduleId: string) => void
  onEdit: () => void
  onChanged: () => void
  onDeleted: () => void
}) {
  const [fires, setFires] = useState<ScheduleFire[]>([])
  const [cursor, setCursor] = useState<string | undefined>()
  const [busy, setBusy] = useState(false)
  const [confirming, setConfirming] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const o = { endpoint }
  const latest = s.last_fire?.fire_id

  // Read again whenever the schedule reports a newer fire than the one here.
  useEffect(() => {
    const ac = new AbortController()
    schedulesApi
      .fires(project, s.schedule_id, { limit: HISTORY }, { endpoint, signal: ac.signal })
      .then((page) => {
        setFires(page.fires)
        setCursor(page.page.next_cursor)
      })
      .catch((e) => {
        if ((e as Error).name !== 'AbortError') setError(message(e))
      })
    return () => ac.abort()
  }, [endpoint, project, s.schedule_id, latest])

  const act = async (call: () => Promise<unknown>, then: () => void = onChanged) => {
    setBusy(true)
    setError(null)
    try {
      await call()
      then()
    } catch (e) {
      setError(message(e))
    } finally {
      setBusy(false)
    }
  }

  const older = () =>
    act(async () => {
      const page = await schedulesApi.fires(project, s.schedule_id, { limit: HISTORY, cursor }, o)
      setFires((f) => [...f, ...page.fires])
      setCursor(page.page.next_cursor)
    })

  return (
    <>
      <h3 className="display text-[1.0625rem]">{s.schedule_id}</h3>
      <dl className="mt-3 grid grid-cols-2 gap-x-4 gap-y-1.5">
        <Fact label="State" value={s.state} tone={STATE_TONE[s.state]} />
        <Fact label="Definition" value={s.definition_id + (s.version ? ` v${s.version}` : ', latest version')} />
        <Fact label="Fires" value={timing(s)} />
        <Fact label="Until" value={s.end_at ? when(s.end_at) : 'no end'} muted={!s.end_at} />
        <Fact label="Overlap" value={words(s.overlap)} />
        <Fact label="Missed" value={words(s.missed)} />
      </dl>

      <div className="mt-4 flex flex-wrap items-center gap-2.5">
        <Action disabled={busy} onClick={() => void act(async () => onOpenRun((await schedulesApi.run(project, s.schedule_id, o)).run_id))}>
          Run now
        </Action>
        {s.state === 'paused' ? (
          <Action disabled={busy} onClick={() => void act(() => schedulesApi.resume(project, s.schedule_id, o))}>
            Resume
          </Action>
        ) : (
          s.state === 'active' && (
            <Action disabled={busy} onClick={() => void act(() => schedulesApi.pause(project, s.schedule_id, o))}>
              Pause
            </Action>
          )
        )}
        <Action onClick={() => onRuns(s.schedule_id)}>Show its runs</Action>
        <Action disabled={busy} onClick={onEdit}>
          Change
        </Action>
        {confirming ? (
          <>
            <Action
              disabled={busy}
              onClick={() => void act(() => schedulesApi.delete(project, s.schedule_id, o), onDeleted)}
            >
              Delete it and its history
            </Action>
            <button
              type="button"
              onClick={() => setConfirming(false)}
              className="text-[0.8125rem] text-ink-2 hover:text-ink"
            >
              Keep it
            </button>
          </>
        ) : (
          <button
            type="button"
            onClick={() => setConfirming(true)}
            className="ml-1 text-[0.8125rem] text-oxide hover:text-ink"
          >
            Delete
          </button>
        )}
      </div>
      {error && <Problem>{error}</Problem>}

      {s.upcoming.length > 0 && (
        <section className="mt-5">
          <p className="legend text-ink-3">Next</p>
          <ol className="data mt-2 space-y-1 text-[0.8125rem] text-ink">
            {s.upcoming.map((t) => (
              <li key={t}>{when(t)}</li>
            ))}
          </ol>
        </section>
      )}

      <Payload label="Input" value={s.input} />

      <section className="mt-5">
        <p className="legend text-ink-3">History</p>
        {fires.length === 0 ? (
          <p className="mt-2 text-[0.8125rem] text-ink-3">It has not fired yet.</p>
        ) : (
          <ol className="mt-2 divide-y divide-scribe-2" aria-label="History">
            {fires.map((f) => (
              <li key={f.fire_id} className="grid grid-cols-[minmax(0,1fr)_auto] items-baseline gap-x-4 gap-y-0.5 py-2">
                <span className="data text-[0.8125rem] text-ink">
                  {when(f.fire_time)}
                  {f.until && f.until !== f.fire_time && ` to ${when(f.until)}`}
                </span>
                <span className={`data text-[0.75rem] ${FIRE_TONE[f.outcome] ?? 'text-ink-2'}`}>
                  {f.outcome}
                  {f.trigger === 'manual' && ' by hand'}
                </span>
                {f.run_id && (
                  <button
                    type="button"
                    onClick={() => onOpenRun(f.run_id!)}
                    className="data justify-self-start text-[0.75rem] text-ink-2 hover:text-ink"
                  >
                    {f.run_id}
                  </button>
                )}
                {f.message && <span className="col-span-2 text-[0.75rem] leading-relaxed text-ink-3">{f.message}</span>}
              </li>
            ))}
          </ol>
        )}
        {cursor && (
          <button
            type="button"
            disabled={busy}
            onClick={() => void older()}
            className="mt-3 text-[0.8125rem] text-ink-2 hover:text-ink"
          >
            Older fires
          </button>
        )}
      </section>
    </>
  )
}
