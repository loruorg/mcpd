/**
 * The evaluations screen.
 *
 * What this daemon can score with, what it has scored, and a way to score the
 * newest runs now. The catalogue comes from `GET /v1/api/scorers`, so a scorer
 * appears here the moment the daemon offers it, and a judged one is marked
 * unavailable until a judge is configured rather than hidden.
 */

import { useEffect, useMemo, useState } from 'react'
import type { EvaluationRule, Score, ScorerDefinition, ScorerInfo } from '@/generated/types'
import { evaluations } from './evaluations/api'
import { ScorerDefinitions } from './evaluations/Definitions'
import { LiveRules } from './evaluations/LiveRules'
import { ScoreNow } from './evaluations/ScoreNow'
import { Disconnected } from './Explorer'
import { Remove, useAction } from './datasets/form'
import { deleteScore } from './Judgements'
import { useConnection } from './shell'
import { Empty, Failure, fixed, message, more, Section, Toolbar, when } from './screen-kit'
import type { ScreenProps } from './screen-kit'

export default function Evaluations({ endpoint, onEndpoint, project, onProject, onOpenTrace }: ScreenProps) {
  const { conn, projects, retry } = useConnection(endpoint, onEndpoint)
  const [scorers, setScorers] = useState<ScorerInfo[] | null>(null)
  const [scores, setScores] = useState<Score[] | null>(null)
  const [rules, setRules] = useState<EvaluationRule[] | null>(null)
  const [definitions, setDefinitions] = useState<ScorerDefinition[] | null>(null)
  const [scorerFilter, setScorerFilter] = useState('')
  const [error, setError] = useState<string | null>(null)
  const [nonce, setNonce] = useState(0)
  const deleting = useAction()

  useEffect(() => {
    if (conn.state !== 'connected') return
    const ac = new AbortController()
    const o = { endpoint, signal: ac.signal }
    setError(null)
    Promise.all([
      more.scorers(o, project),
      more.scores({ project, scorer_id: scorerFilter || undefined, limit: 100 }, o),
      evaluations.rules(project, o),
      evaluations.definitions(project, o),
    ])
      .then(([c, s, r, d]) => {
        setScorers(c)
        setScores(s.scores)
        setRules(r)
        setDefinitions(d)
      })
      .catch((e) => {
        if ((e as Error).name !== 'AbortError') setError(message(e))
      })
    return () => ac.abort()
  }, [conn.state, endpoint, project, scorerFilter, nonce])

  /* The mean per scorer over what was read, for a first look before opening
     the list. The count goes beside it: a mean of three is not a finding. */
  const summary = useMemo(() => {
    const by = new Map<string, { sum: number; n: number }>()
    for (const s of scores ?? []) {
      const e = by.get(s.scorer_id) ?? { sum: 0, n: 0 }
      e.sum += s.value
      e.n += 1
      by.set(s.scorer_id, e)
    }
    return [...by.entries()].sort((a, b) => a[0].localeCompare(b[0]))
  }, [scores])

  if (conn.state !== 'connected') {
    return <Disconnected conn={conn} endpoint={endpoint} onEndpoint={onEndpoint} onRetry={retry} />
  }

  const direction = (id: string) => scorers?.find((s) => s.id === id)?.direction

  return (
    <div className="min-h-[calc(100vh-11rem)]">
      <Toolbar
        health={conn.health}
        endpoint={endpoint}
        projects={projects}
        project={project}
        onProject={onProject}
        status={scores ? `${scores.length} scores read` : ''}
      >
        <select
          value={scorerFilter}
          onChange={(e) => setScorerFilter(e.target.value)}
          aria-label="Scorer"
          className="field"
        >
          <option value="">every scorer</option>
          {scorers?.map((s) => (
            <option key={s.id} value={s.id}>
              {s.id}
            </option>
          ))}
        </select>
      </Toolbar>

      <div className="mx-auto max-w-[86rem] px-4 py-6 sm:px-6">
        {error && <Failure title="Query failed" error={error} />}

        <Section title="Score the newest runs">
          {scorers && (
            <ScoreNow
              endpoint={endpoint}
              project={project}
              scorers={scorers}
              onDone={() => setNonce((n) => n + 1)}
              onOpenTrace={onOpenTrace}
            />
          )}
        </Section>

        <Section title="Live scoring">
          {scorers && (
            <LiveRules
              endpoint={endpoint}
              project={project}
              rules={rules}
              scorers={scorers}
              judgedIds={(definitions ?? []).filter((d) => d.kind !== 'code').map((d) => d.id)}
              onChanged={() => setNonce((n) => n + 1)}
            />
          )}
        </Section>

        <Section title="Scorers this project defined">
          {scorers && (
            <ScorerDefinitions
              endpoint={endpoint}
              project={project}
              definitions={definitions}
              scorers={scorers}
              onChanged={() => setNonce((n) => n + 1)}
            />
          )}
        </Section>

        <Section title="Means over the scores read">
          {summary.length === 0 ? (
            <Empty>No score recorded in this project yet.</Empty>
          ) : (
            <dl className="grid grid-cols-2 gap-x-6 gap-y-4 sm:grid-cols-4 xl:grid-cols-6">
              {summary.map(([id, e]) => (
                <div key={id} className="min-w-0">
                  <dt className="legend truncate text-ink-3" title={id}>
                    {id}
                  </dt>
                  <dd className="data mt-1 text-[1.0625rem] text-ink">
                    {fixed(e.sum / e.n, 3)}
                    <span className="ml-2 text-[0.75rem] text-ink-3">
                      n={e.n}
                      {direction(id) === 'lower_is_better' ? ', lower is better' : ''}
                    </span>
                  </dd>
                </div>
              ))}
            </dl>
          )}
        </Section>

        <Section title="Recent scores">
          {deleting.failure}
          {scores && scores.length > 0 && (
            <div className="panel overflow-x-auto">
              <table className="w-full text-left text-[0.8125rem]">
                <thead className="legend text-ink-3">
                  <tr>
                    <th className="px-3 py-2">When</th>
                    <th className="px-3 py-2">Scorer</th>
                    <th className="px-3 py-2">Value</th>
                    <th className="px-3 py-2">Source</th>
                    <th className="px-3 py-2">Reason</th>
                    <th className="px-3 py-2">Run</th>
                    <th className="px-3 py-2" />
                  </tr>
                </thead>
                <tbody>
                  {scores.map((s) => (
                    <tr key={s.score_id} className="border-t border-scribe align-top">
                      <td className="data px-3 py-1.5 whitespace-nowrap">{when(s.timestamp)}</td>
                      <td className="data px-3 py-1.5">
                        {s.scorer_id}
                        {s.span_id && <span className="text-ink-3"> on step {s.span_id.slice(0, 8)}</span>}
                      </td>
                      <td className="data px-3 py-1.5 whitespace-nowrap">
                        {fixed(s.value, 3)}
                        <span className="text-ink-3">
                          {' '}
                          of {fixed(s.min ?? 0, 0)} to {fixed(s.max ?? 1, 0)}
                        </span>
                      </td>
                      <td className="px-3 py-1.5">{s.source}</td>
                      <td className="max-w-[36rem] px-3 py-1.5 text-ink-2">{s.reason ?? ''}</td>
                      <td className="px-3 py-1.5">
                        {s.trace_id && (
                          <button type="button" className="link" onClick={() => onOpenTrace(s.trace_id!)}>
                            open
                          </button>
                        )}
                        {s.score_trace_id && (
                          <>
                            {' '}
                            <button
                              type="button"
                              className="link text-ink-3"
                              title="The judge's own call: the prompt it was sent and the reply it wrote"
                              onClick={() => onOpenTrace(s.score_trace_id!)}
                            >
                              judge call
                            </button>
                          </>
                        )}
                      </td>
                      <td className="px-3 py-1.5">
                        <Remove
                          label="delete"
                          confirm="Delete this score?"
                          onConfirm={() =>
                            deleting.run(async () => {
                              await deleteScore(project, s.score_id, { endpoint })
                              setNonce((n) => n + 1)
                            })
                          }
                        />
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </Section>

        <Section title="Scorers this daemon offers">
          {scorers && (
            <div className="panel overflow-x-auto">
              <table className="w-full text-left text-[0.8125rem]">
                <thead className="legend text-ink-3">
                  <tr>
                    <th className="px-3 py-2">Scorer</th>
                    <th className="px-3 py-2">Kind</th>
                    <th className="px-3 py-2">Better</th>
                    <th className="px-3 py-2">Reads</th>
                    <th className="px-3 py-2">Measures</th>
                  </tr>
                </thead>
                <tbody>
                  {scorers.map((s) => (
                    <tr key={s.id} className={`border-t border-scribe ${s.available ? '' : 'text-ink-3'}`}>
                      <td className="data px-3 py-1.5">{s.id}</td>
                      <td className="px-3 py-1.5">
                        {s.kind}
                        {s.scope === 'thread' && ', whole conversation'}
                        {!s.available && ', needs a judge'}
                      </td>
                      <td className="px-3 py-1.5">{s.direction === 'lower_is_better' ? 'lower' : 'higher'}</td>
                      <td className="data px-3 py-1.5">{s.config_keys.join(', ')}</td>
                      <td className="px-3 py-1.5 text-ink-2">{s.description}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </Section>
      </div>
    </div>
  )
}
