/** What was said of a run: its scores and its feedback, each of which can be deleted. */

import { useState } from 'react'
import { request } from '@/lib/api'
import type { ClientOptions } from '@/lib/api'
import type { Feedback, Score } from '@/generated/types'
import { Remove, useAction } from './datasets/form'

const enc = encodeURIComponent

export const deleteScore = (project: string, id: string, o?: ClientOptions) =>
  request(`/v1/api/scores/${enc(id)}?project=${enc(project)}`, o, undefined, 'DELETE')

const deleteFeedback = (project: string, id: string, o?: ClientOptions) =>
  request(`/v1/api/feedback/${enc(id)}?project=${enc(project)}`, o, undefined, 'DELETE')

const text = (v: unknown) => (typeof v === 'string' ? v : JSON.stringify(v))

/** What a person gave, as one line: `tone: curt` for an annotation. */
export function givenText(kind: string, value: unknown): string {
  const v = value as { field?: string; value?: unknown } | null
  return kind === 'annotation' && v?.field ? `${v.field}: ${text(v.value)}` : text(value)
}

export function Judgements({
  scores,
  feedback,
  project,
  options,
}: {
  scores: Score[]
  feedback: Feedback[]
  project: string
  options: ClientOptions
}) {
  // The run was read once, so what is deleted here is left out by its id.
  const [gone, setGone] = useState<string[]>([])
  const { run, failure } = useAction()
  const remove = (id: string, act: () => Promise<unknown>) =>
    run(async () => {
      await act()
      setGone((g) => [...g, id])
    })
  const kept = scores.filter((s) => !gone.includes(s.score_id))
  const heard = feedback.filter((f) => !gone.includes(f.feedback_id))
  return (
    <>
      {kept.length > 0 && (
        <div className="mt-4">
          {kept.map((s) => (
            <div key={s.score_id} className="mb-3">
              <div className="flex flex-wrap items-baseline gap-x-2">
                <span className="legend text-ink-2">{s.scorer_id}</span>
                {/* Not coloured against a threshold. A score carries no
                    direction in this data, so a rule that reads low as bad is
                    inverted for every scorer where high is the bad end. */}
                <span className="data text-[0.875rem] text-ink">{s.value.toFixed(2)}</span>
                <span className="data text-[0.625rem] text-ink-3">
                  {s.min != null && s.min !== 0 ? `${s.min} to ${s.max ?? 1}` : `of ${s.max ?? 1}`}
                </span>
                <span className="ml-auto text-[0.75rem]">
                  <Remove
                    label="delete"
                    confirm="Delete this score?"
                    onConfirm={() => remove(s.score_id, () => deleteScore(project, s.score_id, options))}
                  />
                </span>
              </div>
              {s.reason && <p className="mt-1 text-[0.8125rem] leading-snug text-ink-2">{s.reason}</p>}
            </div>
          ))}
        </div>
      )}
      {heard.length > 0 && (
        <div className="mt-5 border-t border-scribe-2 pt-4">
          <p className="legend text-ink-3">Human feedback</p>
          {heard.map((f) => (
            <div key={f.feedback_id} className="mt-2">
              <div className="flex flex-wrap items-baseline gap-x-2">
                <span className="data min-w-0 text-[0.8125rem] break-words text-ink">
                  {f.kind === 'annotation' ? '' : `${f.kind}: `}
                  {givenText(f.kind, f.value)}
                </span>
                <span className="ml-auto text-[0.75rem]">
                  <Remove
                    label="delete"
                    confirm="Delete this feedback?"
                    onConfirm={() => remove(f.feedback_id, () => deleteFeedback(project, f.feedback_id, options))}
                  />
                </span>
              </div>
              {f.comment && <p className="mt-1 text-[0.8125rem] text-ink-2">{f.comment}</p>}
            </div>
          ))}
        </div>
      )}
      {failure}
    </>
  )
}
