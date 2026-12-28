/**
 * A definition drawn: one box for each step, in the order the daemon walks
 * them. The boxes are buttons in that same order, so the drawing reads aloud
 * as the list it is, and what a box says never depends on its colour.
 */

import { useMemo } from 'react'
import { BOX, layout, stepsOf } from '@/lib/workflow-graph'
import type { NodeState, Tone } from '@/lib/workflow-graph'
import { words } from './parts'

const TONE: Record<Tone, string> = {
  none: 'text-ink-3',
  live: 'text-amber',
  done: 'text-ink-2',
  bad: 'text-oxide',
  off: 'text-ink-3',
}

export function Graph({
  body,
  states,
  selected,
  onSelect,
}: {
  body: unknown
  /** How far each box has got, for a run. Without it a box says its kind. */
  states?: Map<string, NodeState>
  selected?: string
  onSelect: (key: string | undefined) => void
}) {
  const graph = useMemo(() => layout(stepsOf(body)), [body])
  return (
    <div className="overflow-x-auto py-1">
      <div className="relative mx-auto" style={{ width: graph.width, height: graph.height }}>
        <svg
          aria-hidden="true"
          width={graph.width}
          height={graph.height}
          className="absolute inset-0 fill-none stroke-ink-4"
        >
          {graph.edges.map((d) => (
            <path key={d} d={d} />
          ))}
        </svg>
        <ol aria-label="Steps" className="absolute inset-0">
          {graph.nodes.map(({ key, node, within, x, y }) => {
            const state = states?.get(key)
            const on = key === selected
            return (
              <li key={key} className="absolute" style={{ left: x, top: y, width: BOX.width, height: BOX.height }}>
                <button
                  type="button"
                  aria-pressed={on}
                  onClick={() => onSelect(on ? undefined : key)}
                  title={node.id}
                  className={`h-full w-full rounded-[4px] px-2.5 text-left ${
                    on ? 'bg-ink text-panel-0' : 'bg-panel-2 text-ink hover:bg-well'
                  }`}
                >
                  <span className="data block truncate text-[0.75rem]">{node.id}</span>
                  <span className={`block truncate text-[0.75rem] ${on ? '' : TONE[state?.tone ?? 'none']}`}>
                    {state?.word ?? words(node.kind) + (node.when ? ', conditional' : '')}
                    {within && <span className="sr-only">, inside {within.id}</span>}
                  </span>
                </button>
              </li>
            )
          })}
        </ol>
      </div>
    </div>
  )
}
