/** Which saved destination hears that a run ended, and for which endings. */

import { useEffect, useState } from 'react'
import type { Destination, OnEnd, OnEndTarget } from '@/generated/types'
import { destinationsApi } from './calls'
import { Labelled } from './SchemaForm'

const FAILURES: OnEnd['statuses'] = ['failed', 'timed_out']

/** The request that keeps what a stored schedule says. */
export const kept = (t: OnEndTarget | undefined): OnEnd | undefined =>
  t?.destination_id ? { destination_id: t.destination_id, statuses: t.statuses.length ? t.statuses : undefined } : undefined

export function TellOnEnd({
  endpoint,
  project,
  value,
  onChange,
}: {
  endpoint: string
  project: string
  value: OnEnd | undefined
  onChange: (v: OnEnd | undefined) => void
}) {
  const [destinations, setDestinations] = useState<Destination[]>([])
  useEffect(() => {
    const ac = new AbortController()
    destinationsApi
      .list(project, { endpoint, signal: ac.signal })
      .then(setDestinations)
      // Without the list there is nobody to choose, which is what is shown.
      .catch(() => {})
    return () => ac.abort()
  }, [project, endpoint])
  if (destinations.length === 0 && !value) return null

  return (
    <div className="grid gap-3 sm:grid-cols-2">
      <Labelled label="When it ends, tell">
        {(id) => (
          <select
            id={id}
            value={value?.destination_id ?? ''}
            onChange={(e) =>
              onChange(e.target.value ? { destination_id: e.target.value, statuses: value?.statuses } : undefined)
            }
            className="field w-full"
          >
            <option value="">nobody</option>
            {destinations.map((d) => (
              <option key={d.id} value={d.id}>
                {d.name}
              </option>
            ))}
            {value && !destinations.some((d) => d.id === value.destination_id) && (
              <option value={value.destination_id}>{value.destination_id}</option>
            )}
          </select>
        )}
      </Labelled>
      {value && (
        <Labelled label="About">
          {(id) => (
            <select
              id={id}
              value={value.statuses ? 'some' : 'all'}
              onChange={(e) =>
                onChange({ ...value, statuses: e.target.value === 'all' ? undefined : (value.statuses ?? FAILURES) })
              }
              className="field w-full"
            >
              <option value="all">every ending</option>
              <option value="some">
                {(value.statuses ?? FAILURES ?? []).map((s) => s.replace(/_/g, ' ')).join(', ')}
              </option>
            </select>
          )}
        </Labelled>
      )}
    </div>
  )
}
