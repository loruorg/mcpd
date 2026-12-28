/** What the project can run: each definition, drawn, and what changed in each version. */

import { useEffect, useMemo, useState } from 'react'
import type { Definition } from '@/generated/types'
import { ago } from '@/lib/api'
import { diffDefinitions } from '@/lib/definition-diff'
import type { FieldChange } from '@/lib/definition-diff'
import { insideOf, layout, stepsOf } from '@/lib/workflow-graph'
import { inputSchemaOf, useDefinitions } from './DefinitionPicker'
import { Graph } from './Graph'
import { Action, Payload, Problem } from './parts'
import { Labelled } from './SchemaForm'

const PANEL_ID = 'mcpd-definition-panel'

export function Definitions({
  endpoint,
  project,
  open,
  onOpen,
  onStart,
  onRuns,
}: {
  endpoint: string
  project: string
  /** The definition the address names. */
  open?: string
  onOpen: (id: string | undefined) => void
  /** Start a run of one. */
  onStart: (id: string) => void
  /** List the runs of one. */
  onRuns: (id: string) => void
}) {
  const [error, setError] = useState<string | null>(null)
  const definitions = useDefinitions(endpoint, project, setError)
  // The daemon lists the highest version first within an id.
  const byId = useMemo(() => {
    const groups = new Map<string, Definition[]>()
    for (const d of definitions ?? []) groups.set(d.id, [...(groups.get(d.id) ?? []), d])
    return groups
  }, [definitions])
  const versions = open ? byId.get(open) : undefined

  return (
    <div className="grid min-h-0 grid-rows-[minmax(0,1fr)_auto] 2xl:grid-cols-[minmax(0,1fr)_minmax(0,34rem)] 2xl:grid-rows-1">
      <div className="min-h-0 overflow-y-auto">
        {error && (
          <div className="px-4 pb-3">
            <Problem>{error}</Problem>
          </div>
        )}
        {definitions?.length === 0 && (
          <div className="px-5 py-12">
            <p className="display text-[1.25rem]">No definitions yet.</p>
            <p className="mt-3 max-w-[52ch] text-[0.875rem] leading-relaxed text-ink-2">
              A worker stores its workflows here when it starts.
            </p>
          </div>
        )}
        <ol aria-label="Definitions" className="divide-y divide-scribe-2">
          {[...byId].map(([id, [latest, ...older]]) => (
            <li key={id}>
              <button
                type="button"
                onClick={() => onOpen(id === open ? undefined : id)}
                aria-expanded={id === open}
                aria-controls={PANEL_ID}
                className={`grid w-full grid-cols-[minmax(0,1fr)_auto] items-baseline gap-x-4 px-4 py-3 text-left hover:bg-panel-2 ${
                  id === open ? 'bg-panel-2' : ''
                }`}
              >
                <span className="data truncate text-[0.8125rem] text-ink">
                  {id}
                  <span className="ml-3 text-[0.75rem] text-ink-3">{count(layout(stepsOf(latest.body)).nodes.length, 'step')}</span>
                </span>
                <span className="data text-[0.75rem] text-ink-3">
                  v{latest.version}
                  {older.length > 0 && `, ${older.length} older`} · {ago(latest.created_at)}
                </span>
              </button>
            </li>
          ))}
        </ol>
      </div>
      <aside
        id={PANEL_ID}
        aria-label="Definition"
        className="min-h-0 overflow-y-auto border-t border-scribe-2 p-5 2xl:border-l 2xl:border-t-0"
      >
        {versions ? (
          <Opened key={open} versions={versions} onStart={onStart} onRuns={onRuns} />
        ) : (
          <p className="max-w-[40ch] text-[0.875rem] leading-relaxed text-ink-3">
            Choose a definition to see its steps and what changed between its versions.
          </p>
        )}
      </aside>
    </div>
  )
}

const count = (n: number, what: string) => `${n} ${what}${n === 1 ? '' : 's'}`

function Opened({
  versions,
  onStart,
  onRuns,
}: {
  versions: Definition[]
  onStart: (id: string) => void
  onRuns: (id: string) => void
}) {
  const [version, setVersion] = useState(versions[0].version)
  const shown = versions.find((d) => d.version === version) ?? versions[0]
  const others = versions.filter((d) => d.version !== shown.version)
  // The version before is the one a reader wants to compare with first.
  const before = others.find((d) => d.version < shown.version) ?? others[0]
  const [picked, setPicked] = useState<number | null>(null)
  const other = others.find((d) => d.version === picked) ?? before
  const [step, setStep] = useState<string | undefined>()
  useEffect(() => setStep(undefined), [version])
  const node = step ? nodeAt(shown.body, step) : undefined

  return (
    <>
      <h3 className="display text-[1.0625rem]">{shown.id}</h3>
      <div className="mt-4 grid grid-cols-2 gap-3">
        <VersionSelect label="Version" versions={versions} value={shown.version} onChange={setVersion} />
        {other && <VersionSelect label="Compare with" versions={others} value={other.version} onChange={setPicked} />}
      </div>
      <div className="mt-4 flex items-center gap-2.5">
        <Action onClick={() => onStart(shown.id)}>Start a run</Action>
        <Action onClick={() => onRuns(shown.id)}>Show its runs</Action>
      </div>
      <div className="mt-5">
        <Graph body={shown.body} selected={step} onSelect={setStep} />
      </div>
      {node !== undefined && <Payload label={step!} value={node} />}
      {other && <Changes from={other} to={shown} />}
      <Payload label="Input schema" value={inputSchemaOf(shown)} />
    </>
  )
}

/** The stored settings of one step. */
function nodeAt(body: unknown, key: string): unknown {
  for (const n of stepsOf(body)) {
    if (n.id === key) return n
    const inner = insideOf(n).find((i) => `${n.id}/${i.id}` === key)
    if (inner) return inner
  }
  return undefined
}

function VersionSelect({
  label,
  versions,
  value,
  onChange,
}: {
  label: string
  versions: Definition[]
  value: number
  onChange: (v: number) => void
}) {
  return (
    <Labelled label={label}>
      {(id) => (
        <select id={id} value={value} onChange={(e) => onChange(Number(e.target.value))} className="field w-full">
          {versions.map((d) => (
            <option key={d.version} value={d.version}>
              {d.version}, {ago(d.created_at)}
            </option>
          ))}
        </select>
      )}
    </Labelled>
  )
}

function Changes({ from, to }: { from: Definition; to: Definition }) {
  const [older, newer] = from.version < to.version ? [from, to] : [to, from]
  const diff = useMemo(() => diffDefinitions(older.body, newer.body), [older, newer])
  const rows = [
    ...diff.steps.map((s) => ({ name: s.id, change: s.change as string, fields: s.fields })),
    ...(diff.rest.length ? [{ name: 'definition', change: 'changed', fields: diff.rest }] : []),
  ]
  return (
    <section className="mt-6">
      <p className="legend text-ink-3">
        Changed from version {older.version} to {newer.version}
      </p>
      {rows.length === 0 && <p className="mt-2 text-[0.8125rem] text-ink-2">Nothing.</p>}
      <ul className="mt-2 space-y-3">
        {rows.map((r) => (
          <li key={`${r.name}/${r.change}`}>
            <p className="data text-[0.8125rem] text-ink">
              {r.name} <span className="text-ink-3">{r.change}</span>
            </p>
            {r.fields.length > 0 && (
              <dl className="mt-1 space-y-1">
                {r.fields.map((f) => (
                  <Field key={f.path} field={f} />
                ))}
              </dl>
            )}
          </li>
        ))}
      </ul>
    </section>
  )
}

function Field({ field: f }: { field: FieldChange }) {
  return (
    <div className="data grid grid-cols-[minmax(0,2fr)_minmax(0,3fr)] gap-x-3 text-[0.75rem] leading-relaxed">
      <dt className="break-words text-ink-3">{f.path}</dt>
      <dd className="min-w-0 break-words text-ink">
        {f.before === undefined ? (
          'was not set, '
        ) : (
          <del className="mr-2 text-ink-3">{JSON.stringify(f.before)}</del>
        )}
        {f.after === undefined ? 'not set now' : <ins className="no-underline">{JSON.stringify(f.after)}</ins>}
      </dd>
    </div>
  )
}
