/**
 * Try a prompt version on the project's model, and set two versions side by
 * side.
 *
 * Each cell is one request, so a slow answer holds up nothing but its own
 * cell, and leaving the screen stops the ones that have not started.
 */

import { useEffect, useMemo, useRef, useState } from 'react'
import { request } from '@/lib/api'
import type { ClientOptions } from '@/lib/api'
import type { Dataset, DatasetItem, Prompt, PromptRun, RunPromptRequest } from '@/generated/types'
import { datasets as datasetCalls } from '../datasets/api'
import { Area, Field } from '../datasets/form'
import { Failure, message, more } from '../screen-kit'

const run = (project: string, name: string, body: RunPromptRequest, o: ClientOptions) =>
  request<PromptRun>(
    `/v1/api/prompts/${encodeURIComponent(name)}/run?${new URLSearchParams({ project })}`,
    o,
    body,
  )

/** Requests open at once. The model is usually the one that limits. */
const AT_ONCE = 3
const CASES = [1, 5, 10, 25]

interface Cell {
  state: 'waiting' | 'running' | 'done' | 'failed'
  run?: PromptRun
  error?: string
}
/** One set of variables, with a cell for each version. */
interface Row {
  key: string
  label: string
  cells: Cell[]
}

const brief = (v: unknown) => {
  const s = typeof v === 'string' ? v : JSON.stringify(v)
  return s.length > 160 ? `${s.slice(0, 160)}…` : s
}

export default function Playground({
  endpoint,
  project,
  versions,
  selected,
  onOpenTrace,
}: {
  endpoint: string
  project: string
  versions: Prompt[]
  selected: number
  onOpenTrace: (id: string) => void
}) {
  const [first, setFirst] = useState(selected)
  const [second, setSecond] = useState<number | null>(null)
  const [source, setSource] = useState<'typed' | 'dataset'>('typed')
  const [typed, setTyped] = useState<Record<string, string>>({})
  const [datasets, setDatasets] = useState<Dataset[]>([])
  const [dataset, setDataset] = useState('')
  const [cases, setCases] = useState(5)
  const [columns, setColumns] = useState<number[]>([])
  const [rows, setRows] = useState<Row[]>([])
  const [error, setError] = useState<string | null>(null)
  const going = useRef<AbortController | null>(null)
  const [busy, setBusy] = useState(false)

  // The version chosen in the list above is the one being looked at.
  useEffect(() => setFirst(selected), [selected])
  useEffect(() => {
    const ac = new AbortController()
    more
      .datasets(project, { endpoint, signal: ac.signal })
      .then(setDatasets)
      .catch(() => {})
    return () => {
      ac.abort()
      going.current?.abort()
    }
  }, [endpoint, project])

  const chosen = useMemo(
    () => [first, ...(second !== null && second !== first ? [second] : [])],
    [first, second],
  )
  const variables = useMemo(() => {
    const all = new Set<string>()
    for (const v of versions) if (chosen.includes(v.version)) v.variables.forEach((x) => all.add(x))
    return [...all]
  }, [versions, chosen])

  const start = async () => {
    going.current?.abort()
    const ac = new AbortController()
    going.current = ac
    const o = { endpoint, signal: ac.signal }
    setError(null)
    setBusy(true)
    try {
      const given = Object.fromEntries(variables.flatMap((v) => (typed[v] ? [[v, typed[v]]] : [])))
      let inputs: { key: string; label: string; body: RunPromptRequest }[]
      if (source === 'typed') {
        inputs = [{ key: 'typed', label: '', body: { variables: given } }]
      } else {
        const items: DatasetItem[] = await datasetCalls.items(dataset, null, o)
        if (items.length === 0) throw new Error('That dataset holds no case.')
        inputs = items.slice(0, cases).map((i) => ({
          key: i.item_id,
          label: brief(i.input),
          body: { dataset_id: dataset, item_id: i.item_id, variables: given },
        }))
      }
      setColumns(chosen)
      setRows(inputs.map((i) => ({ key: i.key, label: i.label, cells: chosen.map(() => ({ state: 'waiting' })) })))
      const put = (r: number, c: number, cell: Cell) => {
        if (ac.signal.aborted) return
        setRows((all) =>
          all.map((row, i) => (i === r ? { ...row, cells: row.cells.map((x, j) => (j === c ? cell : x)) } : row)),
        )
      }
      const work = inputs.flatMap((input, r) => chosen.map((version, c) => ({ input, version, r, c })))
      const worker = async () => {
        for (let next = work.shift(); next && !ac.signal.aborted; next = work.shift()) {
          const { input, version, r, c } = next
          put(r, c, { state: 'running' })
          try {
            const answer = await run(project, versions[0].name, { ...input.body, version }, o)
            put(r, c, { state: answer.error ? 'failed' : 'done', run: answer, error: answer.error ?? undefined })
          } catch (e) {
            put(r, c, { state: 'failed', error: message(e) })
          }
        }
      }
      await Promise.all(Array.from({ length: AT_ONCE }, worker))
    } catch (e) {
      if ((e as Error).name !== 'AbortError') setError(message(e))
    } finally {
      if (going.current === ac) setBusy(false)
    }
  }

  const name = (v: Prompt) => `v${v.version}${v.labels.length ? ` (${v.labels.join(', ')})` : ''}`

  return (
    <div className="space-y-5">
      <form
        className="panel space-y-4 p-4"
        onSubmit={(e) => {
          e.preventDefault()
          void start()
        }}
      >
        <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
          <Field label="Version">
            <select className="field w-full" value={first} onChange={(e) => setFirst(Number(e.target.value))}>
              {versions.map((v) => (
                <option key={v.version} value={v.version}>
                  {name(v)}
                </option>
              ))}
            </select>
          </Field>
          <Field label="Compare with">
            <select
              className="field w-full"
              value={second ?? ''}
              onChange={(e) => setSecond(e.target.value ? Number(e.target.value) : null)}
            >
              <option value="">nothing</option>
              {versions
                .filter((v) => v.version !== first)
                .map((v) => (
                  <option key={v.version} value={v.version}>
                    {name(v)}
                  </option>
                ))}
            </select>
          </Field>
          <Field label="Run on">
            <select
              className="field w-full"
              value={source === 'typed' ? '' : dataset}
              onChange={(e) => {
                setSource(e.target.value ? 'dataset' : 'typed')
                setDataset(e.target.value)
              }}
            >
              <option value="">values you type</option>
              {datasets.map((d) => (
                <option key={d.dataset_id} value={d.dataset_id}>
                  {d.name}
                </option>
              ))}
            </select>
          </Field>
          {source === 'dataset' && (
            <Field label="Cases">
              <select className="field w-full" value={cases} onChange={(e) => setCases(Number(e.target.value))}>
                {CASES.map((n) => (
                  <option key={n} value={n}>
                    {n === 1 ? 'the first' : `the first ${n}`}
                  </option>
                ))}
              </select>
            </Field>
          )}
        </div>
        {variables.length > 0 && (
          <div className="grid gap-4 sm:grid-cols-2">
            {variables.map((v) => (
              <Area
                key={v}
                label={v}
                hint={source === 'dataset' ? 'Empty takes the case’s own value.' : undefined}
                value={typed[v] ?? ''}
                onChange={(text) => setTyped((t) => ({ ...t, [v]: text }))}
              />
            ))}
          </div>
        )}
        <div className="flex flex-wrap items-center gap-3">
          <button type="submit" className="legend panel-raised px-3 py-2 text-ink hover:bg-panel-3" disabled={busy}>
            {busy ? 'Running…' : 'Run'}
          </button>
          {busy && (
            <button
              type="button"
              className="link text-[0.8125rem]"
              onClick={() => {
                going.current?.abort()
                setBusy(false)
              }}
            >
              stop
            </button>
          )}
        </div>
      </form>
      {error && <Failure title="Not run" error={error} />}
      {rows.length > 0 && <Answers rows={rows} columns={columns} onOpenTrace={onOpenTrace} />}
    </div>
  )
}

const money = (r: PromptRun) => {
  const c = r.cost?.total_cost
  return c == null ? null : `${r.cost?.currency === 'USD' ? '$' : ''}${Number(c.toPrecision(3))}`
}

function Answers({
  rows,
  columns,
  onOpenTrace,
}: {
  rows: Row[]
  columns: number[]
  onOpenTrace: (id: string) => void
}) {
  return (
    <div className="space-y-6">
      {rows.length > 1 && <Totals rows={rows} columns={columns} />}
      {rows.map((row) => (
        <div key={row.key}>
          {row.label && <p className="data mb-2 text-[0.75rem] break-words text-ink-3">{row.label}</p>}
          <div className={`grid gap-4 ${columns.length > 1 ? 'lg:grid-cols-2' : ''}`}>
            {row.cells.map((cell, i) => (
              <Answer key={columns[i]} version={columns[i]} cell={cell} onOpenTrace={onOpenTrace} />
            ))}
          </div>
        </div>
      ))}
    </div>
  )
}

function Answer({ version, cell, onOpenTrace }: { version: number; cell: Cell; onOpenTrace: (id: string) => void }) {
  const r = cell.run
  const said = r?.output ?? (r?.message ? JSON.stringify(r.message, null, 2) : '')
  const facts = r && [
    r.model,
    r.usage?.input_tokens != null && `${r.usage.input_tokens} in, ${r.usage.output_tokens ?? 0} out`,
    money(r),
    `${(r.latency_ms / 1000).toFixed(1)} s`,
  ]
  return (
    <div className="panel min-w-0 p-4 text-[0.8125rem]">
      <p className="text-ink-3">
        <span className="data text-ink">v{version}</span>
        {facts && ` ${facts.filter(Boolean).join(', ')}`}
        {r?.trace_id && (
          <>
            {' '}
            <button type="button" className="link" onClick={() => onOpenTrace(r.trace_id as string)}>
              open the run
            </button>
          </>
        )}
      </p>
      {cell.state === 'waiting' && <p className="mt-2 text-ink-3">Waiting.</p>}
      {cell.state === 'running' && <p className="mt-2 text-ink-3">Asking the model…</p>}
      {cell.error && <p className="mt-2 text-oxide">{cell.error}</p>}
      {said && <div className="mt-2 break-words whitespace-pre-wrap text-ink">{said}</div>}
      {r?.finish_reason === 'length' && <p className="mt-2 text-ink-3">Cut off at the token limit.</p>}
    </div>
  )
}

/** What each version cost over every case, once there is more than one. */
function Totals({ rows, columns }: { rows: Row[]; columns: number[] }) {
  return (
    <table className="text-left text-[0.8125rem]">
      <thead className="legend text-ink-3">
        <tr>
          {['Version', 'Answered', 'Output tokens', 'Cost', 'Mean time'].map((h) => (
            <th key={h} className="py-1 pr-6">
              {h}
            </th>
          ))}
        </tr>
      </thead>
      <tbody className="data">
        {columns.map((version, i) => {
          const done = rows.flatMap((r) => (r.cells[i].state === 'done' && r.cells[i].run ? [r.cells[i].run] : []))
          const sum = (of: (r: PromptRun) => number | null | undefined) => done.reduce((n, r) => n + (of(r) ?? 0), 0)
          const priced = done.some((r) => r.cost?.total_cost != null)
          return (
            <tr key={version}>
              <td className="py-1 pr-6">v{version}</td>
              <td className="py-1 pr-6">
                {done.length} of {rows.length}
              </td>
              <td className="py-1 pr-6">{sum((r) => r.usage?.output_tokens)}</td>
              <td className="py-1 pr-6">
                {priced ? `$${Number(sum((r) => r.cost?.total_cost).toPrecision(3))}` : 'no price'}
              </td>
              <td className="py-1 pr-6">
                {done.length ? `${(sum((r) => r.latency_ms) / done.length / 1000).toFixed(1)} s` : ''}
              </td>
            </tr>
          )
        })}
      </tbody>
    </table>
  )
}
