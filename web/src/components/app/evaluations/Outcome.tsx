/** What a scoring request answered: the scores, and why a scorer gave none. */

import type { ScoreRunResult } from '@/generated/types'
import { fixed } from '../screen-kit'

/** How many scores are listed before the counts say the rest. */
const LISTED = 20

const count = (n: number, noun: string) => `${n} ${noun}${n === 1 ? '' : 's'}`

export function Outcome({
  result,
  dryRun,
  onOpenTrace,
}: {
  result: ScoreRunResult
  dryRun: boolean
  onOpenTrace: (id: string) => void
}) {
  const run = (id: string) => (
    <button type="button" className="link data" onClick={() => onOpenTrace(id)}>
      {id.slice(0, 8)}
    </button>
  )
  return (
    <div className="mt-4 text-[0.8125rem] text-ink-2">
      <p className="data">
        {count(result.traces_scored, 'run')} read, {count(result.scores.length, 'score')}
        {dryRun ? ' (not stored)' : `, ${result.scores_written} stored`}, {result.skipped.length} declined
      </p>
      <ul className="mt-2 space-y-1">
        {result.scores.slice(0, LISTED).map((s) => (
          <li key={s.score_id}>
            <span className="data text-ink">
              {s.scorer_id} {fixed(s.value, 2)}
            </span>{' '}
            on {s.trace_id && run(s.trace_id)}
            {s.reason && `: ${s.reason}`}
          </li>
        ))}
        {result.skipped.slice(0, LISTED).map((s, i) => (
          <li key={i}>
            <span className="data">{s.scorer_id}</span> on {run(s.trace_id)}: {s.reason}
          </li>
        ))}
      </ul>
    </div>
  )
}
