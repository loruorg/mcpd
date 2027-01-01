/**
 * The use-case pages at `/use-cases/<slug>`.
 *
 * Each one is also the head of a topic: it links the documentation, the guides
 * and the articles about its job, and a blog post links back to it. `match`
 * finds the topic of a post from its slug and tags, so a new post joins its
 * topic without an edit here.
 */
export type Shot = 'trace' | 'conversation' | 'monitors' | 'workflow' | 'runs' | 'search' | 'spend' | 'scores'

export interface UseCase {
  slug: string
  /** The short name, for links and breadcrumbs. */
  name: string
  /** The H1. */
  title: string
  /** The `<title>`, 53 characters at most. */
  head: string
  description: string
  lede: string
  /** The job in order, each step with the page that explains it. */
  steps: { title: string; text: string; link?: { label: string; href: string } }[]
  shot: Shot
  shotAlt: string
  shotCaption: string
  faq: { q: string; a: string }[]
  /** Guides by slug. */
  guides: string[]
  /** The other pages to read, with the text of the link. */
  read: { label: string; href: string }[]
  match: RegExp
}

export const USE_CASES: UseCase[] = [
  {
    slug: 'debug-ai-agents',
    name: 'Debug AI agents',
    title: 'Debug AI agents in production',
    head: 'Debug AI agents in production with traces',
    description:
      'Find the run behind a complaint, read every prompt, tool call and answer in it, and see which step went wrong. Open source, over OpenTelemetry.',
    lede: 'A customer got a wrong answer. Search for what the agent said, open that run, and read each step from the top until one of them stops making sense.',
    steps: [
      {
        title: 'Record every step of the agent',
        text: 'Point an OpenTelemetry exporter at mcpd, or add one of the six SDKs. Each model call, tool call and retrieval arrives with its input, output, tokens, time and cost.',
        link: { label: 'Send OpenTelemetry', href: '/docs/opentelemetry' },
      },
      {
        title: 'Find the run by its text',
        text: 'A complaint rarely comes with a trace id. Search the prompts and answers for a phrase from the message, or filter by user, session, error, duration or number of steps.',
        link: { label: 'Finding a run', href: '/docs/searching' },
      },
      {
        title: 'Read the run from the top',
        text: 'The waterfall shows what ran and for how long, and the conversation shows what the model was told. The first step whose input is already wrong is where to look. The steps after it only pass the mistake on.',
      },
      {
        title: 'Ask who else was affected',
        text: 'Search for the same tool error or the same sentence across all runs. The count says whether you have one bad answer or a hundred.',
        link: { label: 'Queries and dashboards', href: '/docs/queries' },
      },
      {
        title: 'Keep the run as a test',
        text: 'Add it to a dataset with the answer you wanted. The next version of the agent has to pass it before you release.',
        link: { label: 'Regression testing', href: '/docs/testing' },
      },
    ],
    shot: 'trace',
    shotAlt: 'A run in mcpd: a waterfall of model calls and failed order lookups, with the time and cost of each step',
    shotCaption: 'A support agent promised a delivery on Friday. All three order lookups before that answer had failed.',
    faq: [
      { q: 'Do I need to change my agent?', a: 'No, if it already exports OpenTelemetry. Set the endpoint and the key. Without instrumentation, add the one for your framework or use an SDK.' },
      { q: 'Can I see the exact prompt?', a: 'Yes, as it was sent, with the tool results that were put into it. Secrets are removed before anything is stored.' },
      { q: 'What happens to the agent when mcpd is down?', a: 'It keeps running. Model calls never pass through mcpd, and an SDK drops what it cannot deliver.' },
      { q: 'Can my coding agent read the traces?', a: 'Yes. mcpd has an MCP server with read-only tools, so Claude Code or Cursor can find a run and read it.' },
    ],
    guides: ['trace-chat-conversations', 'read-traces-in-claude-code', 'log-openai-api-calls'],
    read: [
      { label: 'Connect the tools you already use', href: '/integrations' },
      { label: 'Read a Claude Code session step by step', href: '/integrations/claude-code' },
      { label: 'Find one bad run without a trace id', href: '/blog/find-one-bad-agent-run' },
      { label: 'Why an agent works locally and fails in production', href: '/blog/agent-works-locally-fails-production' },
      { label: 'Stop a tool call loop', href: '/blog/agent-tool-call-loop' },
      { label: 'Debug an MCP agent', href: '/blog/mcp-agent-debugging' },
    ],
    match: /debug|loop|bad-agent-run|works-locally|mcp-|model-context/,
  },
  {
    slug: 'ai-agent-monitoring',
    name: 'Monitor AI agents',
    title: 'Monitor AI agents and get alerts',
    head: 'AI agent monitoring with alerts to Slack',
    description:
      'Watch the error rate, latency, cost and scores of your AI agents, and get one alert in Slack, PagerDuty, email or a webhook when one of them moves.',
    lede: 'An agent can return HTTP 200 all day while one of its tools is broken. Monitors read the runs themselves, so the alert names the tool, the model or the agent that changed.',
    steps: [
      {
        title: 'Choose what to watch',
        text: 'Error rate, 95th percentile latency, spend, the mean of a scorer, the number of runs, or your own query. A monitor can judge each agent, tool or model apart, so one broken tool among twenty still raises an alert.',
        link: { label: 'Every watch', href: '/docs/alerting' },
      },
      {
        title: 'Try it on past data',
        text: 'The form runs the monitor over the last day, week or month and shows the alerts you would have had. Nothing is saved or sent while you try it.',
      },
      {
        title: 'Send the alert where people look',
        text: 'Slack, PagerDuty, email or a signed webhook. You get one message when the condition starts and one when it ends.',
        link: { label: 'Alerts in Slack', href: '/docs/guides/slack-alerts' },
      },
      {
        title: 'Watch for silence and for odd runs',
        text: 'When traffic stops, a standing alert stays open, because an agent that no longer answers has not recovered. For workflows, a monitor can also report a run that took far more steps than usual.',
      },
      {
        title: 'Add a service level objective',
        text: 'An objective over 30 days catches the slow leak that no threshold sees, and tells you how fast the error budget is going.',
      },
    ],
    shot: 'monitors',
    shotAlt: 'The Monitors screen of mcpd: a monitor on failing tools is alerting, and three on quality, spend and latency are fine',
    shotCaption: 'One monitor watches every tool. It names lookup_order, which fails 44% of its calls.',
    faq: [
      { q: 'What do I need to monitor an AI agent?', a: 'Instrumentation that sends OpenTelemetry, which most agent frameworks have, and a backend that stores the prompts and the cost beside the timings. mcpd is one. The comparison page has the prices and licences of the others.' },
      { q: 'How is this different from an APM tool?', a: 'An APM tool sees requests, status codes and durations. mcpd also stores what the model read and wrote, so it can alert on the quality of answers and you can open the run behind an alert.' },
      { q: 'Will I get an alert for every failed run?', a: 'No. A monitor reports a change of state, once at the start and once at the end. By default it also waits until the window holds twenty runs.' },
      { q: 'Can I alert on answer quality?', a: 'Yes. Score live runs with a rule or a judge model, and watch the mean of that scorer.' },
      { q: 'Can alerts go to more than one place?', a: 'Yes. Destinations are set up once and each monitor names the ones it uses.' },
    ],
    guides: ['slack-alerts', 'collect-user-feedback', 'llm-cost-per-user'],
    read: [
      { label: 'Put cost and failures in Grafana', href: '/integrations/grafana' },
      { label: 'Set a budget alert for an agent', href: '/blog/ai-agent-cost-budget-alert' },
      { label: 'Detect an agent stuck in a loop', href: '/blog/ai-agent-infinite-loop-detection' },
      { label: 'Monitoring in a single binary', href: '/blog/single-binary-agent-monitoring' },
      { label: 'What an agent observability platform records', href: '/blog/agent-observability-platform' },
    ],
    match: /monitor|alert|observability-platform/,
  },
  {
    slug: 'llm-cost-tracking',
    name: 'Track LLM costs',
    title: 'Track LLM costs down to one step',
    head: 'LLM cost tracking per run, user and model',
    description:
      'See what each run, user, model and project costs, with cached tokens priced apart, and get an alert before the bill arrives. Free to host yourself.',
    lede: 'A provider invoice has one total. mcpd prices every model call when it arrives, so you can go from the total to the project, the user, the run and the step that spent it.',
    steps: [
      {
        title: 'Price each call as it arrives',
        text: 'The price book knows the rates of input, output, cached and reasoning tokens, and the tiers for long prompts. An old run keeps the price of its day when the rates change.',
        link: { label: 'How a call is priced', href: '/docs/cost' },
      },
      {
        title: 'Break the spend down',
        text: 'Group it by model, provider, agent, user, session or environment. Then sort the runs by cost and open the first one.',
        link: { label: 'Cost per user', href: '/docs/guides/llm-cost-per-user' },
      },
      {
        title: 'Look for the usual causes',
        text: 'A loop that calls the same tool eight times, a history that is sent again at every step, a cache that never hits, or a large model on a small job.',
        link: { label: 'Find the cause of a cost spike', href: '/blog/llm-cost-spike-root-cause' },
      },
      {
        title: 'Set an alert and a ceiling',
        text: 'A cost monitor tells you when the spend in a window passes a number. A durable workflow can also have a ceiling and stop when a run reaches it.',
        link: { label: 'Budget alerts', href: '/blog/ai-agent-cost-budget-alert' },
      },
    ],
    shot: 'spend',
    shotAlt: 'The Spend screen of mcpd: total spend, tokens and failed runs, a chart by hour, and the spend of each model',
    shotCaption: 'One day of test runs on four models.',
    faq: [
      { q: 'Which prices does mcpd use?', a: 'A built-in book with the public rates of the providers and gateways it knows. You can load your own rates when you have a contract.' },
      { q: 'What happens with a model it does not know?', a: 'The call is stored without a cost. It is not counted as free, so a total never looks lower than it is without a sign.' },
      { q: 'Are cached tokens counted twice?', a: 'No. Providers include them in the input total, and mcpd takes them out and prices them at their own rate.' },
      { q: 'Does it work with self-hosted models?', a: 'Yes. Tokens are recorded for any model, and you can give yours a rate.' },
    ],
    guides: ['llm-cost-per-user', 'log-openai-api-calls', 'slack-alerts'],
    read: [
      { label: 'Record every call through LiteLLM', href: '/integrations/litellm' },
      { label: 'Record what OpenRouter charged', href: '/integrations/openrouter' },
      { label: 'LLM cost calculator', href: '/tools/llm-cost-calculator' },
      { label: 'LLM API prices compared', href: '/llm-pricing' },
      { label: 'Why an LLM bill is high', href: '/blog/llm-bill-high' },
      { label: 'Cost per project', href: '/blog/llm-cost-per-project' },
    ],
    match: /cost|bill|token/,
  },
  {
    slug: 'evaluate-ai-agents',
    name: 'Evaluate AI agents',
    title: 'Evaluate AI agents before each release',
    head: 'AI agent evaluation: datasets, scorers, judges',
    description:
      'Turn failed production runs into test cases, score each version of an agent with rules or a judge model, and fail the build when a score drops.',
    lede: 'A prompt change that fixes one answer can break ten others. Run both versions over the same cases, and compare the scores before you release.',
    steps: [
      {
        title: 'Build a dataset from real runs',
        text: 'Pick runs that failed or that a customer disliked, and write the answer you wanted. You can also import a CSV or a JSONL file. Freeze a version, so that two experiments compare the same cases.',
        link: { label: 'Datasets', href: '/docs/datasets' },
      },
      {
        title: 'Choose the scorers',
        text: 'Use a rule wherever a rule can decide: an exact match, a JSON schema, a latency budget, no repeated tool calls. Use a judge model, with your own key, for the rest.',
        link: { label: 'Scorers and judges', href: '/docs/testing' },
      },
      {
        title: 'Run the experiment',
        text: 'Call your own function once per case from any of the six SDKs, or let mcpd start a workflow run for each case. Tool mocks keep a test from sending a real refund.',
        link: { label: 'Experiments', href: '/docs/experiments' },
      },
      {
        title: 'Compare with the version in production',
        text: 'The comparison shows the difference of each score with a 95% interval. When the sample is too small to decide, it says so.',
      },
      {
        title: 'Put it in CI',
        text: 'The command mcpd eval fails the job when the new version is worse than the baseline.',
        link: { label: 'GitHub Actions setup', href: '/docs/guides/llm-regression-tests-github-actions' },
      },
    ],
    shot: 'scores',
    shotAlt: 'The Evaluations screen of mcpd with the mean of five scorers over seven days',
    shotCaption: 'Five scorers over a week. Answer relevance and faithfulness come from a judge model, the others from rules.',
    faq: [
      { q: 'What is the best way to test an AI agent?', a: 'Keep the runs that failed as cases. Score each new version on them, with rules for what can be checked and a judge model for the rest, and read the runs whose score fell. Then score a share of live traffic, because users ask what no dataset has.' },
      { q: 'How many cases do I need?', a: 'Start with the failures you have and add each new one. With fewer than twenty scored cases on a side, the comparison says that it cannot decide.' },
      { q: 'Can I evaluate runs in production?', a: 'Yes. A scoring rule can score live runs, or a share of them, as they finish.' },
      { q: 'Which judge models can I use?', a: 'Any that answers the OpenAI chat-completions format: a hosted provider, OpenRouter, or a local model on Ollama or vLLM.' },
      { q: 'Are human ratings mixed with scores?', a: 'No. Feedback from people is stored apart, so you can check the judge against it.' },
    ],
    guides: ['llm-regression-tests-github-actions', 'collect-user-feedback', 'trace-langchain-agents'],
    read: [
      { label: 'Test an agent in GitHub Actions', href: '/integrations/github-actions' },
      { label: 'Test an agent with pytest', href: '/integrations/pytest' },
      { label: 'Build an evaluation dataset', href: '/blog/llm-evaluation-dataset' },
      { label: 'Trust an LLM judge', href: '/blog/llm-judge-scoring' },
      { label: 'Scorers that call no model', href: '/blog/deterministic-scorers-llm-output' },
      { label: 'Dataset and judge templates', href: '/templates' },
    ],
    match: /eval|judge|scor|feedback|comparison$|prompt-version/,
  },
  {
    slug: 'durable-ai-agents',
    name: 'Durable AI agents',
    title: 'Durable execution for AI agents',
    head: 'Durable execution for AI agents, open source',
    description:
      'Run agent jobs that survive crashes, deploys and week-long waits. mcpd keeps the state, retries and timers, and your own code runs every step.',
    lede: 'An agent that works for an hour or waits a day for an approval outlives the process that started it. mcpd stores the run between its steps, and any of your workers can continue it.',
    steps: [
      {
        title: 'Write the steps in your own code',
        text: 'Each step is a function in TypeScript, Python, Rust, Go, Kotlin or Elixir. The graph goes to the daemon, and the code and the model keys stay with you.',
        link: { label: 'Write a workflow', href: '/docs/workflows' },
      },
      {
        title: 'Start a worker',
        text: 'It claims one step at a time and sends heartbeats while the step runs. When it dies, its lease runs out and another worker takes the step.',
        link: { label: 'Workers', href: '/docs/workers' },
      },
      {
        title: 'Wait without a process',
        text: 'A run can sleep until a date or wait for an event, such as a click on an approval button. No process is alive during the wait, so a deploy does not end it.',
        link: { label: 'Human approval step', href: '/docs/guides/human-approval-step' },
      },
      {
        title: 'Limit what a run may spend',
        text: 'A definition can have a ceiling on cost, steps and time. A step with a side effect can be set to run at most once.',
      },
      {
        title: 'Read a run like any trace',
        text: 'Each step is a span with its input, output and cost. You can search and score workflow runs, and run a finished one again from any step.',
        link: { label: 'Runs', href: '/docs/runs' },
      },
    ],
    shot: 'workflow',
    shotAlt: 'A refund workflow run in mcpd that waits for an approval, with buttons to approve or reject it',
    shotCaption: 'A refund that waits for a person. No process is alive while it waits.',
    faq: [
      { q: 'Do I need a queue or a database?', a: 'No. The daemon keeps the state in its own SQLite file, or in Postgres when you set it.' },
      { q: 'Does mcpd call the model?', a: 'No. Your worker makes every model and tool call with your own keys.' },
      { q: 'Can a step run twice?', a: 'By default a lost step is offered again, so make it safe to repeat. Mark a step at_most_once when it must not run again.' },
      { q: 'How does it compare with Temporal?', a: 'Temporal is the larger engine and does more for general workflows. mcpd is one binary that also stores prompts, tokens, cost and scores for each step. The comparison page has the prices and limits of both.' },
    ],
    guides: ['human-approval-step', 'read-traces-in-claude-code', 'slack-alerts'],
    read: [
      { label: 'Debug a durable workflow', href: '/blog/durable-workflow-debugging' },
      { label: 'Track the state of a workflow', href: '/blog/agent-workflow-state-tracking' },
      { label: 'mcpd and Temporal compared', href: '/compare/temporal' },
      { label: 'mcpd and Inngest compared', href: '/compare/inngest' },
    ],
    match: /workflow|durable|(?:langgraph$)/,
  },
  {
    slug: 'self-hosted-llm-observability',
    name: 'Self-hosted observability',
    title: 'Self-hosted LLM observability',
    head: 'Self-hosted LLM observability in one binary',
    description:
      'Keep prompts and traces on your own servers: one Apache-2.0 binary with SQLite, Postgres or ClickHouse, SSO, SCIM, an audit log and no telemetry.',
    lede: 'Prompts hold customer names, contracts and medical questions. Run mcpd inside your own network, and none of it goes to another company.',
    steps: [
      {
        title: 'Start one process',
        text: 'One binary holds the ingest, the storage and the interface. The Docker image and the Helm chart run the same binary on a cluster.',
        link: { label: 'Docker and Kubernetes', href: '/deploy' },
      },
      {
        title: 'Choose the storage',
        text: 'SQLite needs no server and is the default. Move to Postgres or ClickHouse when a team shares the instance or the volume grows.',
        link: { label: 'When ClickHouse is worth it', href: '/blog/clickhouse-llm-traces' },
      },
      {
        title: 'Remove secrets before they are stored',
        text: 'Redaction runs before the write. It masks keys and passwords, hashes user ids, and finds credentials pasted into the middle of a prompt.',
        link: { label: 'Redaction and retention', href: '/docs/privacy' },
      },
      {
        title: 'Decide who can read what',
        text: 'Projects, scoped API keys and roles. Single sign-on with any OpenID Connect provider, SCIM and the audit log are in the free version.',
        link: { label: 'Accounts and roles', href: '/docs/accounts' },
      },
      {
        title: 'Answer an erasure request',
        text: 'One call deletes what is stored about one person. Retention deletes the rest after the number of days you set.',
        link: { label: 'LLM traces and the GDPR', href: '/blog/llm-trace-gdpr' },
      },
    ],
    shot: 'runs',
    shotAlt: 'The Runs screen of a self-hosted mcpd: runs of four agents with their status, duration, steps, cost and tokens',
    shotCaption: 'Four agents on one local instance.',
    faq: [
      { q: 'Is the self-hosted version limited?', a: 'No. It has every feature, no event limit and no licence key.' },
      { q: 'Does it send telemetry?', a: 'No. A daemon that you run sends nothing anywhere unless you configure it to.' },
      { q: 'Does it run without internet access?', a: 'Yes. The interface and the price book are inside the binary. Alerts, a judge model and forwarding connect only to the addresses you give them.' },
      { q: 'Can I move from Langfuse or LangSmith?', a: 'Yes. mcpd import copies traces, scores and feedback from both.' },
    ],
    guides: ['log-openai-api-calls', 'trace-langchain-agents', 'llm-cost-per-user'],
    read: [
      { label: 'Tracing on Postgres', href: '/blog/self-hosted-llm-tracing-postgres' },
      { label: 'Tracing on Kubernetes', href: '/blog/llm-tracing-kubernetes' },
      { label: 'What an LLM audit log records', href: '/blog/llm-audit-log' },
      { label: 'Self-hosting costs of other tools', href: '/compare' },
    ],
    match: /self-hosted|sqlite|postgres|clickhouse|kubernetes|gdpr|audit|sso|single-binary|without-database|licen/,
  },
]

export const useCasePath = (slug: string) => `/use-cases/${slug}`

/** The topic of a blog post, or undefined when it fits none. */
export const topicOf = (postSlug: string) => USE_CASES.find((u) => u.match.test(postSlug))
