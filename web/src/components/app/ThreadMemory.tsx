/**
 * What the agent looked up: the memory and retrieval steps of one thread, or of
 * everything that belongs to its resource, newest first.
 *
 * Asked by the run as well as by the step, because many producers name the
 * thread and the resource on the root alone.
 */

import { useEffect, useState } from 'react'
import { api, ago, duration } from '@/lib/api'
import type { Span } from '@/generated/types'
import { LOOKUP_KINDS, passagesOf } from '@/lib/passages'
import { Passages } from './Passages'
import { message } from './screen-kit'
import { Action } from './trace-ui'

const PAGE = 30

/** What was asked for, in one line. */
function asked(input: unknown): string {
  if (typeof input === 'string') return input
  const o = input && typeof input === 'object' ? (input as Record<string, unknown>) : null
  const q = o && [o.query, o.q, o.question, o.text, o.key].find((v) => typeof v === 'string')
  return typeof q === 'string' ? q : input == null ? '' : JSON.stringify(input)
}

export function ThreadMemory({
  endpoint,
  project,
  threadId,
  resourceId,
  onOpen,
}: {
  endpoint: string
  project: string
  threadId: string
  resourceId?: string
  onOpen: (traceId: string, spanId: string) => void
}) {
  const [scope, setScope] = useState<'thread' | 'resource'>('thread')
  const [spans, setSpans] = useState<Span[] | null>(null)
  const [cursor, setCursor] = useState<string | undefined>()
  const [error, setError] = useState<string | null>(null)

  const owner =
    scope === 'resource' && resourceId
      ? { field: 'resource_id', value: resourceId }
      : { field: 'thread_id', value: threadId }

  const read = (after?: string, signal?: AbortSignal) =>
    api
      .searchSpans(
        {
          project,
          filter: { and: [{ field: 'kind', op: 'in', value: LOOKUP_KINDS }, { or: [owner, { in_trace: owner }] }] },
          limit: PAGE,
          cursor: after,
        },
        { endpoint, signal },
      )
      .then((r) => {
        setSpans((held) => (after && held ? [...held, ...r.spans] : r.spans))
        setCursor(r.page.next_cursor)
        setError(null)
      })
      .catch((e) => {
        if ((e as Error).name !== 'AbortError') setError(message(e))
      })

  useEffect(() => {
    const ac = new AbortController()
    setSpans(null)
    void read(undefined, ac.signal)
    return () => ac.abort()
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [endpoint, project, owner.field, owner.value])

  return (
    <div className="min-h-0 overflow-y-auto px-5 py-4">
      {resourceId && (
        <div className="mb-4 flex flex-wrap items-center gap-2">
          <Action pressed={scope === 'thread'} onClick={() => setScope('thread')}>
            this thread
          </Action>
          <Action pressed={scope === 'resource'} onClick={() => setScope('resource')} title={resourceId}>
            every thread of {resourceId}
          </Action>
        </div>
      )}
      {error && <p className="text-[0.875rem] text-oxide">{error}</p>}
      {spans?.length === 0 && (
        <p className="max-w-[56ch] text-[0.875rem] leading-relaxed text-ink-2">
          No memory or retrieval step is recorded here. Steps of kind memory_operation, retrieval,
          rag_vector_operation and rag_action are listed.
        </p>
      )}
      <ol className="space-y-7">
        {spans?.map((s) => {
          const passages = passagesOf(s.output)
          const question = asked(s.input)
          return (
            <li key={`${s.trace_id} ${s.span_id}`}>
              <div className="flex flex-wrap items-baseline gap-x-3">
                <button type="button" className="link text-[0.875rem]" onClick={() => onOpen(s.trace_id, s.span_id)}>
                  {s.name}
                </button>
                <span className="text-[0.75rem] text-ink-3">{s.kind.replaceAll('_', ' ')}</span>
                {s.outcome === 'failed' && <span className="text-[0.75rem] text-oxide">failed</span>}
                <span className="data ml-auto text-[0.6875rem] text-ink-3" title={s.start_time}>
                  {s.duration_ns != null && `${duration(s.duration_ns)}, `}
                  {ago(s.start_time)}
                </span>
              </div>
              {question && <p className="mt-1 line-clamp-2 text-[0.8125rem] break-words text-ink">{question}</p>}
              <div className="mt-3">
                {passages.length > 0 ? (
                  <Passages passages={passages} />
                ) : (
                  s.output != null && (
                    <p className="data line-clamp-3 text-[0.75rem] break-words text-ink-2">{JSON.stringify(s.output)}</p>
                  )
                )}
              </div>
            </li>
          )
        })}
      </ol>
      {cursor && (
        <button type="button" onClick={() => void read(cursor)} className="link mt-5 text-[0.8125rem]">
          Show more
        </button>
      )}
    </div>
  )
}
