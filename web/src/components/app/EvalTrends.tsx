/**
 * How scores and feedback move, over the window the screen is set to.
 *
 * The daemon does the arithmetic over every row in the window. The list further
 * down the screen holds the newest hundred, and a mean of those was a different
 * number from the mean of the window.
 */

import { useEffect, useState } from 'react'
import { givenText } from './Judgements'
import type { AnalyticsResult, Feedback, FeedbackKind, ScorerInfo } from '@/generated/types'
import { ALL_FEEDBACK_KIND } from '@/generated/types'
import { api } from '@/lib/api'
import { before, groupName, queryAnalytics, trend, value } from '@/lib/analytics'
import { RankedBars, TimeChart } from './charts'
import { Empty, Failure, fixed, message, Section, when } from './screen-kit'

interface Scope {
  endpoint: string
  project: string
  /** The window's length, and how the screen names it. */
  seconds: number
  label: string
  /** Changes when something was scored, so the figures are read again. */
  nonce: number
}

const count = (v: number) => Math.round(v).toLocaleString()

/** A reading against the window before, in words. */
function change(now: number | null, was: number | null, show: (v: number) => string): string {
  if (was == null) return 'none in the window before'
  if (now == null || show(now) === show(was)) return `${show(was)} in the window before`
  return `${now > was ? 'up' : 'down'} from ${show(was)}`
}

/** Read a query again whenever the scope changes, keeping the last answer meanwhile. */
function useAnswers(load: () => Promise<AnalyticsResult[]>, key: string) {
  const [answers, setAnswers] = useState<AnalyticsResult[] | null>(null)
  const [error, setError] = useState<string | null>(null)
  useEffect(() => {
    let gone = false
    load()
      .then((r) => {
        if (gone) return
        setAnswers(r)
        setError(null)
      })
      .catch((e) => !gone && setError(message(e)))
    return () => {
      gone = true
    }
    // `key` is everything `load` reads.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key])
  return { answers, error }
}

/** One chart per scorer: its mean over time, and what it was before. */
export function ScoreTrends({ scope, scorer, scorers }: { scope: Scope; scorer: string; scorers: ScorerInfo[] }) {
  const { endpoint, project, seconds, label, nonce } = scope
  const { answers, error } = useAnswers(
    () =>
      Promise.all([
        queryAnalytics(
          {
            project,
            source: 'scores',
            from: `-${seconds}s`,
            measures: [{ agg: 'count' }, { agg: 'mean', field: 'value', label: 'mean' }],
            group_by: ['scorer_id'],
            filter: scorer ? { field: 'scorer_id', value: scorer } : undefined,
            bucket: 'auto',
            compare_previous: true,
            limit: 24,
          },
          { endpoint },
        ),
      ]),
    [endpoint, project, seconds, scorer, nonce].join('|'),
  )
  const r = answers?.[0]
  const lines = r ? trend(r, 'mean', null) : null

  return (
    <Section title={`Scores over the ${label}`}>
      {error && <Failure title="Query failed" error={error} />}
      {r && r.groups.length === 0 && <Empty>Nothing was scored in the {label}.</Empty>}
      {r && lines && r.groups.length > 0 && (
        <div className="grid gap-x-10 gap-y-8 md:grid-cols-2 xl:grid-cols-3">
          {r.groups.map((g, i) => {
            const id = groupName(g)
            const lower = scorers.find((s) => s.id === id)?.direction === 'lower_is_better'
            const mean = value(g, 'mean')
            return (
              <div key={id} className="min-w-0">
                <h3 className="truncate text-[0.875rem] text-ink" title={id}>
                  {id}
                </h3>
                <p className="mt-1 mb-3 flex flex-wrap items-baseline gap-x-3 text-[0.8125rem] text-ink-3">
                  <span className="data text-[1.25rem] text-ink">{fixed(mean, 3)}</span>
                  <span>
                    {change(mean, before(g, 'mean'), (v) => fixed(v, 3))}, {count(value(g, 'count') ?? 0)} scores
                    {lower ? ', lower is better' : ''}
                  </span>
                </p>
                <TimeChart
                  series={[lines.series[i]]}
                  at={lines.at}
                  bucketSeconds={r.bucket_seconds!}
                  format={(v) => fixed(v, 2)}
                  height={96}
                  label={`Mean ${id} score over the ${label}`}
                />
              </div>
            )
          })}
        </div>
      )}
      {r?.truncated && (
        <p className="mt-4 text-[0.8125rem] text-ink-3">The 24 scorers with the most scores. Pick one above to see another.</p>
      )}
    </Section>
  )
}

/** What people said: how many, how good, what they chose, and the newest of it. */
export function FeedbackTrends({ scope, onOpenTrace }: { scope: Scope; onOpenTrace: (id: string) => void }) {
  const { endpoint, project, seconds, label, nonce } = scope
  const window = { project, source: 'feedback' as const, from: `-${seconds}s`, compare_previous: true }
  const { answers, error } = useAnswers(
    () =>
      Promise.all([
        queryAnalytics(
          {
            ...window,
            measures: [
              { agg: 'count' },
              { agg: 'mean', field: 'rating', label: 'rating' },
              { agg: 'count_distinct', field: 'author_id', label: 'people' },
            ],
            bucket: 'auto',
          },
          { endpoint },
        ),
        // Comments and corrections are prose, one value each, so they are
        // counted by kind and read in the list below.
        queryAnalytics(
          {
            ...window,
            measures: [{ agg: 'count' }],
            group_by: ['kind', 'value'],
            filter: { field: 'kind', op: 'not_in', value: ['comment', 'correction'] },
            limit: 12,
          },
          { endpoint },
        ),
      ]),
    [endpoint, project, seconds, nonce].join('|'),
  )
  const total = answers?.[0]
  const given = answers?.[1]
  const all = total?.groups[0]
  const lines = total ? trend(total, 'count', 0) : null
  const any = (value(all, 'count') ?? 0) > 0

  const readings = [
    { k: 'Pieces of feedback', v: value(all, 'count'), was: before(all, 'count'), show: count },
    { k: 'People', v: value(all, 'people'), was: before(all, 'people'), show: count },
    { k: 'Mean rating', v: value(all, 'rating'), was: before(all, 'rating'), show: (v: number) => fixed(v, 2) },
  ]

  return (
    <Section title={`Feedback over the ${label}`}>
      {error && <Failure title="Query failed" error={error} />}
      {all && !any && <Empty>Nobody gave feedback in the {label}.</Empty>}
      {any && lines && total && (
        <>
          <dl className="flex flex-wrap gap-x-10 gap-y-4">
            {readings
              .filter((r) => r.v != null)
              .map((r) => (
                <div key={r.k}>
                  <dt className="text-[0.8125rem] text-ink-3">{r.k}</dt>
                  <dd className="data mt-1 text-[1.25rem] text-ink">{r.show(r.v!)}</dd>
                  <dd className="text-[0.75rem] text-ink-3">{change(r.v, r.was, r.show)}</dd>
                </div>
              ))}
          </dl>
          <div className="mt-6 grid gap-x-10 gap-y-8 lg:grid-cols-2">
            <div className="min-w-0">
              <h3 className="mb-2 text-[0.875rem] text-ink">Given over time</h3>
              <TimeChart
                series={lines.series}
                at={lines.at}
                bucketSeconds={total.bucket_seconds!}
                format={count}
                height={140}
                label={`Pieces of feedback over the ${label}`}
              />
            </div>
            {given && given.groups.length > 0 && (
              <div className="min-w-0">
                <h3 className="mb-3 text-[0.875rem] text-ink">What was given</h3>
                <RankedBars
                  format={count}
                  rows={given.groups.map((g) => ({
                    id: groupName(g),
                    label: groupLabel(groupName(g)),
                    value: value(g, 'count'),
                    note: change(value(g, 'count'), before(g, 'count'), count),
                  }))}
                />
              </div>
            )}
          </div>
        </>
      )}
      <FeedbackList scope={scope} onOpenTrace={onOpenTrace} />
    </Section>
  )
}

/** `thumbs, up` as `thumbs: up`, and an annotation as its field and answer. */
function groupLabel(name: string): string {
  const [kind, ...rest] = name.split(', ')
  const value = rest.join(', ')
  if (kind !== 'annotation') return `${kind}: ${value}`
  try {
    return givenText(kind, JSON.parse(value))
  } catch {
    return value
  }
}

const PAGE = 25

/** The newest feedback, one kind or all, a page at a time. */
function FeedbackList({ scope, onOpenTrace }: { scope: Scope; onOpenTrace: (id: string) => void }) {
  const { endpoint, project, seconds, nonce } = scope
  const [kind, setKind] = useState<FeedbackKind | ''>('')
  const [rows, setRows] = useState<Feedback[]>([])
  const [cursor, setCursor] = useState<string | undefined>()
  const [error, setError] = useState<string | null>(null)

  const read = (after?: string) =>
    api
      .feedback(
        { project, kind: kind || undefined, from: `-${seconds}s`, limit: PAGE, cursor: after },
        { endpoint },
      )
      .then((r) => {
        setRows((held) => (after ? [...held, ...r.feedback] : r.feedback))
        setCursor(r.page.next_cursor)
        setError(null)
      })
      .catch((e) => setError(message(e)))

  useEffect(() => {
    void read()
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [endpoint, project, seconds, kind, nonce])

  if (!rows.length && !kind && !error) return null
  return (
    <div className="mt-8">
      <div className="flex flex-wrap items-center gap-3">
        <h3 className="text-[0.875rem] text-ink">Newest</h3>
        <select
          value={kind}
          onChange={(e) => setKind(e.target.value as FeedbackKind | '')}
          aria-label="Kind of feedback"
          className="field"
        >
          <option value="">every kind</option>
          {ALL_FEEDBACK_KIND.map((k) => (
            <option key={k} value={k}>
              {k}
            </option>
          ))}
        </select>
      </div>
      {error && <Failure title="Query failed" error={error} />}
      {!rows.length && !error && <p className="mt-3 text-[0.875rem] text-ink-3">None of this kind in the window.</p>}
      {rows.length > 0 && (
        <div className="scroll-x mt-3 overflow-x-auto">
          <table className="w-full text-left text-[0.8125rem]">
            <thead className="legend text-ink-3">
              <tr>
                <th className="py-2 pr-3">When</th>
                <th className="px-3 py-2">Kind</th>
                <th className="px-3 py-2">Given</th>
                <th className="px-3 py-2">Comment</th>
                <th className="px-3 py-2">From</th>
                <th className="px-3 py-2">Run</th>
              </tr>
            </thead>
            <tbody>
              {rows.map((f) => (
                <tr key={f.feedback_id} className="border-t border-scribe-2 align-top">
                  <td className="data py-1.5 pr-3 whitespace-nowrap">{when(f.timestamp)}</td>
                  <td className="px-3 py-1.5">{f.kind}</td>
                  <td className="data max-w-[18rem] px-3 py-1.5 break-words">
                    {givenText(f.kind, f.value)}
                  </td>
                  <td className="max-w-[32rem] px-3 py-1.5 break-words text-ink-2">{f.comment ?? ''}</td>
                  <td className="px-3 py-1.5">{f.author_kind?.replace('_', ' ') ?? ''}</td>
                  <td className="px-3 py-1.5">
                    {f.trace_id && (
                      <button type="button" className="link" onClick={() => onOpenTrace(f.trace_id!)}>
                        open
                      </button>
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
      {cursor && (
        <button
          type="button"
          onClick={() => void read(cursor)}
          className="legend panel-raised mt-3 px-3 py-2 text-ink transition-colors hover:bg-panel-3"
        >
          Show more
        </button>
      )}
    </div>
  )
}
