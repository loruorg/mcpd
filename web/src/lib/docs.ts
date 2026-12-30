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
  /** The English `<title>`: what a reader searches for. The other languages are in `docs-heads.ts`. */
  head?: string
}

export interface DocSection {
  legend: string
  entries: DocEntry[]
}

export const DOCS: DocSection[] = [
  {
    legend: 'Start',
    entries: [
      { href: '/docs', title: 'Overview', head: 'Documentation: trace and run AI agents', blurb: 'What mcpd does and how it fits beside your agent.' },
      { href: '/docs/quickstart', title: 'Quickstart', head: 'Quickstart: trace your first AI agent run', blurb: 'Start mcpd and see a trace from your own agent.' },
      { href: '/docs/agents', title: 'Coding agents', head: 'Set up mcpd from Claude Code, Codex or Cursor', blurb: 'Install, connect and read mcpd from a shell, with no question to answer.' },
      { href: '/docs/install', title: 'Install', head: 'Install with Docker, Helm or one binary', blurb: 'Docker, Compose, the Helm chart, the install script or from source.' },
      { href: '/docs/concepts', title: 'Concepts', head: 'LLM tracing concepts: traces, spans, signals', blurb: 'Traces, spans, the six signals and correlation.' },
      { href: '/docs/from-mastra', title: 'Coming from Mastra', head: 'Move from Mastra tracing and workflows', blurb: 'What each Mastra concept becomes, and how to move.' },
      { href: '/docs/guides', title: 'Guides', blurb: 'One job per page: trace a framework, cost per user, alerts, CI and approvals.' },
    ],
  },
  {
    legend: 'Run',
    entries: [
      { href: '/docs/workflows', title: 'Workflows', head: 'Durable workflows for AI agents', blurb: 'Write a definition: constructs, templates, guards, retries and effects.' },
      { href: '/docs/workers', title: 'Workers', head: 'Workflow workers: leases and heartbeats', blurb: 'Serve the steps from your own process: leases, heartbeats, refusals, scaling out.' },
      { href: '/docs/runs', title: 'Runs', head: 'Start, follow and rerun a durable run', blurb: 'Start, follow, answer, cancel and rerun a run.' },
      { href: '/docs/schedules', title: 'Schedules', head: 'Schedule AI agent runs with cron', blurb: 'Start runs on a cron expression or once.' },
    ],
  },
  {
    legend: 'Instrument',
    entries: [
      { href: '/integrations', title: 'Integrations', head: 'Integrations for AI agent tracing', blurb: 'Plugins and settings for the tools you use: coding agents, builders, gateways and CI.' },
      { href: '/docs/integrating', title: 'Integrating', head: 'Integrate by HTTP API, SDK or MCP server', blurb: 'The HTTP API, the six SDKs, the MCP server, and imports.' },
      { href: '/docs/opentelemetry', title: 'OpenTelemetry', head: 'OpenTelemetry backend for LLM traces', blurb: 'Point an existing OpenTelemetry setup at mcpd.' },
      { href: '/docs/sdks/typescript', title: 'TypeScript', head: 'TypeScript SDK for AI agent tracing', blurb: 'Node, Deno, Bun, browsers and edge runtimes.' },
      { href: '/docs/sdks/python', title: 'Python', head: 'Python SDK for AI agent tracing', blurb: 'Sync and async, no required dependencies.' },
      { href: '/docs/sdks/rust', title: 'Rust', head: 'Rust SDK for AI agent tracing', blurb: 'Span guards that end on drop, and a task-local context.' },
      { href: '/docs/sdks/go', title: 'Go', head: 'Go SDK for AI agent tracing', blurb: 'context.Context throughout, standard library only.' },
      { href: '/docs/sdks/kotlin', title: 'Kotlin', head: 'Kotlin SDK for AI agent tracing', blurb: 'Coroutine context and structured concurrency.' },
      { href: '/docs/sdks/elixir', title: 'Elixir', head: 'Elixir SDK for AI agent tracing', blurb: 'A GenServer worker and no dependencies.' },
    ],
  },
  {
    legend: 'Operate',
    entries: [
      { href: '/docs/searching', title: 'Finding a run', head: 'Search LLM prompts, answers and traces', blurb: 'Full-text search over prompts and answers, and every filter.' },
      { href: '/docs/queries', title: 'Queries and dashboards', head: 'Trace queries and dashboards for AI agents', blurb: 'Filter with and, or and not, count by any field, and keep the answers on a dashboard.' },
      { href: '/docs/cost', title: 'Cost accounting', head: 'LLM cost tracking: how calls are priced', blurb: 'How a call is priced, and how to use your own rates.' },
      { href: '/docs/evaluation', title: 'Scores and feedback', head: 'LLM scores, user feedback and review queues', blurb: 'Machine scores, human feedback and the review queue.' },
      { href: '/docs/aspects', title: 'Aspect notes', head: 'Aspect notes: one sentence about each run', blurb: 'One sentence about each finished run, written by your model.' },
      { href: '/docs/themes', title: 'Themes and snapshots', head: 'Themes: group agent runs by shared wording', blurb: 'Aspect notes grouped by shared wording, over time.' },
      { href: '/docs/prompts', title: 'Prompts', head: 'Prompt versioning with labels and rollback', blurb: 'Versioned prompts with labels, fetched by the SDKs and linked to the steps that ran them.' },
      { href: '/docs/datasets', title: 'Datasets', head: 'Datasets: capture, import and freeze test cases', blurb: 'The cases an agent has to pass: capture, import, check, edit and freeze them.' },
      { href: '/docs/testing', title: 'Regression testing', head: 'Regression testing for AI agents', blurb: 'Capture failed runs as cases, and score runs with code, a judge or your own scorers.' },
      { href: '/docs/experiments', title: 'Experiments', head: 'LLM experiments: compare two versions', blurb: 'Run a dataset through your code or a workflow, and compare two versions.' },
      { href: '/docs/alerting', title: 'Monitors and alerts', head: 'LLM monitoring with Slack and PagerDuty alerts', blurb: 'Watch a number, and tell Slack, PagerDuty, email or a webhook when it moves.' },
      { href: '/docs/privacy', title: 'Redaction and retention', head: 'PII redaction and retention for LLM traces', blurb: 'What is redacted before storage, how long data stays, and how to erase one person.' },
      { href: '/docs/sampling', title: 'Sampling', head: 'Trace sampling: rates, head and tail decisions', blurb: 'Keep a fraction of traces, each one whole.' },
    ],
  },
  {
    legend: 'Deploy',
    entries: [
      { href: '/deploy', title: 'Docker and Kubernetes', head: 'Deploy on Docker and Kubernetes with Helm', blurb: 'Docker, Compose, manifests, the Helm chart, and the keys to set.' },
      { href: '/docs/configuration', title: 'Configuration', head: 'Configuration: every flag and variable', blurb: 'Every flag, environment variable and config file key.' },
      { href: '/docs/accounts', title: 'Accounts and organisations', head: 'Accounts, roles, single sign-on and SCIM', blurb: 'Roles, single sign-on, SCIM, two-step log-in and quotas.' },
      { href: '/docs/operations', title: 'Running it', head: 'Run it in production: backups and upgrades', blurb: 'Probes, metrics, backups, upgrades and sizing.' },
      { href: '/docs/forwarding', title: 'Forwarding', head: 'Forward LLM traces to Langfuse or Datadog', blurb: 'Copy what mcpd stores to Langfuse, Datadog or any OTLP receiver.' },
      { href: '/docs/relay', title: 'Relay and regions', head: 'Relay: collect traces in each region', blurb: 'A collector in each region that spools and fails over.' },
      { href: '/docs/security', title: 'Security', head: 'Security: storage, keys and access', blurb: 'What is stored, what leaves the machine, and who can read it.' },
    ],
  },
  {
    legend: 'Reference',
    entries: [
      { href: '/docs/reference/data-model', title: 'Data model', head: 'Data model: every entity and field', blurb: 'Every entity and field.' },
      { href: '/docs/reference/api', title: 'HTTP API', head: 'HTTP API reference: every endpoint', blurb: 'Every endpoint.' },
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
