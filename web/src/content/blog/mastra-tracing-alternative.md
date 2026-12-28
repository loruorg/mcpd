---
description: Need a Mastra tracing alternative? Keep Mastra, add one OTLP exporter, and send spans to mcpd, Langfuse, LangSmith or Braintrust. Learn the five-step setup.
faq:
  - answer: "A Mastra tracing alternative is a tracing backend that receives your agent's OpenTelemetry spans instead of, or beside, Mastra's built-in tracing. You keep the framework and add an OTLP exporter. mcpd forwards what it stores as OTLP, so it can run beside Langfuse, LangSmith or Braintrust."
    question: What is a Mastra tracing alternative?
  - answer: mcpd does not sit in the path of your model calls. It is not a gateway or a proxy, so nothing travels through it to reach a model. If mcpd is slow or down, your agent is not slowed or broken.
    question: Does mcpd sit in the path of my model calls?
  - answer: "When a model is not in the price book, that step gets no cost instead of a cost of zero. An unpriced model therefore never makes a run look free. You can supply your own price book to add the model's rates."
    question: What happens to cost when a model is not in the price book?
image: /blog/mastra-tracing-alternative/featured-5a6b390d2577.webp
image_alt: Illustration for Which mastra tracing alternatives accept OTLP?
publishDate: "2026-12-28"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/mastra-tracing-alternative#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q978185\",\"@type\":\"Thing\",\"description\":\"programming language, superset of JavaScript that compiles to JavaScript\",\"name\":\"TypeScript\",\"sameAs\":[\"https://en.wikipedia.org/wiki/TypeScript\",\"https://www.wikidata.org/wiki/Q978185\",\"https://www.google.com/search?kgmid=/m/0n50hxv\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\",\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\",\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]}],\"datePublished\":\"2026-12-28\",\"description\":\"Need a Mastra tracing alternative? Keep Mastra, add one OTLP exporter, and send spans to mcpd, Langfuse, LangSmith or Braintrust. Learn the five-step setup.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"A Mastra tracing alternative is a tracing backend that receives your agent's OpenTelemetry spans instead of, or beside, Mastra's built-in tracing. You keep the framework and add an OTLP exporter. mcpd forwards what it stores as OTLP, so it can run beside Langfuse, LangSmith or Braintrust.\"},\"name\":\"What is a Mastra tracing alternative?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"mcpd does not sit in the path of your model calls. It is not a gateway or a proxy, so nothing travels through it to reach a model. If mcpd is slow or down, your agent is not slowed or broken.\"},\"name\":\"Does mcpd sit in the path of my model calls?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"When a model is not in the price book, that step gets no cost instead of a cost of zero. An unpriced model therefore never makes a run look free. You can supply your own price book to add the model's rates.\"},\"name\":\"What happens to cost when a model is not in the price book?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q271680\",\"@type\":\"Thing\",\"description\":\"software that supports solution development via inversion of control\",\"name\":\"Software framework\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_framework\",\"https://www.wikidata.org/wiki/Q271680\",\"https://www.google.com/search?kgmid=/m/039w_d\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q21708200\",\"@type\":\"Organization\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q121362277\",\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q117340550\",\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q132393290\",\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q141164091\",\"@type\":\"Organization\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]}],\"name\":\"Which mastra tracing alternatives accept OTLP?\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/VBrnDHMD60oV1U909sCX10kf4B5PXpE1.webp\"},\"url\":\"https://mcpd.sh/blog/mastra-tracing-alternative\"},{\"@id\":\"https://mcpd.sh/blog/mastra-tracing-alternative#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q978185\"},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\"},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"mcpd: the unopinionated agent observatory\",\"url\":\"https://mcpd.sh/\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: OpenTelemetry\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: Cost\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"How to migrate from mastra observability to OTLP\",\"url\":\"https://mcpd.sh/blog/migrate-mastra-observability\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: Forwarding\",\"url\":\"https://mcpd.sh/docs/forwarding\"},{\"@type\":\"CreativeWork\",\"name\":\"Mastra Alternatives: 50 Agent Frameworks Compared (2026)\",\"url\":\"https://infrabase.ai/alternatives/mastra\"},{\"@type\":\"CreativeWork\",\"name\":\"Best Mastra Alternatives (2026): TypeScript Agent Frameworks Compared\",\"url\":\"https://evermind.ai/blogs/the-best-mastra-alternatives-for-building-production-ai-agents\"},{\"@type\":\"CreativeWork\",\"name\":\"Tracing - OpenAI Agents SDK\",\"url\":\"https://openai.github.io/openai-agents-python/tracing/\"},{\"@type\":\"CreativeWork\",\"name\":\"Comparisons - Mastra\",\"url\":\"https://mastra.ai/topics/comparisons\"},{\"@type\":\"CreativeWork\",\"name\":\"OTLP Specification\",\"url\":\"https://opentelemetry.io/docs/specs/otlp/\"},{\"@type\":\"CreativeWork\",\"name\":\"Trace with OpenTelemetry - LangSmith docs\",\"url\":\"https://docs.langchain.com/langsmith/trace-with-opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry - Braintrust docs\",\"url\":\"https://www.braintrust.dev/docs/integrations/sdk-integrations/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"LangSmith alternative open source: How to choose\",\"url\":\"https://mcpd.sh/blog/langsmith-alternative-open-source\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: privacy\",\"url\":\"https://mcpd.sh/docs/privacy\"}],\"dateModified\":\"2026-12-28\",\"datePublished\":\"2026-12-28\",\"description\":\"Need a Mastra tracing alternative? Keep Mastra, add one OTLP exporter, and send spans to mcpd, Langfuse, LangSmith or Braintrust. Learn the five-step setup.\",\"hasPart\":{\"@id\":\"https://mcpd.sh/blog/mastra-tracing-alternative#options\"},\"headline\":\"Which mastra tracing alternatives accept OTLP?\",\"image\":\"https://api.birchseek.com/m/VBrnDHMD60oV1U909sCX10kf4B5PXpE1.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/mastra-tracing-alternative#webpage\"},\"keywords\":[\"mastra tracing alternative\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/mastra-tracing-alternative#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q271680\"},{\"@id\":\"https://www.wikidata.org/wiki/Q21708200\"},{\"@id\":\"https://www.wikidata.org/wiki/Q121362277\"},{\"@id\":\"https://www.wikidata.org/wiki/Q117340550\"},{\"@id\":\"https://www.wikidata.org/wiki/Q132393290\"},{\"@id\":\"https://www.wikidata.org/wiki/Q141164091\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":2104},{\"@id\":\"https://mcpd.sh/blog/mastra-tracing-alternative#options\",\"@type\":\"ItemList\",\"itemListElement\":[{\"@type\":\"ListItem\",\"name\":\"What it is\",\"position\":1},{\"@type\":\"ListItem\",\"name\":\"OTLP ingestion\",\"position\":2},{\"@type\":\"ListItem\",\"name\":\"Licence\",\"position\":3}],\"name\":\"Alternatives compared\",\"numberOfItems\":3},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"large language model company\",\"name\":\"LlamaIndex\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LlamaIndex\",\"https://www.wikidata.org/wiki/Q125446413\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - mastra
  - tracing
  - opentelemetry
  - otlp
  - ai agents
  - observability
title: Which mastra tracing alternatives accept OTLP?
---

**The mastra tracing alternative that needs no new framework is an OpenTelemetry exporter: keep Mastra, send its spans over OTLP, and read them in a tracing backend, beside Mastra's built-in tracing or instead of it. The destination can be [mcpd](https://mcpd.sh/), a daemon that watches the agent from outside, or a vendor tool such as Langfuse, LangSmith or Braintrust.**

A Mastra agent repeats one tool call until it hits its step limit, and that run is one among thousands, which labels alone won't find.

The fix suits a solo engineer who wants a first trace without a sign-up wall or a database cluster, and a platform team that needs redaction and retention. You will be able to choose a Mastra tracing alternative, wire it with one OTLP exporter, and keep or drop Mastra's built-in exporter.

> **Key Takeaways**
> - [Migrate in three moves](https://mcpd.sh/blog/migrate-mastra-observability): add one OTLP exporter, compare one run, then drop the old exporter.
> - mcpd reads both `gen_ai.*` and OpenInference `llm.*` attributes, so [existing instrumentation works unchanged](https://mcpd.sh/docs/opentelemetry).
> - An unknown model has no cost, not a cost of zero, under [mcpd's cost rules](https://mcpd.sh/docs/cost).
> - mcpd [forwards OTLP](https://mcpd.sh/docs/forwarding) to Langfuse, LangSmith, Braintrust, Arize, Phoenix and Datadog, so adopting it never closes the door on them.

## Do you need a Mastra tracing alternative or a new framework?

Replacing Mastra and replacing its tracing are two separate decisions, and you can make the second without the first.

![Illustration for Do you need a Mastra tracing alternative or a new framework?](/blog/mastra-tracing-alternative/image-1-b34e05d8d793.webp)

[Infrabase](https://infrabase.ai/alternatives/mastra) describes Mastra as "a TypeScript-first AI framework for building agents, RAG pipelines, and structured workflows." Tracing is one component inside that package. [EverMind](https://evermind.ai/blogs/the-best-mastra-alternatives-for-building-production-ai-agents) makes the same point about runtimes and memory layers: they are "separate architecture decisions, even when a framework packages them together."

Tracing can move on its own because its transport is open. The [OpenTelemetry specification](https://opentelemetry.io/docs/specs/otlp/) says OTLP "describes the encoding, transport, and delivery mechanism of telemetry data between telemetry sources, intermediaries such as collectors and telemetry backends." Any backend that accepts OTLP can receive spans from any source that sends it.

Other stacks treat tracing as a distinct part too. The [OpenAI Agents SDK documentation](https://openai.github.io/openai-agents-python/tracing/) states that "The Agents SDK includes built-in tracing."

Mastra's own [comparisons index](https://mastra.ai/topics/comparisons), which it describes as "Head-to-heads of frameworks, platforms and tools," includes a post titled "Mastra vs Langfuse: Which Fits Your Apps Best?"

Test the requirement in Mastra before adding anything:

1. Write the need as one sentence, for example "find the run where one tool repeated until the step limit" or "redact personal data before it is stored."
2. Open Mastra's observability docs and check whether the spans it records and the exporters it ships meet that sentence.
3. If they do, keep Mastra's tracing. It is the simplest setup, with nothing extra to run.
4. If one need is missing, add one OTLP destination beside it and leave your agents, workflows and tools untouched.

The [mcpd migration page for Mastra](https://mcpd.sh/docs/from-mastra) shows what to point where and what you keep.

## What does a useful agent trace contain?

A useful agent trace records one run as a tree of nested spans, one per model call, tool call or retrieval, each carrying its prompt, completion, token counts, latency and cost. OpenTelemetry's `gen_ai.*` attributes name these fields, so any OTLP backend can read them.

The root span is the agent's run, and every step hangs beneath it. For a support agent that looks up one order, with assumed timings and token counts, the tree looks like this:

```
invoke_agent support-agent         2.9 s
├─ chat example-model              1.1 s   in 812 / out 64
├─ execute_tool lookup_order       0.4 s
└─ chat example-model              1.3 s   in 1,020 / out 210
```

OpenInference, from Arize, is a second attribute set.

[The OTLP specification](https://opentelemetry.io/docs/specs/otlp/) defines OTLP/HTTP and OTLP/gRPC as the wire formats. Because a span is standard data on a standard wire, you can change the backend without touching the agent. mcpd reads both attribute families, so [existing OpenTelemetry instrumentation](https://mcpd.sh/docs/opentelemetry) works unchanged.

mcpd prices each step once, at ingest, from a price book of per-million-token rates. The [mcpd cost docs](https://mcpd.sh/docs/cost) set one rule for gaps: an unknown model has no cost, not a cost of zero, so a missing price never passes as a free call.

[mcpd's search](https://mcpd.sh/) finds a run by what the model said, and the waterfall then shows every step of that run on one clock.

## Which tracing platforms accept OpenTelemetry from an agent?

Langfuse, LangSmith and Braintrust each document OpenTelemetry ingestion, so an OTLP exporter on a Mastra agent can reach any of them.

1. Langfuse is a dedicated tracing and evaluation product. Its licence is MIT, per the [open-source licence comparison](https://mcpd.sh/blog/langsmith-alternative-open-source). Teams that want to self-host a tracing product often start here, and the [guide to running a Langfuse alternative without a database](https://mcpd.sh/blog/langfuse-alternative-without-database) covers a lighter route.

2. LangSmith is LangChain's tracing and evaluation product. [LangSmith's OpenTelemetry guide](https://docs.langchain.com/langsmith/trace-with-opentelemetry) states that "LangSmith supports OpenTelemetry-based tracing, allowing you to send traces from any OpenTelemetry-compatible application." Teams already on LangChain tooling get traces and evaluation in one place.

3. Braintrust is an evaluation and tracing product. [Braintrust's OpenTelemetry docs](https://www.braintrust.dev/docs/integrations/sdk-integrations/opentelemetry) point an exporter at `OTEL_EXPORTER_OTLP_ENDPOINT=https://api.braintrust.dev/otel`. It suits teams whose main need is running evaluations on traced runs.

The same exporter can feed a second destination. mcpd, an [Apache-2.0](https://github.com/loruorg/mcpd) daemon, forwards what it stores as OTLP. Its [forwarding docs](https://mcpd.sh/docs/forwarding) list presets for Langfuse, LangSmith and Braintrust, and the same mechanism covers Arize, Phoenix, Datadog, Honeycomb, New Relic and Grafana.

Because forwarding is plain OTLP, mcpd can sit beside the tool you already use, and you can drop either one later without touching the agent.

## Which option keeps traces on your own infrastructure?

mcpd keeps agent traces on infrastructure you control, because you build it from source and run it as a daemon next to your agent.

The source lives at github.com/loruorg/mcpd, and the hosted version at mcpd.sh/app is the other start route. Built locally, the daemon gives a solo engineer a first trace with no sign-up wall.

Redaction happens before storage. The [mcpd privacy docs](https://mcpd.sh/docs/privacy) say: "Redaction runs before the write, because a secret deleted afterwards was still written down." A platform team can then show an auditor what was never stored, and the [guide to AI agent tracing for audit compliance](https://mcpd.sh/blog/ai-agent-tracing-audit-compliance) walks through the controls.

mcpd also stays outside the request path. The [mcpd README](https://github.com/loruorg/mcpd) states: "It is not a gateway and not a proxy. Nothing travels through mcpd to reach a model, so mcpd being slow or down cannot slow your agent or break it." Teams that won't route model traffic through a new hop can still use it.

The [mcpd home page](https://mcpd.sh/) says: "Any framework, any language, any model provider. Nothing to adopt." A team can keep Mastra and move only the tracing, and the [Mastra migration reference](https://mcpd.sh/docs/from-mastra) lists what to point where.

## Which Mastra tracing alternative fits which team?

mcpd fits a solo engineer and a platform team that want traces they control, and it can also run beside Langfuse, LangSmith or Braintrust for a team already on one of them.

| | mcpd | Langfuse | LangSmith | Braintrust |
| --- | --- | --- | --- | --- |
| What it is | Agent observatory daemon | Open-source LLM engineering platform | not stated in docs | not stated in docs |
| OTLP ingestion | HTTP JSON, HTTP protobuf, gRPC | Documented | Documented | Documented |
| Licence | Apache-2.0 | MIT | not stated in docs | not stated in docs |

[mcpd describes itself](https://mcpd.sh/) as "the unopinionated agent observatory", and it is free with no paid plan. For the move itself, see [how to migrate from Mastra observability to OTLP](https://mcpd.sh/blog/migrate-mastra-observability).

By reader:

- A solo engineer who wants a first trace with nothing to install: mcpd. Use the hosted version at mcpd.sh/app, or build from source and run `mcpd demo`.
- A platform team needing redaction and retention on its own cluster: mcpd, whose redaction runs before anything is stored.
- A team already on a vendor tool that wants a copy of the spans: mcpd beside it. The [mcpd README](https://github.com/loruorg/mcpd) says what mcpd stores it also forwards "as OTLP, to any endpoint you name".

## How do you point an agent's OTLP export at a new endpoint?

You point an agent's OTLP export at a new endpoint by adding a second exporter in Mastra's observability configuration, then checking one run against your old tool. Agents, workflows, tools and memory stay in Mastra; only the destination of the spans changes.

1. Sign up at [mcpd.sh/app](https://mcpd.sh/app) and create a project with a key. 

 To run locally instead, build from github.com/loruorg/mcpd (Rust and Node are both needed) with `make build`, then run `./target/release/mcpd demo` and open `http://localhost:4317`. The interface loads at that address when the daemon is up, and the [free tracing setup guide](https://mcpd.sh/blog/start-tracing-ai-agents-free) covers the first trace in full.

2. Copy the connection settings from the [mcpd OpenTelemetry docs](https://mcpd.sh/docs/opentelemetry), and pass your project key exactly as that page documents it, using the header it names.

3. Add the OTLP exporter beside the existing one, following Mastra's observability documentation for the exporter configuration. Keep the old exporter running. Your old tool should keep receiving runs, which confirms you changed nothing it depends on.

4. Run one agent and compare. If the agent makes one model call and one tool call, trigger that single run and open it in mcpd.

 You should see a root span with a model span and a tool span beneath it, each showing its prompt, completion, token counts and cost. The same figures should appear in your old tool.

 If no run appears, check three things in order: the exporter settings against the docs page, that the key's scope allows ingest, and that the new exporter is enabled in Mastra's configuration.

5. Drop the old exporter once the run matches. Until the two views agree, keep both exporters running. The [Mastra migration order](https://mcpd.sh/blog/migrate-mastra-observability) follows these same steps, and the [from-Mastra docs page](https://mcpd.sh/docs/from-mastra) shows the concept mapping and a side-by-side OpenTelemetry config.

## When should you keep the built-in exporter?

Keep Mastra's built-in tracing when every question you ask about a run is already answered in Mastra's own tooling. To check, run the agent, open its trace, and try to answer the question that sent you looking elsewhere.

Stay put if the agent is one Mastra service, with no second framework or language, and nobody needs redaction, retention rules or traces that cross services. A second destination then adds configuration to maintain and returns nothing.

Add one when the gap is concrete:

- A Python or Go service joins the system and its spans must share a trace.
- You need full-text search over prompts and completions.
- You need cost per step.
- Payloads must be redacted before they are stored.

An OTLP exporter covers each of these, and the agent stays in Mastra. The [migration guide](https://mcpd.sh/blog/migrate-mastra-observability) walks through the steps.

## Frequently asked questions

### What is a Mastra tracing alternative?

A Mastra tracing alternative is a tracing backend that receives your agent's OpenTelemetry spans instead of, or beside, Mastra's built-in tracing. You keep the framework and add an OTLP exporter. [mcpd forwards what it stores](https://github.com/loruorg/mcpd) as OTLP, so it can run beside Langfuse, LangSmith or Braintrust.

### Does mcpd sit in the path of my model calls?

mcpd stays out of the path of your model calls. The [mcpd README](https://github.com/loruorg/mcpd) explains that it is not a gateway or a proxy, so nothing travels through it to reach a model. If mcpd is slow or down, your agent isn't slowed or broken.

### What happens to cost when a model is not in the price book?

Under [mcpd's cost rules](https://mcpd.sh/docs/cost), that step gets no cost, not a cost of zero, so an unpriced model never makes a run look free. You can supply your own price book to add the model's rates.

## Send your first Mastra run to mcpd

Pick the Mastra agent you already run and add one OTLP exporter beside the one it has. Run the agent once, open that run in mcpd, and compare its waterfall with what your current exporter shows for the same run.

If the old view answers every question you ask, keep it. If it doesn't, drop it and keep the new one. A mastra tracing alternative changes only where the spans go, so removing the exporter or pointing it elsewhere later is one config edit. The [migration walkthrough](https://mcpd.sh/blog/migrate-mastra-observability) gives the order of the three moves.

[Start free at mcpd.sh/app](https://mcpd.sh/app). To self-host, build from source at [github.com/loruorg/mcpd](https://github.com/loruorg/mcpd).

## Sources

[mcpd: the unopinionated agent observatory](https://mcpd.sh/) · [How to migrate from mastra observability to OTLP](https://mcpd.sh/blog/migrate-mastra-observability) · [mcpd docs: OpenTelemetry](https://mcpd.sh/docs/opentelemetry) · [mcpd docs: Cost](https://mcpd.sh/docs/cost) · [mcpd docs: Forwarding](https://mcpd.sh/docs/forwarding) · [Mastra Alternatives: 50 Agent Frameworks Compared (2026)](https://infrabase.ai/alternatives/mastra) · [OTLP Specification](https://opentelemetry.io/docs/specs/otlp/) · [mcpd README](https://github.com/loruorg/mcpd). Every other source is linked where the article cites it.

Facts checked on 26 December 2026 against 15 sources.
