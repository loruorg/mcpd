/**
 * Start a run by hand: which definition, which version, and its input, filled
 * in from the definition's own `input_schema`. The daemon checks the input
 * against that schema and refuses the start when it does not hold.
 */

import { useState } from 'react'
import type { OnEnd, Run } from '@/generated/types'
import { message } from '../screen-kit'
import { runsApi } from './calls'
import { chosen, DefinitionPicker, inputSchemaOf, useDefinitions } from './DefinitionPicker'
import type { Choice } from './DefinitionPicker'
import { Action, Problem } from './parts'
import { SchemaForm, useJsonForm } from './SchemaForm'
import { TellOnEnd } from './TellOnEnd'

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
  const [error, setError] = useState<string | null>(null)
  const definitions = useDefinitions(endpoint, project, setError)
  const [choice, setChoice] = useState<Choice>({ id: initialDefinition ?? '', version: null })
  const [onEnd, setOnEnd] = useState<OnEnd | undefined>()
  const [starting, setStarting] = useState(false)
  const definition = chosen(definitions, choice)
  const form = useJsonForm(inputSchemaOf(definition))

  const start = async () => {
    const input = form.read()
    if (!input || !definition) return
    setStarting(true)
    setError(null)
    try {
      const body = {
        project,
        definition_id: definition.id,
        version: definition.version,
        input: input.value,
        on_end: onEnd,
      }
      onStarted(await runsApi.start(body, { endpoint }))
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
      {definitions && (
        <div className="mt-4 space-y-4">
          <DefinitionPicker definitions={definitions} choice={choice} onChoice={setChoice} />
          {definition && <SchemaForm form={form} label="Input" />}
          <TellOnEnd endpoint={endpoint} project={project} value={onEnd} onChange={setOnEnd} />
        </div>
      )}
      {error && <Problem>{error}</Problem>}
      <div className="mt-5 flex items-center gap-2.5">
        <Action primary type="submit" disabled={!definition || starting}>
          Start
        </Action>
        <Action onClick={onClose}>Close</Action>
      </div>
    </form>
  )
}
