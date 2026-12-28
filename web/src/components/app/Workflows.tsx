/**
 * The workflows screen: the durable runs the daemon holds, what they are
 * waiting for, the schedules that start them, and the definitions they walk.
 *
 * A run is a row the daemon walks, so this screen is the row drawn: where the
 * cursor is, what each attempt answered, who served it, what the run waits
 * for, and the events in the order they were committed. Nothing here is
 * inferred. A status is the daemon's word for it, an absent cost is shown as
 * absent, and a start, an answer or a cancel is a request the daemon decides.
 *
 * The view and what is open in it live in the address, so a reload or a shared
 * link opens on both.
 */

import { useCallback, useEffect, useState } from 'react'
import type { Run } from '@/generated/types'
import { Disconnected } from './Explorer'
import { DaemonTile, ProjectPicker, useConnection } from './shell'
import { Definitions } from './workflows/Definitions'
import { Inbox } from './workflows/Inbox'
import { NO_FILTERS, RunFilterBar, RunList, useRunList } from './workflows/RunList'
import type { RunFilters } from './workflows/RunList'
import { RunInspector } from './workflows/RunInspector'
import { Schedules } from './workflows/Schedules'
import { StartRun } from './workflows/StartRun'
import { useRun } from './workflows/use-run'
import { Action } from './workflows/parts'

/** The panel a row in the list drives. */
const PANEL_ID = 'mcpd-run-panel'

const VIEWS = [
  { id: 'runs', label: 'Runs' },
  { id: 'waiting', label: 'Waiting' },
  { id: 'schedules', label: 'Schedules' },
  { id: 'definitions', label: 'Definitions' },
] as const
type View = (typeof VIEWS)[number]['id']

function placeInUrl(): { view: View; definition?: string } {
  const p = new URLSearchParams(location.search)
  const view = VIEWS.find((x) => x.id === p.get('view'))?.id ?? 'runs'
  return { view, definition: p.get('definition') ?? undefined }
}

export default function Workflows({
  endpoint,
  onEndpoint,
  project,
  onProject,
  onOpenTrace,
  run,
  onRun,
}: {
  endpoint: string
  onEndpoint: (v: string) => void
  project: string
  onProject: (v: string) => void
  onOpenTrace: (traceId: string) => void
  /** The run the address names. */
  run?: string
  onRun: (runId: string | undefined) => void
}) {
  const { conn, projects, retry } = useConnection(endpoint, onEndpoint)
  const [{ view, definition }, setPlace] = useState(placeInUrl)
  const [filters, setFilters] = useState(NO_FILTERS)
  // The definition a start form opens on, `''` for none in particular.
  const [starting, setStarting] = useState<string | null>(null)

  const connected = conn.state === 'connected'
  const list = useRunList(endpoint, project, filters, connected && view === 'runs')

  useEffect(() => {
    const onPop = () => setPlace(placeInUrl())
    window.addEventListener('popstate', onPop)
    return () => window.removeEventListener('popstate', onPop)
  }, [])

  const show = useCallback((next: View, opened?: string) => {
    setPlace({ view: next, definition: opened })
    const p = new URLSearchParams(location.search)
    if (next === 'runs') p.delete('view')
    else p.set('view', next)
    if (opened) p.set('definition', opened)
    else p.delete('definition')
    history.pushState(history.state, '', `${location.pathname}?${p}`)
  }, [])

  const openRun = useCallback(
    (runId: string | undefined) => {
      setStarting(null)
      onRun(runId)
      if (runId) show('runs')
    },
    [onRun, show],
  )

  const startRun = (id: string) => {
    onRun(undefined)
    setStarting(id)
    show('runs')
  }

  const listRuns = (narrowed: Partial<RunFilters>) => {
    setFilters({ ...NO_FILTERS, ...narrowed })
    openRun(undefined)
    show('runs')
  }

  if (conn.state !== 'connected') {
    return <Disconnected conn={conn} endpoint={endpoint} onEndpoint={onEndpoint} onRetry={retry} />
  }

  return (
    <div className="grid min-h-[calc(100vh-11rem)] grid-rows-[auto_minmax(0,1fr)]">
      <div className="flex flex-wrap items-center gap-2.5 border-b border-scribe bg-panel-1 px-4 py-2.5">
        <DaemonTile health={conn.health} endpoint={endpoint} />
        <ProjectPicker
          projects={projects}
          project={project}
          onProject={(p) => {
            // The open run is the other project's.
            onRun(undefined)
            onProject(p)
          }}
        />
        <nav aria-label="Workflow views" className="flex gap-4 px-1.5">
          {VIEWS.map((v) => (
            <button
              key={v.id}
              type="button"
              onClick={() => show(v.id)}
              aria-current={v.id === view ? 'page' : undefined}
              className={`text-[0.875rem] ${v.id === view ? 'font-medium text-ink' : 'text-ink-3 hover:text-ink'}`}
            >
              {v.label}
            </button>
          ))}
        </nav>
        {view === 'runs' && (
          <>
            <RunFilterBar value={filters} onChange={setFilters} />
            <span className="ml-auto">
              <Action
                onClick={() => startRun(filters.definition.trim())}
              >
                Start a run
              </Action>
            </span>
          </>
        )}
      </div>

      {view === 'waiting' && <Inbox endpoint={endpoint} project={project} onOpenRun={openRun} />}
      {view === 'schedules' && (
        <Schedules
          endpoint={endpoint}
          project={project}
          onOpenRun={openRun}
          onRuns={(schedule) => listRuns({ schedule })}
        />
      )}
      {view === 'definitions' && (
        <Definitions
          endpoint={endpoint}
          project={project}
          open={definition}
          onOpen={(id) => show('definitions', id)}
          onStart={startRun}
          onRuns={(id) => listRuns({ definition: id })}
        />
      )}

      {view === 'runs' && (
        <div className="grid min-h-0 grid-rows-[minmax(0,1fr)_auto] 2xl:grid-cols-[minmax(0,1fr)_minmax(0,34rem)] 2xl:grid-rows-1">
          <div className="min-h-0 overflow-y-auto">
            <RunList list={list} openId={run} controls={PANEL_ID} onOpen={openRun} />
          </div>
          <aside
            id={PANEL_ID}
            aria-label="Run detail"
            className="min-h-0 overflow-y-auto border-t border-scribe-2 p-5 2xl:border-l 2xl:border-t-0"
          >
            {starting !== null ? (
              <StartRun
                endpoint={endpoint}
                project={project}
                initialDefinition={starting || undefined}
                onClose={() => setStarting(null)}
                onStarted={(started) => {
                  openRun(started.run_id)
                  void list.load()
                }}
              />
            ) : run ? (
              <OpenRun
                key={run}
                runId={run}
                endpoint={endpoint}
                project={project}
                onProject={onProject}
                onOpenTrace={onOpenTrace}
                onOpenRun={openRun}
                onEnded={() => void list.load()}
                onStarted={(started) => {
                  openRun(started.run_id)
                  void list.load()
                }}
              />
            ) : (
              <p className="max-w-[40ch] text-[0.875rem] leading-relaxed text-ink-3">
                Choose a run to read its attempts, what it is waiting for, and its journal.
              </p>
            )}
          </aside>
        </div>
      )}
    </div>
  )
}

function OpenRun({
  runId,
  endpoint,
  project,
  onProject,
  onOpenTrace,
  onOpenRun,
  onEnded,
  onStarted,
}: {
  runId: string
  endpoint: string
  project: string
  onProject: (v: string) => void
  onOpenTrace: (traceId: string) => void
  onOpenRun: (runId: string) => void
  onEnded: () => void
  onStarted: (run: Run) => void
}) {
  const { detail, events, said, error, reload } = useRun(runId, endpoint, onEnded)
  const owner = detail?.run.project
  // A link names a run and may name no project, so the screen follows the run
  // to the project that owns it rather than listing another one beside it.
  useEffect(() => {
    if (owner && owner !== project) onProject(owner)
  }, [owner, project, onProject])
  return (
    <RunInspector
      endpoint={endpoint}
      detail={detail}
      events={events}
      said={said}
      error={error}
      reload={reload}
      onOpenTrace={onOpenTrace}
      onOpenRun={onOpenRun}
      onStarted={onStarted}
    />
  )
}
