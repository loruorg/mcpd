/**
 * The scorers a project wrote: judge prompts, rubrics, and code scorers with
 * their settings fixed. Saving an edit stores the next version.
 */

import { useState } from 'react'
import type {
  CreateScorerDefinitionRequest,
  ScorerDefinition,
  ScorerDefinitionKind,
  ScorerInfo,
  ScorerScope,
} from '@/generated/types'
import { Empty, Failure, message, when } from '../screen-kit'
import { evaluations } from './api'
import { criteriaOf, rowsOf, RubricFields } from './fields'

export function ScorerDefinitions({
  endpoint,
  project,
  definitions,
  scorers,
  onChanged,
}: {
  endpoint: string
  project: string
  definitions: ScorerDefinition[] | null
  scorers: ScorerInfo[]
  onChanged: () => void
}) {
  const [editing, setEditing] = useState<ScorerDefinition | null>(null)
  const [formKey, setFormKey] = useState(0)

  return (
    <div className="space-y-4">
      {definitions && definitions.length === 0 ? (
        <Empty>
          No scorer defined in this project. Write a judge prompt or a rubric for your agent, or fix the settings of a
          code scorer, and name it in a rule or a scoring pass like any other scorer.
        </Empty>
      ) : (
        <div className="panel overflow-x-auto">
          <table className="w-full text-left text-[0.8125rem]">
            <thead className="legend text-ink-3">
              <tr>
                <th className="px-3 py-2">Scorer</th>
                <th className="px-3 py-2">Kind</th>
                <th className="px-3 py-2">Version</th>
                <th className="px-3 py-2">Better</th>
                <th className="px-3 py-2">Measures</th>
                <th className="px-3 py-2" />
              </tr>
            </thead>
            <tbody>
              {definitions?.map((d) => (
                <tr key={d.id} className="border-t border-scribe align-top">
                  <td className="data px-3 py-1.5">{d.id}</td>
                  <td className="px-3 py-1.5">{kindText(d)}</td>
                  <td className="data px-3 py-1.5" title={when(d.created_at)}>
                    v{d.version}
                  </td>
                  <td className="px-3 py-1.5">{d.direction === 'lower_is_better' ? 'lower' : 'higher'}</td>
                  <td className="max-w-[36rem] px-3 py-1.5 text-ink-2">{d.description}</td>
                  <td className="px-3 py-1.5">
                    <button
                      type="button"
                      className="link"
                      onClick={() => {
                        setEditing(d)
                        setFormKey((k) => k + 1)
                      }}
                    >
                      edit
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
      <DefinitionForm
        key={formKey}
        endpoint={endpoint}
        project={project}
        base={editing}
        scorers={scorers}
        onSaved={() => {
          setEditing(null)
          setFormKey((k) => k + 1)
          onChanged()
        }}
      />
    </div>
  )
}

function kindText(d: ScorerDefinition): string {
  if (d.kind === 'code') return `code, ${d.builtin ?? ''}`
  if (d.kind === 'rubric') return `rubric of ${d.rubric?.length ?? 0}`
  return d.scope === 'thread' ? 'judge prompt, whole conversation' : 'judge prompt'
}

function DefinitionForm({
  endpoint,
  project,
  base,
  scorers,
  onSaved,
}: {
  endpoint: string
  project: string
  base: ScorerDefinition | null
  scorers: ScorerInfo[]
  onSaved: () => void
}) {
  const codes = scorers.filter((s) => s.kind === 'code' && s.needs_config)
  const [id, setId] = useState(base?.id ?? '')
  const [kind, setKind] = useState<ScorerDefinitionKind>(base?.kind ?? 'judge')
  const [description, setDescription] = useState(base?.description ?? '')
  const [lower, setLower] = useState(base?.direction === 'lower_is_better')
  const [prompt, setPrompt] = useState(base?.prompt ?? '')
  const [scope, setScope] = useState<ScorerScope>(base?.scope ?? 'run')
  const [rubric, setRubric] = useState(() => rowsOf(base?.rubric ?? []))
  const [builtin, setBuiltin] = useState(base?.builtin ?? codes[0]?.id ?? '')
  const [config, setConfig] = useState(base?.config ? JSON.stringify(base.config, null, 2) : '{}')
  const [note, setNote] = useState('')
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const keys = codes.find((c) => c.id === builtin)?.config_keys ?? []

  const save = () => {
    setError(null)
    const body: CreateScorerDefinitionRequest = {
      id,
      kind,
      description,
      direction: lower ? 'lower_is_better' : 'higher_is_better',
      note: note || undefined,
    }
    if (kind === 'judge') {
      body.prompt = prompt
      body.scope = scope
    } else if (kind === 'rubric') {
      try {
        body.rubric = criteriaOf(rubric)
      } catch (e) {
        setError(message(e))
        return
      }
    } else {
      body.builtin = builtin
      try {
        body.config = JSON.parse(config)
      } catch {
        setError('The settings are not valid JSON. Write an object such as {"keywords": ["refund"]}.')
        return
      }
    }
    setBusy(true)
    evaluations
      .saveDefinition(project, body, { endpoint })
      .then(onSaved)
      .catch((e) => setError(message(e)))
      .finally(() => setBusy(false))
  }

  return (
    <div className="panel p-4">
      <p className="legend">{base ? `Next version of ${base.id}` : 'New scorer'}</p>
      <div className="mt-3 flex flex-wrap items-center gap-3">
        <label className="flex items-center gap-1.5 text-[0.8125rem]">
          Id
          <input
            className="field data w-44"
            value={id}
            disabled={!!base}
            onChange={(e) => setId(e.target.value)}
            placeholder="cites_policy"
          />
        </label>
        <label className="flex items-center gap-1.5 text-[0.8125rem]">
          Kind
          <select className="field" value={kind} disabled={!!base} onChange={(e) => setKind(e.target.value as ScorerDefinitionKind)}>
            <option value="judge">judge prompt</option>
            <option value="rubric">rubric</option>
            <option value="code">code scorer with settings</option>
          </select>
        </label>
        <label className="flex items-center gap-1.5 text-[0.8125rem]">
          <input type="checkbox" checked={lower} onChange={(e) => setLower(e.target.checked)} />
          lower is better
        </label>
        {kind === 'judge' && (
          <label className="flex items-center gap-1.5 text-[0.8125rem]">
            Reads
            <select className="field" value={scope} onChange={(e) => setScope(e.target.value as ScorerScope)}>
              <option value="run">one run</option>
              <option value="thread">the whole conversation</option>
            </select>
          </label>
        )}
      </div>
      <label className="mt-3 flex items-center gap-1.5 text-[0.8125rem]">
        Measures
        <input
          className="field w-full"
          value={description}
          onChange={(e) => setDescription(e.target.value)}
          placeholder="The answer cites the refund policy by section."
        />
      </label>
      {kind === 'rubric' && (
        <div className="mt-3">
          <RubricFields rows={rubric} onChange={setRubric} />
        </div>
      )}
      {kind === 'judge' && (
        <label className="mt-3 block text-[0.8125rem]">
          <span className="text-ink-3">The criterion the judge grades against, from 0 to 1</span>
          <textarea
            className="field mt-1 block min-h-28 w-full"
            value={prompt}
            onChange={(e) => setPrompt(e.target.value)}
            placeholder="The answer names the section of the refund policy it relies on."
          />
        </label>
      )}
      {kind === 'code' && (
        <div className="mt-3 grid gap-3 sm:grid-cols-[16rem_minmax(0,1fr)]">
          <label className="flex items-center gap-1.5 self-start text-[0.8125rem]">
            Scorer
            <select className="field" value={builtin} onChange={(e) => setBuiltin(e.target.value)}>
              {codes.map((c) => (
                <option key={c.id} value={c.id}>
                  {c.id}
                </option>
              ))}
            </select>
          </label>
          <label className="block text-[0.8125rem]">
            <span className="text-ink-3">Settings, as JSON. This scorer reads {keys.join(', ')}.</span>
            <textarea
              className="field data mt-1 block min-h-24 w-full"
              value={config}
              onChange={(e) => setConfig(e.target.value)}
              spellCheck={false}
            />
          </label>
        </div>
      )}
      <div className="mt-3 flex flex-wrap items-center gap-3">
        <label className="flex min-w-0 flex-1 items-center gap-1.5 text-[0.8125rem]">
          Note
          <input className="field w-full" value={note} onChange={(e) => setNote(e.target.value)} placeholder="What changed" />
        </label>
        <button
          type="button"
          disabled={busy || !id || !description}
          onClick={save}
          className="legend panel-raised px-3 py-2 text-ink transition-colors hover:bg-panel-3"
        >
          {busy ? 'Storing…' : base ? 'Store next version' : 'Store scorer'}
        </button>
      </div>
      {error && <Failure title="Not stored" error={error} />}
    </div>
  )
}
