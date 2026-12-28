/**
 * Filters for `queryTraces`, `querySpans` and `queryAnalytics`.
 *
 * ```ts
 * const slowAndFailed = allOf(
 *   where('outcome', 'eq', 'failed'),
 *   where('metadata.tier', 'in', ['gold', 'platinum']),
 *   someSpan(where('duration_ms', 'gt', 5000)),
 * )
 * ```
 *
 * Field names are the daemon's, in snake case, and a key after `metadata.` is
 * sent as you write it. A name the daemon does not have is refused by the
 * daemon, with the names it does have.
 */

import type { FilterOp } from './generated.js'

/** A filter as the daemon reads it. Build one with the functions here. */
export type Filter =
  | { readonly field: string; readonly op: FilterOp; readonly value: unknown }
  | { readonly and: readonly Filter[] }
  | { readonly or: readonly Filter[] }
  | { readonly not: Filter }
  | { readonly some_span: Filter }
  | { readonly in_trace: Filter }

/**
 * One condition: `where('duration_ms', 'gt', 1500)`.
 *
 * A condition on a field with no value is false, so `ne` and `not_in` match a
 * row that has none. Times take an RFC 3339 string or one relative to now, such
 * as `-24h`.
 */
export function where(field: string, op: FilterOp, value: unknown): Filter {
  return { field, op, value }
}

/** The field has a value. For the opposite, `noneOf(exists(field))`. */
export function exists(field: string): Filter {
  return { field, op: 'exists', value: true }
}

/** Every one of these matches. */
export function allOf(...filters: Filter[]): Filter {
  return { and: filters }
}

/** At least one of these matches. */
export function anyOf(...filters: Filter[]): Filter {
  return { or: filters }
}

/** None of these matches. */
export function noneOf(...filters: Filter[]): Filter {
  const [only] = filters
  return { not: filters.length === 1 && only !== undefined ? only : { or: filters } }
}

/** On runs: one step of the run matches. The fields inside are a step's. */
export function someSpan(filter: Filter): Filter {
  return { some_span: filter }
}

/** On steps: the run the step belongs to matches. The fields inside are a run's. */
export function inTrace(filter: Filter): Filter {
  return { in_trace: filter }
}
