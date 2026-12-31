import { keyRoutes } from './key-routes.js'
import type { KeyScope } from './generated.js'

/** The scopes that can have a key of their own. `ingest` is the API key's. */
export type KeyedScope = Exclude<KeyScope, 'ingest' | 'admin'>

/** A key for each scope that has one. */
export type ScopedKeys = Partial<Record<KeyedScope, string>>

const VARIABLES: Record<KeyedScope, string> = {
  read: 'MCPD_READ_KEY',
  write: 'MCPD_WRITE_KEY',
  execute: 'MCPD_EXECUTE_KEY',
  worker: 'MCPD_WORKER_KEY',
}

/**
 * The key for each scope, from the options and the environment.
 *
 * A key given in code beats the environment, but an API key equal to its own
 * variable came from there: `apiKey: process.env.MCPD_API_KEY` must not hide
 * `MCPD_READ_KEY`, which `mcpd signup` writes beside it.
 */
export function scopedKeys(
  apiKey: string | undefined,
  given: ScopedKeys,
  env: (name: string) => string | undefined,
): ScopedKeys {
  const inCode = apiKey === env('MCPD_API_KEY') ? undefined : apiKey
  const keys: ScopedKeys = {}
  for (const scope of Object.keys(VARIABLES) as KeyedScope[]) {
    const key = given[scope] || inCode || env(VARIABLES[scope])
    if (key) keys[scope] = key
  }
  return keys
}

/** The scope a request needs, or nothing for one outside the generated table. */
export function scopeOf(method: string, path: string): KeyScope | undefined {
  if (method === 'GET') return 'read'
  const parts = (path.split('?', 1)[0] ?? '').split('/')
  return keyRoutes.find(([m, template]) => {
    const wanted = template.split('/')
    return (
      m === method &&
      wanted.length === parts.length &&
      wanted.every((part, i) => part.startsWith('{') || part === parts[i])
    )
  })?.[2]
}
