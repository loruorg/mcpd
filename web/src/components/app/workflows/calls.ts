/** The run surface, call for call, as the workflow views use it. */

import { request } from '@/lib/api'
import type { ClientOptions } from '@/lib/api'
import type {
  Definition,
  DeleteResult,
  Destination,
  EventReceipt,
  RerunRequest,
  Run,
  RunDetail,
  RunEventPage,
  RunListResponse,
  Schedule,
  ScheduleDocument,
  ScheduleFireListResponse,
  ScheduleListResponse,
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
  user_id?: string
  session_id?: string
  resource_id?: string
  from?: string
  parent_run_id?: string
  schedule_id?: string
  rerun_of?: string
  limit?: number
  cursor?: string
}

export const runsApi = {
  list: (q: RunQuery, o?: ClientOptions) => request<RunListResponse>(`/v1/api/runs${qs({ ...q })}`, o),
  get: (id: string, o?: ClientOptions) => request<RunDetail>(`/v1/api/runs/${seg(id)}`, o),
  start: (body: StartRunRequest, o?: ClientOptions) => request<Run>('/v1/api/runs', o, body),
  cancel: (id: string, o?: ClientOptions) => request<Run>(`/v1/api/runs/${seg(id)}/cancel`, o, {}),
  rerun: (id: string, body: RerunRequest, o?: ClientOptions) =>
    request<Run>(`/v1/api/runs/${seg(id)}/rerun`, o, body),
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
  get: (project: string, id: string, version: number, o?: ClientOptions) =>
    request<Definition>(`/v1/api/definitions/${seg(id)}${qs({ project, version })}`, o),
}

export const destinationsApi = {
  /** Where the project's notices can go. */
  list: (project: string, o?: ClientOptions) =>
    request<Destination[]>(`/v1/api/destinations${qs({ project })}`, o),
}

const schedulePath = (project: string, id: string, call = '') => `/v1/api/schedules/${seg(id)}${call}${qs({ project })}`

export const schedulesApi = {
  list: (q: { project: string; limit?: number; cursor?: string }, o?: ClientOptions) =>
    request<ScheduleListResponse>(`/v1/api/schedules${qs({ ...q })}`, o),
  get: (project: string, id: string, o?: ClientOptions) => request<Schedule>(schedulePath(project, id), o),
  put: (project: string, id: string, doc: ScheduleDocument, o?: ClientOptions) =>
    request<Schedule>(schedulePath(project, id), o, doc, 'PUT'),
  delete: (project: string, id: string, o?: ClientOptions) =>
    request<DeleteResult>(schedulePath(project, id), o, undefined, 'DELETE'),
  pause: (project: string, id: string, o?: ClientOptions) =>
    request<Schedule>(schedulePath(project, id, '/pause'), o, {}),
  resume: (project: string, id: string, o?: ClientOptions) =>
    request<Schedule>(schedulePath(project, id, '/resume'), o, {}),
  run: (project: string, id: string, o?: ClientOptions) => request<Run>(schedulePath(project, id, '/run'), o, {}),
  fires: (project: string, id: string, q: { limit?: number; cursor?: string }, o?: ClientOptions) =>
    request<ScheduleFireListResponse>(`/v1/api/schedules/${seg(id)}/fires${qs({ project, ...q })}`, o),
}

/** Where a run's stream is, for a reader that has seen events up to `after` and output up to `said`. */
export const eventStreamUrl = (endpoint: string, id: string, after: number, said: number) =>
  `${endpoint.replace(/\/$/, '')}/v1/api/runs/${seg(id)}/events?after=${after}&deltas_after=${said}`
