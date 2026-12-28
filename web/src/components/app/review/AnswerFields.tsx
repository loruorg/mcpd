/** One input per annotation field, drawn for what the field takes. */

import type { AnnotationField } from '@/generated/types'

/** What a form holds: text as typed, so a half-written number is not lost. */
export type Draft = Record<string, string>

export function draftOf(answers: unknown): Draft {
  const held = (answers ?? {}) as Record<string, unknown>
  return Object.fromEntries(Object.entries(held).map(([k, v]) => [k, String(v)]))
}

/** The answers as the daemon takes them. An emptied field is cleared. */
export function answersOf(fields: AnnotationField[], draft: Draft): Record<string, unknown> {
  return Object.fromEntries(fields.map((f) => [f.name, read(f, draft[f.name] ?? '')]))
}

function read(f: AnnotationField, typed: string): unknown {
  if (!typed.trim()) return null
  if (f.kind === 'boolean') return typed === 'true'
  if (f.kind !== 'number') return typed
  const n = Number(typed)
  if (Number.isNaN(n)) throw new Error(`${f.name} takes a number.`)
  return n
}

export function AnswerFields({
  fields,
  draft,
  onChange,
}: {
  fields: AnnotationField[]
  draft: Draft
  onChange: (d: Draft) => void
}) {
  return (
    <div className="grid gap-x-6 gap-y-3 sm:grid-cols-2 lg:grid-cols-3">
      {fields.map((f) => (
        <label key={f.name} className={`block min-w-0 ${f.kind === 'text' ? 'sm:col-span-2 lg:col-span-3' : ''}`}>
          <span className="data">{f.name}</span>
          <span className="text-ink-3">
            {f.required && ' required'}
            {range(f)}
          </span>
          {f.description && <span className="block text-[0.75rem] text-ink-3">{f.description}</span>}
          <span className="mt-1 block">
            <Input field={f} value={draft[f.name] ?? ''} onChange={(v) => onChange({ ...draft, [f.name]: v })} />
          </span>
        </label>
      ))}
    </div>
  )
}

function range(f: AnnotationField): string {
  if (f.min != null && f.max != null) return ` ${f.min} to ${f.max}`
  if (f.min != null) return ` from ${f.min}`
  return f.max != null ? ` up to ${f.max}` : ''
}

function Input({
  field,
  value,
  onChange,
}: {
  field: AnnotationField
  value: string
  onChange: (v: string) => void
}) {
  if (field.kind === 'text') {
    return <textarea className="field block min-h-16 w-full" value={value} onChange={(e) => onChange(e.target.value)} />
  }
  if (field.kind === 'number') {
    return (
      <input
        className="field data w-28"
        inputMode="decimal"
        value={value}
        onChange={(e) => onChange(e.target.value)}
      />
    )
  }
  const options = field.kind === 'boolean' ? ['true', 'false'] : field.options
  return (
    <select className="field max-w-full" value={value} onChange={(e) => onChange(e.target.value)}>
      <option value="">no answer</option>
      {options.map((o) => (
        <option key={o} value={o}>
          {field.kind === 'boolean' ? (o === 'true' ? 'yes' : 'no') : o}
        </option>
      ))}
    </select>
  )
}
