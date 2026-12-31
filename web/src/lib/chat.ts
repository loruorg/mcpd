/**
 * The messages of a chat, in the one form the interface draws.
 *
 * The daemon rewrites the messages of a LangChain or LangGraph run when they
 * arrive through OpenTelemetry. A run that an SDK sent or an import brought in
 * is stored as it was recorded, so the same forms are read here: a
 * `[role, content]` pair, `{type, data}`, `{type, content}`, a serialised
 * constructor, and a completion as `{generations}`.
 */

export interface Msg {
  role?: string
  content?: unknown
  name?: string
}

type Bag = Record<string, unknown>
const bag = (v: unknown): Bag | null => (v && typeof v === 'object' && !Array.isArray(v) ? (v as Bag) : null)

const ROLES: Record<string, string> = {
  human: 'user',
  ai: 'assistant',
  system: 'system',
  tool: 'tool',
  function: 'function',
}
const PAIR_ROLES = new Set(['user', 'assistant', 'developer', ...Object.keys(ROLES)])

const hasRole = (v: unknown) => typeof bag(v)?.role === 'string'

/** `["user", "Where is my order?"]`, which is one only under `messages`. */
function pair(v: unknown): Msg | null {
  if (!Array.isArray(v) || v.length !== 2 || !PAIR_ROLES.has(v[0])) return null
  if (typeof v[1] !== 'string' && !Array.isArray(v[1])) return null
  return { role: ROLES[v[0]] ?? v[0], content: v[1] }
}

function langchain(v: unknown): Msg | null {
  const o = bag(v)
  if (typeof o?.type !== 'string') return null
  let kind = o.type
  let fields = bag(o.data) ?? o
  if (kind === 'constructor') {
    kind = Array.isArray(o.id) ? String(o.id.at(-1)) : ''
    fields = bag(o.kwargs) ?? {}
  }
  kind = kind.replace(/Message(Chunk)?$/, '').toLowerCase()
  const role = kind === 'chat' ? fields.role : Object.hasOwn(ROLES, kind) ? ROLES[kind] : null
  if (typeof role !== 'string' || !('content' in fields)) return null
  const { content, name, tool_call_id, tool_calls } = fields
  return {
    role,
    content,
    ...(typeof name === 'string' && { name }),
    ...(tool_call_id != null && { tool_call_id }),
    ...(Array.isArray(tool_calls) && tool_calls.length > 0 && { tool_calls }),
  }
}

/** A list with every entry as a message, or null when one is not. */
function chat(list: unknown[], pairs: boolean): Msg[] | null {
  // A model call holds a list for each of its prompts, and there is one.
  if (list.length === 1 && Array.isArray(list[0]) && !pair(list[0])) return chat(list[0], pairs)
  const read = list.map((m) => (hasRole(m) ? (m as Msg) : (langchain(m) ?? (pairs ? pair(m) : null))))
  return read.length > 0 && read.every((m) => m !== null) ? read : null
}

/** A payload with its messages as `{role, content}`, or as it is when it holds none. */
export function plain(v: unknown): unknown {
  if (Array.isArray(v)) return chat(v, false) ?? v
  const o = bag(v)
  if (!o) return v
  if (Array.isArray(o.generations)) {
    const [candidates, ...rest] = o.generations
    if (!Array.isArray(candidates) || rest.length) return v
    const answers = candidates.map((g: unknown) => {
      const { message, text } = bag(g) ?? {}
      if (message !== undefined) return hasRole(message) ? (message as Msg) : langchain(message)
      return typeof text === 'string' ? { role: 'assistant', content: text } : null
    })
    if (!answers.length || answers.includes(null)) return v
    return answers.length === 1 ? answers[0] : answers
  }
  if (Array.isArray(o.messages)) {
    const only = pair(o.messages)
    const messages = only ? [only] : chat(o.messages, true)
    return messages ? { ...o, messages } : v
  }
  if ('content' in o && !('additional_kwargs' in o)) return v
  return langchain(o) ?? v
}
