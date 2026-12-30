/**
 * The glossary at `/glossary`: the words of LLM and agent observability, each
 * with the page that has the detail. The definitions follow the documentation,
 * mostly `/docs/concepts`.
 */
export interface Term {
  /** The anchor on the page. */
  id: string
  name: string
  /** Other names a reader may know it by. */
  also?: string[]
  text: string
  more: { label: string; href: string }
}

export interface TermGroup {
  title: string
  terms: Term[]
}

export const GLOSSARY: TermGroup[] = [
  {
    title: 'Tracing',
    terms: [
      {
        id: 'agent-observability',
        name: 'Agent observability',
        also: ['LLM observability', 'AI agent monitoring'],
        text: 'Recording what an AI agent did in enough detail to explain its answer: every model call, tool call and retrieval, with the exact prompt, the reply, the time and the cost. Uptime and error rates are not enough for an agent, because a wrong answer usually returns without an error.',
        more: { label: 'Debug an agent with traces', href: '/use-cases/debug-ai-agents' },
      },
      {
        id: 'trace',
        name: 'Trace',
        also: ['Run'],
        text: 'Every span of one run, joined by a 128-bit trace id. The parent ids give it the shape of a tree: a tool call made inside a model step is a child of that step.',
        more: { label: 'Traces and spans', href: '/docs/concepts' },
      },
      {
        id: 'span',
        name: 'Span',
        text: 'One unit of work in a trace, such as a model call or a database lookup. It has a name, a kind, a start time, a status and usually an end time. A model span also carries the prompt, the answer, the tokens and the cost.',
        more: { label: 'What a span holds', href: '/docs/concepts' },
      },
      {
        id: 'root-span',
        name: 'Root span',
        text: 'The span with no parent, normally the agent run itself. The trace takes its name and tags from it, and the trace is complete when the root has ended and no other span is open.',
        more: { label: 'Root spans and event spans', href: '/docs/concepts' },
      },
      {
        id: 'session',
        name: 'Session',
        also: ['Conversation', 'Thread'],
        text: 'The traces that belong to one conversation with a user. A complaint is usually about a conversation, so each turn needs the same session id for you to find the others.',
        more: { label: 'Group traces into conversations', href: '/docs/guides/trace-chat-conversations' },
      },
      {
        id: 'tool-call',
        name: 'Tool call',
        also: ['Function call'],
        text: 'A request from the model to run a function, with arguments the model wrote. The result goes into the next prompt. Most agent failures that raise no error start here, with a wrong argument or with a result the model misread.',
        more: { label: 'Fix a tool call loop', href: '/blog/agent-tool-call-loop' },
      },
      {
        id: 'time-to-first-token',
        name: 'Time to first token',
        also: ['TTFT'],
        text: 'How long a user waits before a streamed answer starts. A trace shows it as the gap between the start of the model span and its first chunk.',
        more: { label: 'The levels of a model span', href: '/docs/concepts' },
      },
    ],
  },
  {
    title: 'OpenTelemetry',
    terms: [
      {
        id: 'opentelemetry',
        name: 'OpenTelemetry',
        also: ['OTel'],
        text: 'The open standard for traces, metrics and logs. Code instrumented with it can send the same data to any backend that accepts it, so changing the backend is a change of endpoint.',
        more: { label: 'Send OpenTelemetry to mcpd', href: '/docs/opentelemetry' },
      },
      {
        id: 'otlp',
        name: 'OTLP',
        also: ['OpenTelemetry Protocol'],
        text: 'The protocol that carries OpenTelemetry data. It runs over gRPC or over HTTP, and the HTTP form takes Protobuf or JSON. The variable OTEL_EXPORTER_OTLP_ENDPOINT says where an exporter sends it.',
        more: { label: 'Set the OTLP endpoint', href: '/blog/otel-otlp-endpoint-http-json' },
      },
      {
        id: 'genai-conventions',
        name: 'GenAI semantic conventions',
        also: ['gen_ai attributes'],
        text: 'The attribute names OpenTelemetry defines for model calls, such as gen_ai.request.model and gen_ai.usage.input_tokens. They let a backend price and group a call without knowing which library made it.',
        more: { label: 'Check your own spans', href: '/tools/otel-span-checker' },
      },
      {
        id: 'openinference',
        name: 'OpenInference',
        text: 'A second set of attribute names for model calls, started by Arize, with an llm. prefix. Many framework instrumentations write it. A backend that reads both sets needs no translation step.',
        more: { label: 'Conventions mcpd reads', href: '/docs/opentelemetry' },
      },
      {
        id: 'collector',
        name: 'Collector',
        text: 'A process between your services and the backend that receives telemetry, batches it, can filter or redact it, and sends it on.',
        more: { label: 'A Collector for LLM traces', href: '/blog/opentelemetry-collector-llm-traces' },
      },
      {
        id: 'head-sampling',
        name: 'Head sampling',
        text: 'Deciding whether to keep a trace when it starts, from its id alone. It needs no memory and treats failures like everything else: at a rate of one in ten, nine failed runs in ten are lost.',
        more: { label: 'Sampling strategies', href: '/docs/sampling' },
      },
      {
        id: 'tail-sampling',
        name: 'Tail sampling',
        text: 'Deciding after the run has finished, so that every failed and every slow run can be kept whatever the rate is. The price is memory, because each open trace has to be held until it ends.',
        more: { label: 'Configure tail sampling', href: '/blog/tail-sampling-llm-traces' },
      },
    ],
  },
  {
    title: 'Tokens and cost',
    terms: [
      {
        id: 'token',
        name: 'Token',
        text: 'The unit a model reads and writes, and the unit providers bill. A token is a word or a piece of one. Input and output tokens usually have different prices, and output is rarely the cheaper one.',
        more: { label: 'Compare token prices', href: '/llm-pricing' },
      },
      {
        id: 'cached-tokens',
        name: 'Cached tokens',
        also: ['Prompt caching'],
        text: 'Input tokens the provider has already processed in an earlier call and bills at a lower rate. The input total a provider reports can include them, so a cost that ignores the difference is too high.',
        more: { label: 'How cached tokens are priced', href: '/docs/cost' },
      },
      {
        id: 'price-book',
        name: 'Price book',
        text: 'The table of rates used to turn token counts into money. mcpd applies it once, when a call arrives, so an old run keeps the price that was true that day. A model that is not in the book has no cost, which is different from a cost of zero.',
        more: { label: 'Use your own rates', href: '/docs/cost' },
      },
      {
        id: 'context-window',
        name: 'Context window',
        text: 'The most tokens a model accepts in one call, the prompt and the answer together. An agent that sends its whole history again at each step fills it, and pays for the same text each time.',
        more: { label: 'Why an LLM bill grows', href: '/blog/llm-bill-high' },
      },
    ],
  },
  {
    title: 'Evaluation',
    terms: [
      {
        id: 'scorer',
        name: 'Scorer',
        also: ['Evaluator'],
        text: 'Something that gives a run a number: a regular expression, a schema check, a latency budget or a judge model. The number needs its scale beside it, because 0.7 on its own compares with nothing.',
        more: { label: 'Scorers without a model', href: '/blog/deterministic-scorers-llm-output' },
      },
      {
        id: 'llm-as-a-judge',
        name: 'LLM as a judge',
        text: 'Using a model to grade the output of another. It handles questions a rule cannot, such as whether an answer is supported by its sources. Check it against ratings from people before you trust it, and again after you change its prompt.',
        more: { label: 'Set up a judge you can trust', href: '/blog/llm-judge-scoring' },
      },
      {
        id: 'faithfulness',
        name: 'Faithfulness',
        also: ['Groundedness'],
        text: 'The share of the claims in an answer that the retrieved context supports. The claims that the context contradicts are counted apart, as hallucination.',
        more: { label: 'Built-in rubrics', href: '/docs/testing' },
      },
      {
        id: 'dataset',
        name: 'Evaluation dataset',
        also: ['Golden dataset'],
        text: 'A fixed list of cases an agent has to pass, each with an input and often an expected answer. The most useful cases are real runs that went wrong.',
        more: { label: 'Build one from real runs', href: '/blog/llm-evaluation-dataset' },
      },
      {
        id: 'experiment',
        name: 'Experiment',
        text: 'One version of an agent run over a dataset, with a score for every case. Two experiments over the same dataset version show whether a change helped.',
        more: { label: 'Run an experiment', href: '/docs/experiments' },
      },
      {
        id: 'regression-test',
        name: 'Regression test',
        text: 'A check that a change did not break what worked before. For an agent it compares scores between two versions and allows for chance, because the same prompt can give two different answers.',
        more: { label: 'Regression tests in GitHub Actions', href: '/docs/guides/llm-regression-tests-github-actions' },
      },
      {
        id: 'feedback',
        name: 'Feedback',
        text: 'What a person thought of a run: a thumbs-down, a rating or a corrected answer. Keep it apart from scores. A run that a judge gave 0.9 and a customer disliked is one you want to read.',
        more: { label: 'Collect feedback in your product', href: '/docs/guides/collect-user-feedback' },
      },
      {
        id: 'prompt-version',
        name: 'Prompt version',
        text: 'A numbered, stored copy of a prompt. A label such as production points at one version, so moving the label releases a prompt or rolls it back without a deploy.',
        more: { label: 'Version and label prompts', href: '/docs/prompts' },
      },
    ],
  },
  {
    title: 'Running agents',
    terms: [
      {
        id: 'durable-execution',
        name: 'Durable execution',
        also: ['Durable workflow'],
        text: 'Running a job so that it survives a crash or a deploy. The state between steps is stored outside the process, and another process continues from the last finished step.',
        more: { label: 'Durable execution for agents', href: '/use-cases/durable-ai-agents' },
      },
      {
        id: 'worker',
        name: 'Worker',
        text: 'The process that runs the steps of a workflow. In mcpd it is your own process: it claims one step at a time and keeps your code, your tools and your model keys.',
        more: { label: 'Run a worker', href: '/docs/workers' },
      },
      {
        id: 'lease',
        name: 'Lease',
        text: 'One attempt at a step, held by one worker for a limited time. The worker extends it with heartbeats. When the heartbeats stop, the lease runs out and another worker can take the step.',
        more: { label: 'Leases and heartbeats', href: '/docs/workers' },
      },
      {
        id: 'idempotency',
        name: 'Idempotency',
        text: 'The property of an action that has the same result when it runs twice. A refund needs it, because a retried step can send the same request again. A key that stays the same across retries lets the other side recognise the repeat.',
        more: { label: 'Retries and side effects', href: '/docs/workflows' },
      },
      {
        id: 'human-in-the-loop',
        name: 'Human in the loop',
        text: 'A point where an agent waits for a person before it acts, for example before it pays or deletes something. The wait can take days, so the run has to be stored while it lasts.',
        more: { label: 'Add an approval step', href: '/docs/guides/human-approval-step' },
      },
      {
        id: 'guardrail',
        name: 'Guardrail',
        text: 'A check on the input or the output of a model that can stop or change a run, such as a filter for personal data. A scorer only records a number.',
        more: { label: 'Span kinds', href: '/docs/concepts' },
      },
      {
        id: 'mcp',
        name: 'Model Context Protocol',
        also: ['MCP'],
        text: 'An open protocol that gives a model access to tools and data through a server. An MCP tool that fails can still answer with HTTP 200, so the error shows in the trace and not in the status code.',
        more: { label: 'Trace MCP calls', href: '/blog/model-context-protocol-observability' },
      },
    ],
  },
  {
    title: 'Alerts and data protection',
    terms: [
      {
        id: 'monitor',
        name: 'Monitor',
        text: 'A condition checked on a timer, such as an error rate above 5% in the last five minutes. mcpd reports it once when it starts and once when it ends.',
        more: { label: 'Monitors and alerts', href: '/docs/alerting' },
      },
      {
        id: 'slo',
        name: 'Service level objective',
        also: ['SLO', 'Error budget'],
        text: 'A target for the share of runs that must be good over a period, such as 99% in 30 days. The error budget is the share that may fail, and an alert on how fast it is used catches a slow leak that a threshold misses.',
        more: { label: 'Objectives and burn rates', href: '/docs/alerting' },
      },
      {
        id: 'redaction',
        name: 'Redaction',
        text: 'Removing or masking secrets and personal data in a trace. Done before the data is written, it keeps the value out of the database, its log and its backups.',
        more: { label: 'Redaction rules', href: '/docs/privacy' },
      },
      {
        id: 'retention',
        name: 'Retention',
        text: 'How long traces are kept before they are deleted. Prompts can hold personal data, so the period belongs in a privacy policy as well as in the configuration.',
        more: { label: 'Retention and erasure', href: '/docs/privacy' },
      },
    ],
  },
]

export const TERMS = GLOSSARY.flatMap((g) => g.terms)
