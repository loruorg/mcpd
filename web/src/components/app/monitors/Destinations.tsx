/** Where a project's alerts go: the list, the form, a test, and the choice a monitor makes. */

import { useState } from 'react'
import type { Delivery, Destination, DestinationChannel, PutDestinationRequest } from '@/generated/types'
import { Action, Area, Field, Remove, useAction } from '../datasets/form'
import { Empty } from '../screen-kit'
import { alerts } from './api'
import { DESTINATION } from './describe'

/** What a reader sees of a destination: never its secret, so never the whole URL. */
function detail(d: Destination): string {
  if (d.channel === 'email') return d.to.join(', ')
  if (d.channel === 'webhook') return `${d.host ?? ''}${d.signed ? ', signed' : ', not signed'}`
  return ''
}

export default function Destinations({
  endpoint,
  project,
  destinations,
  onChanged,
}: {
  endpoint: string
  project: string
  destinations: Destination[]
  onChanged: () => void
}) {
  const [editing, setEditing] = useState<Destination | 'new' | null>(null)
  const [tested, setTested] = useState<{ id: string; sent: Delivery[] } | null>(null)
  const { busy, run, failure } = useAction()

  return (
    <div className="space-y-4">
      {destinations.length === 0 ? (
        <Empty>No destination yet. Add a webhook, Slack, PagerDuty or email to hear about alerts.</Empty>
      ) : (
        <div className="panel overflow-x-auto">
          <table className="w-full text-left text-[0.8125rem]">
            <thead className="legend text-ink-3">
              <tr>
                <th className="px-3 py-2">Destination</th>
                <th className="px-3 py-2">Type</th>
                <th className="px-3 py-2">Sends to</th>
                <th className="px-3 py-2" />
              </tr>
            </thead>
            <tbody>
              {destinations.map((d) => (
                <tr key={d.id} className="border-t border-scribe align-top">
                  <td className="px-3 py-1.5">{d.name}</td>
                  <td className="px-3 py-1.5">{DESTINATION[d.channel]}</td>
                  <td className="px-3 py-1.5 text-ink-2">{detail(d)}</td>
                  <td className="px-3 py-1.5">
                    <div className="flex flex-wrap justify-end gap-x-4">
                      <button
                        type="button"
                        className="link"
                        disabled={busy}
                        onClick={() =>
                          run(async () => {
                            setTested(null)
                            const sent = await alerts.testDestination(project, d.id, { endpoint })
                            setTested({ id: d.id, sent })
                          })
                        }
                      >
                        send a test
                      </button>
                      <button type="button" className="link" onClick={() => setEditing(d)}>
                        edit
                      </button>
                      <Remove
                        label="delete"
                        confirm={`Delete ${d.name}?`}
                        onConfirm={() =>
                          run(async () => {
                            await alerts.deleteDestination(project, d.id, { endpoint })
                            onChanged()
                          })
                        }
                      />
                    </div>
                    {tested?.id === d.id &&
                      tested.sent.map((s) => (
                        <p key={s.id} className={`mt-1 text-right ${s.state === 'delivered' ? 'text-ink-2' : 'text-oxide'}`}>
                          {s.state === 'delivered' ? 'The test was delivered.' : `The test failed: ${s.last_error ?? ''}`}
                        </p>
                      ))}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
      {failure}
      {editing ? (
        <DestinationForm
          key={editing === 'new' ? 'new' : editing.id}
          endpoint={endpoint}
          project={project}
          base={editing === 'new' ? null : editing}
          onSaved={() => {
            setEditing(null)
            onChanged()
          }}
          onCancel={() => setEditing(null)}
        />
      ) : (
        <Action onClick={() => setEditing('new')}>Add a destination</Action>
      )}
    </div>
  )
}

function DestinationForm({
  endpoint,
  project,
  base,
  onSaved,
  onCancel,
}: {
  endpoint: string
  project: string
  base: Destination | null
  onSaved: () => void
  onCancel: () => void
}) {
  const [channel, setChannel] = useState<DestinationChannel>(base?.channel ?? 'webhook')
  const [name, setName] = useState(base?.name ?? '')
  const [url, setUrl] = useState('')
  const [secret, setSecret] = useState('')
  const [unsign, setUnsign] = useState(false)
  const [routingKey, setRoutingKey] = useState('')
  const [to, setTo] = useState(base?.to.join('\n') ?? '')
  const { busy, run, failure } = useAction()
  const kept = base ? 'Leave it empty to keep the stored one.' : undefined

  const save = () =>
    run(async () => {
      const body: PutDestinationRequest = { name, channel, version: base?.version }
      if (channel === 'webhook' || channel === 'slack') body.url = url.trim() || undefined
      if (channel === 'webhook') body.secret = unsign ? '' : secret.trim() || undefined
      if (channel === 'pagerduty') body.routing_key = routingKey.trim() || undefined
      if (channel === 'email') body.to = to.split(/[\s,]+/).filter(Boolean)
      if (base) await alerts.updateDestination(project, base.id, body, { endpoint })
      else await alerts.createDestination(project, body, { endpoint })
      onSaved()
    })
  const generate = () =>
    setSecret([...crypto.getRandomValues(new Uint8Array(24))].map((b) => b.toString(16).padStart(2, '0')).join(''))

  return (
    <form
      className="panel space-y-4 p-4"
      autoComplete="off"
      onSubmit={(e) => {
        e.preventDefault()
        save()
      }}
    >
      <div className="grid gap-4 sm:grid-cols-2">
        <Field label="Name">
          <input className="field w-full" value={name} onChange={(e) => setName(e.target.value)} placeholder="On call" required />
        </Field>
        <Field label="Type">
          <select
            className="field w-full"
            value={channel}
            disabled={!!base}
            onChange={(e) => setChannel(e.target.value as DestinationChannel)}
          >
            {Object.entries(DESTINATION).map(([id, label]) => (
              <option key={id} value={id}>
                {label}
              </option>
            ))}
          </select>
        </Field>
      </div>
      {(channel === 'webhook' || channel === 'slack') && (
        <Field label={channel === 'slack' ? 'Incoming webhook URL' : 'URL'} hint={kept}>
          <input
            className="field data w-full"
            type="url"
            value={url}
            onChange={(e) => setUrl(e.target.value)}
            placeholder={channel === 'slack' ? 'https://hooks.slack.com/services/…' : 'https://example.com/alerts'}
            required={!base}
          />
        </Field>
      )}
      {channel === 'webhook' && (
        <div className="space-y-2">
          <Field
            label="Signing secret"
            hint={base?.signed ? kept : 'Optional. Your receiver checks the mcpd-signature header with it.'}
          >
            <input
              className="field data w-full"
              value={secret}
              disabled={unsign}
              onChange={(e) => setSecret(e.target.value)}
              minLength={16}
            />
          </Field>
          <div className="flex flex-wrap items-center gap-4 text-[0.8125rem]">
            <button type="button" className="link" onClick={generate} disabled={unsign}>
              generate one
            </button>
            {secret && <span className="text-ink-3">Copy it to your receiver now. It is not shown again.</span>}
            {base?.signed && (
              <label className="flex items-center gap-2">
                <input type="checkbox" checked={unsign} onChange={(e) => setUnsign(e.target.checked)} />
                Stop signing
              </label>
            )}
          </div>
        </div>
      )}
      {channel === 'pagerduty' && (
        <Field label="Routing key" hint={kept ?? 'From an Events API v2 integration on your service.'}>
          <input
            className="field data w-full"
            value={routingKey}
            onChange={(e) => setRoutingKey(e.target.value)}
            required={!base}
          />
        </Field>
      )}
      {channel === 'email' && (
        <Area
          label="Recipients"
          hint="One address on each line. On a daemon with accounts, only members who can read this project."
          value={to}
          onChange={setTo}
          placeholder="ana@example.com"
        />
      )}
      <div className="flex flex-wrap items-center gap-3">
        <button type="submit" className="legend panel-raised px-3 py-2 text-ink hover:bg-panel-3" disabled={busy}>
          {base ? 'Save changes' : 'Add destination'}
        </button>
        <Action onClick={onCancel}>Cancel</Action>
      </div>
      {failure}
    </form>
  )
}

/** The destinations a monitor or an objective notifies. */
export function DestinationChoice({
  destinations,
  chosen,
  onChange,
}: {
  destinations: Destination[]
  chosen: string[]
  onChange: (ids: string[]) => void
}) {
  if (destinations.length === 0) {
    return (
      <p className="text-[0.8125rem] text-ink-3">
        There is no destination yet, so an alert only shows here. Add one below to be told.
      </p>
    )
  }
  return (
    <fieldset className="text-[0.8125rem]">
      <legend className="text-ink-2">Tell</legend>
      <div className="mt-2 flex flex-wrap gap-x-5 gap-y-2">
        {destinations.map((d) => (
          <label key={d.id} className="flex items-center gap-2">
            <input
              type="checkbox"
              checked={chosen.includes(d.id)}
              onChange={(e) => onChange(e.target.checked ? [...chosen, d.id] : chosen.filter((c) => c !== d.id))}
            />
            {d.name}
          </label>
        ))}
      </div>
    </fieldset>
  )
}
