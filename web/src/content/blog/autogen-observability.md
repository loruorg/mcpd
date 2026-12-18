---
description: How do you add AutoGen observability? Pass a tracer_provider to the runtime, set two OTLP variables and read gen_ai spans. Learn the 5 steps and start tracing.
faq:
  - answer: "You don't need a vendor SDK or account, because current AutoGen packages emit OpenTelemetry traces when you pass a tracer_provider to the runtime, so any OTLP exporter works. Set OTEL_EXPORTER_OTLP_ENDPOINT and OTEL_EXPORTER_OTLP_PROTOCOL, then point them at https://api.mcpd.sh with http/json and a project key, or at mcpd built from source."
    question: Do I need a vendor SDK or account to observe AutoGen?
  - answer: "The AutoGen 0.2 SQLite logger does not apply to current AutoGen, because it belongs to the 0.2 line, whose documentation lists a SQLite and file logger as built-in logging. Current AutoGen logs through the TRACE_LOGGER_NAME logger and traces through the runtime's tracer_provider."
    question: Does the AutoGen 0.2 SQLite logger still apply to current AutoGen?
  - answer: You can send the same traces to another backend later, because mcpd forwards OTLP to any endpoint you name, with presets for Langfuse, LangSmith, Arize, Phoenix, Datadog and Honeycomb. Your AutoGen instrumentation stays as it is when you change the destination for your traces.
    question: Can I send the same traces to another backend later?
image: /blog/autogen-observability/featured-c9f89d1e34d2.webp
image_alt: Illustration for How to add AutoGen observability with OpenTelemetry
publishDate: "2026-12-07"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/autogen-observability#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q949532\",\"@type\":\"Thing\",\"description\":\"chronological record of computer operations\",\"name\":\"Logging\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Logging_(computing)\",\"https://www.wikidata.org/wiki/Q949532\",\"https://www.google.com/search?kgmid=/m/02qxqnj\"]}],\"datePublished\":\"2026-12-07\",\"description\":\"How do you add AutoGen observability? Pass a tracer_provider to the runtime, set two OTLP variables and read gen_ai spans. Learn the 5 steps and start tracing.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You don't need a vendor SDK or account, because current AutoGen packages emit OpenTelemetry traces when you pass a tracer_provider to the runtime, so any OTLP exporter works. Set OTEL_EXPORTER_OTLP_ENDPOINT and OTEL_EXPORTER_OTLP_PROTOCOL, then point them at https://api.mcpd.sh with http/json and a project key, or at mcpd built from source.\"},\"name\":\"Do I need a vendor SDK or account to observe AutoGen?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The AutoGen 0.2 SQLite logger does not apply to current AutoGen, because it belongs to the 0.2 line, whose documentation lists a SQLite and file logger as built-in logging. Current AutoGen logs through the TRACE_LOGGER_NAME logger and traces through the runtime's tracer_provider.\"},\"name\":\"Does the AutoGen 0.2 SQLite logger still apply to current AutoGen?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can send the same traces to another backend later, because mcpd forwards OTLP to any endpoint you name, with presets for Langfuse, LangSmith, Arize, Phoenix, Datadog and Honeycomb. Your AutoGen instrumentation stays as it is when you change the destination for your traces.\"},\"name\":\"Can I send the same traces to another backend later?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q28865\",\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\",\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q319417\",\"@type\":\"Thing\",\"description\":\"serverless relational database management system (RDBMS)\",\"name\":\"SQLite\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SQLite\",\"https://www.wikidata.org/wiki/Q319417\",\"https://www.google.com/search?kgmid=/m/01kgq9\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q209867\",\"@type\":\"Thing\",\"description\":\"data and measurements transferred from a remote location to receiving equipment for monitoring\",\"name\":\"Telemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Telemetry\",\"https://www.wikidata.org/wiki/Q209867\",\"https://www.google.com/search?kgmid=/g/121m7wmb\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2283\",\"@type\":\"Organization\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]}],\"name\":\"How to add AutoGen observability with OpenTelemetry\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/RTnPjFOLS3Ael2K8I8r3A_asrnOrDZGF.webp\"},\"url\":\"https://mcpd.sh/blog/autogen-observability\"},{\"@id\":\"https://mcpd.sh/blog/autogen-observability#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"},{\"@id\":\"https://www.wikidata.org/wiki/Q949532\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"AutoGen Observability \\u0026 Monitoring with OpenTelemetry\",\"url\":\"https://signoz.io/docs/autogen-observability/\"},{\"@type\":\"CreativeWork\",\"name\":\"Agent Observability | AutoGen 0.2\",\"url\":\"https://microsoft.github.io/autogen/0.2/docs/topics/llm-observability/\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"Tracing and Observability | AutoGen\",\"url\":\"https://microsoft.github.io/autogen/stable/user-guide/core-user-guide/framework/telemetry.html\"},{\"@type\":\"CreativeWork\",\"name\":\"autogen_core | AutoGen\",\"url\":\"https://microsoft.github.io/autogen/stable/reference/python/autogen_core.html\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"loruorg/mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"Alerting · mcpd\",\"url\":\"https://mcpd.sh/docs/alerting\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/security\"},{\"@type\":\"CreativeWork\",\"name\":\"Searching · mcpd\",\"url\":\"https://mcpd.sh/docs/searching\"},{\"@type\":\"CreativeWork\",\"name\":\"Forwarding · mcpd\",\"url\":\"https://mcpd.sh/docs/forwarding\"}],\"dateModified\":\"2026-12-07\",\"datePublished\":\"2026-12-07\",\"description\":\"How do you add AutoGen observability? Pass a tracer_provider to the runtime, set two OTLP variables and read gen_ai spans. Learn the 5 steps and start tracing.\",\"headline\":\"How to add AutoGen observability with OpenTelemetry\",\"image\":\"https://api.birchseek.com/m/RTnPjFOLS3Ael2K8I8r3A_asrnOrDZGF.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/autogen-observability#webpage\"},\"keywords\":[\"autogen observability\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/autogen-observability#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q28865\"},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\"},{\"@id\":\"https://www.wikidata.org/wiki/Q319417\"},{\"@id\":\"https://www.wikidata.org/wiki/Q209867\"},{\"@id\":\"https://www.wikidata.org/wiki/Q364\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2283\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1014},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - autogen
  - observability
  - opentelemetry
  - tracing
  - multi-agent
title: How to add AutoGen observability with OpenTelemetry
---

**AutoGen observability [runs on plain OpenTelemetry](https://signoz.io/docs/autogen-observability/) and needs three parts: a `tracer_provider` passed to the runtime, the `OTEL_EXPORTER_OTLP_ENDPOINT` and `OTEL_EXPORTER_OTLP_PROTOCOL` variables, and a backend that reads `gen_ai.*` spans. That backend can be the hosted mcpd at `https://api.mcpd.sh` or mcpd built from source. Emitting the data needs no vendor SDK or account.**

Your multi-agent AutoGen app works locally, then misbehaves in production, and the logs can't say which run went wrong. Tracing records each agent turn, model call and tool call as spans you can open later.

Once tracing is wired up, you can read the shape of a run and go from a user's complaint to the one run that explains it.

> **Key Takeaways**
> - [Cost](https://mcpd.sh/docs/cost) is token counts times a per-million-token rate, priced once at ingest.
> - Deterministic scorers such as [`no_tool_loop` and `cost_budget`](https://mcpd.sh/docs/evaluation) flag looping or expensive runs without calling a model.
> - The exporter sends spans off the model call path, so a slow backend cannot stall your agent.

## How do you set up AutoGen observability with plain OpenTelemetry?

Setting up AutoGen observability over plain OpenTelemetry takes five steps and no vendor package. [AutoGen's tracing documentation](https://microsoft.github.io/autogen/stable/user-guide/core-user-guide/framework/telemetry.html) says "AutoGen has native support for open telemetry", so the runtime only needs a tracer provider.

![Illustration for How do you set up AutoGen observability with plain OpenTelemetry?](/blog/autogen-observability/image-1-60447b87db4e.webp)

1. Pick a start route and install the packages. Run `pip install autogen-core opentelemetry-sdk opentelemetry-exporter-otlp-proto-http`.

 For the hosted route, create a project at mcpd.sh/app and copy its key. For the local route, build from source at github.com/loruorg/mcpd with `make build` (Rust and Node are both needed), then run `./target/release/mcpd demo`.

2. Pass a tracer provider to the runtime.

   ```python
   from autogen_core import SingleThreadedAgentRuntime
   from opentelemetry.exporter.otlp.proto.http.trace_exporter import OTLPSpanExporter
   from opentelemetry.sdk.resources import Resource
   from opentelemetry.sdk.trace import TracerProvider
   from opentelemetry.sdk.trace.export import BatchSpanProcessor

   tracer_provider = TracerProvider(resource=Resource({"service.name": "autogen-app"}))
   tracer_provider.add_span_processor(BatchSpanProcessor(OTLPSpanExporter()))
   runtime = SingleThreadedAgentRuntime(tracer_provider=tracer_provider)
   ```

 The script should start with no import error.

3. Attach a handler to `TRACE_LOGGER_NAME`. The [autogen-core reference](https://microsoft.github.io/autogen/stable/reference/python/autogen_core.html) describes it as the "Logger name used for developer intended trace logging." It adds that the log's content and format shouldn't be depended upon, so read it rather than parse it.

 Call `logging.getLogger(TRACE_LOGGER_NAME).addHandler(logging.StreamHandler())` and set its level to `DEBUG`. Log lines then print in your terminal.

4. Set the exporter variables, then run the app.

 Put the project key in `OTEL_EXPORTER_OTLP_HEADERS`, using the header name on the [mcpd OpenTelemetry page](https://mcpd.sh/docs/opentelemetry), which lists OTLP over HTTP as an ingest route.

   ```shell
   export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
   export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
   ```

 After one agent turn, a run appears in the interface. The [mcpd integration guide](https://mcpd.sh/docs/integrating) covers the other ways in.

5. Run the daemon beside the agent. mcpd's [README on GitHub](https://github.com/loruorg/mcpd) says nothing travels through it to reach a model, so it being slow or down cannot slow your agent or break it. Spans leave through the exporter's batch processor, off the model call path.

## What does one multi-agent run look like as a trace, and what did it cost?

An AutoGen run is a tree of spans: an agent turn at the top, with each model call and tool call nested beneath it. Model spans carry `gen_ai.*` attributes for the model and the input and output token counts, and those counts set the cost.

A turn that calls one tool and then answers looks like this:

```text
agent turn
  model call      (decides to use a tool)
  tool call
  model call      (writes the answer)
```

mcpd also reads the [OpenInference `llm.*` attributes](https://mcpd.sh/docs/opentelemetry), so instrumentation written for either convention works unchanged. The [mcpd concepts page](https://mcpd.sh/docs/concepts) defines the span vocabulary.

mcpd multiplies the token counts on each step by a rate from the price book, then shows the result per run, per model and per project. Its [cost docs](https://mcpd.sh/docs/cost) say it plainly: "An unknown model has no cost, not a cost of zero." You can supply your own price book.

## How does AutoGen observability get you from a complaint to one run?

AutoGen observability gets you from a complaint to one run by flagging runs with checks that never call a model, then searching the payload and opening the step that failed.

1. Score every run with the deterministic scorers. Turn on `no_tool_loop`, `tool_efficiency`, `cost_budget` and `latency_budget`. You get a list of runs with failing scores instead of thousands of unlabelled traces.

2. Add a monitor and a webhook. A [monitor](https://mcpd.sh/docs/alerting) on `cost`, `latency_p95` or `error_rate` latches. It fires once, resolves only on a real reading, and calls your webhook, so you see one fired monitor instead of a page per run.
3. Search the payload. Type a phrase the model said or a tool returned. [Full-text search over the payload](https://mcpd.sh/docs/searching) shows the matching runs, so a user's complaint wording leads you straight to the run.
4. Open the failing step. Read the exact prompt and the exact completion: they are the evidence.

If an AutoGen agent calls the same lookup tool with the same arguments again and again, `no_tool_loop` flags that run. The cost monitor fires once as spend climbs. You open the flagged run's repeated step to see why the agent kept asking, and no model judged anything along the way.

The stored prompts and completions are user data. Retention is set in days, and erasure requests about a person are supported. Access is controlled by the key scopes and roles in the [mcpd security docs](https://mcpd.sh/docs/security).

To try these four steps on your own traces, [read the quickstart](https://mcpd.sh/docs/quickstart).

## Frequently asked questions

### Do I need a vendor SDK or account to observe AutoGen?

No. Current AutoGen packages emit OpenTelemetry traces when you pass a `tracer_provider` to the runtime, so any OTLP exporter works.

### Does the AutoGen 0.2 SQLite logger still apply to current AutoGen?

It belongs to the 0.2 line. [AutoGen 0.2's observability docs](https://microsoft.github.io/autogen/0.2/docs/topics/llm-observability/) document a SQLite and file logger and an AgentOps integration. Current AutoGen logs through the `TRACE_LOGGER_NAME` logger and traces through the runtime's `tracer_provider`.

### Can I send the same traces to another backend later?

Yes. [mcpd forwards OTLP](https://mcpd.sh/docs/forwarding) to any endpoint you name, with presets for Langfuse, LangSmith, Arize, Phoenix, Datadog and Honeycomb. Your instrumentation stays as it is.

## Sources

[AutoGen Observability & Monitoring with OpenTelemetry](https://signoz.io/docs/autogen-observability/) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [Tracing and Observability | AutoGen](https://microsoft.github.io/autogen/stable/user-guide/core-user-guide/framework/telemetry.html) · [autogen_core | AutoGen](https://microsoft.github.io/autogen/stable/reference/python/autogen_core.html) · [OpenTelemetry · mcpd](https://mcpd.sh/docs/opentelemetry) · [loruorg/mcpd README](https://github.com/loruorg/mcpd) · [Alerting · mcpd](https://mcpd.sh/docs/alerting) · [Privacy · mcpd](https://mcpd.sh/docs/security). Every other source is linked where the article cites it.
