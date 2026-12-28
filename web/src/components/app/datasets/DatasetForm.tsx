/** Create a dataset, or change the name, description and schemas of one. */

import { useState } from 'react'
import type { Dataset } from '@/generated/types'
import { datasets, readJson, written } from './api'
import { Action, Area, Field, useAction } from './form'

export function DatasetForm({
  endpoint,
  project,
  dataset,
  onSaved,
}: {
  endpoint: string
  project: string
  dataset?: Dataset
  onSaved: (d: Dataset) => void
}) {
  const [name, setName] = useState(dataset?.name ?? '')
  const [description, setDescription] = useState(dataset?.description ?? '')
  const [input, setInput] = useState(written(dataset?.input_schema))
  const [expected, setExpected] = useState(written(dataset?.expected_schema))
  const { busy, run, failure } = useAction()

  const save = () =>
    run(async () => {
      const inputSchema = readJson(input, 'The input schema')
      const expectedSchema = readJson(expected, 'The expected answer schema')
      // An empty object is how a stored schema is removed.
      const saved = dataset
        ? await datasets.update(
            dataset.dataset_id,
            { name, description, input_schema: inputSchema ?? {}, expected_schema: expectedSchema ?? {} },
            { endpoint },
          )
        : await datasets.create(
            project,
            {
              name,
              description: description || undefined,
              input_schema: inputSchema,
              expected_schema: expectedSchema,
            },
            { endpoint },
          )
      onSaved(saved)
    })

  return (
    <div className="panel p-4">
      <div className="grid gap-3 sm:grid-cols-2">
        <Field label="Name">
          <input
            className="field w-full"
            value={name}
            onChange={(e) => setName(e.target.value)}
            placeholder="Refund questions"
          />
        </Field>
        <Field label="What it is for">
          <input className="field w-full" value={description} onChange={(e) => setDescription(e.target.value)} />
        </Field>
        <Area
          label="Input schema"
          hint="Optional JSON Schema. A case whose input does not satisfy it is refused."
          value={input}
          onChange={setInput}
          placeholder={'{"type": "object", "required": ["question"]}'}
        />
        <Area
          label="Expected answer schema"
          hint="Optional. A case with no expected answer is not checked."
          value={expected}
          onChange={setExpected}
          placeholder={'{"type": "string"}'}
        />
      </div>
      <div className="mt-3">
        <Action disabled={busy || !name.trim()} onClick={save}>
          {busy ? 'Saving…' : dataset ? 'Save dataset' : 'Create dataset'}
        </Action>
      </div>
      {failure}
    </div>
  )
}
