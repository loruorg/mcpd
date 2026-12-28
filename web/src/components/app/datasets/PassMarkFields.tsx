/** Edit what an experiment has to reach, one row per mark. */

import type { PassMarks, ScoreThreshold } from '@/generated/types'

export interface MarkRow {
  scorer: string
  rule: 'gate' | 'min' | 'max'
  limit: string
}

const RULES: [MarkRow['rule'], string][] = [
  ['gate', 'every score perfect'],
  ['min', 'mean at least'],
  ['max', 'mean at most'],
]

export function rowsOf(marks: PassMarks | null | undefined): MarkRow[] {
  if (!marks) return []
  return [
    ...marks.gates.map((scorer): MarkRow => ({ scorer, rule: 'gate', limit: '' })),
    ...marks.thresholds.flatMap((t): MarkRow[] => [
      ...(t.min != null ? [{ scorer: t.scorer_id, rule: 'min' as const, limit: String(t.min) }] : []),
      ...(t.max != null ? [{ scorer: t.scorer_id, rule: 'max' as const, limit: String(t.max) }] : []),
    ]),
  ]
}

/** The marks the rows make, or nothing when no row names a scorer. */
export function marksOf(rows: MarkRow[]): PassMarks | undefined {
  const gates: string[] = []
  const thresholds = new Map<string, ScoreThreshold>()
  for (const { scorer, rule, limit } of rows) {
    const id = scorer.trim()
    if (!id) continue
    if (rule === 'gate') {
      gates.push(id)
      continue
    }
    const value = Number(limit)
    if (!limit.trim() || Number.isNaN(value)) throw new Error(`Give ${id} a number to be held to.`)
    thresholds.set(id, { ...(thresholds.get(id) ?? { scorer_id: id }), [rule]: value })
  }
  return gates.length || thresholds.size ? { gates, thresholds: [...thresholds.values()] } : undefined
}

export function PassMarkFields({
  rows,
  onChange,
  scorers,
}: {
  rows: MarkRow[]
  onChange: (rows: MarkRow[]) => void
  scorers: string[]
}) {
  const set = (i: number, change: Partial<MarkRow>) =>
    onChange(rows.map((r, n) => (n === i ? { ...r, ...change } : r)))
  return (
    <div className="text-[0.8125rem]">
      <datalist id="pass-mark-scorers">
        {scorers.map((s) => (
          <option key={s} value={s} />
        ))}
      </datalist>
      {rows.map((r, i) => (
        <div key={i} className="mb-2 flex flex-wrap items-center gap-2">
          <input
            className="field data w-52"
            aria-label="Scorer"
            list="pass-mark-scorers"
            value={r.scorer}
            onChange={(e) => set(i, { scorer: e.target.value })}
            placeholder="faithfulness"
          />
          <select
            className="field"
            aria-label="Rule"
            value={r.rule}
            onChange={(e) => set(i, { rule: e.target.value as MarkRow['rule'] })}
          >
            {RULES.map(([v, label]) => (
              <option key={v} value={v}>
                {label}
              </option>
            ))}
          </select>
          {r.rule !== 'gate' && (
            <input
              className="field data w-20"
              aria-label="Limit"
              inputMode="decimal"
              value={r.limit}
              onChange={(e) => set(i, { limit: e.target.value })}
              placeholder="0.7"
            />
          )}
          <button type="button" className="link text-ink-3" onClick={() => onChange(rows.filter((_, n) => n !== i))}>
            remove
          </button>
        </div>
      ))}
      <button
        type="button"
        className="link"
        onClick={() => onChange([...rows, { scorer: '', rule: 'gate', limit: '' }])}
      >
        add a pass mark
      </button>
    </div>
  )
}
