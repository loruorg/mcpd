/** Every objective of the project, the budget it has left, and how fast that goes. */

import type { SloState } from '@/generated/types'
import { Remove, useAction } from '../datasets/form'
import { when } from '../screen-kit'
import { alerts } from './api'
import { CONDITION, TONE } from './describe'

/* An objective alerts on how fast its budget goes. One that is already spent
   is not fine, even when nothing burns it now. */
const standing = (s: SloState) =>
  s.condition === 'nominal' && (s.last?.budget_remaining ?? 0) < 0 ? 'budget spent' : CONDITION[s.condition]

export default function SloList({
  endpoint,
  project,
  slos,
  onEdit,
  onChanged,
}: {
  endpoint: string
  project: string
  slos: SloState[]
  onEdit: (s: SloState) => void
  onChanged: () => void
}) {
  const { busy, run, failure } = useAction()
  const act = (what: () => Promise<unknown>) =>
    run(async () => {
      await what()
      onChanged()
    })
  return (
    <div className="space-y-3">
      <div className="panel overflow-x-auto">
        <table className="w-full text-left text-[0.8125rem]">
          <thead className="legend text-ink-3">
            <tr>
              <th className="px-3 py-2">Objective</th>
              <th className="px-3 py-2">State</th>
              <th className="px-3 py-2">Last reading</th>
              <th className="px-3 py-2" />
            </tr>
          </thead>
          <tbody>
            {slos.map((s) => (
              <tr key={s.slo.id} className="border-t border-scribe align-top">
                <td className="px-3 py-2">
                  {s.slo.name}
                  <span className="block text-ink-3">
                    {Number((s.slo.objective * 100).toFixed(4))}% of runs over {s.slo.window_days} days
                  </span>
                </td>
                <td className={`px-3 py-2 whitespace-nowrap ${s.slo.enabled ? TONE[s.condition] : 'text-ink-3'}`}>
                  {s.slo.enabled ? standing(s) : 'off'}
                  {s.tripped_at && <span className="block text-ink-3">since {when(s.tripped_at)}</span>}
                </td>
                <td className="px-3 py-2">{s.last?.detail ?? 'Not evaluated yet.'}</td>
                <td className="px-3 py-2">
                  <div className="flex flex-wrap justify-end gap-x-4">
                    {s.condition === 'tripped' && (
                      <button
                        type="button"
                        className="link"
                        disabled={busy}
                        onClick={() => act(() => alerts.ackSlo(project, s.slo.id, { endpoint }))}
                      >
                        acknowledge
                      </button>
                    )}
                    {s.slo.source === 'stored' ? (
                      <>
                        <button type="button" className="link" onClick={() => onEdit(s)}>
                          edit
                        </button>
                        <Remove
                          label="delete"
                          confirm={`Delete ${s.slo.name}?`}
                          onConfirm={() => act(() => alerts.deleteSlo(project, s.slo.id, { endpoint }))}
                        />
                      </>
                    ) : (
                      <span className="text-ink-3">set in the config file</span>
                    )}
                  </div>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {failure}
    </div>
  )
}
