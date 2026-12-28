/**
 * Which project the screens read.
 *
 * One rule for all of them. The explorer used to keep its own, and only that
 * one read the address bar and moved off a `default` that does not exist, so
 * spend, workflows, evaluations and monitors stayed empty on a daemon whose
 * one project has another name.
 */

export const DEFAULT_PROJECT = 'default'

/** Every project the key reaches, as the daemon spells it. */
export const ALL_PROJECTS = '*'

/** The project the address names, or null when it names none. */
export function projectInUrl(search: string): string | null {
  return new URLSearchParams(search).get('project') || null
}

/**
 * The project to open on: the one the address names, then the logged-in
 * account's own, then `default`, or the first the daemon holds when it holds
 * no `default`.
 *
 * A project in the address is a deliberate choice, and it stands even when the
 * daemon has no signals for it. Moving off it would open a shared link on
 * somebody else's data.
 */
export function resolveProject(named: string | null, own: string | undefined, held: string[]): string {
  if (named) return named
  if (own) return own
  return held.includes(DEFAULT_PROJECT) ? DEFAULT_PROJECT : (held[0] ?? DEFAULT_PROJECT)
}

/** What the picker offers: every project the daemon holds, and the one on screen. */
export function projectOptions(held: string[], current: string): string[] {
  return current === ALL_PROJECTS || held.includes(current) ? held : [current, ...held]
}

/** Keep the choice in the address, so a reload or a link opens on it. */
export function writeProject(project: string) {
  const p = new URLSearchParams(location.search)
  p.set('project', project)
  history.replaceState(history.state, '', `${location.pathname}?${p}`)
}

export function clearProject() {
  const p = new URLSearchParams(location.search)
  p.delete('project')
  const q = p.toString()
  history.replaceState(history.state, '', `${location.pathname}${q ? `?${q}` : ''}`)
}
