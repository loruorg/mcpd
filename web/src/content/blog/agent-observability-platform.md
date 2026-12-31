---
description: "An open source agent observability platform records each run as a tree of steps with prompt, completion and cost. Setup with stock OpenTelemetry packages."
faq:
  - answer: "mcpd doesn't. Your agent calls the model provider directly and sends telemetry to mcpd on the side, so if mcpd is slow or down the agent is not slowed or broken."
    question: "Does an agent observability platform sit in the request path?"
  - answer: "Yes. mcpd reads the OpenTelemetry gen_ai.* attributes and the OpenInference llm.* attributes, so you change only where the exporter sends data."
    question: "Can I use the OpenInference or gen_ai instrumentation I already have?"
  - answer: "No. mcpd stores everything in a single SQLite file by default. A team moves to Postgres or ClickHouse by changing configuration."
    question: "Do I need Postgres or a cluster to try it?"
  - answer: "Yes. A daemon you run forwards what it stores as OTLP to any endpoint you name, so leaving is a configuration change."
    question: "Can I send my data on to another tool later?"
image: /blog/agent-observability-platform/featured-6f493a02ef92.webp
image_alt: "Illustration for Open source agent observability platform: No SDK"
publishDate: "2026-11-06"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/agent-observability-platform#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q43399271\",\"@type\":\"Thing\",\"description\":\"platform for data analytics and monitoring\",\"name\":\"Grafana\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Grafana\",\"https://www.wikidata.org/wiki/Q43399271\",\"https://www.google.com/search?kgmid=/g/11fy132gmf\"]}],\"dateModified\":\"2026-12-14\",\"datePublished\":\"2026-11-06\",\"description\":\"An open source agent observability platform records each run as a tree of steps with prompt, completion and cost. Setup with stock OpenTelemetry packages.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"mcpd doesn't. Your agent calls the model provider directly and sends telemetry to mcpd on the side, so if mcpd is slow or down the agent is not slowed or broken.\"},\"name\":\"Does an agent observability platform sit in the request path?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes. mcpd reads the OpenTelemetry gen_ai.* attributes and the OpenInference llm.* attributes, so you change only where the exporter sends data.\"},\"name\":\"Can I use the OpenInference or gen_ai instrumentation I already have?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. mcpd stores everything in a single SQLite file by default. A team moves to Postgres or ClickHouse by changing configuration.\"},\"name\":\"Do I need Postgres or a cluster to try it?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes. A daemon you run forwards what it stores as OTLP to any endpoint you name, so leaving is a configuration change.\"},\"name\":\"Can I send my data on to another tool later?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q16248637\",\"@type\":\"Organization\",\"description\":\"US IT company\",\"name\":\"Datadog\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Datadog\",\"https://www.wikidata.org/wiki/Q16248637\",\"https://www.google.com/search?kgmid=/m/0wfvvyq\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\",\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q22661306\",\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q141164091\",\"@type\":\"Organization\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q116758847\",\"@type\":\"Organization\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q118876059\",\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]}],\"name\":\"Open source agent observability platform: No SDK\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/VSukSuXLdzmGCry6g4WY2mjDCjZPPbDj.webp\"},\"url\":\"https://mcpd.sh/blog/agent-observability-platform\"},{\"@id\":\"https://mcpd.sh/blog/agent-observability-platform#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"},{\"@id\":\"https://www.wikidata.org/wiki/Q43399271\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"Alerting · mcpd\",\"url\":\"https://mcpd.sh/docs/alerting\"},{\"@type\":\"CreativeWork\",\"name\":\"Evaluation · mcpd\",\"url\":\"https://mcpd.sh/docs/evaluation\"},{\"@type\":\"CreativeWork\",\"name\":\"Trace Context, W3C Recommendation\",\"url\":\"https://www.w3.org/TR/trace-context/\"},{\"@type\":\"CreativeWork\",\"name\":\"Models overview, Anthropic\",\"url\":\"https://docs.anthropic.com/en/docs/about-claude/models/overview\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry Protocol Exporter\",\"url\":\"https://opentelemetry.io/docs/specs/otel/protocol/exporter/\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry Protocol (OTLP) Specification\",\"url\":\"https://opentelemetry.io/docs/specs/otlp/\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenInference Semantic Conventions\",\"url\":\"https://arize-ai.github.io/openinference/spec/semantic_conventions.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Apache License, Version 2.0\",\"url\":\"https://www.apache.org/licenses/LICENSE-2.0\"},{\"@type\":\"CreativeWork\",\"name\":\"Testing · mcpd\",\"url\":\"https://mcpd.sh/docs/testing\"},{\"@type\":\"CreativeWork\",\"name\":\"Security · mcpd\",\"url\":\"https://mcpd.sh/docs/security\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"Relay and regions · mcpd\",\"url\":\"https://mcpd.sh/docs/relay\"}],\"dateModified\":\"2026-12-14\",\"datePublished\":\"2026-11-06\",\"description\":\"An open source agent observability platform records each run as a tree of steps with prompt, completion and cost. Setup with stock OpenTelemetry packages.\",\"headline\":\"Open source agent observability platform: No SDK\",\"image\":\"https://api.birchseek.com/m/VSukSuXLdzmGCry6g4WY2mjDCjZPPbDj.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/agent-observability-platform#webpage\"},\"keywords\":[\"open source agent observability platform\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/agent-observability-platform#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q16248637\"},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\"},{\"@id\":\"https://www.wikidata.org/wiki/Q22661306\"},{\"@id\":\"https://www.wikidata.org/wiki/Q141164091\"},{\"@id\":\"https://www.wikidata.org/wiki/Q116758847\"},{\"@id\":\"https://www.wikidata.org/wiki/Q118876059\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1606},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - agent observability
  - opentelemetry
  - open source
  - llm cost tracking
  - self-hosting
  - agent evaluation
title: "Open source agent observability platform: No SDK"
updatedDate: "2026-12-31"
---

An open source agent observability platform records each agent run as a tree of model calls, tool calls and retrievals, with the exact prompt, completion and cost of every step. [mcpd](https://github.com/loruorg/mcpd) is one: an Apache-2.0 daemon that receives OpenTelemetry from any framework, language or model provider. Nothing travels through it to reach a model.

Your agent works on your laptop, then misbehaves in production. One bad answer is buried in thousands of runs, and nobody can attribute the bill to a step.

## How is it different from logs and traces?

Infrastructure observability asks whether a service is up and fast. A normal trace can say a request returned 200 in 40 ms while the wrong answer sits in the payload. Agent observability stores the payload: the prompt and completion of every step, with its latency, tokens and cost. mcpd's [concepts guide](https://mcpd.sh/docs/concepts) defines the vocabulary.

Take a refund agent that calls an order-lookup tool again and again. Every HTTP request returns 200, the logs show healthy lookups and the latency chart is flat. The span tree shows the loop:

```text
refund_agent (root span)
  chat
  tool lookup_order   200
  chat
  tool lookup_order   200
  tool lookup_order   200
```

Open the second `chat` span: the prompt holds the lookup result, and the completion asks for the same lookup again.

The [W3C Trace Context specification](https://www.w3.org/TR/trace-context/) says the `traceparent` HTTP header "identifies the incoming request in a tracing system". That header is how one trace id follows a request from your API into the agent service and on to its tools.

## How do you set it up without an SDK?

`OTEL_EXPORTER_OTLP_ENDPOINT` and `OTEL_EXPORTER_OTLP_PROTOCOL` are [standard exporter variables](https://opentelemetry.io/docs/specs/otel/protocol/exporter/), and the [OTLP specification](https://opentelemetry.io/docs/specs/otlp/) defines gRPC and HTTP transports. Any exporter that follows them will do.

1. Install the stock OpenTelemetry packages.

```shell
pip install opentelemetry-sdk opentelemetry-exporter-otlp-proto-http
```

2. Create a project and a key in the hosted app, then set the two variables in your agent's environment. Copy the endpoint, the protocol value and the key header from the [OpenTelemetry docs page](https://mcpd.sh/docs/opentelemetry). If the key is passed wrongly, the export fails and the interface stays empty.

3. Wrap the model call in a span that carries the `gen_ai.*` attributes. Take the model identifier from your provider's documentation. [Anthropic's model overview](https://docs.anthropic.com/en/docs/about-claude/models/overview) lists `claude-sonnet-4-5`.

```python
from opentelemetry import trace
from opentelemetry.sdk.trace import TracerProvider
from opentelemetry.sdk.trace.export import BatchSpanProcessor
from opentelemetry.exporter.otlp.proto.http.trace_exporter import OTLPSpanExporter

provider = TracerProvider()
provider.add_span_processor(BatchSpanProcessor(OTLPSpanExporter()))
trace.set_tracer_provider(provider)
tracer = trace.get_tracer("my-agent")

with tracer.start_as_current_span("chat claude-sonnet-4-5") as span:
    span.set_attribute("gen_ai.operation.name", "chat")
    span.set_attribute("gen_ai.request.model", "claude-sonnet-4-5")
    # call the model here, then record what came back
    span.set_attribute("gen_ai.response.model", "claude-sonnet-4-5")
    span.set_attribute("gen_ai.usage.input_tokens", 1200)
    span.set_attribute("gen_ai.usage.output_tokens", 85)

provider.shutdown()
```

4. Run the script and open the project. You should see one run with a single model step, its model names and its token counts. Keep the `provider.shutdown()` call in short scripts: the batch processor sends spans in the background, and a script that exits first sends nothing.

If you already use [OpenInference](https://arize-ai.github.io/openinference/spec/semantic_conventions.html) instrumentation, keep it. mcpd reads its `llm.*` attributes too.

You can [start free](https://mcpd.sh/app) on the hosted version. To self-host, run the published image, `docker run --rm -p 4317:4317 ghcr.io/loruorg/mcpd demo`, or build from source. That needs Rust and Node, because the interface is compiled into the binary:

```shell
make build
./target/release/mcpd demo
```

Open http://localhost:4317 to see the demo data. The [quickstart](https://mcpd.sh/docs/quickstart) covers sending a trace from your own agent.

## What does open source cover?

### Which licence applies?

mcpd is Apache-2.0. The [licence text](https://www.apache.org/licenses/LICENSE-2.0) grants each user "a perpetual, worldwide, non-exclusive, no-charge, royalty-free, irrevocable copyright license to reproduce, prepare Derivative Works of, publicly display, publicly perform, sublicense, and distribute the Work".

### Which features are in the open build?

All of them, with no event limit and no licence key. Single sign-on, SCIM, roles and the audit log are settings on the same binary. The hosted version has plans: Free covers 100,000 events a month, and single sign-on, SCIM and the audit log start with Scale.

### What do you operate?

[One static Rust binary](https://github.com/loruorg/mcpd) with the storage and the web interface built in. It [stores in one SQLite file by default](https://mcpd.sh/blog/agent-observability-sqlite). Set `:memory:` to keep nothing, or Postgres or ClickHouse for a team. Orchestrators can probe `/healthz` and `/readyz`. The [operations guide](https://mcpd.sh/docs/operations) covers the rest.

### Can you get the data out?

A daemon you run forwards what it stores, as OTLP, to any endpoint you name. There are presets for Langfuse, LangSmith, Braintrust, Arize, Phoenix, Datadog, Honeycomb, Grafana and others.

## How do you find one bad run among thousands?

Say a user reports that the refund agent refused a valid refund, and the monthly bill jumps with no step to blame. [How to find one bad agent run](https://mcpd.sh/blog/find-one-bad-agent-run) has the long version of this.

1. Search the payload. Paste a phrase from the agent's reply, such as "I can't process that refund", and [search](https://mcpd.sh) finds the run. A filter on user or model name alone returns thousands.
2. Open the waterfall and the conversation. The same refund-lookup call repeats down the waterfall until the step limit, and the conversation shows each identical tool result. The [runs guide](https://mcpd.sh/docs/runs) covers tracing a failing step.
3. Go from log to span. Logs and traces share a trace id, so the line your tool printed links to the span that wrote it.
4. For the bill, start from the `cost` metric. An exemplar on the spike links to one run, where the per-step cost shows a prompt growing on every turn.
5. Turn on `no_tool_loop`, so the next refund loop doesn't wait for a user complaint.
6. Add monitors. [mcpd evaluates them](https://mcpd.sh/docs/alerting) every 60 seconds on `error_rate`, `latency_p95`, `cost`, `score_mean`, `trace_count`, step-count divergence and run repetition.

A monitor fires once, calls your webhook, and resolves only on a real reading. If traffic stops and no reading arrives, it stays fired, so a quiet hour can't clear an alert for a problem that's still there.

## Why keep scores and feedback separate?

A score is a machine evaluation against a declared scale, such as a check for tool loops or a cost budget. Feedback is a person's judgement of a run. [mcpd keeps them](https://mcpd.sh/docs/evaluation) as two signals and never averages one into the other.

If a refund run passes `no_tool_loop` with 1.0 and a reviewer marks it wrong, a mean of 0.5 can't tell you whether the check caught the failure or missed it. The scale matters for the same reason: 0.8 could mean 8 out of 10 or 80% of a budget.

Scores come from deterministic checks, from a model acting as judge, or from a scorer you define. People work through a review queue, which records feedback beside the scores.

A failed production run can become a case in a dataset, and an experiment then runs two versions of your agent against those cases. The [testing guide](https://mcpd.sh/docs/testing) covers that.

## How is the cost of each step calculated?

A step with 12,000 input tokens and 400 output tokens is priced as 12,000 times the input rate plus 400 times the output rate, each divided by a million. [mcpd does this](https://mcpd.sh/docs/cost) once per step, at ingest. The price book also holds rates for cached tokens and service tiers such as batch, so a step that read half its prompt from cache isn't billed at the full input rate.

If a model name is new, misspelt or served by a gateway under an alias, the step shows its cost as missing. A zero would read as a free step and drag your totals down without a warning. To add the rate, supply your own price book.

Cost is shown per run, per model and per project. The `cost_budget` scorer checks each finished run against a limit you set, and the `cost` monitor calls your webhook when spend crosses the line.

## How do you keep agent traces private and auditable?

The [security documentation](https://mcpd.sh/docs/security) covers these in detail.

1. Redaction runs [before storage](https://mcpd.sh/docs/privacy). A secret you delete later was still written down.
2. Retention is set in days, and erasure requests target a person.
3. A daemon you run sends nothing anywhere by default: no update check, no usage reporting, no telemetry.
4. API keys have six scopes: ingest, read, write, execute, worker and admin. They are compared as SHA-256 hashes, so the stored value isn't a usable key. If you set no keys, ingest and reads are open, which is for a laptop only.
5. Accounts, roles and an audit log record who saw what.
6. Sampling means fewer payloads to protect.
7. A [relay](https://mcpd.sh/docs/relay) runs beside the agents in each region, spools what they send and ships it to the daemons in order. Agents send to a nearby address and never cross a network boundary to reach a single daemon.

## Frequently asked questions

### Does an agent observability platform sit in the request path?

mcpd doesn't. Your agent calls the model provider directly and sends telemetry to mcpd on the side, so if mcpd is slow or down the agent is not slowed or broken.

### Can I use the OpenInference or gen_ai instrumentation I already have?

Yes. mcpd reads the OpenTelemetry `gen_ai.*` attributes and the OpenInference `llm.*` attributes, so you change only where the exporter sends data.

### Do I need Postgres or a cluster to try it?

No. mcpd stores everything in a single SQLite file by default. A team moves to Postgres or ClickHouse by changing configuration.

### Can I send my data on to another tool later?

Yes. A daemon you run forwards what it stores as OTLP to any endpoint you name, so leaving is a configuration change.

## Sources

[mcpd · The unopinionated agent observatory.](https://mcpd.sh) · [mcpd README](https://github.com/loruorg/mcpd) · [OpenTelemetry · mcpd](https://mcpd.sh/docs/opentelemetry) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [Alerting · mcpd](https://mcpd.sh/docs/alerting) · [Evaluation · mcpd](https://mcpd.sh/docs/evaluation) · [Trace Context, W3C Recommendation](https://www.w3.org/TR/trace-context/) · [Security · mcpd](https://mcpd.sh/docs/security).
