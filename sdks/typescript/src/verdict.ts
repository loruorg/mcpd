/** Pass marks, and a test's assertion that an experiment reached them (SDK contract 5.2). */

import type { ExperimentVerdict, PassMarks, ScoreThreshold } from './generated.js'

/** What an experiment has to reach, as a person says it. */
export interface PassMarkInput {
  /** Scorers whose every score must be perfect. */
  gates?: string[]
  /** The lowest mean per scorer. */
  min?: Record<string, number>
  /** The highest mean per scorer. */
  max?: Record<string, number>
}

/** Build the pass marks an experiment or `assertPassed` takes. */
export function passMarks(input: PassMarkInput): PassMarks {
  const thresholds = new Map<string, ScoreThreshold>()
  for (const side of ['min', 'max'] as const) {
    for (const [scorerId, limit] of Object.entries(input[side] ?? {})) {
      thresholds.set(scorerId, { ...(thresholds.get(scorerId) ?? { scorerId }), [side]: limit })
    }
  }
  return { gates: [...(input.gates ?? [])], thresholds: [...thresholds.values()] }
}

/** Thrown by `assertPassed`. Test frameworks report it as a failed test. */
export class ExperimentNotPassedError extends Error {
  /** The verdict, with every mark and its reason. */
  readonly verdict: ExperimentVerdict

  constructor(experimentId: string, verdict: ExperimentVerdict) {
    const failed = verdict.marks.filter((m) => !m.passed)
    super(
      failed.length === 0
        ? `experiment ${experimentId} has no pass marks, so nothing says it is good enough; give assertPassed some, or create the experiment with passMarks`
        : [
            `experiment ${experimentId} does not pass:`,
            ...failed.map((m) => `  ${m.scorerId} (${m.kind}): ${m.reason}`),
          ].join('\n'),
    )
    this.name = 'AssertionError'
    this.verdict = verdict
  }
}
