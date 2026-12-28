/**
 * The passages a retrieval or a memory read brought back.
 *
 * Every retriever writes them a little differently, so this reads the shapes
 * the judges read: a list, or an object holding one under a usual key, of texts
 * or of objects with a text and a score.
 */

export interface Passage {
  text: string
  /** How well it matched, as the retriever put it. */
  score?: number
  /** Where it came from: an id, a title, a file. */
  source?: string
}

const LISTS = ['documents', 'results', 'chunks', 'contexts', 'passages', 'matches', 'memories', 'messages', 'items']
const TEXTS = ['text', 'content', 'page_content', 'pageContent', 'chunk', 'passage', 'document', 'memory', 'value']
const SCORES = ['score', 'similarity', 'relevance', 'relevance_score', 'rerank_score', '_score']
const SOURCES = ['title', 'source', 'file', 'filename', 'path', 'url', 'document_id', 'doc_id', 'id']

type Bag = Record<string, unknown>
const bag = (v: unknown): Bag | null => (v && typeof v === 'object' && !Array.isArray(v) ? (v as Bag) : null)

function first<T>(o: Bag, keys: string[], pick: (v: unknown) => T | undefined): T | undefined {
  for (const k of keys) {
    const v = pick(o[k])
    if (v !== undefined) return v
  }
  return undefined
}

const text = (v: unknown) => (typeof v === 'string' && v.trim() ? v : undefined)
const number = (v: unknown) => (typeof v === 'number' && Number.isFinite(v) ? v : undefined)
const label = (v: unknown) => text(v) ?? (typeof v === 'number' ? String(v) : undefined)

function one(v: unknown): Passage | null {
  if (typeof v === 'string') return v.trim() ? { text: v } : null
  const o = bag(v)
  if (!o) return null
  // Vector stores keep the text and its origin under `metadata` or `payload`,
  // and some wrap the whole document beside its score.
  const inner = [o, bag(o.document), bag(o.node), bag(o.metadata), bag(o.payload)].filter((b): b is Bag => !!b)
  const found = inner.map((b) => first(b, TEXTS, text)).find((t) => t !== undefined)
  if (found === undefined) return null
  // A distance is smaller when it is closer, so it is not shown as a score.
  return {
    text: found,
    score: first(o, SCORES, number),
    source: inner.map((b) => first(b, SOURCES, label)).find((s) => s !== undefined && s !== found),
  }
}

/** The passages in a step's output, best first as it returned them, or none. */
export function passagesOf(output: unknown): Passage[] {
  const o = bag(output)
  const list = Array.isArray(output) ? output : o ? first(o, LISTS, (v) => (Array.isArray(v) ? v : undefined)) : undefined
  return (list ?? []).map(one).filter((p): p is Passage => !!p)
}

/** The kinds of step whose output is something looked up rather than written. */
export const LOOKUP_KINDS = ['memory_operation', 'retrieval', 'rag_vector_operation', 'rag_action'] as const
