---
description: "The mcpd documentation is at mcpd.sh/docs, organised by task. Get a first trace on the hosted version or with Docker, then find the page you need."
faq:
  - answer: "At mcpd.sh/docs. Start with the quickstart at mcpd.sh/docs/quickstart to see a first trace, then open the page for the job in front of you."
    question: "Where is the mcpd documentation, and where should I start?"
  - answer: "Neither. It is an observability daemon, and nothing routes through it, so a slow or stopped daemon can't slow or break the agent."
    question: "Is mcpd a gateway or a proxy for MCP servers, and what happens to my agent if it goes down?"
  - answer: "No. mcpd reads both the gen_ai.* attributes and the OpenInference llm.* attributes, and accepts OTLP over HTTP (JSON and protobuf) or gRPC."
    question: "Do I have to change my existing OpenTelemetry instrumentation?"
  - answer: "Self-hosting is free under Apache-2.0, with every feature and no limits. The hosted version is free up to 100,000 events a month, with 30 days of data, and paid plans start at $49. A daemon you run forwards what it stores as OTLP to any endpoint you name, so you can leave when you like."
    question: "Is mcpd free, and can I leave later?"
image: /blog/mcpd-documentation/featured-e8572aa12728.webp
image_alt: "Illustration for Mcpd documentation: First trace in five minutes"
publishDate: "2026-11-24"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/mcpd-documentation#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q133436854\",\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q8777\",\"@type\":\"Thing\",\"description\":\"application-layer protocol for transferring web resources\",\"name\":\"HTTP\",\"sameAs\":[\"https://en.wikipedia.org/wiki/HTTP\",\"https://www.wikidata.org/wiki/Q8777\",\"https://www.google.com/search?kgmid=/m/03hgt\"]}],\"datePublished\":\"2026-11-24\",\"description\":\"The mcpd documentation is at mcpd.sh/docs, organised by task. Get a first trace on the hosted version or with Docker, then find the page you need.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"At mcpd.sh/docs. Start with the quickstart at mcpd.sh/docs/quickstart to see a first trace, then open the page for the job in front of you.\"},\"name\":\"Where is the mcpd documentation, and where should I start?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Neither. It is an observability daemon, and nothing routes through it, so a slow or stopped daemon can't slow or break the agent.\"},\"name\":\"Is mcpd a gateway or a proxy for MCP servers, and what happens to my agent if it goes down?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. mcpd reads both the gen_ai.* attributes and the OpenInference llm.* attributes, and accepts OTLP over HTTP (JSON and protobuf) or gRPC.\"},\"name\":\"Do I have to change my existing OpenTelemetry instrumentation?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Self-hosting is free under Apache-2.0, with every feature and no limits. The hosted version is free up to 100,000 events a month, with 30 days of data, and paid plans start at $49. A daemon you run forwards what it stores as OTLP to any endpoint you name, so you can leave when you like.\"},\"name\":\"Is mcpd free, and can I leave later?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q7455583\",\"@type\":\"Thing\",\"description\":\"web push technology\",\"name\":\"Server-sent events\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Server-sent_events\",\"https://www.wikidata.org/wiki/Q7455583\",\"https://www.google.com/search?kgmid=/m/0bbzryw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q11189\",\"@type\":\"Thing\",\"description\":\"computer server that makes and receives requests on behalf of a user\",\"name\":\"Proxy server\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Proxy_server\",\"https://www.wikidata.org/wiki/Q11189\",\"https://www.google.com/search?kgmid=/m/0kjbp\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q756100\",\"@type\":\"Thing\",\"description\":\"JavaScript runtime environment\",\"name\":\"Node.js\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Node.js\",\"https://www.wikidata.org/wiki/Q756100\",\"https://www.google.com/search?kgmid=/m/0bbxf89\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q1645574\",\"@type\":\"Thing\",\"description\":\"data serialization format\",\"name\":\"Protocol Buffers\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Protocol_Buffers\",\"https://www.wikidata.org/wiki/Q1645574\",\"https://www.google.com/search?kgmid=/m/04dzxdz\"]}],\"name\":\"mcpd documentation: First trace in five minutes\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/OzGutVhV9a85HOI8rm_j1BHZGYINA-sG.webp\"},\"url\":\"https://mcpd.sh/blog/mcpd-documentation\"},{\"@id\":\"https://mcpd.sh/blog/mcpd-documentation#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q133436854\"},{\"@id\":\"https://www.wikidata.org/wiki/Q8777\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh\"},{\"@type\":\"CreativeWork\",\"name\":\"Integrating · mcpd\",\"url\":\"https://mcpd.sh/docs/integrating\"},{\"@type\":\"CreativeWork\",\"name\":\"HTTP API · mcpd\",\"url\":\"https://mcpd.sh/docs/reference/api\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"GitHub - mozilla-ai/mcpd: Declaratively define and run required tools ...\",\"url\":\"https://github.com/mozilla-ai/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"GitHub - pouriya/mcpd: A ~3MB MCP daemon that exposes any script as a ...\",\"url\":\"https://github.com/pouriya/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"OTLP Exporter Configuration | OpenTelemetry\",\"url\":\"https://opentelemetry.io/docs/languages/sdk-configuration/otlp-exporter/\"},{\"@type\":\"CreativeWork\",\"name\":\"Quickstart · mcpd\",\"url\":\"https://mcpd.sh/docs/quickstart\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenInference Semantic Conventions\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"Trace Context (W3C Recommendation)\",\"url\":\"https://www.w3.org/TR/trace-context/\"},{\"@type\":\"CreativeWork\",\"name\":\"Transports - Model Context Protocol\",\"url\":\"https://modelcontextprotocol.io/specification/2025-06-18/basic/transports\"},{\"@type\":\"CreativeWork\",\"name\":\"Relay and regions · mcpd\",\"url\":\"https://mcpd.sh/docs/relay\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd operations guide\",\"url\":\"https://mcpd.sh/docs/operations\"},{\"@type\":\"CreativeWork\",\"name\":\"Security · mcpd\",\"url\":\"https://mcpd.sh/docs/security\"},{\"@type\":\"CreativeWork\",\"name\":\"Runs · mcpd\",\"url\":\"https://mcpd.sh/docs/runs\"},{\"@type\":\"CreativeWork\",\"name\":\"Workflows · mcpd\",\"url\":\"https://mcpd.sh/docs/workflows\"},{\"@type\":\"CreativeWork\",\"name\":\"Concepts · mcpd\",\"url\":\"https://mcpd.sh/docs/concepts\"}],\"dateModified\":\"2026-11-24\",\"datePublished\":\"2026-11-24\",\"description\":\"The mcpd documentation is at mcpd.sh/docs, organised by task. Get a first trace on the hosted version or with Docker, then find the page you need.\",\"headline\":\"mcpd documentation: First trace in five minutes\",\"image\":\"https://api.birchseek.com/m/OzGutVhV9a85HOI8rm_j1BHZGYINA-sG.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/mcpd-documentation#webpage\"},\"keywords\":[\"mcpd documentation\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/mcpd-documentation#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q7455583\"},{\"@id\":\"https://www.wikidata.org/wiki/Q11189\"},{\"@id\":\"https://www.wikidata.org/wiki/Q756100\"},{\"@id\":\"https://www.wikidata.org/wiki/Q1645574\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1134},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology company, a subsidiary of Alphabet Inc.\",\"name\":\"Google\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Google\",\"https://www.wikidata.org/wiki/Q95\",\"https://www.google.com/search?kgmid=/m/045c7b\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"creation or optimization of a prompt to be given to an artificial intelligence model\",\"name\":\"Prompt engineering\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Prompt_engineering\",\"https://www.wikidata.org/wiki/Q108941486\",\"https://www.google.com/search?kgmid=/g/11p6kpgt_n\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - mcpd
  - ai agents
  - observability
  - opentelemetry
  - tracing
  - quickstart
title: "mcpd documentation: First trace in five minutes"
---

The mcpd documentation is at [mcpd.sh/docs](https://mcpd.sh/docs), organised by task. Start with the [quickstart](https://mcpd.sh/docs/quickstart), which gets you to a first trace on the hosted version or on a daemon you run yourself. After that, open the page for the problem in front of you. There is a list below.

mcpd is a daemon that [records what your agent does](https://mcpd.sh): each model call, tool call and retrieval, with its prompt, completion, latency and cost, in a built-in interface.

## Which mcpd is this?

![Illustration for What does the mcpd documentation cover, and which mcpd is it?](/blog/mcpd-documentation/image-1-dbe4fd018b2e.webp)

Several unrelated projects share the name. [One](https://github.com/mozilla-ai/mcpd) manages MCP servers "via declarative configuration, exposing them as clean HTTP endpoints". [Another](https://github.com/pouriya/mcpd) "turns any executable script into an MCP tool". This one does neither. It is observability for AI agents, and it works with any framework, language and model provider.

It is also not a gateway or a proxy. Model requests go from your code straight to the provider, and a copy of what happened goes to the daemon on the side. If the daemon stops, [your agent keeps working](https://github.com/loruorg/mcpd) and you lose the traces for those minutes.

If trace, span and signal are new terms, read the [concepts page](https://mcpd.sh/docs/concepts).

## How do you get a first trace?

### Hosted

[Sign up at mcpd.sh/app](https://mcpd.sh/app), create a project and copy its key. It is free up to 100,000 events a month.

### Your own daemon

`docker run --rm -p 4317:4317 ghcr.io/loruorg/mcpd demo` starts it with a sample run at `http://localhost:4317`. `curl -fsSL https://mcpd.sh/install.sh | sh` installs the binary for Linux or macOS. To build from [source](https://github.com/loruorg/mcpd), you need Rust and Node, because the interface is compiled into the binary: run `make build`, then `./target/release/mcpd demo`.

### Point your agent at it

Set these before the agent starts. For your own daemon, use its address.

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

Add the project key as an OTLP header, in the form on the [OpenTelemetry page](https://mcpd.sh/docs/opentelemetry). These are [standard OpenTelemetry variables](https://opentelemetry.io/docs/languages/sdk-configuration/otlp-exporter/), so your agent code doesn't change.

Run the agent once. The run appears in the list, and opens as a waterfall of steps. If the list stays empty, check the key header, and check that you restarted the agent after setting the variables.

## What do you see after the first call?

A run is a tree of model calls, tool calls and retrievals. The waterfall puts every step on one clock, and the conversation view shows the exchange with each tool call and its result. Logs and traces share a trace id, so a log line leads back to the step that wrote it.

Search covers the text of prompts and completions. If a customer says your refund agent promised a 90-day window and your policy says 30, paste "90 days".

Cost appears per step, per run, per model and per project. [mcpd prices each step](https://mcpd.sh/docs/cost) once, when it arrives. A model it doesn't know has no cost, and you can supply your own price book.

## How does it connect to the rest of your stack?

Data comes in over OTLP (HTTP or gRPC), Zipkin or Jaeger. mcpd reads both `gen_ai.*` and OpenInference `llm.*` attributes. To follow one request across services, pass the [W3C `traceparent` header](https://www.w3.org/TR/trace-context/).

It goes out as OTLP to any endpoint you name, with presets for Langfuse, LangSmith, Braintrust, Arize, Phoenix, Datadog, Honeycomb, New Relic, Grafana, Sentry and others. A [relay](https://mcpd.sh/docs/relay) can sit beside agents that run far from the daemon.

There are SDKs for TypeScript, Python, Rust, Go, Kotlin and Elixir if you'd rather instrument in code: `npm install mcpd-sdk` or `pip install mcpd-sdk`, for example. The [integrating guide](https://mcpd.sh/docs/integrating) compares the routes.

An agent can read the traces too. `mcpd mcp` is an MCP server over [stdio](https://modelcontextprotocol.io/specification/2025-06-18/basic/transports) with three tools: `find_runs`, `get_run` and `run_stats`.

## What should you configure?

The [operations guide](https://mcpd.sh/docs/operations) covers production: probes, graceful shutdown, backups and upgrades.

- Storage is one SQLite file by default. Teams use Postgres or ClickHouse, and `:memory:` keeps nothing on disk.
- Sampling is off by default. You can keep a fixed share, or use tail sampling to keep the failed, slow and expensive runs.
- Retention is a number of days. Without it the store grows until the disk is full. An erasure request removes what mcpd holds about one person.
- Redaction is on by default and runs before the write. The modes are drop, mask, partial and keyed hash. Add your own rules before real user data arrives.

For access, [API keys carry six scopes](https://mcpd.sh/docs/security): ingest, read, write, execute, worker and admin. Give each caller only what it needs. A key that sends traces can't read prompts if it leaks. The `mcpd mcp` tools obey the same scopes.

For people, start the daemon with `--accounts`. Organisations have four roles (viewer, member, admin and owner), with single sign-on through any OpenID Connect provider, SCIM, quotas and an audit log. These are free when you self-host. On the hosted version, single sign-on, SCIM and the audit log start with the Scale plan.

## Where is each part, by task?

1. A bill that spiked: [cost](https://mcpd.sh/docs/cost), then [alerting](https://mcpd.sh/docs/alerting) for a monitor on spend.
2. A wrong answer in production: [searching](https://mcpd.sh/docs/searching) to find the run, then [evaluation](https://mcpd.sh/docs/evaluation) for scores and feedback.
3. A looping agent: the `no_tool_loop` scorer in [testing](https://mcpd.sh/docs/testing) marks the run, and [runs](https://mcpd.sh/docs/runs) covers durable runs, timers, limits and step failures.
4. Sending your first data: [integrating](https://mcpd.sh/docs/integrating).
5. Telemetry you already emit: [OpenTelemetry](https://mcpd.sh/docs/opentelemetry).
6. Who can see what: [privacy](https://mcpd.sh/docs/privacy) and [security](https://mcpd.sh/docs/security).
7. Steps that must survive a crash: [workflows](https://mcpd.sh/docs/workflows), built from nine constructs.
8. Exact endpoints and fields: the [HTTP API reference](https://mcpd.sh/docs/reference/api) and the [data model](https://mcpd.sh/docs/reference/data-model).

## Frequently asked questions

### Where is the mcpd documentation, and where should I start?

At mcpd.sh/docs. Start with the quickstart at mcpd.sh/docs/quickstart to see a first trace, then open the page for the job in front of you.

### Is mcpd a gateway or a proxy for MCP servers, and what happens to my agent if it goes down?

Neither. It is an observability daemon, and nothing routes through it, so a slow or stopped daemon can't slow or break the agent.

### Do I have to change my existing OpenTelemetry instrumentation?

No. mcpd reads both the `gen_ai.*` attributes and the OpenInference `llm.*` attributes, and accepts OTLP over HTTP (JSON and protobuf) or gRPC.

### Is mcpd free, and can I leave later?

Self-hosting is free under Apache-2.0, with every feature and no limits. The hosted version is free up to 100,000 events a month, with 30 days of data, and paid plans start at $49. A daemon you run forwards what it stores as OTLP to any endpoint you name, so you can leave when you like.

## Sources

[mcpd · The unopinionated agent observatory.](https://mcpd.sh) · [Integrating · mcpd](https://mcpd.sh/docs/integrating) · [mcpd README](https://github.com/loruorg/mcpd) · [OTLP Exporter Configuration | OpenTelemetry](https://opentelemetry.io/docs/languages/sdk-configuration/otlp-exporter/) · [OpenInference Semantic Conventions](https://mcpd.sh/docs/opentelemetry) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [Transports - Model Context Protocol](https://modelcontextprotocol.io/specification/2025-06-18/basic/transports) · [HTTP API · mcpd](https://mcpd.sh/docs/reference/api).
