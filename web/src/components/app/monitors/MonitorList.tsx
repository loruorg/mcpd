/** Every monitor of the project, where it stands, and its groups. */

import { useState } from 'react'
import type { MonitorReading, MonitorState } from '@/generated/types'
import { Remove, useAction } from '../datasets/form'
import { when } from '../screen-kit'
import { alerts } from './api'
import { CONDITION, sentence, TONE } from './describe'

/** Groups listed before the reader asks for the rest. */
const GROUPS_SHOWN = 5

const reading = (r: MonitorReading | null | undefined) => (r ? r.detail : 'Not evaluated yet.')

export default function MonitorList({
  endpoint,
  project,
  monitors,
  onEdit,
  onChanged,
}: {
  endpoint: string
  project: string
  monitors: MonitorState[]
  onEdit: (m: MonitorState) => void
  onChanged: () => void
}) {
  const { busy, run, failure } = useAction()
  const act = (what: () => Promise<unknown>) =>
    run(async () => {
      await what()
      onChanged()
    })
  return (
    <div className="space-y-3">
      <div className="panel overflow-x-auto">
        <table className="w-full text-left text-[0.8125rem]">
          <thead className="legend text-ink-3">
            <tr>
              <th className="px-3 py-2">Monitor</th>
              <th className="px-3 py-2">State</th>
              <th className="px-3 py-2">Last reading</th>
              <th className="px-3 py-2" />
            </tr>
          </thead>
          <tbody>
            {monitors.map((m) => (
              <tr key={m.monitor.id} className="border-t border-scribe align-top">
                <td className="px-3 py-2">
                  {m.monitor.name}
                  <span className="block text-ink-3">{sentence(m.monitor)}</span>
                </td>
                <td className={`px-3 py-2 whitespace-nowrap ${m.monitor.enabled ? TONE[m.condition] : 'text-ink-3'}`}>
                  {m.monitor.enabled ? CONDITION[m.condition] : 'off'}
                  {m.tripped_at && <span className="block text-ink-3">since {when(m.tripped_at)}</span>}
                </td>
                <td className="px-3 py-2 text-ink-2">
                  {m.monitor.group_by ? (
                    <Groups
                      state={m}
                      busy={busy}
                      onAck={(g) => act(() => alerts.ackMonitor(project, m.monitor.id, g, { endpoint }))}
                    />
                  ) : (
                    reading(m.last)
                  )}
                </td>
                <td className="px-3 py-2">
                  <div className="flex flex-wrap justify-end gap-x-4">
                    {m.condition === 'tripped' && (
                      <button
                        type="button"
                        className="link"
                        disabled={busy}
                        onClick={() => act(() => alerts.ackMonitor(project, m.monitor.id, undefined, { endpoint }))}
                      >
                        {m.monitor.group_by ? 'acknowledge all' : 'acknowledge'}
                      </button>
                    )}
                    {m.monitor.source === 'stored' ? (
                      <>
                        <button type="button" className="link" onClick={() => onEdit(m)}>
                          edit
                        </button>
                        <Remove
                          label="delete"
                          confirm={`Delete ${m.monitor.name}?`}
                          onConfirm={() => act(() => alerts.deleteMonitor(project, m.monitor.id, { endpoint }))}
                        />
                      </>
                    ) : (
                      <span className="text-ink-3">set in the config file</span>
                    )}
                  </div>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {failure}
    </div>
  )
}

function Groups({ state, busy, onAck }: { state: MonitorState; busy: boolean; onAck: (group: string) => void }) {
  const [all, setAll] = useState(false)
  if (state.groups.length === 0) return <>Nothing to judge yet.</>
  const shown = all ? state.groups : state.groups.slice(0, GROUPS_SHOWN)
  return (
    <ul className="space-y-1">
      {shown.map((g) => (
        <li key={g.key}>
          <span className={TONE[g.condition]}>
            <span className="data">{g.key}</span> {CONDITION[g.condition]}
          </span>
          {g.condition === 'tripped' && (
            <>
              : {reading(g.last)}{' '}
              <button type="button" className="link" disabled={busy} onClick={() => onAck(g.key)}>
                acknowledge
              </button>
            </>
          )}
        </li>
      ))}
      {state.groups.length > GROUPS_SHOWN && (
        <li>
          <button type="button" className="link" onClick={() => setAll(!all)}>
            {all ? 'fewer' : `${state.groups.length - GROUPS_SHOWN} more`}
          </button>
        </li>
      )}
    </ul>
  )
}
