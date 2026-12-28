/** A small form for `POST /v1/api/score`: which scorers, how many runs, store or not. */

import { useState } from 'react'
import type { ScoreRunResult, ScorerInfo, StepFilter } from '@/generated/types'
import { Failure, message } from '../screen-kit'
import { evaluations } from './api'
import { spanOf, StepFields } from './fields'
import { Outcome } from './Outcome'

export function ScoreNow({
  endpoint,
  project,
  scorers,
  onDone,
  onOpenTrace,
}: {
  endpoint: string
  project: string
  scorers: ScorerInfo[]
  onDone: () => void
  onOpenTrace: (id: string) => void
}) {
  const runnable = scorers.filter((s) => s.available && !s.needs_config)
  const [chosen, setChosen] = useState<string[]>([])
  const [limit, setLimit] = useState(20)
  const [step, setStep] = useState<StepFilter>({})
  const [dryRun, setDryRun] = useState(true)
  const [busy, setBusy] = useState(false)
  const [result, setResult] = useState<ScoreRunResult | null>(null)
  const [error, setError] = useState<string | null>(null)

  const toggle = (id: string) =>
    setChosen((c) => (c.includes(id) ? c.filter((x) => x !== id) : [...c, id]))

  const run = () => {
    setBusy(true)
    setError(null)
    evaluations
      .scoreRuns({ project, scorers: chosen, limit, span: spanOf(step), dry_run: dryRun, trace_ids: [] }, { endpoint })
      .then((r) => {
        setResult(r)
        if (!dryRun) onDone()
      })
      .catch((e) => setError(message(e)))
      .finally(() => setBusy(false))
  }

  return (
    <div className="panel p-4">
      <p className="text-[0.8125rem] text-ink-3">
        Scorers that need no settings. Leave all unticked for the default code set. Judged scorers make one
        model call per run or step.
      </p>
      <div className="mt-3 flex flex-wrap gap-x-4 gap-y-2">
        {runnable.map((s) => (
          <label key={s.id} className="flex items-center gap-1.5 text-[0.8125rem]">
            <input type="checkbox" checked={chosen.includes(s.id)} onChange={() => toggle(s.id)} />
            <span className="data">{s.id}</span>
          </label>
        ))}
      </div>
      <div className="mt-3 flex flex-wrap items-center gap-3">
        <label className="flex items-center gap-1.5 text-[0.8125rem]">
          newest
          <input
            type="number"
            min={1}
            max={500}
            value={limit}
            onChange={(e) => setLimit(Math.max(1, Math.min(500, Number(e.target.value) || 1)))}
            className="field w-20"
          />
          runs
        </label>
        <StepFields value={step} onChange={setStep} />
        <label className="flex items-center gap-1.5 text-[0.8125rem]">
          <input type="checkbox" checked={dryRun} onChange={(e) => setDryRun(e.target.checked)} />
          dry run, store nothing
        </label>
        <button
          type="button"
          disabled={busy}
          onClick={run}
          className="legend panel-raised px-3 py-2 text-ink transition-colors hover:bg-panel-3"
        >
          {busy ? 'Scoring…' : 'Score'}
        </button>
      </div>
      {error && <Failure title="Scoring refused" error={error} />}
      {result && <Outcome result={result} dryRun={dryRun} onOpenTrace={onOpenTrace} />}
    </div>
  )
}
