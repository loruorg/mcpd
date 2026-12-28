/** The typed calls the monitors screen makes. */

import { request } from '@/lib/api'
import type { ClientOptions } from '@/lib/api'
import type {
  Backtest,
  DeleteResult,
  Delivery,
  Destination,
  MonitorState,
  PutDestinationRequest,
  PutMonitorRequest,
  PutSloRequest,
  SloState,
} from '@/generated/types'

const at = (path: string, project: string, extra: Record<string, string> = {}) =>
  `/v1/api/${path}?${new URLSearchParams({ project, ...extra })}`
const enc = encodeURIComponent

export const alerts = {
  monitors: (project: string, o?: ClientOptions) => request<MonitorState[]>(at('monitors', project), o),
  createMonitor: (project: string, body: PutMonitorRequest, o?: ClientOptions) =>
    request<MonitorState>(at('monitors', project), o, body),
  updateMonitor: (project: string, id: string, body: PutMonitorRequest, o?: ClientOptions) =>
    request<MonitorState>(at(`monitors/${enc(id)}`, project), o, body, 'PUT'),
  deleteMonitor: (project: string, id: string, o?: ClientOptions) =>
    request<DeleteResult>(at(`monitors/${enc(id)}`, project), o, undefined, 'DELETE'),
  ackMonitor: (project: string, id: string, group?: string, o?: ClientOptions) =>
    request<MonitorState>(at(`monitors/${enc(id)}/ack`, project, group ? { group } : {}), o, {}),
  backtest: (project: string, monitor: PutMonitorRequest, from: string, o?: ClientOptions) =>
    request<Backtest>(at('monitors/backtest', project), o, { monitor, from }),

  slos: (project: string, o?: ClientOptions) => request<SloState[]>(at('slos', project), o),
  createSlo: (project: string, body: PutSloRequest, o?: ClientOptions) =>
    request<SloState>(at('slos', project), o, body),
  updateSlo: (project: string, id: string, body: PutSloRequest, o?: ClientOptions) =>
    request<SloState>(at(`slos/${enc(id)}`, project), o, body, 'PUT'),
  deleteSlo: (project: string, id: string, o?: ClientOptions) =>
    request<DeleteResult>(at(`slos/${enc(id)}`, project), o, undefined, 'DELETE'),
  ackSlo: (project: string, id: string, o?: ClientOptions) =>
    request<SloState>(at(`slos/${enc(id)}/ack`, project), o, {}),

  destinations: (project: string, o?: ClientOptions) => request<Destination[]>(at('destinations', project), o),
  createDestination: (project: string, body: PutDestinationRequest, o?: ClientOptions) =>
    request<Destination>(at('destinations', project), o, body),
  updateDestination: (project: string, id: string, body: PutDestinationRequest, o?: ClientOptions) =>
    request<Destination>(at(`destinations/${enc(id)}`, project), o, body, 'PUT'),
  deleteDestination: (project: string, id: string, o?: ClientOptions) =>
    request<DeleteResult>(at(`destinations/${enc(id)}`, project), o, undefined, 'DELETE'),
  testDestination: (project: string, id: string, o?: ClientOptions) =>
    request<Delivery[]>(at(`destinations/${enc(id)}/test`, project), o, {}),

  deliveries: (project: string, o?: ClientOptions) =>
    request<Delivery[]>(at('deliveries', project, { limit: '50' }), o),
  retry: (project: string, id: string, o?: ClientOptions) =>
    request<Delivery>(at(`deliveries/${enc(id)}/retry`, project), o, {}),
}
