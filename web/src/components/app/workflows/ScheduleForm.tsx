/**
 * Store a schedule: what to run, when, and with what input. The daemon reads
 * the cron expression and works out the fire times, so a mistake in one comes
 * back in its own words rather than from a second reading of it here.
 */

import { useState } from 'react'
import type { Schedule, ScheduleDocument, ScheduleMissed, ScheduleOverlap } from '@/generated/types'
import { message } from '../screen-kit'
import { schedulesApi } from './calls'
import { chosen, DefinitionPicker, inputSchemaOf, useDefinitions } from './DefinitionPicker'
import type { Choice } from './DefinitionPicker'
import { Action, Problem } from './parts'
import { Labelled, SchemaForm, useJsonForm } from './SchemaForm'
import { kept, TellOnEnd } from './TellOnEnd'

const OVERLAPS: { value: ScheduleOverlap; label: string }[] = [
  { value: 'skip', label: 'skip this one' },
  { value: 'cancel_previous', label: 'cancel the running run' },
  { value: 'allow', label: 'start beside it' },
]
const MISSED: { value: ScheduleMissed; label: string }[] = [
  { value: 'run_once', label: 'start one run' },
  { value: 'skip', label: 'start nothing' },
]

/** An instant as a `datetime-local` control holds it, in the reader's own time. */
function toLocal(iso: string | undefined): string {
  if (!iso) return ''
  const d = new Date(iso)
  return new Date(d.getTime() - d.getTimezoneOffset() * 60_000).toISOString().slice(0, 16)
}
const fromLocal = (local: string) => new Date(local).toISOString()

const HERE = Intl.DateTimeFormat().resolvedOptions().timeZone
const ZONES = Intl.supportedValuesOf('timeZone')

export function ScheduleForm({
  endpoint,
  project,
  schedule,
  onStored,
  onClose,
}: {
  endpoint: string
  project: string
  /** The schedule being changed, or none for a new one. */
  schedule?: Schedule
  onStored: (s: Schedule) => void
  onClose: () => void
}) {
  const [error, setError] = useState<string | null>(null)
  const definitions = useDefinitions(endpoint, project, setError)
  const [choice, setChoice] = useState<Choice>({
    id: schedule?.definition_id ?? '',
    version: schedule?.version ?? null,
  })
  const definition = chosen(definitions, choice)
  const form = useJsonForm(inputSchemaOf(definition), { value: schedule?.input })
  const [id, setId] = useState(schedule?.schedule_id ?? '')
  const [repeats, setRepeats] = useState(!schedule?.run_at)
  const [cron, setCron] = useState(schedule?.cron ?? '0 9 * * mon-fri')
  const [timezone, setTimezone] = useState(schedule?.timezone ?? HERE)
  const [runAt, setRunAt] = useState(toLocal(schedule?.run_at))
  const [endAt, setEndAt] = useState(toLocal(schedule?.end_at))
  const [overlap, setOverlap] = useState<ScheduleOverlap>(schedule?.overlap ?? 'skip')
  const [missed, setMissed] = useState<ScheduleMissed>(schedule?.missed ?? 'run_once')
  const [onEnd, setOnEnd] = useState(() => kept(schedule?.on_end))
  const [storing, setStoring] = useState(false)

  const store = async () => {
    const input = form.read()
    if (!input || !definition) return
    const doc: ScheduleDocument = {
      definition_id: definition.id,
      version: choice.version ?? undefined,
      input: input.value,
      correlation: schedule?.correlation,
      overlap,
      missed,
      on_end: onEnd,
      end_at: endAt ? fromLocal(endAt) : undefined,
      ...(repeats ? { cron, timezone } : { run_at: fromLocal(runAt) }),
    }
    setStoring(true)
    setError(null)
    try {
      onStored(await schedulesApi.put(project, id.trim(), doc, { endpoint }))
    } catch (e) {
      setError(message(e))
    } finally {
      setStoring(false)
    }
  }

  return (
    <form
      onSubmit={(e) => {
        e.preventDefault()
        void store()
      }}
    >
      <h3 className="display text-[1.0625rem]">{schedule ? `Change ${schedule.schedule_id}` : 'New schedule'}</h3>
      {definitions && (
        <div className="mt-4 space-y-4">
          {!schedule && (
            <Labelled label="Name" required hint="Letters, digits, underscores, hyphens and dots.">
              {(c) => (
                <input
                  id={c}
                  value={id}
                  onChange={(e) => setId(e.target.value)}
                  required
                  autoComplete="off"
                  className="field data w-full pr-2.5"
                />
              )}
            </Labelled>
          )}
          <DefinitionPicker definitions={definitions} choice={choice} onChoice={setChoice} />

          <Labelled label="Runs">
            {(c) => (
              <select
                id={c}
                value={repeats ? 'cron' : 'once'}
                onChange={(e) => setRepeats(e.target.value === 'cron')}
                className="field w-full"
              >
                <option value="cron">on a cron expression</option>
                <option value="once">once</option>
              </select>
            )}
          </Labelled>
          {repeats ? (
            <div className="grid gap-3 sm:grid-cols-2">
              <Labelled label="Cron" required hint="Minute, hour, day of month, month, day of week.">
                {(c) => (
                  <input
                    id={c}
                    value={cron}
                    onChange={(e) => setCron(e.target.value)}
                    required
                    spellCheck={false}
                    autoComplete="off"
                    className="field data w-full pr-2.5"
                  />
                )}
              </Labelled>
              <Labelled label="Timezone" hint="The daemon moves with its clock changes.">
                {(c) => (
                  <>
                    <input
                      id={c}
                      value={timezone}
                      onChange={(e) => setTimezone(e.target.value)}
                      list={`${c}-zones`}
                      spellCheck={false}
                      className="field w-full pr-2.5"
                    />
                    <datalist id={`${c}-zones`}>
                      {ZONES.map((z) => (
                        <option key={z} value={z} />
                      ))}
                    </datalist>
                  </>
                )}
              </Labelled>
            </div>
          ) : (
            <Labelled label="At" required hint={`In your own time, ${HERE}.`}>
              {(c) => (
                <input
                  id={c}
                  type="datetime-local"
                  value={runAt}
                  onChange={(e) => setRunAt(e.target.value)}
                  required
                  className="field w-full pr-2.5"
                />
              )}
            </Labelled>
          )}

          <div className="grid gap-3 sm:grid-cols-2">
            <Labelled label="When a run is still running">
              {(c) => (
                <select
                  id={c}
                  value={overlap}
                  onChange={(e) => setOverlap(e.target.value as ScheduleOverlap)}
                  className="field w-full"
                >
                  {OVERLAPS.map((o) => (
                    <option key={o.value} value={o.value}>
                      {o.label}
                    </option>
                  ))}
                </select>
              )}
            </Labelled>
            <Labelled label="After the daemon was down">
              {(c) => (
                <select
                  id={c}
                  value={missed}
                  onChange={(e) => setMissed(e.target.value as ScheduleMissed)}
                  className="field w-full"
                >
                  {MISSED.map((o) => (
                    <option key={o.value} value={o.value}>
                      {o.label}
                    </option>
                  ))}
                </select>
              )}
            </Labelled>
          </div>
          {repeats && (
            <Labelled label="Until" hint={`Leave empty for no end. In your own time, ${HERE}.`}>
              {(c) => (
                <input
                  id={c}
                  type="datetime-local"
                  value={endAt}
                  onChange={(e) => setEndAt(e.target.value)}
                  className="field w-full pr-2.5"
                />
              )}
            </Labelled>
          )}
          <TellOnEnd endpoint={endpoint} project={project} value={onEnd} onChange={setOnEnd} />
          {definition && <SchemaForm form={form} label="Input" />}
          <p className="max-w-[60ch] text-[0.75rem] leading-relaxed text-ink-3">
            In the input, <span className="data text-ink-2">{'${fire_time}'}</span> is the time the run is for.
          </p>
        </div>
      )}
      {error && <Problem>{error}</Problem>}
      <div className="mt-5 flex items-center gap-2.5">
        <Action primary type="submit" disabled={!definition || storing}>
          Save
        </Action>
        <Action onClick={onClose}>Close</Action>
      </div>
    </form>
  )
}
