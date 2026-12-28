/**
 * Schedules: runs the daemon starts by itself, on a cron expression or once.
 *
 * `put` stores a schedule whole, so a deploy can send the same one every time.
 * The daemon works out the fire times and claims each fire in the transaction
 * that starts its run.
 */

import type {
  Correlation,
  RunStatus,
  Run,
  Schedule,
  ScheduleDocument,
  ScheduleFireListResponse,
  ScheduleListResponse,
  ScheduleMissed,
  ScheduleOverlap,
} from './generated.js'
import type { Scoped } from './runs.js'
import { encodeQuery, iso } from './transport.js'
import type { Transport } from './transport.js'

/** When a schedule fires: a cron expression in a timezone, or one instant. */
export type ScheduleTiming =
  | {
      /** Five fields, such as `30 2 * * mon-fri`, or `@daily` and the like. */
      cron: string
      /** An IANA name, such as `Europe/Rome`. Default `UTC`. */
      timezone?: string
      runAt?: never
    }
  | {
      /** Fire once, at this instant. */
      runAt: Date | string
      cron?: never
      timezone?: never
    }

/** What `schedules.put` takes. */
export type ScheduleOptions = ScheduleTiming &
  Scoped & {
    /** Which definition each fire runs. */
    definitionId: string
    /** Which version. Absent runs the highest stored version at each fire. */
    version?: number
    /** The input of each run. A template that can read `${fire_time}` and `${schedule_id}`. */
    input?: unknown
    /** Session, user and the other correlation fields each run carries. */
    correlation?: Partial<Correlation>
    /** No fire is later than this. */
    endAt?: Date | string
    /** What a fire does while a run of this schedule is still running. Default `skip`. */
    overlap?: ScheduleOverlap
    /** What the fires that passed while no daemon ran come to. Default `run_once`. */
    missed?: ScheduleMissed
    /** Tell a saved destination when a run it started ends. */
    onEnd?: { destinationId: string; statuses?: RunStatus[] }
  }


export class SchedulesApi {
  readonly #transport: Transport
  readonly #project: string

  constructor(transport: Transport, project: string) {
    this.#transport = transport
    this.#project = project
  }

  #path(scheduleId: string, call: string, options: Scoped): string {
    const project = options.project ?? this.#project
    return `/v1/api/schedules/${encodeURIComponent(scheduleId)}${call}${encodeQuery({ project })}`
  }

  /** Create a schedule, or replace it. One that is paused stays paused. */
  async put(scheduleId: string, options: ScheduleOptions): Promise<Schedule> {
    const doc: ScheduleDocument = { definitionId: options.definitionId }
    if (options.version !== undefined) doc.version = options.version
    if (options.input !== undefined) doc.input = options.input
    if (options.correlation !== undefined) {
      doc.correlation = { project: options.project ?? this.#project, ...options.correlation }
    }
    if (options.cron !== undefined) doc.cron = options.cron
    if (options.timezone !== undefined) doc.timezone = options.timezone
    if (options.runAt !== undefined) doc.runAt = iso(options.runAt)
    if (options.endAt !== undefined) doc.endAt = iso(options.endAt)
    if (options.overlap !== undefined) doc.overlap = options.overlap
    if (options.missed !== undefined) doc.missed = options.missed
    if (options.onEnd !== undefined) doc.onEnd = options.onEnd
    return await this.#transport.put<Schedule>(this.#path(scheduleId, '', options), doc)
  }

  /** One schedule, with its next five fire times and the last thing it did. */
  async get(scheduleId: string, options: Scoped = {}): Promise<Schedule> {
    return await this.#transport.get<Schedule>(this.#path(scheduleId, '', options))
  }

  /** The project's schedules, by id. */
  async list(
    options: { definitionId?: string; limit?: number; cursor?: string } & Scoped = {},
  ): Promise<ScheduleListResponse> {
    return await this.#transport.get<ScheduleListResponse>('/v1/api/schedules', {
      project: options.project ?? this.#project,
      definitionId: options.definitionId,
      limit: options.limit,
      cursor: options.cursor,
    })
  }

  /** Delete a schedule and its history. The runs it started stay. */
  async delete(scheduleId: string, options: Scoped = {}): Promise<void> {
    await this.#transport.delete(this.#path(scheduleId, '', options))
  }

  /** Stop its fires until it is resumed. */
  async pause(scheduleId: string, options: Scoped = {}): Promise<Schedule> {
    return await this.#transport.post<Schedule>(this.#path(scheduleId, '/pause', options), {})
  }

  /** Start them again, from the first after now. What passed while it was paused is not made up. */
  async resume(scheduleId: string, options: Scoped = {}): Promise<Schedule> {
    return await this.#transport.post<Schedule>(this.#path(scheduleId, '/resume', options), {})
  }

  /** Start one run now, whatever `overlap` says. The next fire does not move. */
  async run(scheduleId: string, options: { idempotencyKey?: string } & Scoped = {}): Promise<Run> {
    const body = options.idempotencyKey === undefined ? {} : { idempotencyKey: options.idempotencyKey }
    return await this.#transport.post<Run>(this.#path(scheduleId, '/run', options), body)
  }

  /** Its history, newest first: every fire that started, was skipped, was missed or failed. */
  async fires(
    scheduleId: string,
    options: { limit?: number; cursor?: string } & Scoped = {},
  ): Promise<ScheduleFireListResponse> {
    return await this.#transport.get<ScheduleFireListResponse>(
      `/v1/api/schedules/${encodeURIComponent(scheduleId)}/fires`,
      { project: options.project ?? this.#project, limit: options.limit, cursor: options.cursor },
    )
  }
}
