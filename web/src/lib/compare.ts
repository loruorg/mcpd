/**
 * What the comparison pages say about other products.
 *
 * Every price and limit comes from the vendor's own page, listed in `sources`,
 * on the date in `checked`. A fact is written here once: the pages, their
 * tables, the index and llms.txt all read this file.
 */
import { dollars, monthlyCost, number, PLANS } from './plans'

export interface Rival {
  slug: string
  name: string
  /** One line: what it is. */
  is: string
  /** The short answer at the top of its page. */
  answer: string
  /** When the other product is the better choice. */
  theirs: string[]
  /** When mcpd is. */
  ours: string[]
  /** What moving to mcpd takes. */
  moving: string
  free: string
  paid: string
  unit: string
  kept: string
  seats: string
  sso: string
  licence: string
  selfHost: string
  /** A month with a million spans or events, or why it cannot be said. */
  million: string
  faq: { q: string; a: string }[]
  sources: string[]
}

export const CHECKED = '2026-12-28'

const [free, pro, scale] = PLANS
const at = (events: number) =>
  Math.min(...PLANS.map((p) => monthlyCost(p, events)).filter((c): c is number => c !== null))

/** mcpd's own column, from the plans the daemon enforces. */
export const OURS = {
  free: `${number(free.events_included!)} events a month`,
  paid: `${dollars(pro.monthly_cents!)} for ${number(pro.events_included!)} events, then ${dollars(pro.overage_cents_per_million!)} a million`,
  unit: 'A stored span, log line, metric point, score or feedback record',
  kept: `${free.retention_days} days free, ${pro.retention_days} days on ${pro.name}, ${scale.retention_days} days on ${scale.name}`,
  seats: `${free.seats} free, no limit after that`,
  sso: `${scale.name}, ${dollars(scale.monthly_cents!)} a month. Free when you host it`,
  licence: 'Apache-2.0, all of it',
  selfHost: 'One binary with SQLite in it. Postgres or ClickHouse when you want them',
  million: dollars(at(1_000_000)),
}

export const RIVALS: Rival[] = [
  {
    slug: 'langfuse',
    name: 'Langfuse',
    is: 'Open-source LLM engineering platform: tracing, prompts and evaluation',
    answer:
      'Both are open source, take OpenTelemetry and cover tracing, prompts and evaluation. Langfuse has the larger community and more ready-made integrations. mcpd is one process to host, runs durable workflows, and keeps single sign-on, SCIM and the audit log in the open-source version.',
    theirs: [
      'You want a product with years of public use and many tutorials.',
      'You need three years of retention on a hosted plan.',
      'You already run Postgres, ClickHouse, Redis and object storage.',
    ],
    ours: [
      'You want to host it without four other services. Langfuse needs PostgreSQL, ClickHouse, Redis or Valkey, and S3 storage beside its two containers.',
      'You need SCIM, an audit log or roles per project without a licence key.',
      'You want the same tool to run the agent’s long jobs: retries, timers and waits that survive a restart.',
    ],
    moving:
      '`mcpd import langfuse --since 30d` copies your traces, scores and feedback. Then point your OpenTelemetry exporter at mcpd. mcpd can forward a copy of new traces to Langfuse while you compare the two.',
    free: '50,000 units a month',
    paid: '$29 for 100,000 units, then $8 per 100,000',
    unit: 'A trace, an observation or a score',
    kept: '30 days free, 90 days on Core, 3 years on Pro',
    seats: '2 free, no limit after that',
    sso: 'Pro with the Teams add-on, $499 a month',
    licence: 'MIT, with commercial folders',
    selfHost: 'Two containers, PostgreSQL, ClickHouse, Redis or Valkey, and S3 storage',
    million: '$101',
    faq: [
      { q: 'Is Langfuse free to self-host?', a: 'The MIT part is. Project roles, retention policies, SCIM, audit logs and masking on the server need a commercial licence key.' },
      { q: 'Which one is cheaper at a million events?', a: `mcpd costs ${OURS.million} and Langfuse Core $101 for a million spans in a month. Scores count on both sides.` },
      { q: 'Can I use both?', a: 'Yes. mcpd forwards spans to any OTLP endpoint and has a preset for Langfuse.' },
    ],
    sources: ['https://langfuse.com/pricing', 'https://langfuse.com/pricing-self-host', 'https://langfuse.com/self-hosting'],
  },
  {
    slug: 'langsmith',
    name: 'LangSmith',
    is: 'LangChain’s closed-source platform for tracing, evaluation and deployment',
    answer:
      'LangSmith is the closest fit for a team that builds on LangChain or LangGraph and accepts a closed, hosted product. mcpd is open source, costs nothing to host yourself, does not charge for members, and treats every framework the same.',
    theirs: [
      'Your agents run on LangGraph and you want to deploy them from the same vendor.',
      'You want the evaluation tools that LangChain’s own guides use.',
      'Your traces hold hundreds of spans each. LangSmith bills by trace, so a long trace costs as much as a short one.',
    ],
    ours: [
      'You must keep prompts on your own servers. LangSmith can be hosted by you only with an Enterprise contract.',
      'More than a few people need access. LangSmith Plus is $39 a member each month.',
      'You use several frameworks, or none.',
    ],
    moving: '`mcpd import langsmith` copies your traces and feedback. LangChain and LangGraph export OpenTelemetry, so new runs arrive when you set the exporter’s endpoint to mcpd.',
    free: '5,000 traces a month',
    paid: '$39 a member with 10,000 traces, then $5 per 1,000',
    unit: 'A trace: one full run',
    kept: '14 days, or 180 days for $2.50 more per 1,000 traces',
    seats: '1 free, then $39 each',
    sso: 'Enterprise, by contract',
    licence: 'Closed source',
    selfHost: 'Enterprise add-on',
    million: '$489 for one member, at 10 spans a trace',
    faq: [
      { q: 'Does mcpd work with LangChain and LangGraph?', a: 'Yes. Both emit OpenTelemetry, and mcpd reads it with no LangChain-specific code in your agent.' },
      { q: 'Is there an open-source version of LangSmith?', a: 'No. The SDK is MIT and the platform is closed.' },
      { q: 'How do the units compare?', a: 'LangSmith counts a run once, whatever its size. mcpd counts each span. With 10 spans a run, 100,000 LangSmith traces are a million mcpd events.' },
    ],
    sources: ['https://www.langchain.com/pricing', 'https://docs.langchain.com/langsmith/self-hosted'],
  },
  {
    slug: 'braintrust',
    name: 'Braintrust',
    is: 'Closed-source evaluation platform with tracing',
    answer:
      'Braintrust is built around evaluation: experiments, scorers and a playground for product teams. mcpd covers datasets, scorers and experiments too, and adds open source, self-hosting without a contract, and durable workflows.',
    theirs: [
      'People who do not write code run most of your evaluations.',
      'Your spans are small. Braintrust bills by gigabyte, so short text costs little.',
      'You want one vendor to manage the interface while the data stays in your cloud.',
    ],
    ours: [
      'You want to read and change the source of the tool that holds your prompts.',
      'You need to host all of it. Braintrust keeps the interface and sign-in on its side.',
      'You score a lot. Braintrust charges $2.50 per 1,000 scores after the included ones, and in mcpd a score is one event.',
    ],
    moving: 'Point your OpenTelemetry exporter at mcpd, import a dataset from CSV or JSON lines, and run the experiment from your own code in one of six languages.',
    free: '1 GB and 10,000 scores a month',
    paid: '$249 for 5 GB and 50,000 scores, then $3 a GB',
    unit: 'A gigabyte processed, and a score',
    kept: '14 days free, 30 days on Pro',
    seats: 'No limit',
    sso: 'Enterprise, by contract',
    licence: 'Closed source',
    selfHost: 'The data plane only. Braintrust runs the interface',
    million: 'Depends on size: billed by gigabyte',
    faq: [
      { q: 'Can Braintrust run fully on my servers?', a: 'No. You can run its data plane, and Braintrust provides the interface, the sign-in and the updates.' },
      { q: 'Does mcpd compare two versions of a prompt?', a: 'Yes. An experiment runs both over the same dataset and shows the difference with a 95% interval. `mcpd eval` fails a CI job when the new one is worse.' },
      { q: 'Does mcpd use a model as a judge?', a: 'Yes, with your own key. It also has scorers that use no model.' },
    ],
    sources: ['https://www.braintrust.dev/pricing', 'https://www.braintrust.dev/docs/admin/self-hosting'],
  },
  {
    slug: 'helicone',
    name: 'Helicone',
    is: 'Open-source gateway and request log for model calls, now part of Experiential Labs',
    answer:
      'Helicone sits between your code and the model provider and logs what passes. mcpd never sits in that path: your agent sends it a copy of what happened. Choose Helicone for caching and routing in the gateway, and mcpd to see whole agent runs with their tools, logs and scores.',
    theirs: [
      'You want a gateway: caching, rate limits and provider fallback in one place.',
      'You want to log model calls by changing one base URL.',
    ],
    ours: [
      'An outage of the monitoring tool must not stop model calls.',
      'You need to see tool calls, retrieval and workflow steps, which never pass through a model gateway.',
      'You need single sign-on without a contract. In Helicone it is an Enterprise feature.',
    ],
    moving: 'Change the base URL back to the provider, and add an OpenTelemetry instrumentation for your model client that exports to mcpd.',
    free: '10,000 requests a month',
    paid: '$79 for 10,000 requests, then by request and gigabyte',
    unit: 'A request, and a gigabyte',
    kept: '7 days free, 1 month on Pro, 3 months on Team',
    seats: '1 free, no limit after that',
    sso: 'Enterprise, by contract',
    licence: 'Apache-2.0',
    selfHost: 'One image with PostgreSQL, ClickHouse and MinIO inside, or each on its own',
    million: 'Not comparable: it counts model requests only',
    faq: [
      { q: 'Does mcpd need a proxy?', a: 'No. Nothing travels through mcpd to reach a model.' },
      { q: 'Does mcpd cache model responses?', a: 'No. It records cached tokens and prices them, and leaves caching to your provider or gateway.' },
      { q: 'Can I keep Helicone as the gateway?', a: 'Yes. Your agent can call the model through it and send its traces to mcpd.' },
    ],
    sources: ['https://www.helicone.ai/pricing', 'https://docs.helicone.ai/getting-started/self-host/docker'],
  },
  {
    slug: 'arize-phoenix',
    name: 'Arize Phoenix',
    is: 'Source-available tracing and evaluation server from Arize, the free sibling of Arize AX',
    answer:
      'Phoenix is a good free tracer with strong evaluation notebooks, mainly for Python teams. mcpd has an open-source licence without a resale limit, SDKs in six languages, durable workflows, and a hosted version of the same product.',
    theirs: [
      'Your evaluation work happens in Python notebooks.',
      'You plan to move to Arize AX for classic machine-learning monitoring.',
    ],
    ours: [
      'Your lawyers want an OSI-approved licence. Phoenix uses the Elastic License 2.0.',
      'You need SCIM or an audit log in the version you host.',
      'You want a hosted version that is the same software. Arize’s hosted product, AX, is separate and closed.',
    ],
    moving: 'Phoenix reads the OpenInference conventions, and so does mcpd. Change the collector endpoint and keep your instrumentation.',
    free: 'AX: 25,000 spans a month',
    paid: 'AX: $50 for 50,000 spans, then $0.80 per 1,000',
    unit: 'AX: a span, and a gigabyte',
    kept: 'AX: 15 days free, 30 days on Pro',
    seats: 'No limit',
    sso: 'AX: Enterprise, by contract',
    licence: 'Elastic License 2.0. AX is closed source',
    selfHost: 'One container with SQLite or PostgreSQL',
    million: '$810 on AX Pro',
    faq: [
      { q: 'Is Phoenix open source?', a: 'Its source is public under the Elastic License 2.0, which forbids offering it as a managed service. mcpd is Apache-2.0.' },
      { q: 'Will my OpenInference instrumentation work?', a: 'Yes. mcpd reads the `llm.*` attributes as well as OpenTelemetry’s `gen_ai.*`.' },
      { q: 'What is the difference between Phoenix and AX?', a: 'Phoenix is the version you host. AX is Arize’s paid cloud, with its own prices and code.' },
    ],
    sources: ['https://arize.com/pricing/', 'https://github.com/Arize-ai/phoenix'],
  },
  {
    slug: 'opik',
    name: 'Opik',
    is: 'Open-source LLM evaluation and tracing from Comet',
    answer:
      'Opik is inexpensive per span and strong on automatic prompt optimisation. mcpd costs a little more per span and adds users and roles when you host it, longer retention on the first paid plan, and durable workflows.',
    theirs: [
      'Price per span decides. Opik’s Pro plan is $19 with 100,000 spans, then $5 per 100,000.',
      'You want an optimiser that rewrites prompts for you.',
      'You use Comet for model training already.',
    ],
    ours: [
      'More than one person uses the server you host. Self-hosted Opik has no user management.',
      'You want a small deployment. Opik runs ClickHouse, MySQL and Redis beside its own services.',
      'You need logs and metrics next to the traces.',
    ],
    moving: 'Opik accepts OpenTelemetry and so does mcpd. Change the endpoint and the key.',
    free: '25,000 spans a month',
    paid: '$19 for 100,000 spans, then $5 per 100,000',
    unit: 'A span',
    kept: '60 days, or 400 days for $29 per 100,000 spans',
    seats: '10 free, 50 on Pro',
    sso: 'Enterprise, by contract',
    licence: 'Apache-2.0',
    selfHost: 'Several containers with ClickHouse, MySQL and Redis',
    million: '$64',
    faq: [
      { q: 'Which one is cheaper?', a: `Opik, at a million spans: $64 against ${OURS.million}. mcpd keeps them for ${pro.retention_days} days and Opik for 60.` },
      { q: 'Does self-hosted Opik have accounts?', a: 'No. Its documentation says that the open-source version has no user management. mcpd has accounts, roles, single sign-on and SCIM in the version you host.' },
      { q: 'Does mcpd optimise prompts?', a: 'No. It versions them, links each run to the version it used, and compares two versions over a dataset.' },
    ],
    sources: ['https://www.comet.com/site/pricing/', 'https://www.comet.com/docs/opik/self-host/overview'],
  },
  {
    slug: 'logfire',
    name: 'Pydantic Logfire',
    is: 'Hosted OpenTelemetry observability for applications, from the Pydantic team',
    answer:
      'Logfire watches your whole Python application at a low price per record, and model calls are one part of it. mcpd is only about agents: what the model saw, what it cost, whether the answer was good, and the workflow around it. It is also open source.',
    theirs: [
      'You want web requests, database queries and model calls in one tool.',
      'You send many small records. $49 includes 10 million.',
      'You like to query traces with SQL.',
    ],
    ours: [
      'You need the server’s source, or want to host it without a contract.',
      'You need datasets, experiments, review queues and prompt versions beside the traces.',
      'You want durable workflows from the same daemon.',
    ],
    moving: 'Logfire’s SDK is built on OpenTelemetry, so an extra exporter sends the same spans to mcpd. Keep Logfire for the rest of the application.',
    free: '10 million records a month',
    paid: '$49 for 10 million records, then $2 a million',
    unit: 'A log, span or metric record',
    kept: '30 days, up to 90 on Growth',
    seats: '1 free, 5 on Team, then $25 each',
    sso: 'Enterprise, by contract',
    licence: 'The server is closed source. The SDK is MIT',
    selfHost: 'Enterprise, by contract',
    million: '$0',
    faq: [
      { q: 'Why is mcpd dearer per record?', a: 'A record in mcpd usually holds a full prompt and its answer, indexed for text search, priced and scored. If you need plain application tracing, Logfire is the cheaper tool.' },
      { q: 'Can I use Pydantic AI with mcpd?', a: 'Yes. Pydantic AI emits OpenTelemetry, and there is a guide for it in the documentation.' },
      { q: 'Is Logfire open source?', a: 'The SDK is. The server is closed.' },
    ],
    sources: ['https://pydantic.dev/pricing', 'https://github.com/pydantic/logfire'],
  },
  {
    slug: 'mastra',
    name: 'Mastra',
    is: 'TypeScript framework for agents, with a hosted platform for its traces',
    answer:
      'Mastra is what you build an agent with, in TypeScript. mcpd is what watches and runs it, in any language. They work together: Mastra exports OpenTelemetry, and mcpd reads it. Compare them only if you look at Mastra’s own platform for observability.',
    theirs: [
      'You need a framework: agents, memory, tools and a playground in one TypeScript package.',
      'Everything you run is Mastra.',
    ],
    ours: [
      'Some of your agents are in Python, Go or another language. mcpd has six SDKs and workflow workers in each.',
      'You need single sign-on, roles or an audit log on your own servers. In Mastra these need an Enterprise licence in production.',
      'You need service level objectives, tail sampling, or a workflow that stops at a cost ceiling.',
    ],
    moving: 'Keep Mastra. Add its OpenTelemetry exporter with mcpd’s endpoint and key, and the runs appear with their steps, tools and costs.',
    free: '100,000 events a month',
    paid: '$25 for 250,000 events, then $10 per 100,000',
    unit: 'An observability event',
    kept: 'Not stated',
    seats: 'No limit',
    sso: 'Enterprise licence',
    licence: 'Apache-2.0, with commercial folders',
    selfHost: 'The framework runs in your own application',
    million: '$100',
    faq: [
      { q: 'Do I have to choose?', a: 'No. Mastra builds the agent and mcpd observes it. The documentation has a page about using both.' },
      { q: 'Does mcpd replace Mastra workflows?', a: 'It can. The mcpd daemon holds the state and your own process runs the steps, in any of six languages.' },
      { q: 'Does mcpd have an agent class or memory?', a: 'No. It records agents, memory operations and tool calls from the framework you use.' },
    ],
    sources: ['https://mastra.ai/pricing', 'https://mastra.ai/docs/license'],
  },
]

/** The table's rows, in one order for every page. */
export const ROWS = [
  ['free', 'Free'],
  ['paid', 'First paid plan'],
  ['million', 'A million spans in a month'],
  ['unit', 'What is counted'],
  ['kept', 'Data kept'],
  ['seats', 'Members'],
  ['sso', 'Single sign-on'],
  ['licence', 'Licence'],
  ['selfHost', 'Hosting it yourself'],
] as const
