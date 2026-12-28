/**
 * The controls of a form made from a JSON Schema. The reading of the schema
 * and of what was typed is in `lib/schema-form`; this only draws it.
 */

import { useId, useMemo, useState } from 'react'
import { draftOf, fieldsOf, parseJson, readDraft } from '@/lib/schema-form'
import type { Draft, Field } from '@/lib/schema-form'

/** A JSON value being filled in: by field, or as text when no form fits. */
export interface JsonForm {
  fields: Field[] | null
  draft: Draft
  set: (name: string, value: string) => void
  text: string
  setText: (value: string) => void
  errors: Record<string, string>
  /** The value, or `undefined` when something has to be corrected first. */
  read: () => { value: unknown } | undefined
}

/**
 * State for a form over `schema`. `omit` leaves out a property the caller
 * draws its own control for, and `value` is what is being edited.
 */
export function useJsonForm(schema: unknown, { omit, value }: { omit?: string; value?: unknown } = {}): JsonForm {
  const fields = useMemo(() => fieldsOf(schema)?.filter((f) => f.name !== omit) ?? null, [schema, omit])
  const [draft, setDraft] = useState<Draft>(() => draftOf(fields ?? [], value))
  const [text, setText] = useState(() => JSON.stringify(value ?? {}, null, 2))
  const [errors, setErrors] = useState<Record<string, string>>({})

  // A new schema is a new form: what was typed for the last one means nothing.
  const [of, setOf] = useState(fields)
  if (of !== fields) {
    setOf(fields)
    setDraft(draftOf(fields ?? [], value))
    setErrors({})
  }

  const read = () => {
    setErrors({})
    if (!fields) {
      if (text.trim() === '') return { value: undefined }
      try {
        return { value: parseJson(text) }
      } catch (e) {
        setErrors({ '': e instanceof Error ? e.message : String(e) })
        return undefined
      }
    }
    const result = readDraft(fields, draft)
    if (result.ok) return { value: { ...unasked(fields, value, omit), ...result.value } }
    setErrors(result.errors)
    return undefined
  }

  return {
    fields,
    draft,
    set: (name, value) => setDraft((d) => ({ ...d, [name]: value })),
    text,
    setText,
    errors,
    read,
  }
}

/** What the edited value holds that no control shows. It is kept, not dropped. */
function unasked(fields: Field[], value: unknown, omit?: string): Record<string, unknown> {
  if (value === null || typeof value !== 'object' || Array.isArray(value)) return {}
  const asked = new Set([...fields.map((f) => f.name), omit])
  return Object.fromEntries(Object.entries(value).filter(([k]) => !asked.has(k)))
}

export function SchemaForm({ form, label }: { form: JsonForm; label: string }) {
  if (!form.fields) {
    return (
      <Labelled label={label} error={form.errors['']}>
        {(id) => (
          <textarea
            id={id}
            value={form.text}
            onChange={(e) => form.setText(e.target.value)}
            rows={6}
            spellCheck={false}
            className="field data w-full pr-2.5 text-[0.75rem] leading-relaxed"
          />
        )}
      </Labelled>
    )
  }
  return (
    <div className="space-y-4">
      {form.fields.map((f) => (
        <Labelled key={f.name} label={f.label} required={f.required} hint={f.description} error={form.errors[f.name]}>
          {(id) => <Control id={id} field={f} value={form.draft[f.name] ?? ''} onChange={(v) => form.set(f.name, v)} />}
        </Labelled>
      ))}
    </div>
  )
}

function Control({ id, field, value, onChange }: { id: string; field: Field; value: string; onChange: (v: string) => void }) {
  if (field.kind === 'boolean' || field.kind === 'choice') {
    const choices: { value: string; label: string }[] =
      field.kind === 'boolean'
        ? [
            { value: 'true', label: 'yes' },
            { value: 'false', label: 'no' },
          ]
        : (field.choices ?? []).map((c) => ({
            value: JSON.stringify(c),
            label: typeof c === 'string' ? c : JSON.stringify(c),
          }))
    return (
      <select id={id} value={value} onChange={(e) => onChange(e.target.value)} className="field w-full">
        <option value="">{field.required ? 'choose' : 'not set'}</option>
        {choices.map((c) => (
          <option key={c.value} value={c.value}>
            {c.label}
          </option>
        ))}
      </select>
    )
  }
  if (field.kind === 'json') {
    return (
      <textarea
        id={id}
        value={value}
        onChange={(e) => onChange(e.target.value)}
        rows={4}
        spellCheck={false}
        placeholder="JSON"
        className="field data w-full pr-2.5 text-[0.75rem] leading-relaxed"
      />
    )
  }
  return (
    <input
      id={id}
      value={value}
      onChange={(e) => onChange(e.target.value)}
      inputMode={field.kind === 'number' ? 'decimal' : undefined}
      autoComplete="off"
      className="field w-full pr-2.5"
    />
  )
}

/** A labelled control, with what the schema says about it and what is wrong with it. */
export function Labelled({
  label,
  required,
  hint,
  error,
  children,
}: {
  label: string
  required?: boolean
  hint?: string
  error?: string
  children: (id: string) => React.ReactNode
}) {
  const id = useId()
  return (
    <div>
      <label htmlFor={id} className="text-[0.8125rem] text-ink">
        {label}
        {required && <span className="ml-1.5 text-ink-3">required</span>}
      </label>
      {hint && <p className="mt-0.5 max-w-[60ch] text-[0.75rem] leading-relaxed text-ink-3">{hint}</p>}
      <div className="mt-1.5">{children(id)}</div>
      {error && (
        <p role="alert" className="mt-1 text-[0.75rem] text-oxide">
          {error}
        </p>
      )}
    </div>
  )
}
