/** The project's runs, the one that moved last first. */

import { useCallback, useEffect, useMemo, useState } from 'react'
import type { Run } from '@/generated/types'
import { ago } from '@/lib/api'
import { message } from '../screen-kit'
import { runsApi } from './calls'
import { Problem, STATUS_TONE, words } from './parts'

const PAGE = 50
const STATUSES = ['running', 'succeeded', 'failed', 'timed_out', 'cancelled'] as const

export interface RunFilters {
  status: string
  definition: string
}

export const NO_FILTERS: RunFilters = { status: '', definition: '' }

export function RunFilterBar({ value, onChange }: { value: RunFilters; onChange: (f: RunFilters) => void }) {
  return (
    <>
      <input
        value={value.definition}
        onChange={(e) => onChange({ ...value, definition: e.target.value })}
        placeholder="definition id"
        spellCheck={false}
        aria-label="Filter by definition"
        className="field data min-w-0 flex-1 pr-2.5 lg:max-w-[20rem]"
      />
      <select
        value={value.status}
        onChange={(e) => onChange({ ...value, status: e.target.value })}
        aria-label="Status"
        className="field"
      >
        <option value="">any status</option>
        {STATUSES.map((s) => (
          <option key={s} value={s}>
            {words(s)}
          </option>
        ))}
      </select>
    </>
  )
}

export function useRunList(endpoint: string, project: string, filters: RunFilters, active: boolean) {
  const [runs, setRuns] = useState<Run[] | null>(null)
  const [cursor, setCursor] = useState<string | undefined>()
  const [error, setError] = useState<string | null>(null)

  const query = useMemo(
    () => ({
      project,
      status: filters.status || undefined,
      definition_id: filters.definition.trim() || undefined,
      limit: PAGE,
    }),
    [project, filters],
  )

  const load = useCallback(
    async (signal?: AbortSignal) => {
      try {
        const res = await runsApi.list(query, { endpoint, signal })
        setRuns(res.runs)
        setCursor(res.page.next_cursor)
        setError(null)
      } catch (e) {
        if ((e as Error).name !== 'AbortError') setError(message(e))
      }
    },
    [query, endpoint],
  )

  // The list follows the daemon: a run that ends moves in the ordering and its
  // status changes, and an operator watching the list expects to see it.
  useEffect(() => {
    if (!active) return
    const ac = new AbortController()
    void load(ac.signal)
    const t = setInterval(() => {
      if (!document.hidden) void load(ac.signal)
    }, 5000)
    return () => {
      ac.abort()
      clearInterval(t)
    }
  }, [active, load])

  const more = useCallback(async () => {
    try {
      const res = await runsApi.list({ ...query, cursor }, { endpoint })
      setRuns((r) => [...(r ?? []), ...res.runs])
      setCursor(res.page.next_cursor)
    } catch (e) {
      setError(message(e))
    }
  }, [cursor, query, endpoint])

  return { runs, error, load, more: cursor ? more : undefined }
}

export function RunList({
  list,
  openId,
  controls,
  onOpen,
}: {
  list: ReturnType<typeof useRunList>
  openId?: string
  /** The panel a row opens, by id. */
  controls: string
  onOpen: (runId: string | undefined) => void
}) {
  const { runs, error, more } = list
  return (
    <>
      {error && (
        <div className="px-4 pb-3">
          <Problem>{error}</Problem>
        </div>
      )}
      {runs?.length === 0 && !error && (
        <div className="px-5 py-12">
          <p className="display text-[1.25rem]">No runs match.</p>
          <p className="mt-3 max-w-[52ch] text-[0.875rem] leading-relaxed text-ink-2">
            A run appears here the moment something starts one. The daemon started with{' '}
            <span className="data text-ink">demo</span> holds one already.
          </p>
        </div>
      )}
      {runs && runs.length > 0 && (
        <ol aria-label="Runs" className="divide-y divide-scribe-2">
          {runs.map((r) => {
            const on = r.run_id === openId
            return (
              <li key={r.run_id}>
                <button
                  type="button"
                  onClick={() => onOpen(on ? undefined : r.run_id)}
                  aria-expanded={on}
                  aria-controls={controls}
                  className={`grid w-full grid-cols-[minmax(0,1fr)_auto] items-baseline gap-x-4 gap-y-1 px-4 py-3 text-left transition-colors sm:grid-cols-[minmax(9rem,14rem)_minmax(0,1fr)_auto_auto] ${
                    on ? 'bg-panel-2' : 'hover:bg-panel-2'
                  }`}
                >
                  <span className="data truncate text-[0.8125rem] text-ink">{r.definition_id}</span>
                  <span className="data truncate text-[0.75rem] text-ink-3">
                    {r.run_id} · v{r.definition_version} · {words(r.cursor.construct)}
                    {r.cursor.step_key ? ` ${r.cursor.step_key}` : ''}
                  </span>
                  <span className={`data text-[0.75rem] ${STATUS_TONE[r.status] ?? 'text-ink-2'}`}>
                    {words(r.status)}
                  </span>
                  <span className="data text-[0.75rem] text-ink-3">{ago(r.updated_at)}</span>
                </button>
              </li>
            )
          })}
        </ol>
      )}
      {more && (
        <button
          type="button"
          onClick={() => void more()}
          className="px-4 py-3 text-[0.8125rem] text-ink-2 hover:text-ink"
        >
          Older runs
        </button>
      )}
    </>
  )
}
