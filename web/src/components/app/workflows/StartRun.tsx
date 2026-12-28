/**
 * Start a run by hand: which definition, which version, and its input, filled
 * in from the definition's own `input_schema`. The daemon checks the input
 * against that schema and refuses the start when it does not hold.
 */

import { useEffect, useMemo, useState } from 'react'
import type { Definition, Run } from '@/generated/types'
import { message } from '../screen-kit'
import { definitionsApi, runsApi } from './calls'
import { Action, Problem } from './parts'
import { Labelled, SchemaForm, useJsonForm } from './SchemaForm'

const schemaOf = (d: Definition | undefined): unknown => (d?.body as { input_schema?: unknown } | undefined)?.input_schema

export function StartRun({
  endpoint,
  project,
  initialDefinition,
  onStarted,
  onClose,
}: {
  endpoint: string
  project: string
  initialDefinition?: string
  onStarted: (run: Run) => void
  onClose: () => void
}) {
  const [definitions, setDefinitions] = useState<Definition[] | null>(null)
  const [id, setId] = useState(initialDefinition ?? '')
  const [version, setVersion] = useState<number | null>(null)
  const [starting, setStarting] = useState(false)
  const [error, setError] = useState<string | null>(null)

  useEffect(() => {
    const ac = new AbortController()
    definitionsApi
      .list(project, { endpoint, signal: ac.signal })
      .then((list) => {
        setDefinitions(list)
        setId((held) => (list.some((d) => d.id === held) ? held : (list[0]?.id ?? '')))
      })
      .catch((e) => {
        if ((e as Error).name !== 'AbortError') setError(message(e))
      })
    return () => ac.abort()
  }, [endpoint, project])

  const ids = useMemo(() => [...new Set((definitions ?? []).map((d) => d.id))], [definitions])
  // The daemon lists the highest version first within an id.
  const versions = useMemo(() => (definitions ?? []).filter((d) => d.id === id), [definitions, id])
  const chosen = versions.find((d) => d.version === version) ?? versions[0]
  const form = useJsonForm(schemaOf(chosen))

  const start = async () => {
    const input = form.read()
    if (!input || !chosen) return
    setStarting(true)
    setError(null)
    try {
      onStarted(
        await runsApi.start({ project, definition_id: chosen.id, version: chosen.version, input: input.value }, { endpoint }),
      )
    } catch (e) {
      setError(message(e))
    } finally {
      setStarting(false)
    }
  }

  return (
    <form
      onSubmit={(e) => {
        e.preventDefault()
        void start()
      }}
    >
      <h3 className="display text-[1.0625rem]">Start a run</h3>
      {definitions?.length === 0 && (
        <p className="mt-3 max-w-[48ch] text-[0.875rem] leading-relaxed text-ink-2">
          This project holds no definition. One is stored when a worker registers a workflow.
        </p>
      )}
      {chosen && (
        <div className="mt-4 space-y-4">
          <div className="grid grid-cols-[minmax(0,1fr)_7rem] gap-3">
            <Labelled label="Definition">
              {(c) => (
                <select
                  id={c}
                  value={id}
                  onChange={(e) => {
                    setId(e.target.value)
                    setVersion(null)
                  }}
                  className="field w-full"
                >
                  {ids.map((x) => (
                    <option key={x} value={x}>
                      {x}
                    </option>
                  ))}
                </select>
              )}
            </Labelled>
            <Labelled label="Version">
              {(c) => (
                <select
                  id={c}
                  value={chosen.version}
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
      <div className="mt-5 flex items-center gap-2.5">
        <Action primary type="submit" disabled={!chosen || starting}>
          Start
        </Action>
        <Action onClick={onClose}>Close</Action>
      </div>
    </form>
  )
}
