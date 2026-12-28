---
description: "Single binary agent monitoring: one executable with storage and UI built in that traces every model and tool call. Setup, monitors and where it stops."
faq:
  - answer: "mcpd doesn't. Nothing travels through it to reach a model, and its SDKs record spans without blocking or throwing. If it stops, you lose telemetry, not requests."
    question: "Does a single binary monitor slow down or break my agent?"
  - answer: "Yes. mcpd reads both gen_ai.* and OpenInference llm.* attributes, so you change only the exporter settings."
    question: "Can I use the OpenTelemetry instrumentation I already have?"
  - answer: "You move storage to Postgres or ClickHouse with the same binary. You can also forward what mcpd stores as OTLP to any endpoint you name."
    question: "What happens when one SQLite file is not enough?"
  - answer: "Yes, if you want to know why an answer was wrong. Set redaction before real data arrives, and set retention in days."
    question: "Should I store prompts and completions at all?"
image: /blog/single-binary-agent-monitoring/featured-d4842c999bc0.webp
image_alt: "Illustration for Single binary agent monitoring: Find the bad run"
publishDate: "2026-11-03"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/single-binary-agent-monitoring#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"datePublished\":\"2026-11-03\",\"description\":\"Single binary agent monitoring: one executable with storage and UI built in that traces every model and tool call. Setup, monitors and where it stops.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"mcpd doesn't. Nothing travels through it to reach a model, and its SDKs record spans without blocking or throwing. If it stops, you lose telemetry, not requests.\"},\"name\":\"Does a single binary monitor slow down or break my agent?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes. mcpd reads both gen_ai.* and OpenInference llm.* attributes, so you change only the exporter settings.\"},\"name\":\"Can I use the OpenTelemetry instrumentation I already have?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You move storage to Postgres or ClickHouse with the same binary. You can also forward what mcpd stores as OTLP to any endpoint you name.\"},\"name\":\"What happens when one SQLite file is not enough?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes, if you want to know why an answer was wrong. Set redaction before real data arrives, and set retention in days.\"},\"name\":\"Should I store prompts and completions at all?\"}],\"name\":\"Single binary agent monitoring: Find the bad run\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/cRHFKo3t72shx0YgzRAojqxL5CDQyAW3.webp\"},\"url\":\"https://mcpd.sh/blog/single-binary-agent-monitoring\"},{\"@id\":\"https://mcpd.sh/blog/single-binary-agent-monitoring#article\",\"@type\":\"BlogPosting\",\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory\",\"url\":\"https://mcpd.sh\"},{\"@type\":\"CreativeWork\",\"name\":\"Alerting · mcpd\",\"url\":\"https://mcpd.sh/docs/alerting\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"loruorg/mcpd\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"Operations · mcpd\",\"url\":\"https://mcpd.sh/docs/operations\"},{\"@type\":\"CreativeWork\",\"name\":\"Write-Ahead Logging - SQLite\",\"url\":\"https://www.sqlite.org/wal.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Trace Context, W3C Recommendation\",\"url\":\"https://www.w3.org/TR/trace-context/\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"Security · mcpd\",\"url\":\"https://mcpd.sh/docs/security\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory\",\"url\":\"https://mcpd.sh/\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenInference semantic conventions\",\"url\":\"https://github.com/Arize-ai/openinference/blob/main/spec/semantic_conventions.md\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry Protocol Exporter\",\"url\":\"https://opentelemetry.io/docs/specs/otel/protocol/exporter/\"},{\"@type\":\"CreativeWork\",\"name\":\"Integrating · mcpd\",\"url\":\"https://mcpd.sh/docs/integrating\"}],\"dateModified\":\"2026-11-03\",\"datePublished\":\"2026-11-03\",\"description\":\"Single binary agent monitoring: one executable with storage and UI built in that traces every model and tool call. Setup, monitors and where it stops.\",\"headline\":\"Single binary agent monitoring: Find the bad run\",\"image\":\"https://api.birchseek.com/m/cRHFKo3t72shx0YgzRAojqxL5CDQyAW3.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/single-binary-agent-monitoring#webpage\"},\"keywords\":[\"single binary agent monitoring\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/single-binary-agent-monitoring#webpage\"},\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1100},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology company, a subsidiary of Alphabet Inc.\",\"name\":\"Google\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Google\",\"https://www.wikidata.org/wiki/Q95\",\"https://www.google.com/search?kgmid=/m/045c7b\"]},{\"@type\":\"Thing\",\"description\":\"defined sequence of activities of an organizational entity, enabled by the systematic organization of resources into processes that transform materials, provide services, or process information\",\"name\":\"Workflow\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Workflow\",\"https://www.wikidata.org/wiki/Q627335\",\"https://www.google.com/search?kgmid=/m/0k5rb\"]},{\"@type\":\"Thing\",\"description\":\"French AI company\",\"name\":\"Mistral AI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Mistral_AI\",\"https://www.wikidata.org/wiki/Q119718658\",\"https://www.google.com/search?kgmid=/g/11kqf7g_rz\"]},{\"@type\":\"Thing\",\"description\":\"collection of data, publication type\",\"name\":\"Data set\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Data_set\",\"https://www.wikidata.org/wiki/Q1172284\",\"https://www.google.com/search?kgmid=/m/02cck\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"benchmark in natural language understanding\",\"name\":\"General Language Understanding Evaluation benchmark\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q64711428\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"large language model company\",\"name\":\"LlamaIndex\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LlamaIndex\",\"https://www.wikidata.org/wiki/Q125446413\"]},{\"@type\":\"Thing\",\"description\":\"Chinese artificial intelligence company\",\"name\":\"DeepSeek\",\"sameAs\":[\"https://en.wikipedia.org/wiki/DeepSeek\",\"https://www.wikidata.org/wiki/Q131577453\",\"https://www.google.com/search?kgmid=/g/11wvrb0s91\"]},{\"@type\":\"Thing\",\"description\":\"language understanding across multiple domains\",\"name\":\"MMLU\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MMLU\",\"https://www.wikidata.org/wiki/Q123721276\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"family of multimodal artificial intelligence models developed by OpenAI\",\"name\":\"GPT-4o\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GPT-4o\",\"https://www.wikidata.org/wiki/Q125919502\",\"https://www.google.com/search?kgmid=/g/11vxhg1zhp\"]},{\"@type\":\"Thing\",\"description\":\"family of large language models developed by OpenAI\",\"name\":\"GPT-5\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GPT-5\",\"https://www.wikidata.org/wiki/Q135297698\"]},{\"@type\":\"Thing\",\"description\":\"a lightweight markup language with plain-text formatting syntax that is popularly used\",\"name\":\"Markdown\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Markdown\",\"https://www.wikidata.org/wiki/Q1193600\",\"https://www.google.com/search?kgmid=/m/0jt0gkj\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - agent monitoring
  - opentelemetry
  - sqlite
  - llm observability
  - cost monitoring
title: "Single binary agent monitoring: Find the bad run"
---

A single binary agent monitor is one executable with its own storage and web interface, so you have no database or collector to run beside it. [mcpd](https://mcpd.sh) is one. It records each model call, tool call and retrieval with its prompt, completion, tokens, latency and cost, and groups them into runs. You point an OpenTelemetry exporter at it.

It suits one engineer or a small team whose agent loops, overspends or answers wrongly in production, and who don't want to stand up a cluster before the first trace.

## What do you get from one binary?

![Illustration for What is single binary agent monitoring?](/blog/single-binary-agent-monitoring/image-1-ce383a23dd9f.webp)

[mcpd](https://github.com/loruorg/mcpd) is a static Rust binary. One command starts everything. If you installed it with `curl -fsSL https://mcpd.sh/install.sh | sh`, that is `mcpd demo`. From a source build:

```shell
./target/release/mcpd demo
```

You probe one process with `/healthz` and `/readyz`, and it shuts down gracefully on SIGTERM. The data sits in one SQLite file, and with [write-ahead logging](https://www.sqlite.org/wal.html) you can browse runs while new spans are being written. Don't copy the live file as a backup. The [operations page](https://mcpd.sh/docs/operations) has the procedure. To upgrade, you replace the executable.

It isn't a gateway or a proxy, so if it is slow or down, your agent is unaffected.

## What does it record that host metrics miss?

A host-metrics agent sees CPU, memory and uptime. An agent fails in what the model said, so you need the payload:

- every model call, tool call and retrieval, as spans in one tree
- the prompt and completion of each step, which [search](https://mcpd.sh/) covers
- tokens, latency and cost per step
- logs, metrics, scores and feedback, [joined to the run](https://mcpd.sh/docs/concepts)

Across services, the [W3C `traceparent` header](https://www.w3.org/TR/trace-context/) carries the trace id, for example `00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01`.

Stored payloads can hold secrets. [Redaction](https://mcpd.sh/docs/security) runs before storage on every signal, with modes to drop, mask, partially show or hash a value. Retention is set in days. A daemon you run sends nothing out by default.

## How do you set it up?

### On your own machine

`docker run -p 4317:4317 -v mcpd-data:/data ghcr.io/loruorg/mcpd`, or the install script above, then open http://localhost:4317 and point your exporter at that address. To build from source, install Rust and Node first:

```shell
git clone https://github.com/loruorg/mcpd
cd mcpd
make build
./target/release/mcpd demo
# open http://localhost:4317
```

With no keys set, ingest and reads are open. Create keys before the daemon is reachable from another machine. The [quickstart](https://mcpd.sh/docs/quickstart) has the remaining commands.

### Hosted

1. Create a project at [mcpd.sh/app](https://mcpd.sh/app) and copy a key.
2. Set the exporter variables in the environment of your agent:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

3. Send the key in the header the [OpenTelemetry page](https://mcpd.sh/docs/opentelemetry) gives. A missing key is the usual reason a first trace doesn't show up.

Both work with LangChain, LangGraph, LlamaIndex, CrewAI, Vercel AI SDK, OpenAI Agents SDK, Pydantic AI and your own loop. mcpd reads `gen_ai.*` and [OpenInference](https://github.com/Arize-ai/openinference/blob/main/spec/semantic_conventions.md) `llm.*` attributes, over `grpc`, `http/protobuf` or `http/json`.

## How do you get from a complaint to one run?

"The agent never finishes": sort runs by duration or step count and open the longest. A loop is a long repeated sequence of the same tool. Compare the arguments on each row. If they're identical, the model ignored the result.

"The bill doubled": look at cost per model and per project to see which one moved, then open the most expensive run. One step with an enormous prompt looks different from many cheap steps.

A screenshot of a wrong answer: paste a sentence of it into search, open that step, and read the prompt and completion. Then read the retrieval step before it. If the retrieval returned the wrong context, fix that. If a [stored prompt](https://mcpd.sh/docs/prompts) wrote the step, the step links to its version.

Once you have the run, add it to a dataset with `no_tool_loop` and `tool_efficiency` as scorers. The old run should fail and the fixed version pass.

## How do monitors avoid false alarms?

You define [monitors](https://mcpd.sh/docs/alerting) in the daemon's config file. Each watches one measure, such as `cost`, `error_rate` or `latency_p95`, every 60 s. It fires once and calls your webhook, then stays fired until a real reading comes back inside the limit. A loop that lasts an hour is one message, not 60. If the agent crashes and sends nothing, the monitor stays open.

For durable workflows there are two more, `step_count_divergence` and `run_repetition`, which catch runs that take far more steps than usual or go round the same one.

A cost monitor can only see spend that has a price. mcpd [prices each step once](https://mcpd.sh/docs/cost), at ingest, and a model missing from the price book has no cost. Add your own rates before you rely on the totals.

## Where does one binary stop?

| Limit | What you meet | Exit |
| --- | --- | --- |
| Retention | Set in days | Change the days, or forward a copy |
| Storage | One SQLite file, one writer | Postgres or ClickHouse |
| Host | One host to lose | Back up the file, run a relay |
| Volume | Every trace kept | Sampling modes |
| Destination | One interface | OTLP forwarding with presets |

With Postgres or ClickHouse, the binary stays the same. A [relay](https://mcpd.sh/docs/relay) beside your agents takes their spans and ships them on, one per region if you need it. Forwarding presets cover Langfuse, LangSmith, Braintrust, Arize, Phoenix, Datadog, Honeycomb, New Relic, Grafana and others.

A platform team runs the same executable with `--accounts` and gets organisations and roles, OpenID Connect single sign-on, SCIM, quotas and an audit log. There isn't a separate edition.

## Frequently asked questions

### Does a single binary monitor slow down or break my agent?

[mcpd](https://github.com/loruorg/mcpd) doesn't. Nothing travels through it to reach a model, and its [SDKs](https://mcpd.sh/docs/integrating) record spans without blocking or throwing. If it stops, you lose telemetry, not requests.

### Can I use the OpenTelemetry instrumentation I already have?

Yes. mcpd reads both `gen_ai.*` and OpenInference `llm.*` attributes, so you change only the exporter settings.

### What happens when one SQLite file is not enough?

You move storage to Postgres or ClickHouse with the same binary. You can also forward what mcpd stores as OTLP to any endpoint you name.

### Should I store prompts and completions at all?

Yes, if you want to know why an answer was wrong. [Set redaction](https://mcpd.sh/docs/privacy) before real data arrives, and set retention in days.

## Sources

[mcpd · The unopinionated agent observatory](https://mcpd.sh) · [Alerting · mcpd](https://mcpd.sh/docs/alerting) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [Privacy · mcpd](https://mcpd.sh/docs/privacy) · [loruorg/mcpd](https://github.com/loruorg/mcpd) · [Operations · mcpd](https://mcpd.sh/docs/operations) · [OpenTelemetry · mcpd](https://mcpd.sh/docs/opentelemetry) · [OpenTelemetry Protocol Exporter](https://opentelemetry.io/docs/specs/otel/protocol/exporter/).
