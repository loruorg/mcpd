/** Run a dataset through a workflow definition: one durable run per case. */

import { useEffect, useState } from 'react'
import type { Dataset, DatasetVersion, Definition, Experiment, ScorerConfig, ScorerInfo } from '@/generated/types'
import { Empty, more } from '../screen-kit'
import { datasets as datasetsApi, readJson } from './api'
import { experiments } from './experiments-api'
import { Action, Area, Field, useAction } from './form'
import { marksOf, PassMarkFields } from './PassMarkFields'
import type { MarkRow } from './PassMarkFields'

export function StartExperiment({
  endpoint,
  project,
  datasets,
  onStarted,
}: {
  endpoint: string
  project: string
  datasets: Dataset[]
  onStarted: (e: Experiment) => void
}) {
  const [definitions, setDefinitions] = useState<Definition[] | null>(null)
  const [scorers, setScorers] = useState<ScorerInfo[]>([])
  const [versions, setVersions] = useState<DatasetVersion[]>([])
  const [dataset, setDataset] = useState(datasets[0]?.dataset_id ?? '')
  const [version, setVersion] = useState('')
  const [definition, setDefinition] = useState('')
  const [name, setName] = useState('')
  const [chosen, setChosen] = useState<string[]>([])
  const [config, setConfig] = useState('')
  const [concurrency, setConcurrency] = useState('4')
  const [marks, setMarks] = useState<MarkRow[]>([])
  const { busy, run, failure } = useAction()

  useEffect(
    () =>
      run(async () => {
        const [found, catalogue] = await Promise.all([
          experiments.definitions(project, { endpoint }),
          more.scorers({ endpoint }, project),
        ])
        setDefinitions(found)
        setScorers(catalogue.filter((s) => s.available))
        setDefinition((d) => d || (found[0]?.id ?? ''))
      }),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [project, endpoint],
  )
  useEffect(() => {
    setVersion('')
    if (dataset) run(async () => setVersions(await datasetsApi.versions(dataset, { endpoint })))
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [dataset, endpoint])

  if (definitions?.length === 0) {
    return (
      <Empty>
        No workflow definition in this project. Store one from a worker, or run the dataset through your own code with
        an SDK&rsquo;s experiment runner.
      </Empty>
    )
  }

  const start = () =>
    run(async () => {
      const started = await experiments.run(
        {
          project,
          name: name.trim() || undefined,
          dataset_id: dataset,
          dataset_version: version ? Number(version) : undefined,
          definition_id: definition,
          scorers: chosen,
          config: readJson(config, 'Scorer settings') as ScorerConfig | undefined,
          concurrency: Number(concurrency) || undefined,
          pass_marks: marksOf(marks),
        },
        { endpoint },
      )
      onStarted(started)
    })
  const ids = [...new Set(definitions?.map((d) => d.id))]

  return (
    <div className="panel p-4">
      <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
        <Field label="Dataset">
          <select className="field w-full" value={dataset} onChange={(e) => setDataset(e.target.value)}>
            {datasets.map((d) => (
              <option key={d.dataset_id} value={d.dataset_id}>
                {d.name}, {d.item_count} cases
              </option>
            ))}
          </select>
        </Field>
        <Field label="Cases">
          <select className="field w-full" value={version} onChange={(e) => setVersion(e.target.value)}>
            <option value="">as they are now</option>
            {versions.map((v) => (
              <option key={v.version} value={v.version}>
                version {v.version}, {v.item_count} cases
              </option>
            ))}
          </select>
        </Field>
        <Field label="Workflow definition" hint="Your workers serve one run per case.">
          <select className="field data w-full" value={definition} onChange={(e) => setDefinition(e.target.value)}>
            {ids.map((id) => (
              <option key={id} value={id}>
                {id}
              </option>
            ))}
          </select>
        </Field>
        <Field label="Name">
          <input className="field w-full" value={name} onChange={(e) => setName(e.target.value)} placeholder="Optional" />
        </Field>
        <Field label="Cases at once">
          <input
            className="field data w-20"
            inputMode="numeric"
            value={concurrency}
            onChange={(e) => setConcurrency(e.target.value)}
          />
        </Field>
      </div>
      <fieldset className="mt-4 text-[0.8125rem]">
        <legend className="text-ink-2">Scorers. With none chosen, the code scorers that need no settings run.</legend>
        <div className="mt-2 grid gap-x-4 gap-y-1 sm:grid-cols-2 lg:grid-cols-4">
          {scorers.map((s) => (
            <label key={s.id} className="flex items-center gap-2" title={s.description}>
              <input
                type="checkbox"
                checked={chosen.includes(s.id)}
                onChange={(e) => setChosen((c) => (e.target.checked ? [...c, s.id] : c.filter((x) => x !== s.id)))}
              />
              <span className="data truncate">{s.id}</span>
            </label>
          ))}
        </div>
      </fieldset>
      <div className="mt-4 grid gap-4 sm:grid-cols-2">
        <Area
          label="Scorer settings"
          hint="Optional JSON. Each case's expected answer is filled in."
          value={config}
          onChange={setConfig}
          placeholder={'{"max_ms": 4000}'}
        />
        <div className="text-[0.8125rem] text-ink-2">
          Pass marks
          <div className="mt-1 text-ink">
            <PassMarkFields rows={marks} onChange={setMarks} scorers={scorers.map((s) => s.id)} />
          </div>
        </div>
      </div>
      <div className="mt-4">
        <Action disabled={busy || !dataset || !definition} onClick={start}>
          {busy ? 'Starting…' : 'Start experiment'}
        </Action>
      </div>
      {failure}
    </div>
  )
}
