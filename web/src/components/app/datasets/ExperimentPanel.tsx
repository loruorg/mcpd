/** One experiment: what it has to reach, each scorer's marks, and every case with its run. */

import { useEffect, useMemo, useState } from 'react'
import type {
  Experiment,
  ExperimentItemResult,
  ExperimentResults,
  ExperimentVerdict,
  PassMarkResult,
  ScorerSummary,
} from '@/generated/types'
import { Empty, fixed, Section } from '../screen-kit'
import { preview } from './api'
import { experiments } from './experiments-api'
import { Action, Remove, useAction } from './form'
import { marksOf, PassMarkFields, rowsOf } from './PassMarkFields'

/** How often a running experiment is read again. */
const POLL_MS = 5000
/** How many cases the table draws at once. */
const PAGE = 100

export function ExperimentPanel({
  endpoint,
  project,
  experiment,
  onChanged,
  onDeleted,
  onOpenTrace,
}: {
  endpoint: string
  project: string
  experiment: Experiment
  onChanged: () => void
  onDeleted: () => void
  onOpenTrace: (id: string) => void
}) {
  const id = experiment.experiment_id
  const [results, setResults] = useState<ExperimentResults | null>(null)
  const [editing, setEditing] = useState(false)
  const { run, failure } = useAction()
  const running = experiment.status === 'running'

  useEffect(() => {
    run(async () => setResults(await experiments.results(project, id, { endpoint })))
    if (!running) return
    const timer = setInterval(onChanged, POLL_MS)
    return () => clearInterval(timer)
    // The record is read again on each poll, and a new record reads its results.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [experiment, endpoint, project])

  const cancel = () =>
    run(async () => {
      await experiments.update(project, id, { status: 'cancelled' }, { endpoint })
      onChanged()
    })
  const remove = () =>
    run(async () => {
      await experiments.remove(project, id, { endpoint })
      onDeleted()
    })

  return (
    <Section
      title={`Results of ${experiment.name}`}
      aside={
        <span className="flex flex-wrap items-baseline gap-4 text-[0.8125rem]">
          <button type="button" className="link" aria-expanded={editing} onClick={() => setEditing((e) => !e)}>
            pass marks
          </button>
          {running && experiment.workflow && (
            <Remove label="cancel" confirm="Cancel it and the runs that are going?" onConfirm={cancel} />
          )}
          <Remove label="delete" confirm="Delete this experiment? Its runs and scores stay." onConfirm={remove} />
        </span>
      }
    >
      <p className="text-[0.8125rem] text-ink-2">{describe(experiment, results)}</p>
      {experiment.error && <p className="mt-1 text-[0.8125rem] text-oxide">{experiment.error}</p>}
      {editing && (
        <Marks
          endpoint={endpoint}
          project={project}
          experiment={experiment}
          scorers={results?.scorers.map((s) => s.scorer_id) ?? []}
          onSaved={() => {
            setEditing(false)
            onChanged()
          }}
        />
      )}
      {failure}
      {results && results.scorers.length > 0 && (
        <Scorers scorers={results.scorers} verdict={results.verdict ?? undefined} />
      )}
      {results &&
        (results.items.length === 0 ? (
          <div className="mt-4">
            <Empty>{running ? 'No case has answered yet.' : 'No run is recorded under this experiment.'}</Empty>
          </div>
        ) : (
          <Cases items={results.items} scorers={results.scorers} onOpenTrace={onOpenTrace} />
        ))}
    </Section>
  )
}

function describe(e: Experiment, r: ExperimentResults | null): string {
  const parts = [e.status as string]
  if (r) parts.push(`${r.runs} runs, ${r.failed} failed`)
  if (e.dataset_version) parts.push(`dataset version ${e.dataset_version}`)
  if (e.workflow) parts.push(`${e.workflow.definition_id} version ${e.workflow.version}`)
  if (e.cost?.total_cost != null) parts.push(`${fixed(e.cost.total_cost, 4)} ${e.cost.currency}`)
  return `${parts.join(', ')}.`
}

function Marks({
  endpoint,
  project,
  experiment,
  scorers,
  onSaved,
}: {
  endpoint: string
  project: string
  experiment: Experiment
  scorers: string[]
  onSaved: () => void
}) {
  const [rows, setRows] = useState(() => {
    const held = rowsOf(experiment.pass_marks)
    return held.length ? held : rowsOf({ gates: [''], thresholds: [] })
  })
  const { busy, run, failure } = useAction()
  const save = () =>
    run(async () => {
      const marks = marksOf(rows)
      if (!marks) throw new Error('Name a scorer to hold this experiment to.')
      await experiments.decide(project, experiment.experiment_id, marks, { endpoint })
      onSaved()
    })
  return (
    <div className="panel mt-3 p-4">
      <PassMarkFields rows={rows} onChange={setRows} scorers={scorers} />
      <div className="mt-3">
        <Action disabled={busy} onClick={save}>
          {busy ? 'Deciding…' : 'Save and decide'}
        </Action>
      </div>
      {failure}
    </div>
  )
}

function Scorers({ scorers, verdict }: { scorers: ScorerSummary[]; verdict?: ExperimentVerdict }) {
  const marks = (id: string) => verdict?.marks.filter((m) => m.scorer_id === id) ?? []
  // A mark whose scorer never ran has no row of its own to sit in.
  const unscored = verdict?.marks.filter((m) => !scorers.some((s) => s.scorer_id === m.scorer_id)) ?? []
  return (
    <div className="mt-4">
      {verdict && verdict.status !== 'scored' && (
        <p className={`text-[0.875rem] ${verdict.status === 'passed' ? 'text-olive' : 'text-oxide'}`}>
          {verdict.status === 'passed' ? 'Passed every mark.' : 'Did not pass.'}
        </p>
      )}
      <div className="panel mt-3 overflow-x-auto">
        <table className="w-full text-left text-[0.8125rem]">
          <thead className="legend text-ink-3">
            <tr>
              <th className="px-3 py-2">Scorer</th>
              <th className="px-3 py-2">Mean</th>
              <th className="px-3 py-2">Lowest</th>
              <th className="px-3 py-2">Highest</th>
              <th className="px-3 py-2">Scores</th>
              <th className="px-3 py-2">Pass mark</th>
            </tr>
          </thead>
          <tbody>
            {scorers.map((s) => (
              <tr key={s.scorer_id} className="border-t border-scribe">
                <td className="data px-3 py-1.5">
                  {s.scorer_id}
                  {s.direction === 'lower_is_better' && <span className="text-ink-3"> lower is better</span>}
                </td>
                <td className="data px-3 py-1.5">{fixed(s.mean)}</td>
                <td className="data px-3 py-1.5">{fixed(s.min)}</td>
                <td className="data px-3 py-1.5">{fixed(s.max)}</td>
                <td className="data px-3 py-1.5">
                  {s.n}
                  {s.missing > 0 && <span className="text-amber"> {s.missing} missing</span>}
                </td>
                <td className="px-3 py-1.5">
                  {marks(s.scorer_id).map((m, i) => (
                    <Mark key={i} mark={m} />
                  ))}
                </td>
              </tr>
            ))}
            {unscored.map((m, i) => (
              <tr key={`${m.scorer_id}-${i}`} className="border-t border-scribe">
                <td className="data px-3 py-1.5">{m.scorer_id}</td>
                <td className="px-3 py-1.5" colSpan={4} />
                <td className="px-3 py-1.5">
                  <Mark mark={m} />
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  )
}

function Mark({ mark }: { mark: PassMarkResult }) {
  return (
    <span className={`block ${mark.passed ? 'text-ink-2' : 'text-oxide'}`}>
      {mark.passed ? 'holds' : 'fails'}: {mark.reason}
    </span>
  )
}

function Cases({
  items,
  scorers,
  onOpenTrace,
}: {
  items: ExperimentItemResult[]
  scorers: ScorerSummary[]
  onOpenTrace: (id: string) => void
}) {
  const [only, setOnly] = useState(false)
  const [shown, setShown] = useState(PAGE)
  const best = useMemo(
    () => new Map(scorers.map((s) => [s.scorer_id, s.direction === 'lower_is_better' ? 0 : 1])),
    [scorers],
  )
  const marks = (i: ExperimentItemResult) => i.scores as Record<string, number>
  const imperfect = (i: ExperimentItemResult) =>
    i.status !== 'ok' || Object.entries(marks(i)).some(([s, v]) => v !== best.get(s))
  const rows = only ? items.filter(imperfect) : items
  return (
    <div className="mt-6">
      <label className="flex items-center gap-2 text-[0.8125rem] text-ink-2">
        <input type="checkbox" checked={only} onChange={(e) => setOnly(e.target.checked)} />
        only cases that failed or lost marks
      </label>
      <div className="panel mt-3 overflow-x-auto">
        <table className="w-full text-left text-[0.8125rem]">
          <thead className="legend text-ink-3">
            <tr>
              <th className="px-3 py-2">Input</th>
              <th className="px-3 py-2">Answer</th>
              <th className="px-3 py-2">Expected</th>
              {scorers.map((s) => (
                <th key={s.scorer_id} className="px-3 py-2">
                  {s.scorer_id}
                </th>
              ))}
              <th className="px-3 py-2">Run</th>
            </tr>
          </thead>
          <tbody>
            {rows.slice(0, shown).map((i) => (
              <tr key={i.trace_id} className="border-t border-scribe align-top">
                <td className="data max-w-[22rem] px-3 py-1.5 break-words">
                  {i.turn != null && <span className="text-ink-3">turn {i.turn}: </span>}
                  {preview(i.input_preview ?? '', 160)}
                </td>
                <td className="data max-w-[22rem] px-3 py-1.5 break-words">
                  {i.status === 'error' ? (
                    <span className="text-oxide">failed</span>
                  ) : (
                    preview(i.output_preview ?? '', 160)
                  )}
                </td>
                <td className="data max-w-[18rem] px-3 py-1.5 break-words text-ink-2">
                  {i.expected == null ? '' : preview(i.expected, 160)}
                </td>
                {scorers.map((s) => {
                  const v = marks(i)[s.scorer_id]
                  return (
                    <td
                      key={s.scorer_id}
                      className={`data px-3 py-1.5 ${v !== undefined && v !== best.get(s.scorer_id) ? 'text-oxide' : ''}`}
                    >
                      {fixed(v, 2)}
                    </td>
                  )
                })}
                <td className="px-3 py-1.5">
                  <button type="button" className="link" onClick={() => onOpenTrace(i.trace_id)}>
                    open
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {rows.length > shown && (
        <button type="button" className="link mt-3 text-[0.8125rem]" onClick={() => setShown((n) => n + PAGE)}>
          show more, {rows.length - shown} left
        </button>
      )}
    </div>
  )
}
