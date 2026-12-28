/** One run and its journal, followed while the run is going. */

import { useCallback, useEffect, useRef, useState } from 'react'
import type { RunDetail, RunEvent, StepDelta } from '@/generated/types'
import { readStream } from '@/lib/event-stream'
import { addDelta, type Said } from '@/lib/live-output'
import { message } from '../screen-kit'
import { eventStreamUrl, runsApi } from './calls'

/** How long to wait before reading a stream that broke again. */
const RECONNECT_MS = 2000

/** Events by sequence number, deduplicated: a page and a stream may overlap. */
function merge(current: RunEvent[], incoming: RunEvent[]): RunEvent[] {
  if (incoming.length === 0) return current
  const seen = new Map(current.map((e) => [e.seq, e]))
  for (const e of incoming) seen.set(e.seq, e)
  return [...seen.values()].sort((a, b) => a.seq - b.seq)
}

const pause = (ms: number, signal: AbortSignal) =>
  new Promise<void>((resolve) => {
    const t = setTimeout(resolve, ms)
    signal.addEventListener('abort', () => {
      clearTimeout(t)
      resolve()
    })
  })

export function useRun(runId: string, endpoint: string, onEnded: () => void) {
  const [detail, setDetail] = useState<RunDetail | null>(null)
  const [events, setEvents] = useState<RunEvent[]>([])
  const [said, setSaid] = useState<Said>({})
  const [error, setError] = useState<string | null>(null)

  // At most one read of the run in flight and one waiting. A burst of events
  // would otherwise be a burst of reads of the same row.
  const reading = useRef(false)
  const again = useRef(false)
  const reload = useCallback(async () => {
    if (reading.current) {
      again.current = true
      return
    }
    reading.current = true
    try {
      do {
        again.current = false
        const next = await runsApi.get(runId, { endpoint })
        setDetail(next)
        setError(null)
      } while (again.current)
    } catch (e) {
      setError(message(e))
    } finally {
      reading.current = false
    }
  }, [runId, endpoint])

  const ended = useRef(onEnded)
  ended.current = onEnded

  useEffect(() => {
    const ac = new AbortController()
    let after = -1
    let heard = 0
    void reload()
    void (async () => {
      const running = () => runsApi.get(runId, { endpoint, signal: ac.signal }).then((d) => d.run.status === 'running')
      let live = false
      let done = false
      // The daemon replays from `after`, streams what follows, and closes the
      // stream when the run ends. A stream that breaks is read again from the
      // last event and the last output seen, so nothing is missed or read twice.
      while (!done && !ac.signal.aborted) {
        try {
          const going = await running()
          live ||= going
          await readStream(eventStreamUrl(endpoint, runId, after, heard), endpoint, ac.signal, (f) => {
            if (f.event === 'step_delta') {
              const delta = JSON.parse(f.data) as StepDelta
              heard = Math.max(heard, delta.n)
              setSaid((held) => addDelta(held, delta))
              return
            }
            const event = JSON.parse(f.data) as RunEvent
            after = Math.max(after, event.seq)
            setEvents((held) => merge(held, [event]))
            // The run itself changes under every event.
            void reload()
          })
          done = !(await running())
        } catch {
          await pause(RECONNECT_MS, ac.signal)
        }
      }
      if (ac.signal.aborted) return
      await reload()
      if (live) ended.current()
    })()
    return () => ac.abort()
  }, [runId, endpoint, reload])

  return { detail, events, said, error, reload }
}
