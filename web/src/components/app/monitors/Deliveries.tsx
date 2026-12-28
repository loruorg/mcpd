/** What the project sent, and a way to send again what was given up. */

import type { Delivery, Destination } from '@/generated/types'
import { useAction } from '../datasets/form'
import { Empty, when } from '../screen-kit'
import { alerts } from './api'

function state(d: Delivery): string {
  if (d.state === 'delivered') return 'delivered'
  if (d.state === 'dead') return `given up after ${d.attempts} ${d.attempts === 1 ? 'attempt' : 'attempts'}`
  return d.attempts === 0 ? 'waiting' : `next attempt ${when(d.next_attempt_at)}`
}

export default function Deliveries({
  endpoint,
  project,
  deliveries,
  destinations,
  onChanged,
}: {
  endpoint: string
  project: string
  deliveries: Delivery[]
  destinations: Destination[]
  onChanged: () => void
}) {
  const { busy, run, failure } = useAction()
  const name = (id: string | null | undefined) =>
    id ? (destinations.find((d) => d.id === id)?.name ?? 'a deleted destination') : 'a webhook'
  if (deliveries.length === 0) return <Empty>Nothing was sent in the last 14 days.</Empty>
  return (
    <div className="space-y-3">
      <div className="panel max-h-96 overflow-auto">
        <table className="w-full text-left text-[0.8125rem]">
          <thead className="legend text-ink-3">
            <tr>
              <th className="px-3 py-2">When</th>
              <th className="px-3 py-2">Said</th>
              <th className="px-3 py-2">To</th>
              <th className="px-3 py-2">State</th>
              <th className="px-3 py-2" />
            </tr>
          </thead>
          <tbody>
            {deliveries.map((d) => (
              <tr key={d.id} className="border-t border-scribe align-top">
                <td className="data px-3 py-1.5 whitespace-nowrap text-ink-2">{when(d.created_at)}</td>
                <td className="px-3 py-1.5">{d.summary}</td>
                <td className="px-3 py-1.5 text-ink-2">{name(d.destination_id)}</td>
                <td className={`px-3 py-1.5 ${d.state === 'dead' ? 'text-oxide' : 'text-ink-2'}`}>
                  {state(d)}
                  {d.last_error && <span className="block text-ink-3">{d.last_error}</span>}
                </td>
                <td className="px-3 py-1.5 text-right">
                  {d.state === 'dead' && (
                    <button
                      type="button"
                      className="link"
                      disabled={busy}
                      onClick={() =>
                        run(async () => {
                          await alerts.retry(project, d.id, { endpoint })
                          onChanged()
                        })
                      }
                    >
                      send again
                    </button>
                  )}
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
