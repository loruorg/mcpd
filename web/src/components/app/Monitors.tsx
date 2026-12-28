/**
 * The monitors screen.
 *
 * Every monitor and objective of the project, the state each is latched in,
 * and the reading that put it there. A tripped one stays tripped until it
 * recovers or somebody acknowledges it. Below them, where alerts are sent and
 * what became of the ones that were.
 */

import { useCallback, useEffect, useState } from 'react'
import type { Delivery, Destination, MonitorState, SloState } from '@/generated/types'
import { Action } from './datasets/form'
import { Disconnected } from './Explorer'
import { alerts } from './monitors/api'
import Deliveries from './monitors/Deliveries'
import Destinations from './monitors/Destinations'
import MonitorForm from './monitors/MonitorForm'
import MonitorList from './monitors/MonitorList'
import SloForm from './monitors/SloForm'
import SloList from './monitors/SloList'
import { useConnection } from './shell'
import { Empty, Failure, message, Section, Toolbar } from './screen-kit'
import type { ScreenProps } from './screen-kit'

interface Read {
  monitors: MonitorState[]
  slos: SloState[]
  destinations: Destination[]
  deliveries: Delivery[]
}

export default function Monitors({ endpoint, onEndpoint, project, onProject }: ScreenProps) {
  const { conn, projects, retry } = useConnection(endpoint, onEndpoint)
  const [read, setRead] = useState<Read | null>(null)
  const [monitor, setMonitor] = useState<MonitorState | 'new' | null>(null)
  const [slo, setSlo] = useState<SloState | 'new' | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [nonce, setNonce] = useState(0)
  const refresh = useCallback(() => setNonce((n) => n + 1), [])

  // A form belongs to the project it was opened in.
  useEffect(() => {
    setRead(null)
    setMonitor(null)
    setSlo(null)
  }, [project])

  useEffect(() => {
    if (conn.state !== 'connected' || !project) return
    const ac = new AbortController()
    const o = { endpoint, signal: ac.signal }
    setError(null)
    Promise.all([
      alerts.monitors(project, o),
      alerts.slos(project, o),
      alerts.destinations(project, o),
      alerts.deliveries(project, o),
    ])
      .then(([monitors, slos, destinations, deliveries]) => setRead({ monitors, slos, destinations, deliveries }))
      .catch((e) => {
        if ((e as Error).name !== 'AbortError') setError(message(e))
      })
    // Conditions move on the daemon's timer, so the screen follows it.
    const t = setInterval(refresh, 30_000)
    return () => {
      ac.abort()
      clearInterval(t)
    }
  }, [conn.state, endpoint, project, nonce, refresh])

  if (conn.state !== 'connected') {
    return <Disconnected conn={conn} endpoint={endpoint} onEndpoint={onEndpoint} onRetry={retry} />
  }

  const alerting = read
    ? [...read.monitors, ...read.slos].filter((s) => s.condition === 'tripped').length
    : 0
  const at = { endpoint, project }

  return (
    <div className="min-h-[calc(100vh-11rem)]">
      <Toolbar
        health={conn.health}
        endpoint={endpoint}
        projects={projects}
        project={project}
        onProject={onProject}
        status={read ? (alerting === 0 ? 'nothing is alerting' : `${alerting} alerting`) : ''}
      />
      <div className="mx-auto max-w-[86rem] px-4 py-6 sm:px-6">
        {error && <Failure title="Query failed" error={error} />}
        {read && (
          <>
            <Section title="Monitors">
              <div className="space-y-4">
                {read.monitors.length === 0 && monitor === null && (
                  <Empty>No monitor watches this project yet. One tells you when a number crosses a line.</Empty>
                )}
                {read.monitors.length > 0 && (
                  <MonitorList {...at} monitors={read.monitors} onEdit={setMonitor} onChanged={refresh} />
                )}
                {monitor ? (
                  <MonitorForm
                    key={monitor === 'new' ? 'new' : `${monitor.monitor.id}-${monitor.monitor.version}`}
                    {...at}
                    base={monitor === 'new' ? null : monitor.monitor}
                    destinations={read.destinations}
                    onSaved={() => {
                      setMonitor(null)
                      refresh()
                    }}
                    onCancel={() => setMonitor(null)}
                  />
                ) : (
                  <Action onClick={() => setMonitor('new')}>Create a monitor</Action>
                )}
              </div>
            </Section>

            <Section title="Service level objectives">
              <div className="space-y-4">
                {read.slos.length === 0 && slo === null && (
                  <Empty>
                    No objective yet. One is a promise, such as 99% of runs succeed, and it alerts when you are on
                    course to break it.
                  </Empty>
                )}
                {read.slos.length > 0 && <SloList {...at} slos={read.slos} onEdit={setSlo} onChanged={refresh} />}
                {slo ? (
                  <SloForm
                    key={slo === 'new' ? 'new' : `${slo.slo.id}-${slo.slo.version}`}
                    {...at}
                    base={slo === 'new' ? null : slo.slo}
                    destinations={read.destinations}
                    onSaved={() => {
                      setSlo(null)
                      refresh()
                    }}
                    onCancel={() => setSlo(null)}
                  />
                ) : (
                  <Action onClick={() => setSlo('new')}>Create an objective</Action>
                )}
              </div>
            </Section>

            <Section title="Destinations">
              <Destinations {...at} destinations={read.destinations} onChanged={refresh} />
            </Section>

            <Section title="Sent">
              <Deliveries {...at} deliveries={read.deliveries} destinations={read.destinations} onChanged={refresh} />
            </Section>
          </>
        )}
      </div>
    </div>
  )
}
