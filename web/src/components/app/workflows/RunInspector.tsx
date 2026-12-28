/** One run: where it is, what it waits for, its attempts and its journal. */

import { useState } from 'react'
import type { Run, RunDetail, RunEvent, StepAttempt } from '@/generated/types'
import { ago, money } from '@/lib/api'
import { message, when } from '../screen-kit'
import { clock } from '../shell'
import { Answer } from './Answer'
import { runsApi } from './calls'
import { ATTEMPT_TONE, Fact, Payload, Problem, STATUS_TONE, words } from './parts'
import { Reruns, RunAgain } from './RunAgain'

export function RunInspector({
  endpoint,
  detail,
  events,
  error,
  reload,
  onOpenTrace,
  onOpenRun,
  onStarted,
}: {
  endpoint: string
  detail: RunDetail | null
  events: RunEvent[]
  error: string | null
  reload: () => Promise<void>
  onOpenTrace: (traceId: string) => void
  onOpenRun: (runId: string) => void
  /** A new run was started from this one. */
  onStarted: (run: Run) => void
}) {
  const [cancelling, setCancelling] = useState(false)
  const [refused, setRefused] = useState<string | null>(null)
  const [again, setAgain] = useState(false)
  if (!detail) return error ? <Problem>{error}</Problem> : <p className="text-[0.875rem] text-ink-3">Reading the run.</p>

  const { run } = detail
  const running = run.status === 'running'

  const cancel = async () => {
    setCancelling(true)
    setRefused(null)
    try {
      await runsApi.cancel(run.run_id, { endpoint })
      await reload()
    } catch (e) {
      setRefused(message(e))
    } finally {
      setCancelling(false)
    }
  }

  if (again) {
    return <RunAgain run={run} endpoint={endpoint} onStarted={onStarted} onClose={() => setAgain(false)} />
  }

  return (
    <>
      <h3 className="display text-[1.0625rem]">
        {run.definition_id}
        <span className="data ml-2 text-[0.75rem] text-ink-3">v{run.definition_version}</span>
      </h3>

      <dl className="mt-3 grid grid-cols-2 gap-x-4 gap-y-1.5">
        <Fact label="Status" value={words(run.status)} tone={STATUS_TONE[run.status]} />
        <Fact label="Run" value={run.run_id} />
        <Fact label="Started" value={`${when(run.created_at)}, ${ago(run.created_at)}`} />
        <Fact
          label="Ended"
          value={run.ended_at ? `${when(run.ended_at)}, ${ago(run.ended_at)}` : 'still running'}
          muted={!run.ended_at}
        />
        <Fact label="Steps used" value={String(run.steps_used) + (run.max_steps ? ` of ${run.max_steps}` : '')} />
        <Fact
          label="Cost"
          value={run.cost_usd > 0 ? money(run.cost_usd) : 'nothing priced'}
          muted={run.cost_usd === 0}
        />
        {run.schedule_id && <Fact label="Schedule" value={run.schedule_id} />}
        {run.rerun_of && (
          <Fact label="Started again" value={run.rerun_from ? `from ${run.rerun_from}` : 'from the first step'} />
        )}
        {run.idempotency_key && <Fact label="Idempotency key" value={run.idempotency_key} />}
      </dl>

      {run.error && (
        <div className="mt-4">
          <p className="legend text-oxide">Error</p>
          <p className="mt-1 text-[0.8125rem] leading-snug text-ink">{run.error}</p>
        </div>
      )}

      <div className="mt-4 flex flex-wrap items-baseline gap-x-5 gap-y-2 text-[0.8125rem]">
        <button type="button" onClick={() => onOpenTrace(run.trace_id)} className="text-ink-2 hover:text-ink">
          Open the trace
        </button>
        {run.parent_run_id && (
          <button type="button" onClick={() => onOpenRun(run.parent_run_id!)} className="text-ink-2 hover:text-ink">
            Open the parent run
          </button>
        )}
        {run.rerun_of && (
          <button type="button" onClick={() => onOpenRun(run.rerun_of!)} className="text-ink-2 hover:text-ink">
            Open the run it came from
          </button>
        )}
        {!running && (
          <button type="button" onClick={() => setAgain(true)} className="text-ink-2 hover:text-ink">
            Run again
          </button>
        )}
        {running && (
          <button
            type="button"
            onClick={() => void cancel()}
            disabled={cancelling}
            className="text-oxide hover:text-ink disabled:text-ink-3"
          >
            {cancelling ? 'Cancelling' : 'Cancel the run'}
          </button>
        )}
      </div>
      {(refused ?? error) && <Problem>{refused ?? error}</Problem>}

      {detail.waits.map((w) => (
        <section key={w.step_key} className="mt-6" aria-label={`Waiting at ${w.step_key}`}>
          <p className="legend text-ink-3">Waiting for an answer</p>
          <p className="mt-1.5 text-[0.9375rem] leading-snug text-ink">{w.message ?? `${w.event} for ${w.key}`}</p>
          <p className="data mb-3 mt-1 truncate text-[0.75rem] text-ink-3">
            {w.step_key} · {w.event} / {w.key} · until {when(w.expires_at)}
          </p>
          <Answer wait={w} endpoint={endpoint} onAnswered={() => void reload()} />
        </section>
      ))}

      <Payload label="Input" value={run.input} />
      <Payload label="Output" value={run.output} />
      <Payload label="State" value={isEmpty(run.state) ? undefined : run.state} />

      <Reruns run={run} endpoint={endpoint} onOpenRun={onOpenRun} />

      {detail.attempts.length > 0 && (
        <section className="mt-5">
          <p className="legend text-ink-3">Attempts</p>
          <ol className="mt-2 divide-y divide-scribe-2">
            {[...detail.attempts]
              .sort((a, b) => a.created_at.localeCompare(b.created_at))
              .map((a) => (
                <Attempt key={`${a.step_key}/${a.attempt}`} attempt={a} />
              ))}
          </ol>
        </section>
      )}

      {events.length > 0 && (
        <section className="mt-5">
          <p className="legend text-ink-3">
            Journal
            {running && (
              <span
                role="img"
                className="mcpd-tail-pip ml-2 inline-block h-1.5 w-1.5 rounded-full bg-amber align-middle"
                aria-label="live"
              />
            )}
          </p>
          <ol className="mt-2 divide-y divide-scribe-2" aria-label="Journal">
            {events.map((e) => (
              <li key={e.seq} className="grid grid-cols-[2.5rem_minmax(0,1fr)_auto] items-baseline gap-x-3 py-1.5">
                <span className="data text-[0.75rem] text-ink-3">{e.seq}</span>
                <span className="data min-w-0 truncate text-[0.8125rem] text-ink">
                  {words(e.kind)}
                  <span className="ml-2 text-ink-3">{payloadLine(e.payload)}</span>
                </span>
                <span className="data text-[0.75rem] text-ink-3" title={when(e.at)}>
                  {clock(e.at)}
                </span>
              </li>
            ))}
          </ol>
        </section>
      )}
    </>
  )
}

function Attempt({ attempt: a }: { attempt: StepAttempt }) {
  const [open, setOpen] = useState(false)
  return (
    <li>
      <button
        type="button"
        onClick={() => setOpen((o) => !o)}
        aria-expanded={open}
        className="grid w-full grid-cols-[minmax(0,1fr)_auto_auto] items-baseline gap-x-3 py-1.5 text-left"
      >
        <span className="data truncate text-[0.8125rem] text-ink">
          {a.step_key}
          <span className="ml-1.5 text-ink-3">#{a.attempt}</span>
          <span className="ml-2 text-[0.75rem] text-ink-3">{a.kind}</span>
        </span>
        <span className={`data text-[0.75rem] ${ATTEMPT_TONE[a.status] ?? 'text-ink-2'}`}>{words(a.status)}</span>
        <span className="data text-[0.75rem] text-ink-3">{a.copied_from ? 'copied' : (a.lease_owner ?? '')}</span>
      </button>
      {open && (
        <div className="pb-3">
          {a.error && (
            <p className="text-[0.8125rem] text-oxide">
              {words(a.error.class)}: {a.error.message}
            </p>
          )}
          {a.usage && (a.usage.input_tokens != null || a.usage.output_tokens != null) && (
            <p className="data mt-1 text-[0.75rem] text-ink-3">
              {a.usage.input_tokens ?? 0} in, {a.usage.output_tokens ?? 0} out
              {a.cost_usd != null && a.cost_usd > 0 ? `, ${money(a.cost_usd)}` : ''}
            </p>
          )}
          <Payload label="Input" value={a.input} />
          <Payload label="Output" value={a.output} />
          <Payload label="State" value={a.state} />
        </div>
      )}
    </li>
  )
}

const isEmpty = (v: unknown) => v !== null && typeof v === 'object' && Object.keys(v).length === 0

/** One line of a payload: the fields worth a glance, never the whole object. */
function payloadLine(payload: unknown): string {
  if (!payload || typeof payload !== 'object') return ''
  const p = payload as Record<string, unknown>
  const parts: string[] = typeof p.step_key === 'string' ? [p.step_key] : []
  for (const key of ['rerun_of', 'from_step', 'attempt', 'worker_id', 'class', 'message', 'status', 'event', 'construct', 'index']) {
    if (p[key] !== undefined && p[key] !== null) parts.push(`${words(key)} ${String(p[key])}`)
  }
  return parts.join(' · ')
}
