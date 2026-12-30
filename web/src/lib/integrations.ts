/**
 * The integrations: one page per tool, at `/integrations/<slug>`.
 *
 * One list, read by the index, the pages, the structured data and every page
 * that links them. An entry goes in with its page, so the index never links a
 * page that does not exist. English only, like the guides.
 */
import { GUIDES, guidePath } from '@/lib/guides'
import { absolute, breadcrumbs, graph, SITE_ID, SOFTWARE_ID } from '@/lib/schema'

/** What the reader already uses, in the order the index shows the groups. */
export const KINDS = [
  { id: 'agent', label: 'Coding and personal agents' },
  { id: 'builder', label: 'Agent builders and chat' },
  { id: 'gateway', label: 'Model gateways' },
  { id: 'ci', label: 'Tests and CI' },
  { id: 'dashboard', label: 'Editors and dashboards' },
  { id: 'host', label: 'Places to run mcpd' },
] as const

export type IntegrationKind = (typeof KINDS)[number]['id']

export interface Integration {
  slug: string
  /** The tool's own name, as its makers write it. */
  name: string
  kind: IntegrationKind
  /** The page's H1: the task, as a reader would search for it. */
  title: string
  /** The `<title>`, when the H1 is too long for one. The layout adds " · mcpd". */
  short?: string
  /** The meta description. Under 155 characters. */
  description: string
  /** One line for the index. */
  blurb: string
  /** ISO date the page last changed. */
  updated: string
  /** `owner/name` of our code for it on GitHub. Absent when settings are enough. */
  repo?: string
}

export const INTEGRATIONS_PATH = '/integrations'

export const INTEGRATIONS: Integration[] = [
  {
    slug: 'claude-code',
    name: 'Claude Code',
    kind: 'agent',
    title: 'Trace Claude Code sessions',
    description: 'A plugin that records each Claude Code turn in mcpd: the prompt, model calls with tokens and cost, tool calls and sub-agents. Two steps to install.',
    blurb: 'Each turn as a run: the prompt, model calls with cost, tool calls and sub-agents.',
    updated: '2026-12-31',
    repo: 'loruorg/mcpd-coding-agents',
  },
  {
    slug: 'codex',
    name: 'OpenAI Codex CLI',
    kind: 'agent',
    title: 'Trace OpenAI Codex CLI sessions',
    short: 'Trace Codex CLI sessions',
    description: 'A plugin that records each Codex turn in mcpd: the prompt, model calls with tokens and cost, commands with their output, and sub-agents.',
    blurb: 'Each turn as a run: the prompt, model calls with cost, commands and sub-agents.',
    updated: '2026-12-31',
    repo: 'loruorg/mcpd-coding-agents',
  },
  {
    slug: 'openclaw',
    name: 'OpenClaw',
    kind: 'agent',
    title: 'See what your OpenClaw agent did',
    short: 'Trace OpenClaw agent runs',
    description:
      'Record each turn of an OpenClaw agent in mcpd: prompts, tool calls, sub-agents, tokens and cost. One plugin, and chat ids stay on your machine.',
    blurb: 'Each message your agent answers, with its model calls, tools, sub-agents and cost.',
    updated: '2026-12-30',
    repo: 'loruorg/mcpd-openclaw',
  },
  {
    slug: 'hermes-agent',
    name: 'Hermes Agent',
    kind: 'agent',
    title: 'See what your Hermes agent did',
    short: 'Trace Hermes Agent turns',
    description:
      'Record each turn of Hermes Agent in mcpd: prompts, tool calls, sub-agents, tokens and cost. One plugin, no dependencies, and chat ids stay with you.',
    blurb: 'Each turn on the command line or in a chat, with its model calls, tools, sub-agents and cost.',
    updated: '2026-12-31',
    repo: 'loruorg/mcpd-hermes',
  },
  {
    slug: 'opencode',
    name: 'opencode',
    kind: 'agent',
    title: 'Trace opencode sessions',
    description:
      'A plugin for opencode 1 and 2 that records each prompt as one run: model calls, tool output, changed files, sub-agents, tokens and cost.',
    blurb: 'Each prompt as a run: model calls with cost, tool output, changed files and sub-agents.',
    updated: '2026-12-30',
    repo: 'loruorg/mcpd-opencode',
  },
  {
    slug: 'pi',
    name: 'pi',
    kind: 'agent',
    title: 'Trace pi coding agent sessions',
    description:
      'An extension for the pi coding agent that records each prompt as one run: model calls, tool output, edits, sub-agents, tokens and cost.',
    blurb: 'Each prompt as a run: model calls with cost, tool output, edits and sub-agents.',
    updated: '2026-12-30',
    repo: 'loruorg/mcpd-pi',
  },
  {
    slug: 'litellm',
    name: 'LiteLLM',
    kind: 'gateway',
    title: 'Trace LiteLLM calls',
    description:
      'Record every call through the LiteLLM proxy in mcpd: prompt, answer, tokens, cost, retries and sessions. It takes one callback and four variables.',
    blurb: 'Each call through the proxy with its prompt, answer, tokens, cost and retries.',
    updated: '2026-12-30',
  },
  {
    slug: 'openrouter',
    name: 'OpenRouter',
    kind: 'gateway',
    title: 'Send OpenRouter traces to mcpd',
    description:
      'Record every OpenRouter request in mcpd with Broadcast: prompt, answer, tokens, the price you paid and each provider it tried. No code to change.',
    blurb: 'Each request with its prompt, answer and the price you paid, sent by OpenRouter itself.',
    updated: '2026-12-30',
  },
  {
    slug: 'n8n',
    name: 'n8n',
    kind: 'builder',
    title: 'Trace n8n AI agents and workflows',
    description:
      'Send n8n executions to mcpd with three settings, record prompts and answers with our nodes, score runs, and start a workflow when an alert fires.',
    blurb: 'Executions as runs, and nodes that record, find and score runs and act on alerts.',
    updated: '2026-12-30',
    repo: 'loruorg/n8n-nodes-mcpd',
  },
  {
    slug: 'dify',
    name: 'Dify',
    kind: 'builder',
    title: 'Trace Dify apps and workflows',
    description:
      'Record each message and workflow run of a Dify app in mcpd: prompts, answers, tool calls, tokens and errors. It takes one form in each app.',
    blurb: 'Each message and workflow run with its prompts, answers, tool calls and tokens.',
    updated: '2026-12-30',
  },
  {
    slug: 'open-webui',
    name: 'Open WebUI',
    kind: 'builder',
    title: 'Record Open WebUI chats',
    short: 'Trace Open WebUI chats',
    description:
      'A filter function that records each Open WebUI answer in mcpd: prompts, tool calls, tokens and time, and the thumbs that people give. No packages.',
    blurb: 'Each answer with its prompt, tool calls, tokens and time, and the thumbs up or down.',
    updated: '2026-12-31',
    repo: 'loruorg/mcpd-open-webui',
  },
  {
    slug: 'github-actions',
    name: 'GitHub Actions',
    kind: 'ci',
    title: 'See what your AI agent did in a GitHub Actions job',
    short: 'Test AI agents in GitHub Actions',
    description:
      'A GitHub Action that lists each agent run of a job with its errors, tokens, cost and time, and fails the job when a pull request makes them worse.',
    blurb: 'Each agent run in the job summary, limits that fail the job, and a comparison with main.',
    updated: '2026-12-31',
    repo: 'loruorg/mcpd-action',
  },
  {
    slug: 'pytest',
    name: 'pytest',
    kind: 'ci',
    title: 'Trace the tests of an AI agent in pytest',
    short: 'Test AI agents with pytest',
    description:
      'A pytest plugin that records each test of an agent as a run: outcome, model calls, tool calls, tokens and cost. A dataset becomes test cases.',
    blurb: 'Each test as a run, the link of each failed one, and a dataset as test cases.',
    updated: '2026-12-31',
    repo: 'loruorg/pytest-mcpd',
  },
  {
    slug: 'grafana',
    name: 'Grafana',
    kind: 'dashboard',
    title: 'Grafana dashboards for AI agent cost and failures',
    short: 'Grafana dashboards for AI agents',
    description:
      'A Grafana data source for mcpd: cost, failures, tokens and latency of AI agents beside your other dashboards, with alert rules and traces.',
    blurb: 'Cost, failures, tokens and latency beside your other dashboards, with alert rules.',
    updated: '2026-12-31',
    repo: 'loruorg/mcpd-grafana-datasource',
  },
  {
    slug: 'coolify',
    name: 'Coolify',
    kind: 'host',
    title: 'Run mcpd on Coolify',
    short: 'Self-host agent tracing on Coolify',
    description:
      'Self-host AI agent tracing on Coolify: one Compose file to paste, generated keys, your own domain with HTTPS, volume backups and updates.',
    blurb: 'One Compose file to paste. Coolify makes the keys, the address and the backups.',
    updated: '2026-12-31',
  },
  {
    slug: 'dokploy',
    name: 'Dokploy',
    kind: 'host',
    title: 'Run mcpd on Dokploy',
    short: 'Self-host agent tracing on Dokploy',
    description:
      'Self-host AI agent tracing on Dokploy: import mcpd with generated keys and a domain, then add HTTPS, volume backups to S3 and updates.',
    blurb: 'One text to import. Dokploy makes the keys and the domain, and backs up to S3.',
    updated: '2026-12-31',
  },
]

export const integrationPath = (slug: string) => `${INTEGRATIONS_PATH}/${slug}`

export function integration(slug: string): Integration {
  const found = INTEGRATIONS.find((x) => x.slug === slug)
  // Without this a page with a slug the list does not hold would publish with no title.
  if (!found) throw new Error(`no integration "${slug}" in web/src/lib/integrations.ts`)
  return found
}

/** The groups that have an entry, each with its entries in list order. */
export const integrationGroups = () =>
  KINDS.map((kind) => ({ ...kind, entries: INTEGRATIONS.filter((x) => x.kind === kind.id) })).filter(
    (group) => group.entries.length > 0,
  )

/** Previous and next page, in the order of the index. The first one leads back to it. */
export function integrationNeighbours(slug: string) {
  const order = integrationGroups().flatMap((group) => group.entries)
  const i = order.findIndex((x) => x.slug === slug)
  const entry = (x: Integration | undefined) => (x ? { href: integrationPath(x.slug), title: x.name } : undefined)
  return {
    prev: i === 0 ? { href: INTEGRATIONS_PATH, title: 'Integrations' } : entry(order[i - 1]),
    next: entry(order[i + 1]),
  }
}

/** Frameworks whose own instrumentation reaches mcpd, each with the guide that shows how. */
const FRAMEWORK_GUIDES: Record<string, string> = {
  'log-openai-api-calls': 'OpenAI API',
  'trace-langchain-agents': 'LangChain and LangGraph',
  'trace-vercel-ai-sdk': 'Vercel AI SDK',
  'trace-pydantic-ai': 'Pydantic AI',
}

export const frameworks = GUIDES.filter((g) => FRAMEWORK_GUIDES[g.slug]).map((g) => ({
  name: FRAMEWORK_GUIDES[g.slug]!,
  href: guidePath(g.slug),
  blurb: g.blurb,
}))

/** What the daemon connects to by itself, with a setting. */
export const BUILT_IN = [
  { name: 'Slack', href: guidePath('slack-alerts'), blurb: 'A message when a monitor fires and when it ends.' },
  { name: 'PagerDuty', href: '/docs/alerting', blurb: 'An incident when a monitor fires, resolved when it ends.' },
  { name: 'Datadog, Honeycomb and other trace stores', href: '/docs/forwarding', blurb: 'A copy of what mcpd stores, filtered and redacted for each one.' },
  { name: 'Langfuse and LangSmith', href: '/docs/integrating', blurb: 'Copies your history with mcpd import.' },
  { name: 'Prometheus', href: '/docs/operations', blurb: 'The daemon’s own counters at /metrics.' },
  { name: 'OpenTelemetry Collector, Zipkin and Jaeger', href: '/docs/opentelemetry', blurb: 'All three send to the same port.' },
]

/** TechArticle and BreadcrumbList for one page. */
export function integrationSchema(x: Integration): string[] {
  const url = absolute(integrationPath(x.slug))
  return [
    graph(
      {
        '@type': 'TechArticle',
        headline: x.title,
        description: x.description,
        url,
        mainEntityOfPage: url,
        inLanguage: 'en',
        dateModified: x.updated,
        isPartOf: { '@id': SITE_ID },
        about: [{ '@id': SOFTWARE_ID }, { '@type': 'SoftwareApplication', name: x.name }],
      },
      breadcrumbs([
        { name: 'Integrations', path: INTEGRATIONS_PATH },
        { name: x.name, path: integrationPath(x.slug) },
      ]),
    ),
  ]
}

/** CollectionPage with an ItemList of every page, and the trail to the index. */
export function integrationsIndexSchema(title: string, description: string): string[] {
  return [
    graph(
      {
        '@type': 'CollectionPage',
        name: title,
        description,
        url: absolute(INTEGRATIONS_PATH),
        inLanguage: 'en',
        isPartOf: { '@id': SITE_ID },
        mainEntity: {
          '@type': 'ItemList',
          numberOfItems: INTEGRATIONS.length,
          itemListElement: INTEGRATIONS.map((x, i) => ({
            '@type': 'ListItem',
            position: i + 1,
            name: x.name,
            url: absolute(integrationPath(x.slug)),
          })),
        },
      },
      breadcrumbs([{ name: 'Integrations', path: INTEGRATIONS_PATH }]),
    ),
  ]
}
