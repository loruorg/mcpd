/**
 * The run surface of the daemon, as a client: definitions, runs, events, and
 * the worker protocol `Worker` drives.
 *
 * These calls throw on failure, like the read API, because a run you asked
 * for and did not get is news. A worker call refused with a 409 throws a
 * `StepConflictError` carrying the daemon's closed reason, which is what lets
 * a worker tell a fence from its own landed call.
 */

import type {
  AppendDeltas,
  ClaimRequest,
  ClaimResponse,
  Correlation,
  Definition,
  DefinitionDocument,
  DefinitionVersion,
  DeltaAck,
  EventReceipt,
  LeaseState,
  Run,
  RunDeltaPage,
  RunDetail,
  RunEvent,
  RunEventPage,
  RunListResponse,
  RunStatus,
  StepAck,
  OnEnd,
  StepConflict,
  StepDelta,
  StepFailure as StepFailureBody,
  StepResult,
  WaitListResponse,
  WorkerRegistered,
  WorkerRegistration,
  WouldRepeat,
} from './generated.js'
import type { QueryValue, Transport } from './transport.js'
import { McpdError, OUTPUT_OPAQUE_KEYS, fromWire, iso } from './transport.js'

/** A worker call the daemon refused with one of the four closed reasons. */
export class StepConflictError extends McpdError {
  /** The daemon's answer in full. */
  readonly conflict: StepConflict

  constructor(conflict: StepConflict, cause: McpdError) {
    super(`${conflict.reason}: ${conflict.message}`, {
      status: 409,
      retryable: false,
      body: cause.body,
      cause,
    })
    this.name = 'StepConflictError'
    this.conflict = conflict
  }
}

/** A rerun refused because an `at_most_once` step that already started would run again. */
export class WouldRepeatError extends McpdError {
  /** The steps that would run again. */
  readonly steps: string[]

  constructor(refusal: WouldRepeat, cause: McpdError) {
    super(refusal.message, { status: 409, retryable: false, body: cause.body, cause })
    this.name = 'WouldRepeatError'
    this.steps = refusal.steps
  }
}

/** The 409 as the typed error its body describes, or as it came. */
function refusal(error: McpdError): McpdError {
  try {
    const body = fromWire<Partial<StepConflict & WouldRepeat> | null>(JSON.parse(error.body ?? ''))
    if (body?.reason) return new StepConflictError(body as StepConflict, error)
    if (body?.error === 'would_repeat') return new WouldRepeatError(body as WouldRepeat, error)
  } catch {
    // A body that is not JSON came from something in front of the daemon.
  }
  return error
}

/** Rethrow a 409 as a typed refusal, and anything else unchanged. */
function typed<T>(promise: Promise<T>): Promise<T> {
  return promise.catch((error: unknown) => {
    throw error instanceof McpdError && error.status === 409 ? refusal(error) : error
  })
}

const sleep = (ms: number): Promise<void> =>
  new Promise((resolve) => {
    setTimeout(resolve, ms)
  })

/** A run that ended without succeeding, thrown by `wait` with the run attached. */
export class RunFailedError extends McpdError {
  /** `failed`, `timed_out` or `cancelled`. (`status` is the HTTP status, unused here.) */
  readonly runStatus: RunStatus
  /** The run as it ended. */
  readonly run: Run

  constructor(run: Run) {
    super(`run ${run.runId} ${run.status}${run.error ? `: ${run.error}` : ''}`, { retryable: false })
    this.name = 'RunFailedError'
    this.runStatus = run.status
    this.run = run
  }
}

/** What `wait` answers: the run as it ended, with its output to hand. */
export interface RunResult {
  /** Always `succeeded`; any other ending throws. */
  status: RunStatus
  /** What the definition's `output` template rendered. */
  output: unknown
  /** The priced usage the steps reported, in USD. */
  costUsd: number
  /** How many attempts the run spent. */
  stepsUsed: number
  /** The trace every step of the run landed in. */
  traceId: string
  /** The run in full. */
  run: Run
}

/** What every run call may name. */
export interface Scoped {
  /** Which project. Needed only when the key reaches several. */
  project?: string
}

/** What `runs.start` takes. */
export interface StartRunOptions extends Scoped {
  /** Which definition to run. A `Workflow` may be passed in its place. */
  definitionId: string
  /** Which version. Absent pins the highest stored version at start time. */
  version?: number
  /** The run's input, validated against the definition's `input_schema` when it has one. */
  input?: unknown
  /** Session, user and the other correlation fields the run's spans carry. */
  correlation?: Partial<Correlation>
  /** From -100 to 100. Higher runs are offered to workers first. Absent takes the definition's. */
  priority?: number
  /** Unique per project while held: a retry of this call returns the same run. */
  idempotencyKey?: string
  /** Whom to tell when the run ends: a saved destination, or a URL and the secret that signs what it gets. */
  onEnd?: OnEnd
}

/** What `runs.list` takes. A run is listed when every filter holds. */
export interface RunFilter extends Scoped {
  /** Only runs in this status. */
  status?: RunStatus
  /** Only runs of this definition. */
  definitionId?: string
  /** Only runs whose correlation names this end user. */
  userId?: string
  /** Only runs whose correlation names this session. */
  sessionId?: string
  /** Only runs whose correlation names this resource. */
  resourceId?: string
  /** Only runs that started at this instant or later. */
  from?: Date | string
  /** Only runs that started before this instant. */
  to?: Date | string
  /** Only the child runs of this run. */
  parentRunId?: string
  /** Only runs this schedule started. */
  scheduleId?: string
  /** Only runs started again from this run. */
  rerunOf?: string
  /** Page size, 1 to 500. */
  limit?: number
  /** The cursor from the previous page. */
  cursor?: string
}

/** What `runs.rerun` takes. Leave everything out to start the same run again. */
export interface RerunOptions {
  /** The top-level step to start at. What came before it is copied and does not run again. */
  fromStep?: string
  /** The new run's input. Absent keeps the ended run's. */
  input?: unknown
  /** Which version. Absent keeps the ended run's. The steps before `fromStep` must not differ. */
  version?: number
  /** Run an `at_most_once` step again although it already started. */
  repeatAtMostOnce?: boolean
  /** Unique per project while held: a retry of this call returns the same run. */
  idempotencyKey?: string
}

/** Definitions: the immutable, versioned documents the daemon walks. */
export class DefinitionsApi {
  readonly #transport: Transport
  readonly #project: string

  constructor(transport: Transport, project: string) {
    this.#transport = transport
    this.#project = project
  }

  /** Store one version of a definition, and read the version back. */
  async put(doc: DefinitionDocument, options: Scoped = {}): Promise<DefinitionVersion> {
    return await this.#transport.post<DefinitionVersion>(
      `/v1/api/definitions${query({ project: options.project ?? this.#project })}`,
      doc,
    )
  }

  /** One definition: the latest version, unless `version` names one. */
  async get(id: string, options: { version?: number } & Scoped = {}): Promise<Definition> {
    return await this.#transport.get<Definition>(`/v1/api/definitions/${encodeURIComponent(id)}`, {
      project: options.project ?? this.#project,
      version: options.version,
    })
  }

  /** Every stored version in the project, or every version of one id. */
  async list(options: { id?: string } & Scoped = {}): Promise<Definition[]> {
    return await this.#transport.get<Definition[]>('/v1/api/definitions', {
      project: options.project ?? this.#project,
      id: options.id,
    })
  }
}

/** How long one read of a run's output waits for more. */
const OUTPUT_WAIT_MS = 20_000
/** How many reads of a run's output in a row may fail before a watch gives up. */
const OUTPUT_RETRIES = 5

/** Runs: start, read, watch, cancel, run again, signal. */
export class RunsApi {
  readonly #transport: Transport
  readonly #project: string

  constructor(transport: Transport, project: string) {
    this.#transport = transport
    this.#project = project
  }

  /** Start a run. The response is the run as stored, with its trace id. */
  async start(options: StartRunOptions): Promise<Run> {
    const body: Record<string, unknown> = {
      project: options.project ?? this.#project,
      definitionId: options.definitionId,
    }
    if (options.version !== undefined) body['version'] = options.version
    if (options.input !== undefined) body['input'] = options.input
    if (options.correlation !== undefined) {
      body['correlation'] = { project: options.project ?? this.#project, ...options.correlation }
    }
    if (options.priority !== undefined) body['priority'] = options.priority
    if (options.onEnd !== undefined) body['onEnd'] = options.onEnd
    if (options.idempotencyKey !== undefined) body['idempotencyKey'] = options.idempotencyKey
    return await this.#transport.post<Run>('/v1/api/runs', body)
  }

  /** One run and everything durable about it: its journal, deadlines and waits. */
  async get(runId: string): Promise<RunDetail> {
    return await this.#transport.get<RunDetail>(`/v1/api/runs/${encodeURIComponent(runId)}`)
  }

  /** Runs in the project, most recently updated first. */
  async list(options: RunFilter = {}): Promise<RunListResponse> {
    return await this.#transport.get<RunListResponse>('/v1/api/runs', {
      project: options.project ?? this.#project,
      status: options.status,
      definitionId: options.definitionId,
      userId: options.userId,
      sessionId: options.sessionId,
      resourceId: options.resourceId,
      from: options.from && iso(options.from),
      to: options.to && iso(options.to),
      parentRunId: options.parentRunId,
      scheduleId: options.scheduleId,
      rerunOf: options.rerunOf,
      limit: options.limit,
      cursor: options.cursor,
    })
  }

  /** End a run and every child run under it. Cancelling an ended run changes nothing. */
  async cancel(runId: string): Promise<Run> {
    return await this.#transport.post<Run>(`/v1/api/runs/${encodeURIComponent(runId)}/cancel`, {})
  }

  /**
   * Start a new run from one that has ended, from its first step or from
   * `fromStep`. The ended run does not change. Throws `WouldRepeatError` when
   * an `at_most_once` step that already started would run again.
   */
  async rerun(runId: string, options: RerunOptions = {}): Promise<Run> {
    return await typed(
      this.#transport.post<Run>(`/v1/api/runs/${encodeURIComponent(runId)}/rerun`, { ...options }),
    )
  }

  /** A page of the run's journal, from `after` exclusive. */
  async events(runId: string, options: { after?: number; limit?: number } = {}): Promise<RunEventPage> {
    return await this.#transport.get<RunEventPage>(
      `/v1/api/runs/${encodeURIComponent(runId)}/events`,
      { after: options.after, limit: options.limit },
    )
  }

  /**
   * Every event of a run as it happens, from `after` exclusive, until the run
   * ends. A client that stops and starts again passes the last `seq` it saw
   * and misses nothing that was committed.
   */
  async *watch(
    runId: string,
    options: { after?: number; pollMs?: number } = {},
  ): AsyncGenerator<RunEvent, void, undefined> {
    let after = options.after ?? -1
    const pollMs = options.pollMs ?? 500
    for (;;) {
      const page = await this.events(runId, { after, limit: 500 })
      let ended = false
      for (const event of page.events) {
        after = Math.max(after, Number(event.seq))
        yield event
        if (event.kind === 'run_ended') ended = true
      }
      if (ended) return
      if (page.hasMore) continue
      await sleep(pollMs)
    }
  }

  /**
   * What the bodies of a run have said while they run, after the delta numbered
   * `after`. `waitMs` is how long the daemon may wait for output when there is
   * none. What was said is kept for one hour.
   */
  async deltas(
    runId: string,
    options: { after?: number; step?: string; limit?: number; waitMs?: number } = {},
  ): Promise<RunDeltaPage> {
    return await this.#transport.get<RunDeltaPage>(
      `/v1/api/runs/${encodeURIComponent(runId)}/deltas`,
      { after: options.after, step: options.step, limit: options.limit, waitMs: options.waitMs },
      { waitMs: options.waitMs, opaque: OUTPUT_OPAQUE_KEYS },
    )
  }

  /**
   * What the bodies of a run say, as they say it, until the run ends. A
   * connection that is lost is made again and goes on where it was. Reads that
   * keep failing throw, and `after` with the `n` of the last delta goes on from
   * there.
   */
  async *watchOutput(
    runId: string,
    options: { after?: number; step?: string } = {},
  ): AsyncGenerator<StepDelta, void, undefined> {
    let after = options.after ?? 0
    let failed = 0
    for (;;) {
      let page: RunDeltaPage
      try {
        page = await this.deltas(runId, { after, step: options.step, waitMs: OUTPUT_WAIT_MS })
      } catch (error) {
        if (!(error instanceof McpdError && error.retryable) || ++failed > OUTPUT_RETRIES) throw error
        await sleep(1_000)
        continue
      }
      failed = 0
      yield* page.deltas
      after = page.next
      if (page.ended) return
    }
  }

  /**
   * Wait for a run to end and return it with its output. A run that ended
   * `failed`, `timed_out` or `cancelled` throws `RunFailedError` carrying the
   * run; a run still going after `timeoutMs` throws a plain `McpdError`.
   */
  async wait(
    runId: string,
    options: { after?: number; timeoutMs?: number; pollMs?: number } = {},
  ): Promise<RunResult> {
    // Written against the page rather than over `watch`: a paused generator
    // cannot be closed while it is asleep inside a poll, so a timeout here
    // would leak a loop that keeps polling a run nobody is waiting for.
    const deadline = options.timeoutMs === undefined ? undefined : Date.now() + options.timeoutMs
    const pollMs = options.pollMs ?? 500
    let after = options.after ?? -1
    for (;;) {
      const page = await this.events(runId, { after, limit: 500 })
      let ended = false
      for (const event of page.events) {
        after = Math.max(after, Number(event.seq))
        if (event.kind === 'run_ended') ended = true
      }
      if (ended) break
      if (page.hasMore) continue
      if (deadline !== undefined && Date.now() >= deadline) {
        throw new McpdError(`run ${runId} is still running after ${options.timeoutMs}ms`, { retryable: true })
      }
      await sleep(deadline === undefined ? pollMs : Math.min(pollMs, Math.max(0, deadline - Date.now())))
    }
    const detail = await this.get(runId)
    const run = detail.run
    if (run.status !== 'succeeded') throw new RunFailedError(run)
    return {
      status: run.status,
      output: run.output,
      costUsd: run.costUsd,
      stepsUsed: run.stepsUsed,
      traceId: run.traceId,
      run,
    }
  }

  /** `start`, then `wait`. */
  async startAndWait(
    options: StartRunOptions & { timeoutMs?: number; pollMs?: number },
  ): Promise<RunResult> {
    const { timeoutMs, pollMs, ...start } = options
    const run = await this.start(start)
    return await this.wait(run.runId, { timeoutMs, pollMs })
  }

  /**
   * What the project's running runs are waiting for, the wait that expires
   * soonest first, each with its message and the schema of an answer.
   */
  async waits(
    options: { event?: string; limit?: number; cursor?: string } & Scoped = {},
  ): Promise<WaitListResponse> {
    return await this.#transport.get<WaitListResponse>('/v1/api/waits', {
      project: options.project ?? this.#project,
      event: options.event,
      limit: options.limit,
      cursor: options.cursor,
    })
  }

  /**
   * Deliver an event to one run through its own open wait. `stepKey` names the
   * wait when the run holds several on the event.
   */
  async signal(
    runId: string,
    options: { event: string; stepKey?: string; payload?: unknown; eventId?: string },
  ): Promise<EventReceipt> {
    const body: Record<string, unknown> = { event: options.event }
    if (options.stepKey !== undefined) body['stepKey'] = options.stepKey
    if (options.payload !== undefined) body['payload'] = options.payload
    if (options.eventId !== undefined) body['eventId'] = options.eventId
    return await this.#transport.post<EventReceipt>(
      `/v1/api/runs/${encodeURIComponent(runId)}/signal`,
      body,
    )
  }
}

/** Events: the door a webhook or an approval console posts to. */
export class EventsApi {
  readonly #transport: Transport
  readonly #project: string

  constructor(transport: Transport, project: string) {
    this.#transport = transport
    this.#project = project
  }

  /**
   * Route an event by name and key to the run waiting for it. Send your own
   * `eventId` from any handler that can be retried, such as a webhook: a
   * repeat of a supplied id is answered `duplicate` and writes nothing.
   */
  async publish(
    options: { event: string; key: string; payload?: unknown; eventId?: string } & Scoped,
  ): Promise<EventReceipt> {
    const body: Record<string, unknown> = {
      project: options.project ?? this.#project,
      event: options.event,
      key: options.key,
    }
    if (options.payload !== undefined) body['payload'] = options.payload
    if (options.eventId !== undefined) body['eventId'] = options.eventId
    return await this.#transport.post<EventReceipt>('/v1/api/events', body)
  }
}

/** The worker protocol, call for call. `Worker` drives it; a bare script can too. */
export class StepsApi {
  readonly #transport: Transport
  readonly #project: string

  constructor(transport: Transport, project: string) {
    this.#transport = transport
    this.#project = project
  }

  /** Announce a worker and store what it serves. */
  async register(
    options: { workerId: string; definitions: DefinitionDocument[] } & Scoped,
  ): Promise<WorkerRegistered> {
    const body: WorkerRegistration = {
      project: options.project ?? this.#project,
      workerId: options.workerId,
      definitions: options.definitions,
    }
    return await this.#transport.post<WorkerRegistered>('/v1/api/workers/register', body)
  }

  /** Offer up to `max` runnable steps, waiting up to `waitMs` for one. */
  async claim(
    options: { workerId: string; max: number; waitMs: number; runId?: string } & Scoped,
  ): Promise<ClaimResponse> {
    const body: ClaimRequest = {
      project: options.project ?? this.#project,
      workerId: options.workerId,
      max: options.max,
      waitMs: options.waitMs,
    }
    if (options.runId !== undefined) body.runId = options.runId
    return await this.#transport.post<ClaimResponse>('/v1/api/steps/claim', body, { waitMs: options.waitMs })
  }

  /** Declare that the body is running. Required under `at_most_once`. */
  async started(leaseId: string): Promise<LeaseState> {
    return await typed(
      this.#transport.post<LeaseState>(`/v1/api/steps/${encodeURIComponent(leaseId)}/started`, {}),
    )
  }

  /** Extend the lease. The only evidence the daemon has that a worker is alive. */
  async heartbeat(leaseId: string): Promise<LeaseState> {
    return await typed(
      this.#transport.post<LeaseState>(`/v1/api/steps/${encodeURIComponent(leaseId)}/heartbeat`, {}),
    )
  }

  /** Send some of what the body says while it runs. A worker does this for `ctx.emit`. */
  async appendDeltas(leaseId: string, deltas: AppendDeltas): Promise<DeltaAck> {
    return await typed(
      this.#transport.post<DeltaAck>(`/v1/api/steps/${encodeURIComponent(leaseId)}/deltas`, deltas, {
        opaque: OUTPUT_OPAQUE_KEYS,
      }),
    )
  }

  /** Finish the step. */
  async complete(leaseId: string, result: StepResult): Promise<StepAck> {
    return await typed(
      this.#transport.post<StepAck>(`/v1/api/steps/${encodeURIComponent(leaseId)}/complete`, result),
    )
  }

  /** Fail the step, with the class that decides whether it is retried. */
  async fail(leaseId: string, failure: StepFailureBody): Promise<StepAck> {
    return await typed(
      this.#transport.post<StepAck>(`/v1/api/steps/${encodeURIComponent(leaseId)}/fail`, failure),
    )
  }
}

function query(params: Record<string, QueryValue>): string {
  const p = new URLSearchParams()
  for (const [k, v] of Object.entries(params)) {
    if (v === undefined || v === '') continue
    p.set(k, String(v))
  }
  const s = p.toString()
  return s ? `?${s}` : ''
}
