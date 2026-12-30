/**
 * Counts the few steps that say whether hosted mcpd works for people: an
 * account, a first run, a plan. The page of mcpd.sh carries the visit counter.
 * The interface of a daemon somebody runs has none, so there this does nothing.
 */

type Step = 'signup' | 'first_run' | 'plan_started'

declare global {
  interface Window {
    micaforge?: (command: 'event', name: Step, props?: Record<string, string>) => void
  }
}

export function countStep(step: Step, props?: Record<string, string>): void {
  window.micaforge?.('event', step, props)
}

/** Count the first run of a project that this browser has seen empty. */
export function noteRuns(project: string, any: boolean): void {
  if (!window.micaforge) return
  const key = `mcpd:empty:${project}`
  try {
    if (!any) localStorage.setItem(key, '1')
    else if (localStorage.getItem(key)) {
      localStorage.removeItem(key)
      countStep('first_run')
    }
  } catch {
    // Storage can be refused. The step is then not counted.
  }
}
