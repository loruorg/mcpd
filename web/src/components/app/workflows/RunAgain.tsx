/**
 * Start a new run from one that has ended: at which step, with which input,
 * on which version. The daemon decides whether that is possible. When a step
 * that must not run twice would, it says which, and the reader confirms.
 */

import { useEffect, useMemo, useState } from 'react'
import type { Definition, Run } from '@/generated/types'
import { ago, DaemonError } from '@/lib/api'
import { message } from '../screen-kit'
import { runsApi } from './calls'
import { inputSchemaOf, useDefinitions } from './DefinitionPicker'
import { Action, Problem, STATUS_TONE, words } from './parts'
import { Labelled, SchemaForm, useJsonForm } from './SchemaForm'

/** The ids of a definition's top-level steps, in order. */
const stepIds = (d: Definition | undefined): string[] =>
  ((d?.body as { steps?: { id: string }[] } | undefined)?.steps ?? []).map((s) => s.id)

export function RunAgain({
  run,
  endpoint,
  onStarted,
  onClose,
}: {
  run: Run
  endpoint: string
  onStarted: (run: Run) => void
  onClose: () => void
}) {
  const [error, setError] = useState<string | null>(null)
  const definitions = useDefinitions(endpoint, run.project, setError)
  const versions = useMemo(
    () => definitions?.filter((d) => d.id === run.definition_id) ?? [],
    [definitions, run.definition_id],
  )
  const [version, setVersion] = useState(run.definition_version)
  const held = versions.find((d) => d.version === run.definition_version)
  // The first step has nothing before it, so starting there is starting over.
  const later = stepIds(held).slice(1, run.cursor.index + 1)
  const [picked, setPicked] = useState<string | null>(null)
  const failedAt = run.status === 'succeeded' ? undefined : later[run.cursor.index - 1]
  const from = picked ?? failedAt ?? ''

  const form = useJsonForm(inputSchemaOf(versions.find((d) => d.version === version)), { value: run.input })
  const [repeats, setRepeats] = useState<string[] | null>(null)
  const [starting, setStarting] = useState(false)

  const start = async (repeat: boolean) => {
    const input = form.read()
    if (!input) return
    setStarting(true)
    setError(null)
    setRepeats(null)
    try {
      const body = {
        version,
        input: input.value,
        ...(from && { from_step: from }),
        ...(repeat && { repeat_at_most_once: true }),
      }
      onStarted(await runsApi.rerun(run.run_id, body, { endpoint }))
    } catch (e) {
      if (e instanceof DaemonError && e.body.steps) setRepeats(e.body.steps)
      else setError(message(e))
    } finally {
      setStarting(false)
    }
  }

  return (
    <form
      onSubmit={(e) => {
        e.preventDefault()
        void start(false)
      }}
    >
      <h3 className="display text-[1.0625rem]">Run {run.definition_id} again</h3>
      {held && (
        <div className="mt-4 space-y-4">
          <div className="grid grid-cols-[minmax(0,1fr)_7rem] items-end gap-3">
            <Labelled label="Start at" hint="Steps before it are copied from this run and do not run again.">
              {(id) => (
                <select
                  id={id}
                  value={from}
                  onChange={(e) => {
                    setPicked(e.target.value)
                    setRepeats(null)
                  }}
                  className="field w-full"
                >
                  <option value="">the first step</option>
                  {later.map((step) => (
                    <option key={step} value={step}>
                      {step}
                    </option>
                  ))}
                </select>
              )}
            </Labelled>
            <Labelled label="Version">
              {(id) => (
                <select
                  id={id}
                  value={version}
                  onChange={(e) => setVersion(Number(e.target.value))}
                  className="field w-full"
                >
                  {versions.map((d) => (
                    <option key={d.version} value={d.version}>
                      {d.version}
                    </option>
                  ))}
                </select>
              )}
            </Labelled>
          </div>
          <SchemaForm form={form} label="Input" />
        </div>
      )}
      {error && <Problem>{error}</Problem>}
      {repeats && (
        <Problem>
          {repeats.join(', ')} already ran and must run at most once. Running again can repeat what it did outside.
        </Problem>
      )}
      <div className="mt-5 flex items-center gap-2.5">
        {repeats ? (
          <Action primary onClick={() => void start(true)} disabled={starting}>
            Run it all the same
          </Action>
        ) : (
          <Action primary type="submit" disabled={!held || starting}>
            Run again
          </Action>
        )}
        <Action onClick={onClose}>Close</Action>
      </div>
    </form>
  )
}

/** The runs started again from this one. */
export function Reruns({ run, endpoint, onOpenRun }: { run: Run; endpoint: string; onOpenRun: (id: string) => void }) {
  const [runs, setRuns] = useState<Run[]>([])
  useEffect(() => {
    const ac = new AbortController()
    runsApi
      .list({ project: run.project, rerun_of: run.run_id }, { endpoint, signal: ac.signal })
      .then((page) => setRuns(page.runs))
      // The run itself is on screen and says what went wrong with the daemon.
      .catch(() => {})
    return () => ac.abort()
  }, [run.project, run.run_id, endpoint])
  if (runs.length === 0) return null
  return (
    <section className="mt-5">
      <p className="legend text-ink-3">Run again</p>
      <ol className="mt-2 divide-y divide-scribe-2" aria-label="Runs started again from this one">
        {runs.map((r) => (
          <li key={r.run_id}>
            <button
              type="button"
              onClick={() => onOpenRun(r.run_id)}
              className="grid w-full grid-cols-[minmax(0,1fr)_auto_auto] items-baseline gap-x-3 py-1.5 text-left"
            >
              <span className="data truncate text-[0.8125rem] text-ink">
                {r.run_id}
                <span className="ml-2 text-ink-3">{r.rerun_from ? `from ${r.rerun_from}` : 'from the first step'}</span>
              </span>
              <span className={`data text-[0.75rem] ${STATUS_TONE[r.status] ?? 'text-ink-2'}`}>{words(r.status)}</span>
              <span className="data text-[0.75rem] text-ink-3">{ago(r.created_at)}</span>
            </button>
          </li>
        ))}
      </ol>
    </section>
  )
}
