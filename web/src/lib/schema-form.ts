/**
 * A form from a JSON Schema, and a JSON value back from what was typed.
 *
 * A run's input and the answer to a wait are both JSON the definition has a
 * schema for, so both are filled in with the same form. Only what a person can
 * fill in with one control becomes a field: text, a number, a choice, yes or
 * no. A nested object or a list is a JSON field, and so is a schema that is
 * not an object's. The daemon checks the result against the whole schema, so
 * nothing here has to repeat its rules.
 */

/** The parts of a JSON Schema a form reads. */
export interface JsonSchema {
  type?: string | string[]
  title?: string
  description?: string
  properties?: Record<string, JsonSchema>
  required?: string[]
  enum?: unknown[]
  const?: unknown
  default?: unknown
  format?: string
  $ref?: string
  $defs?: Record<string, JsonSchema>
  definitions?: Record<string, JsonSchema>
}

export type FieldKind = 'text' | 'number' | 'boolean' | 'choice' | 'json'

export interface Field {
  name: string
  label: string
  description?: string
  required: boolean
  kind: FieldKind
  /** The choices, as they are typed in the schema. */
  choices?: unknown[]
  /** What the control opens on. */
  initial: string
}

/** What a person typed, by field name. */
export type Draft = Record<string, string>

function asSchema(value: unknown): JsonSchema | null {
  return value !== null && typeof value === 'object' && !Array.isArray(value) ? (value as JsonSchema) : null
}

/** Follow a reference inside the same document, once. */
function deref(schema: JsonSchema, root: JsonSchema): JsonSchema {
  const at = schema.$ref?.match(/^#\/(\$defs|definitions)\/([^/]+)$/)
  if (!at) return schema
  const held = root[at[1] as '$defs' | 'definitions']?.[at[2]!]
  return held ? { ...held, ...schema, $ref: undefined } : schema
}

function kindOf(s: JsonSchema): FieldKind {
  if (s.enum) return 'choice'
  const types = (Array.isArray(s.type) ? s.type : [s.type]).filter((t) => t !== 'null')
  if (types.length !== 1) return 'json'
  switch (types[0]) {
    case 'string':
      return 'text'
    case 'number':
    case 'integer':
      return 'number'
    case 'boolean':
      return 'boolean'
    default:
      return 'json'
  }
}

/** A value as its control shows it. */
export function shown(kind: FieldKind, value: unknown): string {
  if (value === undefined) return ''
  if (kind === 'text' && typeof value === 'string') return value
  return kind === 'json' ? JSON.stringify(value, null, 2) : JSON.stringify(value)
}

/**
 * The fields of an object schema, the required ones first, or `null` for a
 * schema a form cannot be made from. The daemon stores a document with its keys
 * sorted, so there is no declared order to keep.
 */
export function fieldsOf(schema: unknown): Field[] | null {
  const root = asSchema(schema)
  if (!root) return null
  const top = deref(root, root)
  if (!top.properties || (top.type !== undefined && top.type !== 'object')) return null
  const required = new Set(top.required ?? [])
  const fields = Object.entries(top.properties).map(([name, declared]) => {
    const s = deref(asSchema(declared) ?? {}, root)
    const kind = kindOf(s)
    return {
      name,
      label: s.title ?? name,
      description: s.description,
      required: required.has(name),
      kind,
      choices: s.enum,
      initial: shown(kind, s.const ?? s.default),
    }
  })
  return [...fields.filter((f) => f.required), ...fields.filter((f) => !f.required)]
}

/** What the controls open on: the value being edited, or the schema's defaults. */
export function draftOf(fields: Field[], value?: unknown): Draft {
  const held = value !== null && typeof value === 'object' ? (value as Record<string, unknown>) : undefined
  return Object.fromEntries(fields.map((f) => [f.name, held ? shown(f.kind, held[f.name]) : f.initial]))
}

/** The value one field holds, `undefined` when it was left out. */
function valueOf(field: Field, raw: string): unknown {
  if (raw === '') {
    if (field.required) throw new Error('Fill this in.')
    return undefined
  }
  switch (field.kind) {
    case 'text':
      return raw
    case 'number': {
      const n = Number(raw)
      if (!Number.isFinite(n)) throw new Error('This has to be a number.')
      return n
    }
    case 'boolean':
    case 'choice':
      return JSON.parse(raw)
    case 'json':
      return parseJson(raw)
  }
}

/** JSON as typed, with the parser's own complaint when it is not. */
export function parseJson(raw: string): unknown {
  try {
    return JSON.parse(raw)
  } catch (e) {
    throw new Error(`This is not JSON: ${e instanceof Error ? e.message : String(e)}`)
  }
}

/** The object the form describes, or what is wrong with it, by field name. */
export function readDraft(
  fields: Field[],
  draft: Draft,
): { ok: true; value: Record<string, unknown> } | { ok: false; errors: Record<string, string> } {
  const value: Record<string, unknown> = {}
  const errors: Record<string, string> = {}
  for (const f of fields) {
    try {
      const v = valueOf(f, draft[f.name] ?? '')
      if (v !== undefined) value[f.name] = v
    } catch (e) {
      errors[f.name] = e instanceof Error ? e.message : String(e)
    }
  }
  return Object.keys(errors).length ? { ok: false, errors } : { ok: true, value }
}
