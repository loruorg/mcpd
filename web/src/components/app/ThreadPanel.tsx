/**
 * The thread screen: every run in one conversation thread, read in place, and
 * what the agent looked up along the way.
 *
 * Opening a run does not leave the thread. The panel appears beside the index,
 * and prev and next walk that thread's own list, so reading six runs of one
 * conversation is six presses rather than six round trips through the explorer.
 */

import { useCallback, useEffect, useState } from 'react'
import { api, ago, duration, money } from '@/lib/api'
import type { ThreadSummary, Trace } from '@/generated/types'
import { ScoreThread } from './evaluations/ScoreThread'
import { Disconnected } from './Explorer'
import { DaemonTile, ProjectPicker, useConnection } from './shell'
import { ThreadIndex } from './ThreadIndex'
import { ALL_PROJECTS } from './project'
import { ThreadMemory } from './ThreadMemory'
import { TracePanel } from './TracePanel'
import { Action, CopyValue, SearchField } from './trace-ui'
import type { TraceQuery } from '@/lib/api'

/** How many runs of one thread are listed. */
const THREAD_PAGE = 100

/* ----------------------------------------------------------------- runs --- */

function ThreadRuns({
  traces,
  loading,
  error,
  threadId,
  onOpen,
}: {
  traces: Trace[]
  loading: boolean
  error: string | null
  threadId: string
  onOpen: (id: string) => void
}) {
  if (error) {
    return (
      <div className="p-5">
        <p className="legend text-oxide">Query failed</p>
        <p className="mt-2 text-[0.875rem] text-ink-2">{error}</p>
      </div>
    )
  }
  if (!traces.length) {
    return (
      <div className="p-5">
        <p className="legend text-ink-3">{loading ? 'Reading' : 'Nothing here'}</p>
        <p className="mt-2 max-w-[46ch] text-[0.875rem] leading-relaxed text-ink-2">
          {loading
            ? 'Asking the daemon for this thread.'
            : `The daemon holds no run whose thread id is ${threadId}. It may have fallen out of the retention window.`}
        </p>
      </div>
    )
  }
  return (
    <ol className="min-h-0 divide-y divide-scribe-2 overflow-y-auto" aria-label={`Runs in thread ${threadId}`}>
      {traces.map((t, i) => (
        <li key={t.trace_id}>
          <button
            type="button"
            onClick={() => onOpen(t.trace_id)}
            className="grid w-full grid-cols-[2.5rem_minmax(0,1fr)] items-baseline gap-x-4 px-5 py-3.5 text-left transition-colors hover:bg-panel-2"
          >
            {/* Position in the thread, which is what prev and next walk. */}
            <span className="data text-right text-[0.6875rem] text-ink-3">{i + 1}</span>
            <span className="min-w-0">
              <span className="flex items-baseline gap-2">
                <span
                  className={`truncate text-[0.9375rem] ${
                    t.status === 'error' ? 'text-oxide' : 'text-ink'
                  }`}
                >
                  {t.name}
                </span>
                {t.status === 'error' && (
                  <span className="data shrink-0 text-[0.625rem] text-oxide">fault</span>
                )}
                {t.outcome === 'blocked' && (
                  <span className="data shrink-0 text-[0.625rem] text-amber">blocked</span>
                )}
                <span className="data ml-auto shrink-0 text-[0.6875rem] text-ink-3" title={t.start_time}>
                  {ago(t.start_time)}
                </span>
              </span>
              <span className="mt-1 flex flex-wrap items-baseline gap-x-3 gap-y-1">
                {t.duration_ns != null && (
                  <span className="data text-[0.6875rem] text-ink-3">
                    {duration(t.duration_ns)}
                  </span>
                )}
                <span className="data text-[0.6875rem] text-ink-3">{t.span_count} steps</span>
                {t.cost?.total_cost != null && (
                  <span className="data text-[0.6875rem] text-ink-3">
                    {money(t.cost.total_cost, t.cost.currency)}
                  </span>
                )}
                {!t.is_complete && <span className="data text-[0.6875rem] text-amber">running</span>}
              </span>
            </span>
          </button>
        </li>
      ))}
    </ol>
  )
}

/* --------------------------------------------------------------- screen --- */

export default function Threads({
  endpoint,
  onEndpoint,
  project,
  onProject,
  initialThread,
  initialTrace,
  onOpenConversation,
}: {
  endpoint: string
  onEndpoint: (v: string) => void
  project: string
  onProject: (v: string) => void
  initialThread?: string
  initialTrace?: string
  /** Read one run of this thread as the conversation its spans encode. */
  onOpenConversation: (traceId: string, project: string) => void
}) {
  const { conn, projects, retry } = useConnection(endpoint, onEndpoint)

  const [threadId, setThreadId] = useState<string | null>(initialThread ?? null)
  /** The row it was opened from, when it was opened from the index. */
  const [picked, setPicked] = useState<ThreadSummary | null>(null)
  const [view, setView] = useState<'runs' | 'memory' | 'score'>('runs')
  const [typed, setTyped] = useState(initialThread ?? '')
  const [runs, setRuns] = useState<Trace[]>([])
  const [runsLoading, setRunsLoading] = useState(false)
  const [runsError, setRunsError] = useState<string | null>(null)
  const [open, setOpen] = useState<string | null>(initialTrace ?? null)
  const [openSpan, setOpenSpan] = useState<string | null>(null)

  // Over every project, a thread picked from the index says which one it is in.
  const scope = project === ALL_PROJECTS ? (picked?.project ?? project) : project
  // One that was typed says so with its first run.
  const held = scope === ALL_PROJECTS ? (runs[0]?.correlation.project ?? scope) : scope

  /* ---- one thread's own list ---- */

  useEffect(() => {
    if (!threadId || conn.state !== 'connected') {
      setRuns([])
      return
    }
    const ac = new AbortController()
    setRunsLoading(true)
    setRunsError(null)
    const params: TraceQuery = {
      project: scope,
      thread_id: threadId,
      sort: 'start_time',
      order: 'asc',
      limit: THREAD_PAGE,
    }
    api
      .traces(params, { endpoint, signal: ac.signal })
      .then((res) => setRuns(res.traces))
      .catch((e) => {
        if ((e as Error).name === 'AbortError') return
        setRunsError(e instanceof Error ? e.message : String(e))
      })
      .finally(() => setRunsLoading(false))
    return () => ac.abort()
  }, [threadId, scope, endpoint, conn.state])

  const chooseThread = useCallback((id: string, summary?: ThreadSummary) => {
    setThreadId(id)
    setPicked(summary ?? null)
    setView('runs')
    setTyped(id)
    setOpen(null)
    setOpenSpan(null)
  }, [])

  const at = open ? runs.findIndex((t) => t.trace_id === open) : -1
  const prev = at > 0 ? runs[at - 1] : null
  const next = at >= 0 && at < runs.length - 1 ? runs[at + 1] : null

  const step = useCallback((t: Trace | null) => {
    if (!t) return
    setOpen(t.trace_id)
    setOpenSpan(null)
  }, [])

  if (conn.state !== 'connected') {
    return (
      <Disconnected conn={conn} endpoint={endpoint} onEndpoint={onEndpoint} onRetry={retry} />
    )
  }

  return (
    <div className="grid min-h-[calc(100vh-8rem)] grid-rows-[auto_minmax(0,1fr)] lg:h-[calc(100vh-8rem)]">
      <div className="border-b border-scribe bg-panel-1">
        <div className="flex flex-wrap items-center gap-2.5 px-4 py-2.5">
          <DaemonTile health={conn.health} endpoint={endpoint} />
          <ProjectPicker projects={projects} project={project} onProject={onProject} all />
          {/* A thread id is exact, so this is a lookup rather than a search:
              the daemon matches it whole. */}
          <form
            className="flex min-w-0 flex-1 items-center gap-2 lg:max-w-[26rem] lg:flex-none"
            onSubmit={(e) => {
              e.preventDefault()
              if (typed.trim()) chooseThread(typed.trim())
            }}
          >
            <SearchField
              className="min-w-0 flex-1 lg:w-[20rem]"
              value={typed}
              onChange={setTyped}
              label="Thread id"
              placeholder="thread id"
            />
            <Action
              onClick={() => typed.trim() && chooseThread(typed.trim())}
              disabled={!typed.trim() || typed.trim() === threadId}
              title="Read the runs in this thread"
            >
              open
            </Action>
          </form>
        </div>
        <div className="ticks opacity-40" aria-hidden="true" />
      </div>

      <div className="grid min-h-0 lg:grid-cols-[minmax(0,26rem)_minmax(0,1fr)]">
        {/* One pane at a time where there is no room for two. */}
        <div className={`grid min-h-0 ${threadId ? 'max-lg:hidden' : ''}`}>
          <ThreadIndex endpoint={endpoint} project={project} selected={threadId} selectedProject={picked?.project} onSelect={chooseThread} />
        </div>

        <section className={`grid min-h-0 overflow-hidden ${threadId ? '' : 'max-lg:hidden'}`}>
          {!threadId ? (
            <div className="grid place-content-center p-10">
              <p className="max-w-[46ch] text-center text-[0.9375rem] leading-relaxed text-ink-2">
                Choose a thread to read its runs, and what the agent looked up in memory and in
                documents along the way.
              </p>
            </div>
          ) : (
            <div className="grid min-h-0 grid-rows-[auto_minmax(0,1fr)] overflow-hidden">
              <header className="flex flex-wrap items-baseline gap-x-4 gap-y-2 border-b border-scribe-2 px-5 py-3">
                <span className="lg:hidden">
                  <Action onClick={() => setThreadId(null)} title="Back to every thread">
                    threads
                  </Action>
                </span>
                <h2 className="legend text-ink-3 max-lg:hidden">Thread</h2>
                <CopyValue value={threadId} className="data text-[0.8125rem] text-ink">
                  <span>{threadId}</span>
                </CopyValue>
                <span className="data text-[0.6875rem] text-ink-3">
                  {runsLoading
                    ? 'reading…'
                    : `${runs.length} run${runs.length === 1 ? '' : 's'}`}
                </span>

                <div className="ml-auto flex flex-wrap items-center gap-1.5">
                  {!open && (
                    <>
                      <Action pressed={view === 'runs'} onClick={() => setView('runs')}>
                        runs
                      </Action>
                      <Action pressed={view === 'memory'} onClick={() => setView('memory')}>
                        memory and retrieval
                      </Action>
                      {runs.length > 0 && (
                        <Action
                          pressed={view === 'score'}
                          onClick={() => setView('score')}
                          title="Score the conversation as a whole"
                        >
                          score
                        </Action>
                      )}
                    </>
                  )}
                  {/* Prev and next are drawn only while a run is open, because
                      with nothing open they have no run to be previous to, and
                      a disabled control whose reason names a position the
                      reader is not at explains nothing. */}
                  {at >= 0 && (
                    <>
                      <Action
                        onClick={() => step(prev)}
                        disabled={!prev}
                        title={
                          prev
                            ? `Previous run: ${prev.name}`
                            : 'This is the first run in this thread'
                        }
                      >
                        prev
                      </Action>
                      <Action
                        onClick={() => step(next)}
                        disabled={!next}
                        title={
                          next ? `Next run: ${next.name}` : 'This is the last run in this thread'
                        }
                      >
                        next
                      </Action>
                      <span className="data text-[0.6875rem] text-ink-3">
                        run {at + 1} of {runs.length}
                      </span>
                    </>
                  )}
                  {open && (
                    <Action
                      onClick={() => {
                        setOpen(null)
                        setOpenSpan(null)
                      }}
                      title="Back to the thread"
                    >
                      back
                    </Action>
                  )}
                </div>
              </header>

              {open ? (
                <TracePanel
                  key={open}
                  traceId={open}
                  project={runs[at]?.correlation.project ?? held}
                  endpoint={endpoint}
                  spanId={openSpan}
                  onSpanChange={setOpenSpan}
                  className="min-h-0"
                  headerAction={
                    <Action
                      onClick={() => onOpenConversation(open, runs[at]?.correlation.project ?? held)}
                      title="Read this run as the conversation its steps encode"
                    >
                      conversation
                    </Action>
                  }
                />
              ) : view === 'memory' ? (
                <ThreadMemory
                  endpoint={endpoint}
                  project={held}
                  threadId={threadId}
                  resourceId={picked?.resource_id ?? runs.find((r) => r.correlation.resource_id)?.correlation.resource_id}
                  onOpen={(trace, span) => {
                    setOpen(trace)
                    setOpenSpan(span)
                  }}
                />
              ) : view === 'score' ? (
                <div className="min-h-0 overflow-y-auto">
                  <ScoreThread
                    key={threadId}
                    endpoint={endpoint}
                    project={held}
                    threadId={threadId}
                    onOpenTrace={(id) => {
                      setOpen(id)
                      setOpenSpan(null)
                    }}
                  />
                </div>
              ) : (
                <ThreadRuns
                  traces={runs}
                  loading={runsLoading}
                  error={runsError}
                  threadId={threadId}
                  onOpen={(id) => {
                    setOpen(id)
                    setOpenSpan(null)
                  }}
                />
              )}
            </div>
          )}
        </section>
      </div>
    </div>
  )
}
