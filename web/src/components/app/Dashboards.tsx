/**
 * The dashboards screen: a project's saved questions, and their answers now.
 *
 * Which dashboard is open and the window it looks at are in the address, so a
 * copied link opens on the same figures for everybody who may read the project.
 */

import { useCallback, useEffect, useState } from 'react'
import type { Dashboard, Destination, Monitor, Widget } from '@/generated/types'
import { ago } from '@/lib/api'
import { dashboards, STARTER, WINDOWS } from './dashboards/api'
import { draftOf } from './dashboards/monitor'
import { WidgetForm } from './dashboards/WidgetForm'
import { WidgetView } from './dashboards/WidgetView'
import { Action, Remove, useAction } from './datasets/form'
import { Disconnected } from './Explorer'
import { alerts } from './monitors/api'
import MonitorForm from './monitors/MonitorForm'
import { Empty, Failure, message, Toolbar } from './screen-kit'
import type { ScreenProps } from './screen-kit'
import { useConnection } from './shell'
import { CopyValue } from './trace-ui'

/** How often an open dashboard asks again. */
const REFRESH_MS = 60_000
const MOST_WIDGETS = 24
const BLANK: Widget = { title: '', kind: 'number', source: 'traces', measures: [{ agg: 'count' }] }

function inUrl(name: string): string | null {
  return typeof window === 'undefined' ? null : new URLSearchParams(location.search).get(name)
}

function writeUrl(values: Record<string, string | null>) {
  const p = new URLSearchParams(location.search)
  for (const [k, v] of Object.entries(values)) {
    if (v) p.set(k, v)
    else p.delete(k)
  }
  history.replaceState(history.state, '', `${location.pathname}?${p}`)
}

export default function Dashboards({ endpoint, onEndpoint, project, onProject }: ScreenProps) {
  const { conn, projects, retry } = useConnection(endpoint, onEndpoint)
  const [all, setAll] = useState<Dashboard[] | null>(null)
  const [openId, setOpenId] = useState<string | null>(() => inUrl('dashboard'))
  const [range, setRange] = useState<string | null>(() => inUrl('window'))
  const [error, setError] = useState<string | null>(null)
  const { busy, run, failure } = useAction()

  const open = useCallback((id: string | null) => {
    setOpenId(id)
    setRange(null)
    writeUrl({ dashboard: id, window: null })
  }, [])

  useEffect(() => {
    if (conn.state !== 'connected') return
    const ac = new AbortController()
    setAll(null)
    setError(null)
    dashboards
      .list(project, { endpoint, signal: ac.signal })
      .then(setAll)
      .catch((e) => {
        if ((e as Error).name !== 'AbortError') setError(message(e))
      })
    return () => ac.abort()
  }, [conn.state, endpoint, project])

  // Leaving the screen takes its parameters with it.
  useEffect(() => () => writeUrl({ dashboard: null, window: null }), [])

  if (conn.state !== 'connected') {
    return <Disconnected conn={conn} endpoint={endpoint} onEndpoint={onEndpoint} onRetry={retry} />
  }

  const current = all?.find((d) => d.id === openId) ?? null
  const create = (name: string, widgets: Widget[]) =>
    run(async () => {
      const made = await dashboards.create(project, { name, widgets }, { endpoint })
      setAll((was) => [...(was ?? []), made])
      open(made.id)
    })

  return (
    <div className="min-h-[calc(100vh-11rem)]">
      <Toolbar
        health={conn.health}
        endpoint={endpoint}
        projects={projects}
        project={project}
        onProject={(p) => {
          open(null)
          onProject(p)
        }}
      >
        {current && (
          <>
            <select className="field" aria-label="Dashboard" value={current.id} onChange={(e) => open(e.target.value || null)}>
              <option value="">every dashboard</option>
              {all?.map((d) => (
                <option key={d.id} value={d.id}>
                  {d.name}
                </option>
              ))}
            </select>
            <select
              className="field"
              aria-label="Window"
              value={range ?? current.window}
              onChange={(e) => {
                setRange(e.target.value)
                writeUrl({ window: e.target.value })
              }}
            >
              {!WINDOWS.some(([id]) => id === (range ?? current.window)) && (
                <option value={range ?? current.window}>{(range ?? current.window).slice(1)}</option>
              )}
              {WINDOWS.map(([id, label]) => (
                <option key={id} value={id}>
                  {label}
                </option>
              ))}
            </select>
          </>
        )}
      </Toolbar>

      <div className="mx-auto max-w-[86rem] px-4 py-6 sm:px-6">
        {error && <Failure title="Query failed" error={error} />}
        {failure}
        {all && openId && !current && (
          <Empty>
            This project has no dashboard with that id. It may have been deleted, or it is in another project.{' '}
            <button type="button" className="link" onClick={() => open(null)}>
              See the ones it has
            </button>
          </Empty>
        )}
        {all && !openId && <Index all={all} busy={busy} onOpen={open} onCreate={create} />}
        {current && (
          <Board
            key={`${current.id} ${current.version}`}
            board={current}
            endpoint={endpoint}
            window={range ?? current.window}
            onSaved={(d) => setAll((was) => was?.map((x) => (x.id === d.id ? d : x)) ?? null)}
            onDeleted={() => {
              setAll((was) => was?.filter((x) => x.id !== current.id) ?? null)
              open(null)
            }}
          />
        )}
      </div>
    </div>
  )
}

/** An address that opens on this dashboard for whoever may read the project. */
function linkTo(d: Dashboard, looks: string): string {
  const p = new URLSearchParams({ screen: 'dashboards', project: d.project, dashboard: d.id, window: looks })
  return `${location.origin}${location.pathname}?${p}`
}

function Index({
  all,
  busy,
  onOpen,
  onCreate,
}: {
  all: Dashboard[]
  busy: boolean
  onOpen: (id: string) => void
  onCreate: (name: string, widgets: Widget[]) => void
}) {
  const [name, setName] = useState('')
  const given = name.trim()
  return (
    <div className="max-w-[46rem]">
      {all.length === 0 && (
        <Empty>
          No dashboard yet. One is a page of numbers, charts and tables over this project’s runs, steps, scores,
          feedback and metrics.
        </Empty>
      )}
      <ul>
        {all.map((d) => (
          <li key={d.id}>
            <button
              type="button"
              onClick={() => onOpen(d.id)}
              className="flex w-full items-baseline gap-4 py-2.5 text-left text-[0.9375rem] text-ink hover:underline"
            >
              <span className="min-w-0 truncate">{d.name}</span>
              <span className="data ml-auto shrink-0 text-[0.75rem] text-ink-3">
                {d.widgets.length} widget{d.widgets.length === 1 ? '' : 's'}, changed {ago(d.updated_at)}
              </span>
            </button>
          </li>
        ))}
      </ul>
      <form
        className="mt-6 flex flex-wrap items-center gap-3"
        onSubmit={(e) => {
          e.preventDefault()
          if (given) onCreate(given, STARTER)
        }}
      >
        <input className="field w-64" aria-label="Name" placeholder="Name of a new dashboard" value={name} onChange={(e) => setName(e.target.value)} />
        <button type="submit" className="legend panel-raised px-3 py-2 text-ink hover:bg-panel-3 disabled:text-ink-3" disabled={busy || !given}>
          Create with the usual numbers
        </button>
        <Action disabled={busy || !given} onClick={() => onCreate(given, [])}>
          Create empty
        </Action>
      </form>
    </div>
  )
}

function Board({
  board,
  endpoint,
  window: looks,
  onSaved,
  onDeleted,
}: {
  board: Dashboard
  endpoint: string
  window: string
  onSaved: (d: Dashboard) => void
  onDeleted: () => void
}) {
  const { project } = board
  const [editing, setEditing] = useState(board.widgets.length === 0)
  const [name, setName] = useState(board.name)
  const [widgets, setWidgets] = useState(board.widgets)
  /** The widget in the form: its place, or one past the end for a new one. */
  const [writing, setWriting] = useState<number | null>(null)
  const [watching, setWatching] = useState<{ draft: Partial<Monitor>; destinations: Destination[] } | null>(null)
  const [made, setMade] = useState(false)
  const [nonce, setNonce] = useState(0)
  const { busy, run, failure } = useAction()
  const reading = { endpoint, project, window: looks, nonce }

  useEffect(() => {
    const t = setInterval(() => {
      if (document.visibilityState === 'visible') setNonce((n) => n + 1)
    }, REFRESH_MS)
    return () => clearInterval(t)
  }, [])

  const stop = () => {
    setName(board.name)
    setWidgets(board.widgets)
    setWriting(null)
    setEditing(false)
  }
  const save = () =>
    run(async () => {
      onSaved(await dashboards.update(project, board.id, { name, window: looks, widgets, version: board.version }, { endpoint }))
    })
  const move = (from: number, by: number) => {
    const next = [...widgets]
    next.splice(from + by, 0, ...next.splice(from, 1))
    setWidgets(next)
  }

  return (
    <>
      <div className="flex flex-wrap items-center gap-3">
        {editing ? (
          <input className="field w-72" aria-label="Name" value={name} onChange={(e) => setName(e.target.value)} />
        ) : (
          <h2 className="display text-[1.25rem]">{board.name}</h2>
        )}
        <div className="ml-auto flex flex-wrap items-center gap-3 text-[0.8125rem]">
          {editing ? (
            <>
              <button
                type="button"
                className="btn-primary px-4 py-2 text-[0.8125rem] disabled:opacity-50"
                disabled={busy || writing !== null || !name.trim()}
                onClick={save}
              >
                Save
              </button>
              <Action onClick={stop}>Cancel</Action>
              <Remove
                label="Delete"
                confirm="For everybody in this project?"
                onConfirm={() => run(async () => dashboards.remove(project, board.id, { endpoint }).then(onDeleted))}
              />
            </>
          ) : (
            <>
              <CopyValue value={linkTo(board, looks)} className="link">
                Copy the link
              </CopyValue>
              <Action onClick={() => setEditing(true)}>Edit</Action>
            </>
          )}
        </div>
      </div>
      {editing && <p className="mt-2 text-[0.8125rem] text-ink-3">It is saved with the window chosen above.</p>}
      {failure}

      {made && !watching && (
        <p className="mt-4 text-[0.8125rem] text-ink-2" role="status">
          The monitor is made. It is on the Monitors screen.
        </p>
      )}

      {watching && (
        <div className="mt-6">
          <MonitorForm
            endpoint={endpoint}
            project={project}
            base={null}
            draft={watching.draft}
            destinations={watching.destinations}
            onSaved={() => {
              setWatching(null)
              setMade(true)
            }}
            onCancel={() => setWatching(null)}
          />
        </div>
      )}

      <div className="mt-6 grid grid-cols-1 gap-x-10 gap-y-10 lg:grid-cols-2">
        {widgets.map((w, i) =>
          writing === i ? (
            <div key={i} className="lg:col-span-2">
              <WidgetForm
                base={w}
                reading={reading}
                onCancel={() => setWriting(null)}
                onDone={(next) => {
                  setWidgets(widgets.map((x, n) => (n === i ? next : x)))
                  setWriting(null)
                }}
              />
            </div>
          ) : (
            <section key={i} className={`min-w-0 ${w.wide ? 'lg:col-span-2' : ''}`}>
              <div className="mb-3 flex flex-wrap items-baseline gap-x-4 gap-y-1">
                <h3 className="text-[0.9375rem] text-ink">{w.title}</h3>
                <span className="ml-auto flex flex-wrap gap-x-4 text-[0.75rem] text-ink-3">
                  {editing ? (
                    <>
                      <button type="button" className="link" onClick={() => setWriting(i)}>
                        change
                      </button>
                      {i > 0 && (
                        <button type="button" className="link" onClick={() => move(i, -1)}>
                          earlier
                        </button>
                      )}
                      {i < widgets.length - 1 && (
                        <button type="button" className="link" onClick={() => move(i, 1)}>
                          later
                        </button>
                      )}
                      <button type="button" className="link" onClick={() => setWidgets(widgets.filter((_, n) => n !== i))}>
                        remove
                      </button>
                    </>
                  ) : (
                    <button
                      type="button"
                      className="link"
                      title="Be told when this number crosses a line"
                      onClick={() =>
                        run(async () =>
                          setWatching({
                            draft: draftOf(w, looks),
                            destinations: await alerts.destinations(project, { endpoint }),
                          }),
                        )
                      }
                    >
                      create a monitor
                    </button>
                  )}
                </span>
              </div>
              <WidgetView widget={w} reading={reading} />
            </section>
          ),
        )}
        {writing === widgets.length && (
          <div className="lg:col-span-2">
            <WidgetForm
              base={BLANK}
              reading={reading}
              onCancel={() => setWriting(null)}
              onDone={(next) => {
                setWidgets([...widgets, next])
                setWriting(null)
              }}
            />
          </div>
        )}
      </div>
      {editing && writing === null && widgets.length < MOST_WIDGETS && (
        <div className="mt-8">
          <Action onClick={() => setWriting(widgets.length)}>Add a widget</Action>
        </div>
      )}
    </>
  )
}
