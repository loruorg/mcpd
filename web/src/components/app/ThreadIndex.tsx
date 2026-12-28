/**
 * The threads of a project, from `GET /v1/api/threads`: what each one holds,
 * who it is for and when it was last active, filtered and sorted by the daemon
 * over every run it keeps.
 */

import { useEffect, useState } from 'react'
import { api, ago, money, tokens } from '@/lib/api'
import type { ThreadSummary } from '@/generated/types'
import { ALL_PROJECTS } from './project'
import { FilterBar, toParams } from './Filters'
import type { FilterValues } from './Filters'
import { LOG_WINDOWS, since } from './shell'
import { message } from './screen-kit'

const PAGE = 50

const SORTS = [
  { id: 'last_active', label: 'last active' },
  { id: 'started', label: 'newest' },
  { id: 'runs', label: 'most runs' },
  { id: 'errors', label: 'most failures' },
  { id: 'cost', label: 'dearest' },
  { id: 'tokens', label: 'most tokens' },
]

/** The run filters that `GET /v1/api/threads` takes as well. */
const FILTERS = ['name', 'outcome', 'tags', 'environment', 'service_name', 'release', 'metadata', 'session_id', 'user_id', 'resource_id']

export function ThreadIndex({
  endpoint,
  project,
  selected,
  selectedProject,
  onSelect,
}: {
  endpoint: string
  project: string
  selected: string | null
  /** The project of the open thread, when it was opened from here. */
  selectedProject?: string
  onSelect: (id: string, summary: ThreadSummary) => void
}) {
  const [windowId, setWindowId] = useState('all')
  const [sort, setSort] = useState('last_active')
  const [filters, setFilters] = useState<FilterValues>({})
  const [threads, setThreads] = useState<ThreadSummary[] | null>(null)
  const [cursor, setCursor] = useState<string | undefined>()
  const [error, setError] = useState<string | null>(null)
  const seconds = LOG_WINDOWS.find((w) => w.id === windowId)?.seconds ?? 0
  const wanted = JSON.stringify(toParams(filters))

  const read = (after?: string, signal?: AbortSignal) =>
    api
      .threads(
        { project, ...JSON.parse(wanted), from: since(seconds), sort, preview: true, limit: PAGE, cursor: after },
        { endpoint, signal },
      )
      .then((r) => {
        setThreads((held) => (after && held ? [...held, ...r.threads] : r.threads))
        setCursor(r.page.next_cursor)
        setError(null)
      })
      .catch((e) => {
        if ((e as Error).name !== 'AbortError') setError(message(e))
      })

  useEffect(() => {
    const ac = new AbortController()
    void read(undefined, ac.signal)
    return () => ac.abort()
    // `wanted` stands for the filters, so an empty field added to the bar does
    // not read the list again.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [endpoint, project, seconds, sort, wanted])

  const narrowed = wanted !== '{}' || seconds > 0

  const isOpen = (t: ThreadSummary) =>
    t.thread_id === selected && (!selectedProject || t.project === selectedProject)

  return (
    <div className="grid min-h-0 grid-rows-[auto_minmax(0,1fr)] border-b border-scribe-2 lg:border-r lg:border-b-0">
      <FilterBar values={filters} onChange={setFilters} endpoint={endpoint} project={project} only={FILTERS}>
        <select value={windowId} onChange={(e) => setWindowId(e.target.value)} aria-label="Window" className="field">
          {LOG_WINDOWS.map((w) => (
            <option key={w.id} value={w.id}>
              {w.label}
            </option>
          ))}
        </select>
        <select value={sort} onChange={(e) => setSort(e.target.value)} aria-label="Sort by" className="field">
          {SORTS.map((s) => (
            <option key={s.id} value={s.id}>
              {s.label}
            </option>
          ))}
        </select>
      </FilterBar>

      <div className="min-h-0 overflow-y-auto">
        {error && <p className="p-5 text-[0.875rem] text-oxide">{error}</p>}
        {!error && threads?.length === 0 && (
          <p className="max-w-[38ch] p-5 text-[0.875rem] leading-relaxed text-ink-2">
            {narrowed
              ? 'No thread has a run that matches.'
              : 'No run in this project carries a thread id. Set thread_id on the correlation, and the runs of one conversation group here.'}
          </p>
        )}
        <ol role="listbox" aria-label="Threads">
          {threads?.map((t) => (
            <li key={`${t.project} ${t.thread_id}`} className="border-b border-scribe-2">
              <button
                type="button"
                role="option"
                aria-selected={isOpen(t)}
                onClick={() => onSelect(t.thread_id, t)}
                className={`w-full px-4 py-3 text-left transition-colors ${
                  isOpen(t) ? 'bg-panel-3' : 'hover:bg-panel-2'
                }`}
              >
                <span className="flex items-baseline gap-2">
                  <span className="truncate text-[0.875rem] text-ink">{t.last_input_preview ?? t.last_name ?? t.thread_id}</span>
                  <span className="data ml-auto shrink-0 text-[0.6875rem] text-ink-3" title={t.last_active_at}>
                    {ago(t.last_active_at)}
                  </span>
                </span>
                <span className="data mt-1 block truncate text-[0.6875rem] text-ink-3" title={t.thread_id}>
                  {project === ALL_PROJECTS ? `${t.project} / ${t.thread_id}` : t.thread_id}
                </span>
                <span className="data mt-1 flex flex-wrap gap-x-3 text-[0.6875rem] text-ink-3">
                  <span>
                    {t.run_count} run{t.run_count === 1 ? '' : 's'}
                  </span>
                  {t.error_count > 0 && <span className="text-oxide">{t.error_count} failed</span>}
                  {t.blocked_count > 0 && <span className="text-amber">{t.blocked_count} blocked</span>}
                  {t.input_tokens + t.output_tokens > 0 && <span>{tokens(t.input_tokens + t.output_tokens)} tokens</span>}
                  {t.total_cost != null && <span>{money(t.total_cost, 'USD')}</span>}
                </span>
              </button>
            </li>
          ))}
        </ol>
        {cursor && (
          <button type="button" onClick={() => void read(cursor)} className="link m-4 text-[0.8125rem]">
            Show more
          </button>
        )}
      </div>
    </div>
  )
}
