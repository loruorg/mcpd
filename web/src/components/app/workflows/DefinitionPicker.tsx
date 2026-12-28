/** Which definition, and which version of it, for a run or a schedule. */

import { useEffect, useMemo, useState } from 'react'
import type { Definition } from '@/generated/types'
import { message } from '../screen-kit'
import { definitionsApi } from './calls'
import { Labelled } from './SchemaForm'

/** The schema of a definition's input, when it declares one. */
export const inputSchemaOf = (d: Definition | undefined): unknown =>
  (d?.body as { input_schema?: unknown } | undefined)?.input_schema

export function useDefinitions(endpoint: string, project: string, onError: (m: string) => void) {
  const [definitions, setDefinitions] = useState<Definition[] | null>(null)
  useEffect(() => {
    const ac = new AbortController()
    definitionsApi
      .list(project, { endpoint, signal: ac.signal })
      .then(setDefinitions)
      .catch((e) => {
        if ((e as Error).name !== 'AbortError') onError(message(e))
      })
    return () => ac.abort()
  }, [endpoint, project, onError])
  return definitions
}

export interface Choice {
  id: string
  /** `null` is the highest stored one. */
  version: number | null
}

/** The definition a choice names, or the first one held when it names none. */
export function chosen(definitions: Definition[] | null, choice: Choice): Definition | undefined {
  if (!definitions) return undefined
  // The daemon lists the highest version first within an id.
  const id = definitions.some((d) => d.id === choice.id) ? choice.id : definitions[0]?.id
  const versions = definitions.filter((d) => d.id === id)
  return versions.find((d) => d.version === choice.version) ?? versions[0]
}

export function DefinitionPicker({
  definitions,
  choice,
  onChoice,
}: {
  definitions: Definition[]
  choice: Choice
  onChoice: (c: Choice) => void
}) {
  const ids = useMemo(() => [...new Set(definitions.map((d) => d.id))], [definitions])
  const current = chosen(definitions, choice)
  if (!current) {
    return (
      <p className="max-w-[48ch] text-[0.875rem] leading-relaxed text-ink-2">
        This project holds no definition. One is stored when a worker registers a workflow.
      </p>
    )
  }
  return (
    <div className="grid grid-cols-[minmax(0,1fr)_7rem] gap-3">
      <Labelled label="Definition">
        {(c) => (
          <select
            id={c}
            value={current.id}
            onChange={(e) => onChoice({ id: e.target.value, version: null })}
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
            value={choice.version ?? ''}
            onChange={(e) => onChoice({ id: current.id, version: e.target.value ? Number(e.target.value) : null })}
            className="field w-full"
          >
            <option value="">latest</option>
            {definitions
              .filter((d) => d.id === current.id)
              .map((d) => (
                <option key={d.version} value={d.version}>
                  {d.version}
                </option>
              ))}
          </select>
        )}
      </Labelled>
    </div>
  )
}
