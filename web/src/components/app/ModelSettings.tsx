/** The model a project's judged scorers and playground call, and the form that sets it. */

import { useCallback, useEffect, useState } from 'react'
import { request } from '@/lib/api'
import type { ClientOptions } from '@/lib/api'
import type { DeleteResult, ModelSettings, ModelTest, PutModelSettingsRequest } from '@/generated/types'
import { Action, Field, Remove, useAction } from './datasets/form'
import { Failure, message } from './screen-kit'

const at = (project: string, path = '') => `/v1/api/model-settings${path}?${new URLSearchParams({ project })}`

export const modelSettings = {
  get: (project: string, o?: ClientOptions) => request<ModelSettings>(at(project), o),
  put: (project: string, body: PutModelSettingsRequest, o?: ClientOptions) =>
    request<ModelSettings>(at(project), o, body, 'PUT'),
  remove: (project: string, o?: ClientOptions) => request<DeleteResult>(at(project), o, undefined, 'DELETE'),
  test: (project: string, o?: ClientOptions) => request<ModelTest>(at(project, '/test'), o, {}),
}

/** Whose model it is, in one sentence. */
function current(s: ModelSettings): string {
  if (s.source === 'none') return 'No model is set, so judged scorers cannot run in this project.'
  if (s.source === 'daemon') return `This project uses the daemon’s model, ${s.model} at ${s.base_url}.`
  return `This project uses ${s.model} at ${s.base_url}${s.has_api_key ? '' : ', with no API key'}.`
}

export function ModelSettingsPanel({
  endpoint,
  project,
  onChanged,
}: {
  endpoint: string
  project: string
  onChanged: () => void
}) {
  const [settings, setSettings] = useState<ModelSettings | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [editing, setEditing] = useState(false)
  const [tested, setTested] = useState<ModelTest | null>(null)
  const { busy, run, failure } = useAction()

  const load = useCallback(
    (signal?: AbortSignal) =>
      modelSettings
        .get(project, { endpoint, signal })
        .then(setSettings)
        .catch((e) => {
          if ((e as Error).name !== 'AbortError') setError(message(e))
        }),
    [endpoint, project],
  )
  useEffect(() => {
    const ac = new AbortController()
    setSettings(null)
    setEditing(false)
    setTested(null)
    setError(null)
    void load(ac.signal)
    return () => ac.abort()
  }, [load])

  if (error) return <Failure title="Query failed" error={error} />
  if (!settings) return null
  const changed = () => {
    setEditing(false)
    setTested(null)
    void load()
    onChanged()
  }

  return (
    <div className="space-y-4 text-[0.875rem]">
      <p className="max-w-[70ch] text-ink-2">{current(settings)}</p>
      {editing ? (
        <SettingsForm
          endpoint={endpoint}
          project={project}
          base={settings}
          onSaved={changed}
          onCancel={() => setEditing(false)}
        />
      ) : (
        <div className="flex flex-wrap items-center gap-4 text-[0.8125rem]">
          <Action onClick={() => setEditing(true)}>
            {settings.source === 'project' ? 'Change it' : 'Use a model of your own'}
          </Action>
          {settings.source !== 'none' && (
            <Action
              disabled={busy}
              onClick={() =>
                run(async () => {
                  setTested(null)
                  setTested(await modelSettings.test(project, { endpoint }))
                })
              }
            >
              {busy ? 'Asking…' : 'Test it'}
            </Action>
          )}
          {settings.source === 'project' && (
            <Remove
              label="remove"
              confirm="Remove this model and its key?"
              onConfirm={() =>
                run(async () => {
                  await modelSettings.remove(project, { endpoint })
                  changed()
                })
              }
            />
          )}
        </div>
      )}
      {tested && (
        <p className={tested.ok ? 'text-ink-2' : 'text-oxide'}>
          {tested.ok ? `It answered in ${tested.latency_ms} ms.` : `No answer: ${tested.detail}`}
        </p>
      )}
      {failure}
    </div>
  )
}

function SettingsForm({
  endpoint,
  project,
  base,
  onSaved,
  onCancel,
}: {
  endpoint: string
  project: string
  base: ModelSettings
  onSaved: () => void
  onCancel: () => void
}) {
  const own = base.source === 'project'
  const [url, setUrl] = useState(own ? (base.base_url ?? '') : '')
  const [model, setModel] = useState(own ? (base.model ?? '') : '')
  const [key, setKey] = useState('')
  const [timeout, setTimeoutSeconds] = useState(String((own && base.timeout_seconds) || 30))
  const { busy, run, failure } = useAction()
  return (
    <form
      className="panel space-y-4 p-4"
      autoComplete="off"
      onSubmit={(e) => {
        e.preventDefault()
        run(async () => {
          const body: PutModelSettingsRequest = {
            base_url: url.trim(),
            model: model.trim(),
            api_key: key.trim() || undefined,
            timeout_seconds: Number(timeout),
            version: base.version ?? undefined,
          }
          await modelSettings.put(project, body, { endpoint })
          onSaved()
        })
      }}
    >
      <div className="grid gap-4 sm:grid-cols-2">
        <Field label="Base URL" hint="Of an OpenAI-shaped API. mcpd adds /chat/completions.">
          <input
            className="field data w-full"
            type="url"
            value={url}
            onChange={(e) => setUrl(e.target.value)}
            placeholder="https://api.openai.com/v1"
            required
          />
        </Field>
        <Field label="Model" hint="Each score names it. Scores from two models do not compare.">
          <input
            className="field data w-full"
            value={model}
            onChange={(e) => setModel(e.target.value)}
            placeholder="gpt-4o-mini"
            required
          />
        </Field>
        <Field
          label="API key"
          hint={
            own && base.has_api_key
              ? 'Leave it empty to keep the stored one. A new host needs it again.'
              : 'Encrypted when it is stored, and never shown again.'
          }
        >
          <input
            className="field data w-full"
            type="password"
            autoComplete="new-password"
            value={key}
            onChange={(e) => setKey(e.target.value)}
          />
        </Field>
        <Field label="Longest call" hint="In seconds, 1 to 300.">
          <input
            className="field data w-full"
            inputMode="numeric"
            value={timeout}
            onChange={(e) => setTimeoutSeconds(e.target.value)}
          />
        </Field>
      </div>
      <p className="max-w-[70ch] text-[0.8125rem] text-ink-3">
        The runs you grade are sent to this address. The calls are billed by whoever runs it, not by mcpd.
      </p>
      <div className="flex flex-wrap items-center gap-3">
        <button type="submit" className="legend panel-raised px-3 py-2 text-ink hover:bg-panel-3" disabled={busy}>
          {busy ? 'Saving…' : 'Save'}
        </button>
        <Action onClick={onCancel}>Cancel</Action>
      </div>
      {failure}
    </form>
  )
}
