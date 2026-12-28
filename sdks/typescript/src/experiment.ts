/**
 * The experiment runner (SDK contract 5.2).
 *
 * The daemon never calls the agent under test. This does, in your process, once
 * per dataset case inside a root span that names the experiment and the case,
 * and then asks the daemon to score what was recorded.
 */

import { contextReady, contextStore } from './context.js'
import type { CurrentCase } from './cases.js'
import { scorerConfigDefaults } from './generated.js'
import type { DatasetItem, Experiment, ExperimentResults, PassMarks, ScorerConfig } from './generated.js'
import { runInSpan } from './span.js'
import type { McpdSpan } from './span.js'
import type { TraceOptions } from './client.js'
import { McpdError } from './transport.js'

/** The attribute the daemon reads to find the case a run answered. */
export const DATASET_ITEM_ATTRIBUTE = 'mcpd.dataset_item_id'

/** The attribute that says which turn of a multi-turn case a run answered, from 1. */
export const DATASET_TURN_ATTRIBUTE = 'mcpd.dataset_turn'

/** The most cases the daemon answers in one page. */
const MAX_CASES = 5000

/** How `runExperiment` names, scores and paces an experiment. */
export interface RunExperimentOptions {
  /** The experiment's name, and the name of each run's root span. Defaults to the dataset id. */
  name?: string
  /** The scorers, as `POST /v1/api/score` takes them. Empty runs the code scorers that need no settings. */
  scorers?: string[]
  /** Settings for the scorers. Each case's expected answer is filled in by the daemon. */
  config?: Partial<ScorerConfig>
  /** How many cases run at once. 4 by default. */
  concurrency?: number
  /** Anything you want to keep with the experiment, such as the prompt version under test. */
  metadata?: unknown
  /** Run a frozen version of the dataset. By default the daemon freezes the cases as they are. */
  datasetVersion?: number
  /** What the experiment has to reach. The results then carry its verdict. See `passMarks`. */
  passMarks?: PassMarks
  /** The experiment this one is compared with. */
  baselineId?: string
}

/**
 * The code under test: called with each case's input, and what it returns is
 * the answer. For a case with `turns` it is called once per turn, in order,
 * with the turn's input.
 */
export type ExperimentTarget = (input: unknown, item: DatasetItem) => unknown

/** What the runner needs from a client. `Mcpd` is one. */
export interface ExperimentHost {
  readonly enabled: boolean
  readonly project: string
  trace(name: string, options?: TraceOptions): McpdSpan
  flush(): Promise<boolean>
  createExperiment(experiment: Experiment): Promise<Experiment>
  listDatasetItems(datasetId: string, options?: { limit?: number; version?: number }): Promise<DatasetItem[]>
  scoreExperiment(experimentId: string, scorers: string[], config?: Partial<ScorerConfig>): Promise<unknown>
  experimentResults(experimentId: string): Promise<ExperimentResults>
  diagnose(operation: string, error: unknown): void
  /** Say which case the trace is answering, or that it is done. */
  bindCase(traceId: string, current: CurrentCase | undefined): void
}

/** The settings as an experiment stores them: every list the caller left out is empty. */
function settings(config: Partial<ScorerConfig>): ScorerConfig {
  return {
    forbidden: [],
    keywords: [],
    expectedTools: [],
    forbiddenTools: [],
    context: [],
    rubric: [],
    availableTools: [],
    ...scorerConfigDefaults,
    ...config,
  }
}

/** Run `target` over every case of a dataset, score the answers and return the results. */
export async function runExperiment(
  host: ExperimentHost,
  datasetId: string,
  target: ExperimentTarget,
  options: RunExperimentOptions = {},
): Promise<ExperimentResults> {
  if (!host.enabled) {
    throw new McpdError('runExperiment needs an enabled client: no run would reach the daemon to be scored')
  }
  const concurrency = options.concurrency ?? 4
  if (!Number.isInteger(concurrency) || concurrency < 1) {
    throw new McpdError(`runExperiment concurrency must be a whole number of at least 1, got ${concurrency}`)
  }
  const draft: Experiment = {
    experimentId: '',
    name: options.name ?? datasetId,
    datasetId,
    status: 'running',
    startedAt: new Date().toISOString(),
    itemCount: 0,
    correlation: { project: host.project },
  }
  if (options.metadata !== undefined) draft.metadata = options.metadata
  if (options.datasetVersion !== undefined) draft.datasetVersion = options.datasetVersion
  if (options.scorers !== undefined) draft.scorers = options.scorers
  if (options.config !== undefined) draft.config = settings(options.config)
  if (options.passMarks !== undefined) draft.passMarks = options.passMarks
  if (options.baselineId !== undefined) draft.baselineId = options.baselineId

  let experiment: Experiment | undefined
  try {
    experiment = await host.createExperiment(draft)
    const page: { limit: number; version?: number } = { limit: MAX_CASES }
    // The version the daemon pinned, so what runs is what the answers are
    // marked against even if somebody edits the dataset meanwhile.
    if (experiment.datasetVersion != null) page.version = experiment.datasetVersion
    const items = await host.listDatasetItems(datasetId, page)

    // A fixed set of workers pulls the next case, so at most `concurrency`
    // targets are in flight however long the dataset is.
    const running = experiment
    let next = 0
    const worker = async (): Promise<void> => {
      while (next < items.length) {
        await runCase(host, running, items[next++]!, target)
      }
    }
    await Promise.all(Array.from({ length: Math.min(concurrency, items.length) }, worker))

    if (!(await host.flush())) {
      throw new McpdError('the runs did not reach the daemon before the flush deadline, so none was scored')
    }
    await host.scoreExperiment(running.experimentId, options.scorers ?? [], options.config)
    const results = await host.experimentResults(running.experimentId)
    const summary: Record<string, number> = {}
    for (const scorer of results.scorers) summary[scorer.scorerId] = scorer.mean
    await host.createExperiment({
      ...running,
      status: 'succeeded',
      finishedAt: new Date().toISOString(),
      itemCount: items.length,
      summary,
    })
    return results
  } catch (error) {
    if (experiment !== undefined) {
      try {
        await host.createExperiment({
          ...experiment,
          status: 'failed',
          finishedAt: new Date().toISOString(),
          error: error instanceof Error ? error.message : String(error),
        })
      } catch (recording) {
        host.diagnose('runExperiment could not record the failed status', recording)
      }
    }
    throw error
  }
}

/**
 * One case. A conversation runs its turns one after another on one thread, and
 * stops at a turn that failed.
 */
async function runCase(
  host: ExperimentHost,
  experiment: Experiment,
  item: DatasetItem,
  target: ExperimentTarget,
): Promise<void> {
  if (item.turns == null) {
    await runTurn(host, experiment, { item }, item.input, target)
    return
  }
  const threadId = `${experiment.experimentId}:${item.itemId}`
  for (const [i, turn] of item.turns.entries()) {
    if (!(await runTurn(host, experiment, { item, turn: i + 1, threadId }, turn.input, target))) return
  }
}

/** One root span around the target. False when the target threw, which fails that span only. */
async function runTurn(
  host: ExperimentHost,
  experiment: Experiment,
  current: CurrentCase,
  input: unknown,
  target: ExperimentTarget,
): Promise<boolean> {
  await contextReady()
  const attributes: Record<string, unknown> = { [DATASET_ITEM_ATTRIBUTE]: current.item.itemId }
  if (current.turn !== undefined) attributes[DATASET_TURN_ATTRIBUTE] = current.turn
  const correlation: { experimentId: string; threadId?: string } = { experimentId: experiment.experimentId }
  if (current.threadId !== undefined) correlation.threadId = current.threadId
  const span = host.trace(experiment.name, {
    kind: 'agent_run',
    // A sampled-out case would be a case with no answer.
    sampled: true,
    input,
    attributes,
    correlation,
  })
  host.bindCase(span.traceId, current)
  try {
    await contextStore().run(span, () =>
      runInSpan(span, async (run) => {
        const output = await target(input, current.item)
        if (output !== undefined) run.setOutput(output)
      }),
    )
    return true
  } catch {
    // Recorded on the span by `runInSpan`; the next case still runs.
    return false
  } finally {
    host.bindCase(span.traceId, undefined)
  }
}
