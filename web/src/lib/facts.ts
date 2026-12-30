/**
 * What mcpd is, what it costs and how to start, in the same words everywhere.
 *
 * The home page, the pricing page, the documentation index, the quickstart,
 * llms.txt, the README and `mcpd instructions` carry the key facts.
 * `tests/facts.test.ts` fails when the README or the guide differs. The words
 * are in `facts-strings.ts`, and the numbers come from the plans.
 *
 * Imports carry their extension, so that test reads this file under plain node.
 */
import { FACTS_TEXT } from './facts-strings.ts'
import { locale, type Locale } from './locales.ts'
import { dollars, PLANS } from './plans.ts'

const [free, pro, scale] = PLANS

export interface Question {
  q: string
  a: string
  /** The page where the answer continues. */
  more?: string
}

/** Where each answer continues, in the order of the questions. */
const MORE: readonly (string | undefined)[] = [
  undefined, undefined, '/docs/opentelemetry', undefined, '/pricing', undefined, '/deploy',
  '/docs/workflows', '/docs/testing', '/docs/alerting', '/docs/privacy', '/docs/agents', '/compare',
]

function fill(text: string, code: Locale): string {
  const count = (n: number) => n.toLocaleString(locale(code).tag)
  const values: Record<string, string> = {
    free: count(free.events_included!),
    pro: dollars(pro.monthly_cents!),
    proEvents: count(pro.events_included!),
    more: dollars(pro.overage_cents_per_million!),
    scale: dollars(scale.monthly_cents!),
  }
  return text.replace(/\{(\w+)\}/g, (_, name: string) => {
    const value = values[name]
    if (value === undefined) throw new Error(`facts-strings.ts (${code}) names {${name}}, which has no value`)
    return value
  })
}

/** The headings over the facts and the questions. */
export const headings = (code: Locale) => ({ short: FACTS_TEXT[code].short, questions: FACTS_TEXT[code].questions })

export const keyFacts = (code: Locale): [label: string, text: string][] =>
  FACTS_TEXT[code].facts.map(([label, text]) => [label, fill(text, code)])

export const questions = (code: Locale): Question[] =>
  FACTS_TEXT[code].faq.map(([q, a], i) => ({ q, a: fill(a, code), ...(MORE[i] ? { more: MORE[i] } : {}) }))

export const KEY_FACTS = keyFacts('en')
export const FAQ = questions('en')
