/** The fields for one step of a run, and for the criteria of a rubric. */

import type { RubricCriterion, SpanKind, StepFilter } from '@/generated/types'

/** The kinds of step worth scoring on their own: those with a question and an answer. */
const STEP_KINDS: SpanKind[] = [
  'agent_run',
  'model_generation',
  'tool_call',
  'mcp_tool_call',
  'client_tool_call',
  'provider_tool_call',
  'retrieval',
  'workflow_step',
]

/** The step a form asks for, or nothing when both fields are empty. */
export function spanOf(s: StepFilter): StepFilter | undefined {
  const name = s.name?.trim() || undefined
  return s.kind || name ? { kind: s.kind, name } : undefined
}

export function StepFields({ value, onChange }: { value: StepFilter; onChange: (v: StepFilter) => void }) {
  return (
    <>
      <label className="flex items-center gap-1.5 text-[0.8125rem]">
        Score
        <select
          className="field"
          value={value.kind ?? ''}
          onChange={(e) => onChange({ ...value, kind: (e.target.value || undefined) as SpanKind | undefined })}
        >
          <option value="">{value.name?.trim() ? 'steps of any kind' : 'the whole run'}</option>
          {STEP_KINDS.map((k) => (
            <option key={k} value={k}>
              each {k} step
            </option>
          ))}
        </select>
      </label>
      <label className="flex items-center gap-1.5 text-[0.8125rem]">
        Step name
        <input
          className="field data w-36"
          value={value.name ?? ''}
          onChange={(e) => onChange({ ...value, name: e.target.value })}
          placeholder="any"
        />
      </label>
    </>
  )
}

export interface CriterionRow {
  text: string
  required: boolean
  weight: string
}

export function rowsOf(rubric: RubricCriterion[]): CriterionRow[] {
  if (rubric.length === 0) return [{ text: '', required: false, weight: '1' }]
  return rubric.map((c) => ({ text: c.text, required: c.required, weight: String(c.weight) }))
}

export function criteriaOf(rows: CriterionRow[]): RubricCriterion[] {
  return rows
    .filter((r) => r.text.trim())
    .map((r) => {
      const weight = Number(r.weight)
      if (!r.weight.trim() || !(weight > 0)) throw new Error(`Give "${r.text.trim()}" a weight above 0.`)
      return { text: r.text.trim(), required: r.required, weight }
    })
}

export function RubricFields({ rows, onChange }: { rows: CriterionRow[]; onChange: (rows: CriterionRow[]) => void }) {
  const set = (i: number, change: Partial<CriterionRow>) =>
    onChange(rows.map((r, n) => (n === i ? { ...r, ...change } : r)))
  return (
    <div className="text-[0.8125rem]">
      <p className="text-ink-3">
        What the answer is held to. The score is the weighted share that is met, and 0 when a required one is not.
      </p>
      {rows.map((r, i) => (
        <div key={i} className="mt-2 flex flex-wrap items-center gap-3">
          <input
            className="field min-w-[14rem] flex-1"
            aria-label={`Criterion ${i + 1}`}
            value={r.text}
            onChange={(e) => set(i, { text: e.target.value })}
            placeholder="The answer names the refund policy it relies on."
          />
          <label className="flex items-center gap-1.5">
            <input type="checkbox" checked={r.required} onChange={(e) => set(i, { required: e.target.checked })} />
            required
          </label>
          <label className="flex items-center gap-1.5">
            weight
            <input
              className="field data w-16"
              inputMode="decimal"
              value={r.weight}
              onChange={(e) => set(i, { weight: e.target.value })}
            />
          </label>
          <button type="button" className="link text-ink-3" onClick={() => onChange(rows.filter((_, n) => n !== i))}>
            remove
          </button>
        </div>
      ))}
      <button
        type="button"
        className="link mt-2"
        onClick={() => onChange([...rows, { text: '', required: false, weight: '1' }])}
      >
        add a criterion
      </button>
    </div>
  )
}
