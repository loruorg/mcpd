/** The calls the dataset screens make, and how a case's fields are typed by hand. */

import { request } from '@/lib/api'
import type { ClientOptions } from '@/lib/api'
import type {
  Dataset,
  DatasetDiff,
  DatasetItem,
  DatasetItemChange,
  DatasetVersion,
  ImportDatasetRequest,
  ImportDatasetResult,
} from '@/generated/types'

const enc = encodeURIComponent
const at = (id: string, rest = '') => `/v1/api/datasets/${enc(id)}${rest}`

/** The fields of a dataset a person writes. */
export type DatasetDraft = Pick<Dataset, 'name' | 'description' | 'input_schema' | 'expected_schema'>

export const datasets = {
  create: (project: string, d: DatasetDraft, o: ClientOptions) =>
    request<Dataset>('/v1/api/datasets', o, {
      ...d,
      dataset_id: '',
      item_count: 0,
      created_at: new Date().toISOString(),
      correlation: { project },
    }),
  update: (id: string, d: Partial<DatasetDraft>, o: ClientOptions) => request<Dataset>(at(id), o, d, 'PATCH'),
  remove: (id: string, o: ClientOptions) => request<{ deleted: number }>(at(id), o, undefined, 'DELETE'),
  items: (id: string, version: number | null, o: ClientOptions) =>
    request<DatasetItem[]>(at(id, `/items?limit=5000${version ? `&version=${version}` : ''}`), o),
  addItem: (id: string, item: Partial<DatasetItem>, o: ClientOptions) =>
    request<{ added: number }>(at(id, '/items'), o, [{ input: null, ...item, item_id: '', dataset_id: id }]),
  updateItem: (id: string, item: string, change: Record<string, unknown>, o: ClientOptions) =>
    request<DatasetItem>(at(id, `/items/${enc(item)}`), o, change, 'PATCH'),
  removeItem: (id: string, item: string, purge: boolean, o: ClientOptions) =>
    request<{ deleted: number }>(at(id, `/items/${enc(item)}${purge ? '?purge=true' : ''}`), o, undefined, 'DELETE'),
  history: (id: string, item: string, o: ClientOptions) =>
    request<DatasetItemChange[]>(at(id, `/items/${enc(item)}/history`), o),
  importFile: (id: string, body: ImportDatasetRequest, o: ClientOptions) =>
    request<ImportDatasetResult>(at(id, '/import'), o, body),
  versions: (id: string, o: ClientOptions) => request<DatasetVersion[]>(at(id, '/versions'), o),
  freeze: (id: string, note: string, o: ClientOptions) =>
    request<DatasetVersion>(at(id, '/versions'), o, note ? { note } : {}),
  diff: (id: string, from: number, to: number | null, o: ClientOptions) =>
    request<DatasetDiff>(at(id, `/versions/diff?from=${from}${to ? `&to=${to}` : ''}`), o),
}

/** A stored value as a person edits it: text stays text, anything else is JSON. */
export function written(v: unknown): string {
  if (v === undefined || v === null) return ''
  if (typeof v === 'string' && read(v) === v) return v
  return JSON.stringify(v, null, 2)
}

/** What a person typed, as the value it stores. Empty is no value. */
export function read(text: string): unknown {
  const t = text.trim()
  if (!t) return undefined
  try {
    return JSON.parse(t)
  } catch {
    return text
  }
}

/** The same for a field that has to be JSON, such as a schema. */
export function readJson(text: string, field: string): unknown {
  if (!text.trim()) return undefined
  try {
    return JSON.parse(text)
  } catch (e) {
    throw new Error(`${field} is not valid JSON: ${e instanceof Error ? e.message : String(e)}`)
  }
}

export function preview(v: unknown, max = 300): string {
  const s = typeof v === 'string' ? v : JSON.stringify(v)
  if (s === undefined) return ''
  return s.length > max ? `${s.slice(0, max)}…` : s
}
