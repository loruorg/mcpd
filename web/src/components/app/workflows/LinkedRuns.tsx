/** Runs that belong with the one that is open: its children, its reruns. */

import { useEffect, useState } from 'react'
import type { Run } from '@/generated/types'
import { ago } from '@/lib/api'
import { runsApi } from './calls'
import { STATUS_TONE, words } from './parts'

export function LinkedRuns({
  label,
  project,
  where,
  revision,
  note,
  endpoint,
  onOpenRun,
}: {
  label: string
  project: string
  where: { parent_run_id: string } | { rerun_of: string }
  /** Read again when this changes. */
  revision?: number
  note: (run: Run) => string
  endpoint: string
  onOpenRun: (id: string) => void
}) {
  const [runs, setRuns] = useState<Run[]>([])
  const query = JSON.stringify({ project, ...where })
  useEffect(() => {
    const ac = new AbortController()
    runsApi
      .list(JSON.parse(query), { endpoint, signal: ac.signal })
      .then((page) => setRuns(page.runs))
      // The open run is on screen and says what went wrong with the daemon.
      .catch(() => {})
    return () => ac.abort()
  }, [query, revision, endpoint])
  if (runs.length === 0) return null
  return (
    <section className="mt-5">
      <p className="legend text-ink-3">{label}</p>
      <ol className="mt-2 divide-y divide-scribe-2" aria-label={label}>
        {runs.map((r) => (
          <li key={r.run_id}>
            <button
              type="button"
              onClick={() => onOpenRun(r.run_id)}
              className="grid w-full grid-cols-[minmax(0,1fr)_auto_auto] items-baseline gap-x-3 py-1.5 text-left"
            >
              <span className="data truncate text-[0.8125rem] text-ink">
                {r.run_id}
                <span className="ml-2 text-ink-3">{note(r)}</span>
              </span>
              <span className={`data text-[0.75rem] ${STATUS_TONE[r.status] ?? 'text-ink-2'}`}>{words(r.status)}</span>
              <span className="data text-[0.75rem] text-ink-3">{ago(r.created_at)}</span>
            </button>
          </li>
        ))}
      </ol>
    </section>
  )
}
