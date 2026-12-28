/**
 * The rules that score runs as they finish.
 *
 * A rule is stored as versions, and a score names the version that made it.
 */

import { useState } from 'react'
import type { CreateEvaluationRuleRequest, EvaluationRule, ScorerInfo, StepFilter } from '@/generated/types'
import { Empty, Failure, message, when } from '../screen-kit'
import { evaluations } from './api'
import { spanOf, StepFields } from './fields'

/** A rule's body as a request, so a toggle posts the same rule with one change. */
function ruleRequest(r: EvaluationRule): CreateEvaluationRuleRequest {
  return {
    id: r.id,
    enabled: r.enabled,
    scorers: r.scorers,
    sample_rate: r.sample_rate,
    name: r.name ?? undefined,
    kind: r.kind ?? undefined,
    environment: r.environment ?? undefined,
    tags: r.tags,
    status: r.status ?? undefined,
    config: r.config ?? undefined,
    span: r.span ?? undefined,
    max_judged_per_minute: r.max_judged_per_minute,
  }
}

function filterText(r: EvaluationRule): string {
  const parts: string[] = []
  if (r.name) parts.push(`name ${r.name}`)
  if (r.kind) parts.push(`kind ${r.kind}`)
  if (r.environment) parts.push(`environment ${r.environment}`)
  if (r.status) parts.push(`outcome ${r.status}`)
  if (r.tags.length) parts.push(`tags ${r.tags.join(', ')}`)
  const runs = parts.length ? parts.join('; ') : 'every finished run'
  if (!r.span) return runs
  const steps = [r.span.kind, r.span.name].filter(Boolean).join(' ')
  return `each ${steps} step of ${runs}`
}

export function LiveRules({
  endpoint,
  project,
  rules,
  scorers,
  onChanged,
  judgedIds = [],
}: {
  endpoint: string
  project: string
  rules: EvaluationRule[] | null
  scorers: ScorerInfo[]
  onChanged: () => void
  /** The project's judge definitions, which make a model call like a rubric does. */
  judgedIds?: string[]
}) {
  const [busy, setBusy] = useState<string | null>(null)
  const [error, setError] = useState<string | null>(null)

  const toggle = (r: EvaluationRule) => {
    setBusy(r.id)
    setError(null)
    evaluations
      .saveRule(project, { ...ruleRequest(r), enabled: !r.enabled, note: r.enabled ? 'turned off' : 'turned on' }, { endpoint })
      .then(onChanged)
      .catch((e) => setError(message(e)))
      .finally(() => setBusy(null))
  }

  return (
    <div className="space-y-4">
      {rules && rules.length === 0 ? (
        <Empty>
          No live scoring rule in this project. A rule scores runs as they finish, with the scorers you name, on
          the share of runs you choose.
        </Empty>
      ) : (
        <div className="panel overflow-x-auto">
          <table className="w-full text-left text-[0.8125rem]">
            <thead className="legend text-ink-3">
              <tr>
                <th className="px-3 py-2">Rule</th>
                <th className="px-3 py-2">State</th>
                <th className="px-3 py-2">Scorers</th>
                <th className="px-3 py-2">Share</th>
                <th className="px-3 py-2">Runs</th>
                <th className="px-3 py-2">Judged a minute</th>
                <th className="px-3 py-2">Version</th>
                <th className="px-3 py-2" />
              </tr>
            </thead>
            <tbody>
              {rules?.map((r) => (
                <tr key={r.id} className="border-t border-scribe align-top">
                  <td className="data px-3 py-1.5">{r.id}</td>
                  <td className={`px-3 py-1.5 ${r.enabled ? 'text-olive' : 'text-ink-3'}`}>{r.enabled ? 'on' : 'off'}</td>
                  <td className="data px-3 py-1.5 text-ink-2">{r.scorers.join(', ')}</td>
                  <td className="data px-3 py-1.5">{Math.round(r.sample_rate * 1000) / 10}%</td>
                  <td className="px-3 py-1.5 text-ink-2">{filterText(r)}</td>
                  <td className="data px-3 py-1.5">{r.max_judged_per_minute}</td>
                  <td className="data px-3 py-1.5 whitespace-nowrap" title={when(r.created_at)}>
                    v{r.version}
                  </td>
                  <td className="px-3 py-1.5">
                    <button type="button" className="link" disabled={busy === r.id} onClick={() => toggle(r)}>
                      {r.enabled ? 'turn off' : 'turn on'}
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
      {error && <Failure title="Not stored" error={error} />}
      <NewRule endpoint={endpoint} project={project} scorers={scorers} judgedIds={judgedIds} onSaved={onChanged} />
    </div>
  )
}

function NewRule({
  endpoint,
  project,
  scorers,
  judgedIds,
  onSaved,
}: {
  endpoint: string
  project: string
  scorers: ScorerInfo[]
  judgedIds: string[]
  onSaved: () => void
}) {
  const isJudged = (s: ScorerInfo) => s.kind === 'judge' || s.kind === 'criterion' || judgedIds.includes(s.id)
  const runnable = scorers.filter((s) => s.available && !s.needs_config)
  const [id, setId] = useState('')
  const [chosen, setChosen] = useState<string[]>([])
  const [share, setShare] = useState(10)
  const [name, setName] = useState('')
  const [environment, setEnvironment] = useState('')
  const [step, setStep] = useState<StepFilter>({})
  const [enabled, setEnabled] = useState(false)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)

  const toggle = (s: string) => setChosen((c) => (c.includes(s) ? c.filter((x) => x !== s) : [...c, s]))
  const judged = chosen.filter((c) => {
    const s = scorers.find((x) => x.id === c)
    return s ? isJudged(s) : false
  }).length

  const save = () => {
    setBusy(true)
    setError(null)
    evaluations
      .saveRule(
        project,
        {
          id,
          enabled,
          scorers: chosen,
          sample_rate: share / 100,
          name: name || undefined,
          environment: environment || undefined,
          span: spanOf(step),
        },
        { endpoint },
      )
      .then(() => {
        setId('')
        setChosen([])
        onSaved()
      })
      .catch((e) => setError(message(e)))
      .finally(() => setBusy(false))
  }

  return (
    <div className="panel p-4">
      <p className="legend">New rule</p>
      <div className="mt-3 flex flex-wrap items-center gap-3">
        <label className="flex items-center gap-1.5 text-[0.8125rem]">
          Id
          <input className="field data w-44" value={id} onChange={(e) => setId(e.target.value)} placeholder="checkout-quality" />
        </label>
        <label className="flex items-center gap-1.5 text-[0.8125rem]">
          Score
          <input
            type="number"
            min={0}
            max={100}
            className="field w-20"
            value={share}
            onChange={(e) => setShare(Math.max(0, Math.min(100, Number(e.target.value) || 0)))}
          />
          % of runs
        </label>
        <label className="flex items-center gap-1.5 text-[0.8125rem]">
          Run name
          <input className="field w-36" value={name} onChange={(e) => setName(e.target.value)} placeholder="any" />
        </label>
        <label className="flex items-center gap-1.5 text-[0.8125rem]">
          Environment
          <input className="field w-32" value={environment} onChange={(e) => setEnvironment(e.target.value)} placeholder="any" />
        </label>
        <StepFields value={step} onChange={setStep} />
      </div>
      <div className="mt-3 flex flex-wrap gap-x-4 gap-y-2">
        {runnable.map((s) => (
          <label key={s.id} className="flex items-center gap-1.5 text-[0.8125rem]" title={s.description}>
            <input type="checkbox" checked={chosen.includes(s.id)} onChange={() => toggle(s.id)} />
            <span className="data">{s.id}</span>
            {isJudged(s) && <span className="text-ink-3">judged</span>}
          </label>
        ))}
      </div>
      <div className="mt-3 flex flex-wrap items-center gap-3">
        <label className="flex items-center gap-1.5 text-[0.8125rem]">
          <input type="checkbox" checked={enabled} onChange={(e) => setEnabled(e.target.checked)} />
          turn it on now
        </label>
        <button
          type="button"
          disabled={busy || !id || chosen.length === 0}
          onClick={save}
          className="legend panel-raised px-3 py-2 text-ink transition-colors hover:bg-panel-3"
        >
          {busy ? 'Storing…' : 'Store rule'}
        </button>
        {judged > 0 && (
          <span className="text-[0.75rem] text-ink-3">
            {judged} judged scorer{judged > 1 ? 's' : ''}: one model call each per scored run or step, at most 30 a minute.
          </span>
        )}
      </div>
      {error && <Failure title="Not stored" error={error} />}
    </div>
  )
}
