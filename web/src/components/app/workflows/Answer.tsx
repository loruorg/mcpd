/**
 * The answer to one open wait.
 *
 * A wait whose schema has a boolean `approved`, or that has no schema, is an
 * approval: two buttons send `{ "approved": true }` and `{ "approved": false }`
 * with whatever else the schema asks for. Any other schema is a form with one
 * button.
 */

import { useMemo, useState } from 'react'
import type { RunWait } from '@/generated/types'
import { fieldsOf } from '@/lib/schema-form'
import { message } from '../screen-kit'
import { runsApi } from './calls'
import { Action, Problem } from './parts'
import { SchemaForm, useJsonForm } from './SchemaForm'

/** The property the two buttons set. */
const APPROVED = 'approved'

export function Answer({ wait, endpoint, onAnswered }: { wait: RunWait; endpoint: string; onAnswered: () => void }) {
  const schema = wait.payload_schema
  const asksApproval = useMemo(
    () => schema == null || (fieldsOf(schema)?.some((f) => f.name === APPROVED && f.kind === 'boolean') ?? false),
    [schema],
  )
  const [asJson, setAsJson] = useState(false)
  const form = useJsonForm(asJson ? undefined : schema, {
    omit: asksApproval && !asJson ? APPROVED : undefined,
  })
  const [sending, setSending] = useState(false)
  const [error, setError] = useState<string | null>(null)
  // One id for this answer, so two clicks are one event. A refused payload
  // does not spend it, so a corrected one goes out under the same id.
  const [eventId] = useState(() => crypto.randomUUID())

  const buttons = asksApproval && !asJson
  // With no schema there is nothing to fill in beside the two buttons.
  const hasForm = asJson || schema != null

  const send = async (approved?: boolean) => {
    let payload: unknown = {}
    if (hasForm) {
      const read = form.read()
      if (!read) return
      payload = read.value
    }
    if (approved !== undefined) payload = { ...(payload as object), [APPROVED]: approved }
    setSending(true)
    setError(null)
    try {
      await runsApi.signal(
        wait.run_id,
        { event: wait.event, step_key: wait.step_key, payload, event_id: eventId },
        { endpoint },
      )
      onAnswered()
    } catch (e) {
      setError(message(e))
    } finally {
      setSending(false)
    }
  }

  return (
    <form
      onSubmit={(e) => {
        e.preventDefault()
        if (!buttons) void send()
      }}
    >
      {hasForm && <SchemaForm form={form} label="Payload" />}
      <div className={`flex flex-wrap items-center gap-2.5 ${hasForm && (form.fields?.length ?? 1) > 0 ? 'mt-4' : ''}`}>
        {buttons ? (
          <>
            <Action primary disabled={sending} onClick={() => void send(true)}>
              Approve
            </Action>
            <Action disabled={sending} onClick={() => void send(false)}>
              Reject
            </Action>
          </>
        ) : (
          <Action primary type="submit" disabled={sending}>
            Send the answer
          </Action>
        )}
        {schema == null && (
          <button
            type="button"
            onClick={() => setAsJson((v) => !v)}
            className="ml-1 text-[0.8125rem] text-ink-2 hover:text-ink"
          >
            {asJson ? 'Approve or reject instead' : 'Send a JSON payload instead'}
          </button>
        )}
      </div>
      {error && <Problem>{error}</Problem>}
    </form>
  )
}
