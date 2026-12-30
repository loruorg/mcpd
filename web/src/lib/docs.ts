/**
 * The documentation map.
 *
 * One list, used for the sidebar, the previous/next links, the search index and
 * the sitemap. A page listed here and not created fails the build.
 */

export interface DocEntry {
  href: string
  title: string
  /** One line, shown under the title in the index and used as the meta description fallback. */
  blurb: string
}

export interface DocSection {
  legend: string
  entries: DocEntry[]
}

export const DOCS: DocSection[] = [
  {
    legend: 'Start',
    entries: [
      { href: '/docs', title: 'Overview', blurb: 'What mcpd does and how it fits beside your agent.' },
      { href: '/docs/quickstart', title: 'Quickstart', blurb: 'Start mcpd and see a trace from your own agent.' },
      { href: '/docs/agents', title: 'Coding agents', blurb: 'Install, connect and read mcpd from a shell, with no question to answer.' },
      { href: '/docs/install', title: 'Install', blurb: 'Docker, Compose, the Helm chart, the install script or from source.' },
      { href: '/docs/concepts', title: 'Concepts', blurb: 'Traces, spans, the six signals and correlation.' },
      { href: '/docs/from-mastra', title: 'Coming from Mastra', blurb: 'What each Mastra concept becomes, and how to move.' },
      { href: '/docs/guides', title: 'Guides', blurb: 'One job per page: trace a framework, cost per user, alerts, CI and approvals.' },
    ],
  },
  {
    legend: 'Run',
    entries: [
      { href: '/docs/workflows', title: 'Workflows', blurb: 'Write a definition: constructs, templates, guards, retries and effects.' },
      { href: '/docs/workers', title: 'Workers', blurb: 'Serve the steps from your own process: leases, heartbeats, refusals, scaling out.' },
      { href: '/docs/runs', title: 'Runs', blurb: 'Start, follow, answer, cancel and rerun a run.' },
      { href: '/docs/schedules', title: 'Schedules', blurb: 'Start runs on a cron expression or once.' },
    ],
  },
  {
    legend: 'Instrument',
    entries: [
      { href: '/integrations', title: 'Integrations', blurb: 'Plugins and settings for the tools you use: coding agents, builders, gateways and CI.' },
      { href: '/docs/integrating', title: 'Integrating', blurb: 'The HTTP API, the six SDKs, the MCP server, and imports.' },
      { href: '/docs/opentelemetry', title: 'OpenTelemetry', blurb: 'Point an existing OpenTelemetry setup at mcpd.' },
      { href: '/docs/sdks/typescript', title: 'TypeScript', blurb: 'Node, Deno, Bun, browsers and edge runtimes.' },
      { href: '/docs/sdks/python', title: 'Python', blurb: 'Sync and async, no required dependencies.' },
      { href: '/docs/sdks/rust', title: 'Rust', blurb: 'Span guards that end on drop, and a task-local context.' },
      { href: '/docs/sdks/go', title: 'Go', blurb: 'context.Context throughout, standard library only.' },
      { href: '/docs/sdks/kotlin', title: 'Kotlin', blurb: 'Coroutine context and structured concurrency.' },
      { href: '/docs/sdks/elixir', title: 'Elixir', blurb: 'A GenServer worker and no dependencies.' },
    ],
  },
  {
    legend: 'Operate',
    entries: [
      { href: '/docs/searching', title: 'Finding a run', blurb: 'Full-text search over prompts and answers, and every filter.' },
      { href: '/docs/queries', title: 'Queries and dashboards', blurb: 'Filter with and, or and not, count by any field, and keep the answers on a dashboard.' },
      { href: '/docs/cost', title: 'Cost accounting', blurb: 'How a call is priced, and how to use your own rates.' },
      { href: '/docs/evaluation', title: 'Scores and feedback', blurb: 'Machine scores, human feedback and the review queue.' },
      { href: '/docs/aspects', title: 'Aspect notes', blurb: 'One sentence about each finished run, written by your model.' },
      { href: '/docs/themes', title: 'Themes and snapshots', blurb: 'Aspect notes grouped by shared wording, over time.' },
      { href: '/docs/prompts', title: 'Prompts', blurb: 'Versioned prompts with labels, fetched by the SDKs and linked to the steps that ran them.' },
      { href: '/docs/datasets', title: 'Datasets', blurb: 'The cases an agent has to pass: capture, import, check, edit and freeze them.' },
      { href: '/docs/testing', title: 'Regression testing', blurb: 'Capture failed runs as cases, and score runs with code, a judge or your own scorers.' },
      { href: '/docs/experiments', title: 'Experiments', blurb: 'Run a dataset through your code or a workflow, and compare two versions.' },
      { href: '/docs/alerting', title: 'Monitors and alerts', blurb: 'Watch a number, and tell Slack, PagerDuty, email or a webhook when it moves.' },
      { href: '/docs/privacy', title: 'Redaction and retention', blurb: 'What is redacted before storage, how long data stays, and how to erase one person.' },
      { href: '/docs/sampling', title: 'Sampling', blurb: 'Keep a fraction of traces, each one whole.' },
    ],
  },
  {
    legend: 'Deploy',
    entries: [
      { href: '/deploy', title: 'Docker and Kubernetes', blurb: 'Docker, Compose, manifests, the Helm chart, and the keys to set.' },
      { href: '/docs/configuration', title: 'Configuration', blurb: 'Every flag, environment variable and config file key.' },
      { href: '/docs/accounts', title: 'Accounts and organisations', blurb: 'Roles, single sign-on, SCIM, two-step log-in and quotas.' },
      { href: '/docs/operations', title: 'Running it', blurb: 'Probes, metrics, backups, upgrades and sizing.' },
      { href: '/docs/forwarding', title: 'Forwarding', blurb: 'Copy what mcpd stores to Langfuse, Datadog or any OTLP receiver.' },
      { href: '/docs/relay', title: 'Relay and regions', blurb: 'A collector in each region that spools and fails over.' },
      { href: '/docs/security', title: 'Security', blurb: 'What is stored, what leaves the machine, and who can read it.' },
    ],
  },
  {
    legend: 'Reference',
    entries: [
      { href: '/docs/reference/data-model', title: 'Data model', blurb: 'Every entity and field.' },
      { href: '/docs/reference/api', title: 'HTTP API', blurb: 'Every endpoint.' },
    ],
  },
]

export const ALL_DOCS: DocEntry[] = DOCS.flatMap((s) => s.entries)

/** Previous and next in reading order, for the footer of a page. */
export function neighbours(href: string) {
  const i = ALL_DOCS.findIndex((d) => d.href === href)
  return {
    prev: i > 0 ? ALL_DOCS[i - 1] : undefined,
    next: i >= 0 && i < ALL_DOCS.length - 1 ? ALL_DOCS[i + 1] : undefined,
  }
}
