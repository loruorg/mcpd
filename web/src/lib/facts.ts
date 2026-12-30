/**
 * What mcpd is, what it costs and how to start, in the same words everywhere.
 *
 * The home page, the pricing page, the documentation index, the quickstart,
 * llms.txt, the README and `mcpd instructions` all carry KEY_FACTS.
 * `tests/facts.test.ts` fails when the README or the guide differs.
 *
 * Imports carry their extension, so that test reads this file under plain node.
 */
import { dollars, EVENT_RULE, number, PLANS } from './plans.ts'

const [free, pro, scale] = PLANS

export const DEMO = 'docker run --rm -p 4317:4317 ghcr.io/loruorg/mcpd demo'
const events = number(free.events_included!)

export const KEY_FACTS: readonly (readonly [label: string, text: string])[] = [
  [
    'What it is',
    'An open-source daemon for AI agents. It records every model call, tool call and retrieval, scores the runs, and runs durable workflows.',
  ],
  [
    'Price',
    `Free to host yourself, with every feature. Hosted at mcpd.sh: free up to ${events} events a month, with no card, then ${pro.name} at ${dollars(pro.monthly_cents!)} a month.`,
  ],
  ['Start', `Sign up at https://mcpd.sh/app, or run \`${DEMO}\` and open http://localhost:4317.`],
  [
    'Main difference',
    'One Rust binary with its storage built in. It receives OpenTelemetry from any framework and language, and no model call passes through it.',
  ],
]

export interface Question {
  q: string
  a: string
  /** Where the answer continues. */
  more?: { href: string; label: string }
}

export const FAQ: readonly Question[] = [
  {
    q: 'What is mcpd?',
    a: 'An open-source daemon for AI agents. It records each run with its prompts, answers, latency and cost, scores it, and runs durable workflows whose steps are your own code.',
  },
  {
    q: 'Who is it for?',
    a: 'Teams that ship agents and need to know why a run went wrong, what it cost, and whether a new version is better. One person can run it on a laptop, and the same binary serves a company.',
  },
  {
    q: 'Which frameworks and languages does it work with?',
    a: 'Any that send OpenTelemetry. mcpd reads the OpenTelemetry and OpenInference conventions for model calls, and it accepts Zipkin and Jaeger. There are SDKs for TypeScript, Python, Rust, Go, Kotlin and Elixir.',
    more: { href: '/docs/opentelemetry', label: 'OpenTelemetry' },
  },
  {
    q: 'Do my model calls go through mcpd?',
    a: 'No. mcpd is not a gateway or a proxy. Your agent calls its model as before and sends mcpd a record of what happened. When mcpd is down, your agent keeps working.',
  },
  {
    q: 'What does it cost?',
    a: `Hosting it yourself is free. The hosted version is free up to ${events} events a month, with no card. ${pro.name} costs ${dollars(pro.monthly_cents!)} a month for ${number(pro.events_included!)} events and ${dollars(pro.overage_cents_per_million!)} for each million more. ${scale.name} costs ${dollars(scale.monthly_cents!)} and adds single sign-on, SCIM and the audit log.`,
    more: { href: '/pricing', label: 'Pricing' },
  },
  { q: 'What is an event?', a: EVENT_RULE },
  {
    q: 'Can I host it myself?',
    a: 'Yes. It is one static binary or one container, with a Helm chart for Kubernetes. It stores in SQLite, Postgres or ClickHouse. Every feature is in it, with no licence key and no telemetry.',
    more: { href: '/deploy', label: 'Docker and Kubernetes' },
  },
  {
    q: 'What is a durable workflow?',
    a: 'A run whose progress mcpd stores. Your workers claim one step at a time and run it in your own process. Retries, timers and waits survive a crash or a deploy, so a run can wait a week for an approval.',
    more: { href: '/docs/workflows', label: 'Workflows' },
  },
  {
    q: 'How does it evaluate runs?',
    a: 'With built-in scorers, your own scorers, or a model as the judge, on live runs or on a dataset. Experiments compare two versions with confidence intervals, and a CI job can fail on a regression.',
    more: { href: '/docs/testing', label: 'Regression testing' },
  },
  {
    q: 'Does it send alerts?',
    a: 'Yes. Monitors watch error rate, latency, cost, scores or any metric, and tell Slack, PagerDuty, email or a webhook.',
    more: { href: '/docs/alerting', label: 'Monitors and alerts' },
  },
  {
    q: 'What happens to secrets in a prompt?',
    a: 'mcpd redacts known keys, tokens and private keys before it stores anything. You can add your own rules, set how long data stays, and erase the data of one person.',
    more: { href: '/docs/privacy', label: 'Redaction and retention' },
  },
  {
    q: 'Can my coding agent use it?',
    a: 'Yes. The MCP server gives Claude Code, Cursor and other agents read-only tools to find a failed run and read its steps, prompts and scores.',
    more: { href: '/docs/agents', label: 'mcpd for coding agents' },
  },
  {
    q: 'How does it differ from Langfuse and LangSmith?',
    a: 'All three trace and evaluate agents. mcpd is one process to host, runs durable workflows, and has single sign-on, SCIM and the audit log in its open-source version. The comparisons give prices, limits, and when the other tool is the better choice.',
    more: { href: '/compare', label: 'Comparisons' },
  },
]
