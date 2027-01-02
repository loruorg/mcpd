---
description: "LLM observability without a proxy: point your agent's OpenTelemetry exporter at a daemon beside it, and read each run's prompt, cost and latency."
faq:
  - answer: "Read the status banner on the specification page before you pin to attribute names. mcpd reads both gen_ai.* and OpenInference llm.*, so a later rename costs you little."
    question: "Are the OpenTelemetry GenAI conventions stable enough to build on?"
  - answer: "Any framework whose instrumentation emits OpenTelemetry spans, with any model provider."
    question: "Which frameworks and providers work with an OpenTelemetry-based setup?"
  - answer: "Sample. mcpd can keep a fixed fraction by a hash of the trace id. With tail sampling it decides after the run has finished, so it keeps the failed, slow and expensive runs and a share of the rest."
    question: "How do I keep trace volume down in production?"
image: /blog/llm-observability-without-proxy/featured-5b72d239108a.webp
image_alt: Illustration for How to set up LLM observability without a proxy
publishDate: "2026-12-04"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/llm-observability-without-proxy#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q11189\",\"@type\":\"Thing\",\"description\":\"computer server that makes and receives requests on behalf of a user\",\"name\":\"Proxy server\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Proxy_server\",\"https://www.wikidata.org/wiki/Q11189\",\"https://www.google.com/search?kgmid=/m/0kjbp\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q165194\",\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]}],\"dateModified\":\"2027-01-02\",\"datePublished\":\"2026-12-04\",\"description\":\"LLM observability without a proxy: point your agent's OpenTelemetry exporter at a daemon beside it, and read each run's prompt, cost and latency.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Read the status banner on the specification page before you pin to attribute names. mcpd reads both gen_ai.* and OpenInference llm.*, so a later rename costs you little.\"},\"name\":\"Are the OpenTelemetry GenAI conventions stable enough to build on?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Any framework whose instrumentation emits OpenTelemetry spans, with any model provider.\"},\"name\":\"Which frameworks and providers work with an OpenTelemetry-based setup?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Sample. mcpd can keep a fixed fraction by a hash of the trace id. With tail sampling it decides after the run has finished, so it keeps the failed, slow and expensive runs and a share of the rest.\"},\"name\":\"How do I keep trace volume down in production?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q21708200\",\"@type\":\"Organization\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\",\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q116758847\",\"@type\":\"Organization\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q121366924\",\"@type\":\"Thing\",\"description\":\"method of access restriction against automated systems or unauthorized users\",\"name\":\"rate limiting\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q121366924\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q117340550\",\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q756100\",\"@type\":\"Thing\",\"description\":\"JavaScript runtime environment\",\"name\":\"Node.js\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Node.js\",\"https://www.wikidata.org/wiki/Q756100\",\"https://www.google.com/search?kgmid=/m/0bbxf89\"]}],\"name\":\"How to set up LLM observability without a proxy\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/N06JIFuT8YUKyFt7EdhzheVC2Qa5npSr.webp\"},\"url\":\"https://mcpd.sh/blog/llm-observability-without-proxy\"},{\"@id\":\"https://mcpd.sh/blog/llm-observability-without-proxy#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q11189\"},{\"@id\":\"https://www.wikidata.org/wiki/Q165194\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh\"},{\"@type\":\"CreativeWork\",\"name\":\"loruorg/mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry Protocol Exporter\",\"url\":\"https://opentelemetry.io/docs/specs/otel/protocol/exporter/\"},{\"@type\":\"CreativeWork\",\"name\":\"Annotate code for tracing | LangSmith\",\"url\":\"https://docs.smith.langchain.com/observability/how_to_guides/annotate_code\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/integrating\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry Tracing SDK\",\"url\":\"https://opentelemetry.io/docs/specs/otel/trace/sdk/\"},{\"@type\":\"CreativeWork\",\"name\":\"Relay and regions · mcpd\",\"url\":\"https://mcpd.sh/docs/relay\"},{\"@type\":\"CreativeWork\",\"name\":\"The chat completion object | OpenAI API Reference\",\"url\":\"https://platform.openai.com/docs/api-reference/chat/object\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"Messages | Anthropic API Reference\",\"url\":\"https://docs.anthropic.com/en/api/messages\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"LLM Proxies: Friend or Foe? | Modelmetry\",\"url\":\"https://modelmetry.com/blog/llm-proxies-friend-or-foe\"},{\"@type\":\"CreativeWork\",\"name\":\"No LLM Proxy, No Observability: Hidden Costs - amplifyit.io\",\"url\":\"https://www.amplifyit.io/blog/no-llm-proxy-no-observability-hidden-costs\"},{\"@type\":\"CreativeWork\",\"name\":\"Sampling · mcpd\",\"url\":\"https://mcpd.sh/docs/sampling\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"}],\"dateModified\":\"2027-01-02\",\"datePublished\":\"2026-12-04\",\"description\":\"LLM observability without a proxy: point your agent's OpenTelemetry exporter at a daemon beside it, and read each run's prompt, cost and latency.\",\"headline\":\"How to set up LLM observability without a proxy\",\"image\":\"https://api.birchseek.com/m/N06JIFuT8YUKyFt7EdhzheVC2Qa5npSr.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/llm-observability-without-proxy#webpage\"},\"keywords\":[\"llm observability without a proxy\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/llm-observability-without-proxy#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q21708200\"},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\"},{\"@id\":\"https://www.wikidata.org/wiki/Q116758847\"},{\"@id\":\"https://www.wikidata.org/wiki/Q121366924\"},{\"@id\":\"https://www.wikidata.org/wiki/Q117340550\"},{\"@id\":\"https://www.wikidata.org/wiki/Q756100\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1092},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"data and measurements transferred from a remote location to receiving equipment for monitoring\",\"name\":\"Telemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Telemetry\",\"https://www.wikidata.org/wiki/Q209867\",\"https://www.google.com/search?kgmid=/g/121m7wmb\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - llm observability
  - opentelemetry
  - ai agents
  - tracing
  - llm cost tracking
  - redaction
title: "How to set up LLM observability without a proxy"
updatedDate: "2027-01-02"
---

You can get LLM observability without a proxy. Run a daemon that receives OpenTelemetry, such as [mcpd](https://mcpd.sh), beside your agent, and point the agent's exporter at it. Each span carries the prompt, completion, tokens and latency, and mcpd adds the cost. [Nothing travels through mcpd](https://github.com/loruorg/mcpd) to reach a model, so if it is slow or down, your agent isn't.

Say a refund agent repeats the same tool call in production until the bill jumps. You want the prompt, the answer and the per-step cost of that one run, without rerouting your model traffic to get them.

## How do you set it up?

![Illustration for How do you set up LLM observability without a proxy?](/blog/llm-observability-without-proxy/image-1-dd4d85430923.webp)

1. Create a project at [mcpd.sh/app](https://mcpd.sh/app) and copy its key, or run your own daemon with `docker run -p 4317:4317 -v mcpd-data:/data ghcr.io/loruorg/mcpd`.

2. Set the standard [OTLP exporter variables](https://opentelemetry.io/docs/specs/otel/protocol/exporter/) in the agent's environment. For your own daemon, the endpoint is its address.

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
# add your project key as the OTLP header described at https://mcpd.sh/docs/opentelemetry
```

3. Run the agent. Existing OpenTelemetry and OpenInference instrumentation works as is. The run should appear as a waterfall, with model-call and tool-call spans under the root.

If no trace appears, check that the key has the ingest scope, that the endpoint is the right one, and that the protocol is set. The [quickstart](https://mcpd.sh/docs/quickstart) goes through the [first trace](https://mcpd.sh/blog/mcpd-documentation).

## Which routes are there, and what does each capture?

| Route | Captures | Cannot capture | Where it runs |
| --- | --- | --- | --- |
| Vendor SDK | Spans, tokens, latency, tool calls, payloads, in that vendor's format | Calls outside the code you wrap | Inside the agent process |
| OpenTelemetry instrumentation | Model-call spans with tokens, latency, tool calls; payloads only if enabled | Price, unless something adds it | Inside the agent process |
| Usage-API polling | Tokens and cost per time bucket | One run's prompt, completion or tool calls | A scheduled job anywhere |
| Daemon or collector beside the agent | Whatever the instrumentation emits, plus price, redaction and storage | Anything the instrumentation doesn't emit | A separate process on the same host or network |

The daemon receives what the first two emit, so the usual setup is OpenTelemetry instrumentation plus a daemon. [mcpd's integrating guide](https://mcpd.sh/docs/integrating) lists the other ways in.

A vendor SDK is code you add to the agent. [LangSmith's](https://docs.smith.langchain.com/observability/how_to_guides/annotate_code), for example, uses the `@traceable` decorator. That's fine if you're already all-in on one vendor, and awkward for a mixed fleet. Usage-API polling answers "what did we spend per day" with no code change, and nothing about a single run.

## What happens when the observer is slow or down?

The agent keeps working. Finished spans wait in a bounded queue and leave from a background worker. The [OpenTelemetry SDK's batch processor](https://opentelemetry.io/docs/specs/otel/trace/sdk/) has a `maxQueueSize`: "The maximum queue size. After the size is reached spans are dropped." mcpd's six SDKs follow the same rule: recording a span doesn't block, throw or grow without bound.

You lose the traces from that window. To cover longer gaps, run mcpd as a [relay](https://mcpd.sh/docs/relay) beside your agents. It spools what they send and ships it on in order.

A proxy sits in the call path. If it is slow, the model call is slow, and if it is down, the call fails.

## How do you read the prompt and cost of one run?

A customer writes that the refund agent promised money it had no right to give. Paste a phrase from the agent's reply into [full-text search](https://mcpd.sh/docs/searching) and open the run. The waterfall shows every step on one clock, the conversation view shows the tool calls in order, and the model step holds the prompt and the completion. That step is an ordinary OpenTelemetry span (the values here are made up):

```json
{
  "gen_ai.operation.name": "chat",
  "gen_ai.request.model": "example-model",
  "gen_ai.usage.input_tokens": 1200,
  "gen_ai.usage.output_tokens": 85
}
```

The token counts come from the provider. [OpenAI](https://platform.openai.com/docs/api-reference/chat/object) returns a `usage` object with `prompt_tokens` and `completion_tokens`, and [Anthropic](https://docs.anthropic.com/en/api/messages) returns `input_tokens` and `output_tokens`. mcpd [prices them once](https://mcpd.sh/docs/cost), at ingest, from a price book that handles cached tokens, long-prompt tiers and service tiers. A model missing from the book has no cost until you add a rate, because a zero would hide the gap in every total.

Prompts hold personal data and secrets. [mcpd redacts before the write](https://mcpd.sh/docs/privacy) (drop, mask, partial or keyed hash), "because a secret deleted afterwards was still written down." Retention is set in days, erasure requests remove a person's data, and a daemon you run sends nothing anywhere by default. The [security guide](https://mcpd.sh/docs/security) covers keys and access.

## What do you give up without a proxy?

[Modelmetry's write-up](https://modelmetry.com/blog/llm-proxies-friend-or-foe) describes proxies as "offering features like caching, rate limiting, and a unified API for multiple LLM providers." [Amplify IT](https://www.amplifyit.io/blog/no-llm-proxy-no-observability-hidden-costs) puts the cost of skipping one this way: "you lose the control plane that makes AI systems governable."

Those jobs move:

- Caching and routing go into your application or its framework.
- Rate limits are the provider's, plus a limiter in your application that stops one busy service from using them all.
- Keys go into a secrets manager. Give each service its own provider key, so you can revoke one without touching the rest.

mcpd never stops a request in flight. If you need a hard spend cap or a cache shared across teams, use a gateway for that. You can still run mcpd beside it for traces.

A daemon you run forwards what it stores as OTLP to any endpoint you name, with presets for Langfuse, LangSmith, Braintrust, Arize, Phoenix, Datadog, Honeycomb, New Relic, Grafana, Sentry, Weave, Laminar, Helicone, Opik, Elastic and Dynatrace.

## Frequently asked questions

### Are the OpenTelemetry GenAI conventions stable enough to build on?

Read the status banner on the specification page before you pin to attribute names. [mcpd](https://mcpd.sh/docs/opentelemetry) reads both `gen_ai.*` and OpenInference `llm.*`, so a later rename costs you little.

### Which frameworks and providers work with an OpenTelemetry-based setup?

Any framework whose instrumentation emits OpenTelemetry spans, with any model provider.

### How do I keep trace volume down in production?

[Sample](https://mcpd.sh/docs/sampling). mcpd can keep a fixed fraction by a hash of the trace id. With tail sampling it decides after the run has finished, so it keeps the failed, slow and expensive runs and a share of the rest.

## Sources

[mcpd · The unopinionated agent observatory.](https://mcpd.sh) · [loruorg/mcpd README](https://github.com/loruorg/mcpd) · [OpenTelemetry Protocol Exporter](https://opentelemetry.io/docs/specs/otel/protocol/exporter/) · [Annotate code for tracing | LangSmith](https://docs.smith.langchain.com/observability/how_to_guides/annotate_code) · [OpenTelemetry · mcpd](https://mcpd.sh/docs/integrating) · [OpenTelemetry Tracing SDK](https://opentelemetry.io/docs/specs/otel/trace/sdk/) · [Relay and regions · mcpd](https://mcpd.sh/docs/relay) · [Cost · mcpd](https://mcpd.sh/docs/cost).
