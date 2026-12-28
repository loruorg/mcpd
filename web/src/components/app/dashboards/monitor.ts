/** A widget's number as a monitor to finish: everything but the threshold. */

import type { Monitor, Widget } from '@/generated/types'

const UNIT: Record<string, number> = { m: 60, h: 3_600, d: 86_400 }

/** `-24h` in seconds, kept to what one evaluation may look back over. */
function seconds(window: string): number {
  const n = Number(window.slice(1, -1)) * (UNIT[window.slice(-1)] ?? 1)
  return Math.min(Math.max(Number.isFinite(n) ? n : 900, 60), 30 * 86_400)
}

/**
 * The monitor on what a widget measures. A widget split into groups watches the
 * total, because a monitor's groups are the agents, tools and models it knows.
 */
export function draftOf(w: Widget, window: string): Partial<Monitor> {
  const [measure] = w.measures
  return {
    name: w.title,
    watch: 'measure',
    query_source: w.source,
    measure,
    filter: w.filter,
    window_seconds: Math.min(seconds(window), 86_400),
    compare: 'above',
  }
}
