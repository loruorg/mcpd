/**
 * Reads OpenTelemetry spans of model calls and says which attributes a backend
 * needs and does not find. Runs in the browser, on what the reader pastes.
 *
 * The current names are those of the OpenTelemetry GenAI conventions. `former`
 * holds the names that the conventions replaced or removed.
 */
type Value = string | number | boolean | null | object
type Attributes = Record<string, Value>

interface Check {
  id: string
  label: string
  current: string[]
  former: string[]
  openinference: string[]
  number?: boolean
  optional?: boolean
  /** What goes wrong without it. */
  without: string
}

export const CHECKS: Check[] = [
  { id: 'operation', label: 'Kind of step', current: ['gen_ai.operation.name'], former: [], openinference: ['openinference.span.kind'], without: 'A backend has to guess whether this is a model call, a tool call or an agent.' },
  { id: 'model', label: 'Model', current: ['gen_ai.request.model', 'gen_ai.response.model'], former: [], openinference: ['llm.model_name'], without: 'The call cannot be priced or grouped by model.' },
  { id: 'provider', label: 'Provider', current: ['gen_ai.provider.name'], former: ['gen_ai.system'], openinference: ['llm.provider', 'llm.system'], without: 'A model that two providers sell can get the price of the wrong one.' },
  { id: 'input', label: 'Input tokens', current: ['gen_ai.usage.input_tokens'], former: ['gen_ai.usage.prompt_tokens'], openinference: ['llm.token_count.prompt'], number: true, without: 'The call has no input cost.' },
  { id: 'output', label: 'Output tokens', current: ['gen_ai.usage.output_tokens'], former: ['gen_ai.usage.completion_tokens'], openinference: ['llm.token_count.completion'], number: true, without: 'The call has no output cost.' },
  { id: 'prompt', label: 'Prompt', current: ['gen_ai.input.messages'], former: ['gen_ai.prompt'], openinference: ['input.value', 'llm.input_messages'], without: 'You can see that a call was made, and not what the model read. Many instrumentations leave the content out until you turn it on.' },
  { id: 'answer', label: 'Answer', current: ['gen_ai.output.messages'], former: ['gen_ai.completion'], openinference: ['output.value', 'llm.output_messages'], without: 'You cannot search for a run by what the model said.' },
  { id: 'cached', label: 'Cached tokens', current: ['gen_ai.usage.cache_read.input_tokens'], former: ['gen_ai.usage.cache_read_input_tokens'], openinference: ['llm.token_count.prompt_details.cache_read'], number: true, optional: true, without: 'If the provider served a part of the prompt from its cache, the cost comes out too high.' },
  { id: 'conversation', label: 'Conversation', current: ['gen_ai.conversation.id'], former: [], openinference: ['session.id'], optional: true, without: 'You cannot find the other turns of the same conversation.' },
]

export type State = 'found' | 'former' | 'text' | 'missing' | 'optional'
export interface Result { label: string; state: State; name?: string; note: string }
export interface SpanReport { name: string; results: Result[] }

/** `{ key, value: { stringValue } }` pairs of OTLP JSON, or a plain object. */
function attributesOf(raw: unknown): Attributes {
  if (Array.isArray(raw)) {
    const out: Attributes = {}
    for (const a of raw as { key?: string; value?: Record<string, Value> }[]) {
      if (!a?.key || !a.value) continue
      const [type, v] = Object.entries(a.value)[0] ?? []
      if (type === undefined || v === undefined) continue
      out[a.key] = type === 'intValue' || type === 'doubleValue' ? Number(v) : v
    }
    return out
  }
  return raw && typeof raw === 'object' ? (raw as Attributes) : {}
}

interface RawSpan { name?: string; attributes?: unknown }

function spansOf(json: unknown): RawSpan[] {
  if (Array.isArray(json)) return json.flatMap(spansOf)
  if (!json || typeof json !== 'object') return []
  const o = json as Record<string, unknown>
  if (Array.isArray(o.resourceSpans)) return o.resourceSpans.flatMap(spansOf)
  if (Array.isArray(o.scopeSpans)) return o.scopeSpans.flatMap(spansOf)
  if (Array.isArray(o.spans)) return (o.spans as unknown[]).flatMap(spansOf)
  if ('attributes' in o) return [o as RawSpan]
  // A bare attribute map: every key holds a dot.
  return Object.keys(o).some((k) => k.includes('.')) ? [{ name: 'span', attributes: o }] : []
}

const isModelCall = (a: Attributes) =>
  Object.keys(a).some((k) => k.startsWith('gen_ai.') || k.startsWith('llm.')) || a['openinference.span.kind'] === 'LLM'

function check(c: Check, a: Attributes): Result {
  const keys = Object.keys(a)
  const find = (names: string[]) => names.find((n) => (n in a && a[n] !== '' && a[n] !== null) || keys.some((k) => k.startsWith(`${n}.`) && !c.number))
  const name = find(c.current) ?? find(c.openinference)
  const former = name ? undefined : find(c.former)
  const used = name ?? former
  if (!used) return { label: c.label, state: c.optional ? 'optional' : 'missing', note: c.without }
  if (c.number && typeof a[used] === 'string') return { label: c.label, state: 'text', name: used, note: 'The value is text. Send it as a number (intValue), or a backend may not add it up.' }
  if (former) return { label: c.label, state: 'former', name: former, note: `OpenTelemetry has replaced this name. The current one is ${c.current[0]}.` }
  return { label: c.label, state: 'found', name: used, note: '' }
}

/** Throws a message for the reader when the text is not JSON or holds no model call. */
export function checkSpans(text: string): SpanReport[] {
  let json: unknown
  try {
    json = JSON.parse(text)
  } catch {
    throw new Error('This is not valid JSON. Paste one span, a list of spans, or a whole OTLP export.')
  }
  const spans = spansOf(json)
  if (spans.length === 0) throw new Error('There is no span in this JSON. A span has a list or an object called attributes.')
  const reports = spans
    .map((s) => ({ name: s.name ?? 'span', a: attributesOf(s.attributes) }))
    .filter((s) => isModelCall(s.a))
    .map((s) => ({ name: s.name, results: CHECKS.map((c) => check(c, s.a)) }))
  if (reports.length === 0) throw new Error('None of the spans is a model call. A model call has attributes that start with gen_ai. or llm.')
  return reports
}

export const EXAMPLE = `{
  "name": "chat gpt-6.2-sol",
  "attributes": [
    { "key": "gen_ai.operation.name", "value": { "stringValue": "chat" } },
    { "key": "gen_ai.system", "value": { "stringValue": "openai" } },
    { "key": "gen_ai.request.model", "value": { "stringValue": "gpt-6.2-sol" } },
    { "key": "gen_ai.usage.input_tokens", "value": { "stringValue": "1284" } },
    { "key": "gen_ai.usage.output_tokens", "value": { "intValue": "212" } }
  ]
}`
