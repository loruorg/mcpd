/**
 * Which project an open run is in, on a screen that reads every project.
 *
 * A run is read from one project. A row on screen says which, and a link that
 * came from somewhere else may carry the trace id alone, so the daemon is asked.
 */

import { useEffect, useState } from 'react'
import { api } from '@/lib/api'
import type { ClientOptions } from '@/lib/api'
import { ALL_PROJECTS } from './project'

/** The project, or null while it is not known. */
export function useRunProject(
  project: string,
  traceId: string | null,
  known: string | null | undefined,
  { endpoint, apiKey }: ClientOptions,
): string | null {
  const settled = project !== ALL_PROJECTS ? project : (known ?? null)
  const [found, setFound] = useState<{ traceId: string; project: string } | null>(null)

  useEffect(() => {
    if (settled || !traceId) return
    const ac = new AbortController()
    api
      .searchTraces(
        { project: ALL_PROJECTS, filter: { field: 'trace_id', op: 'eq', value: traceId }, limit: 1 },
        { endpoint, apiKey, signal: ac.signal },
      )
      .then((r) => r.traces[0] && setFound({ traceId, project: r.traces[0].correlation.project }))
      .catch(() => {})
    return () => ac.abort()
  }, [settled, traceId, endpoint, apiKey])

  return settled ?? (found && found.traceId === traceId ? found.project : null)
}
