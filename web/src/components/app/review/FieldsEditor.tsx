/** Edit what a project asks its reviewers, one row per field. */

import { useState } from 'react'
import type { AnnotationField, AnnotationFieldKind, AnnotationFields } from '@/generated/types'
import { Action, useAction } from '../datasets/form'
import { review } from './api'

interface Row {
  name: string
  kind: AnnotationFieldKind
  description: string
  options: string
  min: string
  max: string
  required: boolean
}

const KINDS: [AnnotationFieldKind, string][] = [
  ['choice', 'a choice'],
  ['number', 'a number'],
  ['boolean', 'yes or no'],
  ['text', 'text'],
]

const EMPTY: Row = { name: '', kind: 'choice', description: '', options: '', min: '', max: '', required: false }

function rowOf(f: AnnotationField): Row {
  return {
    name: f.name,
    kind: f.kind,
    description: f.description ?? '',
    options: f.options.join('\n'),
    min: f.min == null ? '' : String(f.min),
    max: f.max == null ? '' : String(f.max),
    required: f.required,
  }
}

function limit(r: Row, which: 'min' | 'max'): number | undefined {
  if (r.kind !== 'number' || !r[which].trim()) return undefined
  const n = Number(r[which])
  if (Number.isNaN(n)) throw new Error(`The ${which} of ${r.name} is not a number.`)
  return n
}

function fieldOf(r: Row): AnnotationField {
  return {
    name: r.name.trim(),
    kind: r.kind,
    description: r.description.trim() || undefined,
    options:
      r.kind === 'choice'
        ? r.options
            .split('\n')
            .map((o) => o.trim())
            .filter(Boolean)
        : [],
    min: limit(r, 'min'),
    max: limit(r, 'max'),
    required: r.required,
  }
}

export function FieldsEditor({
  endpoint,
  project,
  stored,
  onSaved,
}: {
  endpoint: string
  project: string
  stored: AnnotationFields
  onSaved: (f: AnnotationFields) => void
}) {
  const [rows, setRows] = useState<Row[]>(() => (stored.fields.length ? stored.fields.map(rowOf) : [EMPTY]))
  const { busy, run, failure } = useAction()
  const set = (i: number, change: Partial<Row>) => setRows(rows.map((r, n) => (n === i ? { ...r, ...change } : r)))
  const save = () =>
    run(async () => {
      const fields = rows.filter((r) => r.name.trim()).map(fieldOf)
      onSaved(await review.saveFields(project, { fields, version: stored.version }, { endpoint }))
    })

  return (
    <div className="panel p-4 text-[0.8125rem]">
      <p className="text-ink-2">
        What a reviewer answers about each run. The answers of a finished review are stored on the run as feedback.
        Removing a field keeps the answers it already has.
      </p>
      {rows.map((r, i) => (
        <div key={i} className="mt-4 flex flex-wrap items-start gap-3">
          <input
            className="field data w-36"
            aria-label="Field name"
            value={r.name}
            onChange={(e) => set(i, { name: e.target.value })}
            placeholder="tone"
          />
          <select
            className="field"
            aria-label="Answered with"
            value={r.kind}
            onChange={(e) => set(i, { kind: e.target.value as AnnotationFieldKind })}
          >
            {KINDS.map(([k, label]) => (
              <option key={k} value={k}>
                {label}
              </option>
            ))}
          </select>
          {r.kind === 'choice' && (
            <textarea
              className="field min-h-16 w-44"
              aria-label="Options, one a line"
              value={r.options}
              onChange={(e) => set(i, { options: e.target.value })}
              placeholder={'One option\na line'}
            />
          )}
          {r.kind === 'number' && (
            <span className="flex items-center gap-1.5">
              <input
                className="field data w-16"
                aria-label="Lowest"
                inputMode="decimal"
                value={r.min}
                onChange={(e) => set(i, { min: e.target.value })}
                placeholder="1"
              />
              to
              <input
                className="field data w-16"
                aria-label="Highest"
                inputMode="decimal"
                value={r.max}
                onChange={(e) => set(i, { max: e.target.value })}
                placeholder="5"
              />
            </span>
          )}
          <input
            className="field min-w-[12rem] flex-1"
            aria-label="What to look at"
            value={r.description}
            onChange={(e) => set(i, { description: e.target.value })}
            placeholder="What to look at"
          />
          <label className="flex items-center gap-1.5 self-center">
            <input type="checkbox" checked={r.required} onChange={(e) => set(i, { required: e.target.checked })} />
            required
          </label>
          <button
            type="button"
            className="link self-center text-ink-3"
            onClick={() => setRows(rows.filter((_, n) => n !== i))}
          >
            remove
          </button>
        </div>
      ))}
      <div className="mt-4 flex flex-wrap items-center gap-4">
        <button type="button" className="link" onClick={() => setRows([...rows, EMPTY])}>
          add a field
        </button>
        <Action disabled={busy} onClick={save}>
          {busy ? 'Storing…' : 'Store fields'}
        </Action>
      </div>
      {failure}
    </div>
  )
}
