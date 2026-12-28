/** What the bodies of a run said while they ran, put back together. */

import type { StepDelta } from '../generated/types'

/** The most text kept for one attempt. The start goes first. */
const KEEP = 200_000

/** What each attempt said so far, by `attemptKey`. */
export type Said = Readonly<Record<string, string>>

export const attemptKey = (stepKey: string, attempt: number) => `${stepKey}/${attempt}`

/** Text goes on where it stopped. Any other value has a line of its own. */
function write(said: string, item: unknown): string {
  if (typeof item === 'string') return said + item
  const gap = said === '' || said.endsWith('\n') ? '' : '\n'
  return `${said}${gap}${JSON.stringify(item)}\n`
}

export function addDelta(said: Said, delta: StepDelta): Said {
  const key = attemptKey(delta.step_key, delta.attempt)
  return { ...said, [key]: delta.items.reduce<string>(write, said[key] ?? '').slice(-KEEP) }
}
