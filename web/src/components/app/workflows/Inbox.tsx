/**
 * What the project's running runs are waiting for, and the way to answer it.
 * The wait that expires soonest is first, because it is the one a person can
 * be too late for.
 */

import { useCallback, useEffect, useState } from 'react'
import type { RunWait } from '@/generated/types'
import { ago } from '@/lib/api'
import { message, when } from '../screen-kit'
import { Answer } from './Answer'
import { runsApi } from './calls'
import { Problem } from './parts'

const PAGE = 50

const keyOf = (w: RunWait) => `${w.run_id}/${w.step_key}`

export function Inbox({
  endpoint,
  project,
  onOpenRun,
}: {
  endpoint: string
  project: string
  onOpenRun: (runId: string) => void
}) {
  const [waits, setWaits] = useState<RunWait[] | null>(null)
  const [cursor, setCursor] = useState<string | undefined>()
  const [open, setOpen] = useState<string | null>(null)
  const [error, setError] = useState<string | null>(null)

  const load = useCallback(
    async (signal?: AbortSignal) => {
      try {
        const page = await runsApi.waits({ project, limit: PAGE }, { endpoint, signal })
        setWaits(page.waits)
        setCursor(page.page.next_cursor)
        setError(null)
      } catch (e) {
        if ((e as Error).name !== 'AbortError') setError(message(e))
      }
    },
    [endpoint, project],
  )

  useEffect(() => {
    setWaits(null)
    const ac = new AbortController()
    void load(ac.signal)
    // Paused while an answer is being written, so the list does not move under
    // the form.
    const t = setInterval(() => {
      if (!document.hidden && open === null) void load(ac.signal)
    }, 5000)
    return () => {
      ac.abort()
      clearInterval(t)
    }
  }, [load, open])

  const more = async () => {
    try {
      const page = await runsApi.waits({ project, limit: PAGE, cursor }, { endpoint })
      setWaits((w) => [...(w ?? []), ...page.waits])
      setCursor(page.page.next_cursor)
    } catch (e) {
      setError(message(e))
    }
  }

  return (
    <div className="mx-auto w-full max-w-[56rem] px-4 py-6 sm:px-6">
      {error && <Problem>{error}</Problem>}
      {waits?.length === 0 && (
        <>
          <p className="display text-[1.25rem]">Nothing is waiting for an answer.</p>
          <p className="mt-3 max-w-[52ch] text-[0.875rem] leading-relaxed text-ink-2">
            A run that reaches a <span className="data text-ink">wait_event</span> step appears here until an event
            answers it or its deadline passes.
          </p>
        </>
      )}
      {waits && waits.length > 0 && (
        <ol aria-label="Open waits" className="divide-y divide-scribe-2">
          {waits.map((w) => {
            const key = keyOf(w)
            const on = key === open
            return (
              <li key={key} className="py-4">
                <button
                  type="button"
                  onClick={() => setOpen(on ? null : key)}
                  aria-expanded={on}
                  className="grid w-full grid-cols-[minmax(0,1fr)_auto] items-baseline gap-x-6 gap-y-1 text-left"
                >
                  <span className="text-[0.9375rem] leading-snug text-ink">{w.message ?? `${w.event} for ${w.key}`}</span>
                  <span className="data text-[0.75rem] text-ink-3" title={when(w.created_at)}>
                    {ago(w.created_at)}
                  </span>
                  <span className="data col-span-2 truncate text-[0.75rem] text-ink-3">
                    {w.definition_id} · {w.step_key} · {w.event} / {w.key} · until {when(w.expires_at)}
                  </span>
                </button>
                {on && (
                  <div className="mt-4">
                    <Answer
                      wait={w}
                      endpoint={endpoint}
                      onAnswered={() => {
                        setWaits((held) => held?.filter((x) => keyOf(x) !== key) ?? null)
                        setOpen(null)
                      }}
                    />
                    <button
                      type="button"
                      onClick={() => onOpenRun(w.run_id)}
                      className="mt-4 text-[0.8125rem] text-ink-2 hover:text-ink"
                    >
                      Open the run
                    </button>
                  </div>
                )}
              </li>
            )
          })}
        </ol>
      )}
      {cursor && (
        <button type="button" onClick={() => void more()} className="mt-4 text-[0.8125rem] text-ink-2 hover:text-ink">
          Later deadlines
        </button>
      )}
    </div>
  )
}
