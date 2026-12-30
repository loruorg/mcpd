/** The cost of one model call, by the rule in `crates/mcpd-core/src/cost.rs`. Runs at build time and in the calculator. */
export interface Rates {
  input: number
  output: number
  cache_read?: number
  tiers?: { above_input_tokens: number; input?: number; output?: number; cache_read?: number }[]
}

export interface Usage {
  /** Every input token, the cached ones included, as providers report it. */
  input: number
  cached: number
  output: number
}

/** US dollars. A prompt over a tier's threshold is priced whole at that tier. */
export function callCost(rates: Rates, use: Usage): number {
  const tier = [...(rates.tiers ?? [])].reverse().find((t) => use.input > t.above_input_tokens)
  const input = tier?.input ?? rates.input
  const output = tier?.output ?? rates.output
  const read = tier?.cache_read ?? rates.cache_read ?? input
  const cached = Math.min(use.cached, use.input)
  return ((use.input - cached) * input + cached * read + use.output * output) / 1_000_000
}

/** With as many decimals as it needs, `max` at most and two at least. */
const dollars = (n: number, max: number) =>
  `$${n.toLocaleString('en-US', { minimumFractionDigits: 2, maximumFractionDigits: Math.max(2, Math.min(max, 12)) })}`

/** A result: whole dollars when it is large, and three digits when it is small. */
export function usd(n: number): string {
  if (n === 0) return '$0'
  if (n >= 1000) return `$${Math.round(n).toLocaleString('en-US')}`
  return dollars(n, n >= 1 ? 2 : 2 - Math.floor(Math.log10(n)))
}

/** A published rate, exactly. */
export const rate = (n: number): string => (Number.isInteger(n) ? `$${n}` : dollars(n, 6))
