/** The run surface, call for call, as the workflow views use it. */

import { request } from '@/lib/api'
import type { ClientOptions } from '@/lib/api'
import type {
  Definition,
  EventReceipt,
  Run,
  RunDetail,
  RunEventPage,
  RunListResponse,
  SignalRequest,
  StartRunRequest,
  WaitListResponse,
} from '@/generated/types'

const qs = (params: Record<string, string | number | undefined>) => {
  const p = new URLSearchParams()
  for (const [k, v] of Object.entries(params)) if (v !== undefined && v !== '') p.set(k, String(v))
  const s = p.toString()
  return s ? `?${s}` : ''
}

const seg = encodeURIComponent

export interface RunQuery {
  project: string
  status?: string
  definition_id?: string
  limit?: number
  cursor?: string
}

export const runsApi = {
  list: (q: RunQuery, o?: ClientOptions) => request<RunListResponse>(`/v1/api/runs${qs({ ...q })}`, o),
  get: (id: string, o?: ClientOptions) => request<RunDetail>(`/v1/api/runs/${seg(id)}`, o),
  start: (body: StartRunRequest, o?: ClientOptions) => request<Run>('/v1/api/runs', o, body),
  cancel: (id: string, o?: ClientOptions) => request<Run>(`/v1/api/runs/${seg(id)}/cancel`, o, {}),
  signal: (id: string, body: SignalRequest, o?: ClientOptions) =>
    request<EventReceipt>(`/v1/api/runs/${seg(id)}/signal`, o, body),
  events: (id: string, q: { after?: number; limit?: number }, o?: ClientOptions) =>
    request<RunEventPage>(`/v1/api/runs/${seg(id)}/events${qs({ ...q })}`, o),
  waits: (q: { project: string; event?: string; limit?: number; cursor?: string }, o?: ClientOptions) =>
    request<WaitListResponse>(`/v1/api/waits${qs({ ...q })}`, o),
}

export const definitionsApi = {
  /** Every version of every definition, the highest version first within an id. */
  list: (project: string, o?: ClientOptions) =>
    request<Definition[]>(`/v1/api/definitions${qs({ project })}`, o),
}

/** Where a run's event stream is, for a reader that has seen `after`. */
export const eventStreamUrl = (endpoint: string, id: string, after: number) =>
  `${endpoint.replace(/\/$/, '')}/v1/api/runs/${seg(id)}/events?after=${after}`
