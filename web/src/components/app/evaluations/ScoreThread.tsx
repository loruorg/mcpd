/** Score one conversation as a whole, from the thread screen. */

import { useEffect, useState } from 'react'
import type { ScoreRunResult, ScorerInfo } from '@/generated/types'
import { Action, useAction } from '../datasets/form'
import { more } from '../screen-kit'
import { evaluations } from './api'
import { Outcome } from './Outcome'

export function ScoreThread({
  endpoint,
  project,
  threadId,
  onOpenTrace,
}: {
  endpoint: string
  project: string
  threadId: string
  onOpenTrace: (id: string) => void
}) {
  const [scorers, setScorers] = useState<ScorerInfo[] | null>(null)
  const [chosen, setChosen] = useState<string[]>([])
  const [result, setResult] = useState<ScoreRunResult | null>(null)
  const { busy, run, failure } = useAction()

  useEffect(() => {
    run(async () => {
      const all = await more.scorers({ endpoint }, project)
      setScorers(all.filter((s) => s.scope === 'thread'))
    })
    // `run` is new on each render and holds no state of its own.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [endpoint, project])

  const toggle = (id: string) => setChosen((c) => (c.includes(id) ? c.filter((x) => x !== id) : [...c, id]))
  const score = () =>
    run(async () =>
      setResult(await evaluations.scoreThread(project, threadId, { scorers: chosen, dry_run: false }, { endpoint })),
    )

  return (
    <div className="px-5 py-4 text-[0.8125rem]">
      <p className="text-ink-2">
        {scorers?.some((s) => !s.available)
          ? 'These scorers need a judge. Set one up in the configuration first.'
          : 'Each scorer reads up to the last 50 runs together, with one model call. The score is kept on the last run.'}
      </p>
      <div className="mt-3 flex flex-wrap items-center gap-x-4 gap-y-2">
        {scorers?.map((s) => (
          <label key={s.id} className="flex items-center gap-1.5" title={s.description}>
            <input
              type="checkbox"
              disabled={!s.available}
              checked={chosen.includes(s.id)}
              onChange={() => toggle(s.id)}
            />
            <span className="data">{s.id}</span>
          </label>
        ))}
        <Action disabled={busy || chosen.length === 0} onClick={score}>
          {busy && scorers ? 'Scoring…' : 'Score'}
        </Action>
      </div>
      {failure}
      {result && <Outcome result={result} dryRun={false} onOpenTrace={onOpenTrace} />}
    </div>
  )
}
