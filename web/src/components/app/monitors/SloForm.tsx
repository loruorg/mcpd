/** Create or change an objective. */

import { useState } from 'react'
import type { Destination, PutSloRequest, Slo } from '@/generated/types'
import { Action, Field, useAction } from '../datasets/form'
import { alerts } from './api'
import { DestinationChoice } from './Destinations'

/** A fraction as the percentage a person types, without floating point noise. */
const percent = (v: number) => String(Number((v * 100).toFixed(6)))

export default function SloForm({
  endpoint,
  project,
  base,
  destinations,
  onSaved,
  onCancel,
}: {
  endpoint: string
  project: string
  base: Slo | null
  destinations: Destination[]
  onSaved: () => void
  onCancel: () => void
}) {
  const [name, setName] = useState(base?.name ?? '')
  const [target, setTarget] = useState(base ? percent(base.objective) : '99')
  const [days, setDays] = useState(String(base?.window_days ?? 30))
  const [minSamples, setMinSamples] = useState(String(base?.min_samples ?? 20))
  const [chosen, setChosen] = useState<string[]>(base?.destinations ?? [])
  const [enabled, setEnabled] = useState(base?.enabled ?? true)
  const { busy, run, failure } = useAction()

  const save = () =>
    run(async () => {
      const objective = Number(target) / 100
      if (!(objective >= 0 && objective < 1)) throw new Error('The target is a percentage from 0 up to 100, such as 99.5.')
      const body: PutSloRequest = {
        name,
        objective,
        window_days: Number(days),
        min_samples: Number(minSamples),
        destinations: chosen,
        enabled,
        version: base?.version ?? undefined,
      }
      if (base) await alerts.updateSlo(project, base.id, body, { endpoint })
      else await alerts.createSlo(project, body, { endpoint })
      onSaved()
    })

  return (
    <form
      className="panel space-y-5 p-4"
      onSubmit={(e) => {
        e.preventDefault()
        save()
      }}
    >
      <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
        <Field label="Name">
          <input
            className="field w-full"
            value={name}
            onChange={(e) => setName(e.target.value)}
            placeholder="Support agent succeeds"
            required
          />
        </Field>
        <Field label="Runs that must succeed" hint="In percent.">
          <input className="field data w-full" inputMode="decimal" value={target} onChange={(e) => setTarget(e.target.value)} required />
        </Field>
        <Field label="Over" hint="In days, 1 to 365.">
          <input className="field data w-full" inputMode="numeric" value={days} onChange={(e) => setDays(e.target.value)} required />
        </Field>
        <Field label="Least runs" hint="In the last hour and in the last six.">
          <input className="field data w-full" inputMode="numeric" value={minSamples} onChange={(e) => setMinSamples(e.target.value)} />
        </Field>
      </div>
      <DestinationChoice destinations={destinations} chosen={chosen} onChange={setChosen} />
      <label className="flex items-center gap-2 text-[0.8125rem]">
        <input type="checkbox" checked={enabled} onChange={(e) => setEnabled(e.target.checked)} />
        Evaluate this objective
      </label>
      <div className="flex flex-wrap items-center gap-3">
        <button type="submit" className="legend panel-raised px-3 py-2 text-ink hover:bg-panel-3" disabled={busy}>
          {base ? 'Save changes' : 'Create objective'}
        </button>
        <Action onClick={onCancel}>Cancel</Action>
      </div>
      {failure}
    </form>
  )
}
