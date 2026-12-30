/**
 * Pages for a reader who wants to leave a product or is choosing one.
 *
 * A search has one page. Where an article on the blog already answers it, the
 * entry links the article and there is no page here.
 */
import { postPath } from '@/lib/blog'

export interface Alternative {
  slug: string
  label: string
  href: string
}

export interface AlternativePage {
  slug: string
  /** Why people look for another tool, from facts in `compare.ts`. */
  why: string[]
  /** Which product fits which need, as slugs of `RIVALS`, or `mcpd`. */
  picks: { need: string; slug: string; text: string }[]
  /** When to stay. */
  stay: string
  /** How to change over. */
  change: string
  faq: { q: string; a: string }[]
}

export const ALTERNATIVE_PAGES: AlternativePage[] = [
  {
    slug: 'braintrust',
    why: [
      'The first paid plan is $249 a month, with 5 GB and 50,000 scores. There is nothing between it and the free plan.',
      'It is closed source, and you can host only the data plane. The interface and the sign-in stay with Braintrust.',
      'Scores cost extra, $2.50 for each 1,000 over the included ones, so a team that scores every run pays for it.',
    ],
    picks: [
      { need: 'You want to host all of it', slug: 'mcpd', text: 'One Apache-2.0 binary with datasets, scorers, experiments and a CI check. Single sign-on, SCIM and the audit log are in the free version, and a score is one event.' },
      { need: 'You want the largest open-source community', slug: 'langfuse', text: 'Tracing, prompts and evaluation with many ready-made integrations. Hosting it takes PostgreSQL, ClickHouse, Redis and object storage.' },
      { need: 'You want the lowest price for each span', slug: 'opik', text: 'Its Pro plan is $19 with 100,000 spans. It can also rewrite prompts for you. The version you host has no user accounts.' },
      { need: 'Your evaluation lives in Python notebooks', slug: 'arize-phoenix', text: 'A free server in one container with strong evaluation notebooks. Its licence, the Elastic License 2.0, forbids offering it as a service.' },
    ],
    stay: 'Stay with Braintrust when people who do not write code run most of your evaluations. Its playground and its review screens are made for them.',
    change: 'Export your datasets as CSV or JSON lines and import them into the new tool. Then point the OpenTelemetry exporter at it. Keep both running for a week, and compare the scores of the same runs.',
    faq: [
      { q: 'Is there an open-source alternative to Braintrust?', a: 'Yes. mcpd and Opik are Apache-2.0, and Langfuse is MIT outside its commercial folders. All three have datasets, scorers and experiments.' },
      { q: 'What is the cheapest alternative?', a: 'Hosting an open-source tool yourself. Among the hosted plans, Opik starts at $19, Langfuse at $29 and mcpd at $49 a month. mcpd includes 500,000 events in that price.' },
      { q: 'Can I keep my scorers?', a: 'Scorers written as functions in your own code move with small changes. A judge prompt can be copied as it is.' },
    ],
  },
  {
    slug: 'arize-phoenix',
    why: [
      'Phoenix has the Elastic License 2.0. The source is public, but the licence is not approved by the Open Source Initiative, and you may not offer Phoenix as a managed service.',
      'The hosted product, Arize AX, is separate and closed, so moving from your own server to the cloud is a change of product.',
      'AX Pro includes 50,000 spans for $50, and a million spans in a month cost $810.',
    ],
    picks: [
      { need: 'You want an open-source licence and the same product hosted', slug: 'mcpd', text: 'Apache-2.0, one binary like Phoenix, and mcpd.sh runs the same software. It reads the OpenInference attributes, so your instrumentation stays.' },
      { need: 'You want prompt management and a large community', slug: 'langfuse', text: 'The most used open-source tool of this list. It needs four services beside its own containers when you host it.' },
      { need: 'You want automatic prompt optimisation', slug: 'opik', text: 'Apache-2.0, with optimisers that rewrite a prompt against a dataset.' },
      { need: 'You want SQL over your traces', slug: 'laminar', text: 'Apache-2.0, with a SQL editor and recordings of browser sessions.' },
    ],
    stay: 'Stay with Phoenix when your evaluation happens in Python notebooks, or when you plan to use Arize AX for classic machine-learning models too.',
    change: 'Phoenix instrumentation is OpenInference over OpenTelemetry. Change the collector endpoint and add the key of the new tool. The instrumentors stay as they are, if the tool reads the llm. attributes. mcpd does.',
    faq: [
      { q: 'Is Arize Phoenix open source?', a: 'Its source is public under the Elastic License 2.0. That licence forbids selling it as a managed service, so it does not meet the usual definition of open source.' },
      { q: 'What is the difference between Phoenix and Arize AX?', a: 'Phoenix is the free server that you host. AX is the paid cloud product of the same company, with its own code and prices.' },
      { q: 'Which alternative also runs in one container?', a: 'mcpd. It keeps its data in SQLite, and can use PostgreSQL or ClickHouse.' },
    ],
  },
  {
    slug: 'logfire',
    why: [
      'The server is closed source, and hosting it yourself needs an Enterprise contract.',
      'It is made for whole applications. Datasets, review queues and prompt versions are not its main subject.',
      'Members cost $25 each after the five that the Team plan includes.',
    ],
    picks: [
      { need: 'You want an open-source server for agents', slug: 'mcpd', text: 'Apache-2.0. It reads the spans of Pydantic AI over OpenTelemetry and adds scorers, datasets, experiments and durable workflows.' },
      { need: 'You want prompt management with many integrations', slug: 'langfuse', text: 'Open source outside its commercial folders, with a large community and a hosted plan from $29.' },
      { need: 'You want traces free on your own server', slug: 'arize-phoenix', text: 'One container with SQLite or PostgreSQL, under the Elastic License 2.0.' },
    ],
    stay: 'Stay with Logfire when you want web requests, database queries and model calls in one place. At $49 for 10 million records it is far cheaper for each record than any tool in this list.',
    change: 'The Logfire SDK is built on OpenTelemetry. Add a second OTLP exporter, and the same spans also go to the new tool. You can keep Logfire for the application and send only the agent spans elsewhere.',
    faq: [
      { q: 'Can I use Pydantic AI without Logfire?', a: 'Yes. Pydantic AI emits OpenTelemetry. Set an OTLP endpoint and any compatible backend receives its runs.' },
      { q: 'Is Logfire open source?', a: 'The SDK is, under the MIT licence. The server is closed source.' },
      { q: 'Is there a free alternative?', a: 'mcpd, Phoenix and Langfuse are free to host yourself. Logfire’s own free plan has 10 million records a month.' },
    ],
  },
  {
    slug: 'temporal',
    why: [
      'A Temporal service is a server and a database, and larger installations add Elasticsearch. That is a lot for one agent that waits for an approval.',
      'Workflow code is replayed, so it has to be deterministic. A model call, a random number or the current time inside it breaks the replay.',
      'It records what went into an activity and what came out. Tokens, cost and the quality of an answer are up to you.',
    ],
    picks: [
      { need: 'Your workflows are agents', slug: 'mcpd', text: 'Durable steps, retries, timers and approvals in one binary, with the prompt, tokens, cost and scores of every step. A run can have a ceiling on what it spends.' },
      { need: 'Your code runs on a serverless platform', slug: 'inngest', text: 'It calls your functions over HTTP and is good at reacting to events. The server is under the Server Side Public License.' },
    ],
    stay: 'Stay with Temporal when workflows are a platform for the whole company, when they run for years, or when you need a service level agreement on the engine. It is under the MIT licence and its cloud includes single sign-on.',
    change: 'Do not migrate running workflows. Start new ones on the new engine, let the old ones finish, and keep the code inside your activities.',
    faq: [
      { q: 'Is there a Temporal alternative in Rust?', a: 'mcpd is written in Rust and ships as one static binary. Your steps can be in Rust, TypeScript, Python, Go, Kotlin or Elixir.' },
      { q: 'Which alternative needs no database?', a: 'mcpd and Inngest both start with a built-in SQLite file. Both can use Postgres later.' },
      { q: 'Do I need durable execution for an agent?', a: 'Only when a run can outlive its process: long jobs, waits for people, or steps with side effects that must not be lost. A chat answer that takes ten seconds does not need it.' },
    ],
  },
]

const page = (slug: string, name: string): Alternative => ({ slug, label: `${name} alternatives`, href: `/alternatives/${slug}` })

/** Every alternatives page, here or on the blog. */
export const ALTERNATIVES: Alternative[] = [
  { slug: 'langfuse', label: 'Langfuse alternatives', href: postPath('open-source-langfuse-alternative') },
  { slug: 'langsmith', label: 'LangSmith alternatives', href: postPath('langsmith-alternative-open-source') },
  { slug: 'helicone', label: 'Helicone alternatives', href: postPath('helicone-alternative-open-source') },
  { slug: 'mastra', label: 'Mastra tracing alternatives', href: postPath('mastra-tracing-alternative') },
  page('braintrust', 'Braintrust'),
  page('arize-phoenix', 'Arize Phoenix'),
  page('logfire', 'Pydantic Logfire'),
  page('temporal', 'Temporal'),
]

/** Comparisons of two other products, on the blog. */
export const BETWEEN_OTHERS: Alternative[] = [
  { slug: 'langfuse-vs-helicone', label: 'Langfuse vs Helicone', href: postPath('langfuse-vs-helicone') },
  { slug: 'opik-vs-langfuse', label: 'Opik vs Langfuse', href: postPath('opik-vs-langfuse') },
  { slug: 'langsmith-vs-arize-phoenix', label: 'LangSmith vs Arize Phoenix', href: postPath('langsmith-vs-arize-phoenix') },
  { slug: 'langfuse-self-hosted-vs-cloud', label: 'Langfuse self-hosted or Cloud', href: postPath('langfuse-self-hosted-vs-cloud') },
  { slug: 'openai-agents-sdk-vs-langgraph', label: 'OpenAI Agents SDK vs LangGraph', href: postPath('openai-agents-sdk-vs-langgraph') },
]
