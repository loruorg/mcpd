/** Add a case to a dataset, or edit one. */

import { useState } from 'react'
import type { DatasetItem } from '@/generated/types'
import { datasets, read, readJson, written } from './api'
import { Action, Area, Field, useAction } from './form'

export function CaseForm({
  endpoint,
  datasetId,
  item,
  onSaved,
}: {
  endpoint: string
  datasetId: string
  item?: DatasetItem
  onSaved: () => void
}) {
  const [input, setInput] = useState(written(item?.input))
  const [expected, setExpected] = useState(written(item?.expected))
  const [metadata, setMetadata] = useState(written(item?.metadata))
  const [turns, setTurns] = useState(written(item?.turns))
  const [mocks, setMocks] = useState(written(item?.tool_mocks))
  const [scorers, setScorers] = useState((item?.scorers ?? []).join(', '))
  const { busy, run, failure } = useAction()

  const save = () =>
    run(async () => {
      const names = scorers.split(',').map((s) => s.trim()).filter(Boolean)
      // `null` removes a field the case had, which is what emptying it means.
      const fields = {
        input: read(input) ?? null,
        expected: read(expected) ?? null,
        metadata: readJson(metadata, 'Metadata') ?? null,
        turns: readJson(turns, 'Turns') ?? null,
        tool_mocks: readJson(mocks, 'Tool mocks') ?? null,
        scorers: names.length ? names : null,
      }
      if (item) await datasets.updateItem(datasetId, item.item_id, fields, { endpoint })
      else {
        await datasets.addItem(datasetId, fields as Partial<DatasetItem>, { endpoint })
        for (const clear of [setInput, setExpected, setMetadata, setTurns, setMocks, setScorers]) clear('')
      }
      onSaved()
    })

  const more = Boolean(item?.turns || item?.tool_mocks || item?.scorers || item?.metadata)
  return (
    <div className="panel p-4">
      <div className="grid gap-3 sm:grid-cols-2">
        <Area label="Input" hint="Text, or JSON." value={input} onChange={setInput} tall />
        <Area
          label="Expected answer"
          hint="Text, or JSON. Leave it empty for an open-ended case."
          value={expected}
          onChange={setExpected}
          tall
        />
      </div>
      <details className="mt-3" open={more}>
        <summary className="cursor-pointer text-[0.8125rem] text-ink-2">
          Turns, tool mocks, scorers and metadata
        </summary>
        <div className="mt-3 grid gap-3 sm:grid-cols-2">
          <Area
            label="Turns"
            hint="A list, for a case with more than one turn. The input above is then not sent."
            value={turns}
            onChange={setTurns}
            placeholder={'[{"input": "Where is my order?", "expected": "Leeds"}]'}
          />
          <Area
            label="Tool mocks"
            hint="A list. A runner answers tools from these and refuses any other."
            value={mocks}
            onChange={setMocks}
            placeholder={'[{"tool": "find_order", "output": {"city": "Leeds"}}]'}
          />
          <Field label="Scorers for this case" hint="Run as well as the experiment's own. Separate ids with commas.">
            <input
              className="field data w-full"
              value={scorers}
              onChange={(e) => setScorers(e.target.value)}
              placeholder="answer_correctness"
            />
          </Field>
          <Area label="Metadata" value={metadata} onChange={setMetadata} placeholder={'{"level": "hard"}'} />
        </div>
      </details>
      <div className="mt-3">
        <Action disabled={busy || !(input.trim() || turns.trim())} onClick={save}>
          {busy ? 'Saving…' : item ? 'Save case' : 'Add case'}
        </Action>
      </div>
      {failure}
    </div>
  )
}
