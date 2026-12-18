---
description: "Can you get LLM observability without a proxy? Yes: point your agent's OpenTelemetry exporter at mcpd and read each run's prompt, cost and latency. Start free."
faq:
  - answer: The specification page declares the stability level in a status banner, so check that banner before you pin to attribute names. mcpd reads both gen_ai.* and OpenInference llm.* attributes, so either attribute family ingests and a later rename costs you little.
    question: Are the OpenTelemetry GenAI conventions stable enough to build on?
  - answer: An OpenTelemetry-based setup with mcpd works with LangChain, LangGraph, LlamaIndex, CrewAI, Vercel AI SDK, OpenAI Agents SDK, Pydantic AI, AutoGen, Semantic Kernel, Haystack, DSPy or a custom loop. On the provider side it covers OpenAI, Anthropic, Google Gemini, Mistral, Azure OpenAI, Groq, Ollama and vLLM.
    question: Which frameworks and providers work with an OpenTelemetry-based setup?
  - answer: "You keep trace volume down in production by setting one of five sampling modes: always, never, ratio, deterministic or tail. Tail sampling decides once a trace is complete, so it can keep the runs worth reading and drop the rest."
    question: How do I keep trace volume down in production?
image: /blog/llm-observability-without-proxy/featured-5b72d239108a.webp
image_alt: Illustration for How to set up LLM observability without a proxy
publishDate: "2026-12-04"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/llm-observability-without-proxy#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q11189\",\"@type\":\"Thing\",\"description\":\"computer server that makes and receives requests on behalf of a user\",\"name\":\"Proxy server\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Proxy_server\",\"https://www.wikidata.org/wiki/Q11189\",\"https://www.google.com/search?kgmid=/m/0kjbp\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q165194\",\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]}],\"datePublished\":\"2026-12-04\",\"description\":\"Can you get LLM observability without a proxy? Yes: point your agent's OpenTelemetry exporter at mcpd and read each run's prompt, cost and latency. Start free.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The specification page declares the stability level in a status banner, so check that banner before you pin to attribute names. mcpd reads both gen_ai.* and OpenInference llm.* attributes, so either attribute family ingests and a later rename costs you little.\"},\"name\":\"Are the OpenTelemetry GenAI conventions stable enough to build on?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"An OpenTelemetry-based setup with mcpd works with LangChain, LangGraph, LlamaIndex, CrewAI, Vercel AI SDK, OpenAI Agents SDK, Pydantic AI, AutoGen, Semantic Kernel, Haystack, DSPy or a custom loop. On the provider side it covers OpenAI, Anthropic, Google Gemini, Mistral, Azure OpenAI, Groq, Ollama and vLLM.\"},\"name\":\"Which frameworks and providers work with an OpenTelemetry-based setup?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You keep trace volume down in production by setting one of five sampling modes: always, never, ratio, deterministic or tail. Tail sampling decides once a trace is complete, so it can keep the runs worth reading and drop the rest.\"},\"name\":\"How do I keep trace volume down in production?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q21708200\",\"@type\":\"Organization\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\",\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q116758847\",\"@type\":\"Organization\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q121366924\",\"@type\":\"Thing\",\"description\":\"method of access restriction against automated systems or unauthorized users\",\"name\":\"rate limiting\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q121366924\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q117340550\",\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q756100\",\"@type\":\"Thing\",\"description\":\"JavaScript runtime environment\",\"name\":\"Node.js\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Node.js\",\"https://www.wikidata.org/wiki/Q756100\",\"https://www.google.com/search?kgmid=/m/0bbxf89\"]}],\"name\":\"How to set up LLM observability without a proxy\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/N06JIFuT8YUKyFt7EdhzheVC2Qa5npSr.webp\"},\"url\":\"https://mcpd.sh/blog/llm-observability-without-proxy\"},{\"@id\":\"https://mcpd.sh/blog/llm-observability-without-proxy#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q11189\"},{\"@id\":\"https://www.wikidata.org/wiki/Q165194\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh\"},{\"@type\":\"CreativeWork\",\"name\":\"loruorg/mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry Protocol Exporter\",\"url\":\"https://opentelemetry.io/docs/specs/otel/protocol/exporter/\"},{\"@type\":\"CreativeWork\",\"name\":\"Annotate code for tracing | LangSmith\",\"url\":\"https://docs.smith.langchain.com/observability/how_to_guides/annotate_code\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/integrating\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry Tracing SDK\",\"url\":\"https://opentelemetry.io/docs/specs/otel/trace/sdk/\"},{\"@type\":\"CreativeWork\",\"name\":\"Relay and regions · mcpd\",\"url\":\"https://mcpd.sh/docs/relay\"},{\"@type\":\"CreativeWork\",\"name\":\"The chat completion object | OpenAI API Reference\",\"url\":\"https://platform.openai.com/docs/api-reference/chat/object\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"Messages | Anthropic API Reference\",\"url\":\"https://docs.anthropic.com/en/api/messages\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"LLM Proxies: Friend or Foe? | Modelmetry\",\"url\":\"https://modelmetry.com/blog/llm-proxies-friend-or-foe\"},{\"@type\":\"CreativeWork\",\"name\":\"No LLM Proxy, No Observability: Hidden Costs - amplifyit.io\",\"url\":\"https://www.amplifyit.io/blog/no-llm-proxy-no-observability-hidden-costs\"},{\"@type\":\"CreativeWork\",\"name\":\"Sampling · mcpd\",\"url\":\"https://mcpd.sh/docs/sampling\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"}],\"dateModified\":\"2026-12-04\",\"datePublished\":\"2026-12-04\",\"description\":\"Can you get LLM observability without a proxy? Yes: point your agent's OpenTelemetry exporter at mcpd and read each run's prompt, cost and latency. Start free.\",\"headline\":\"How to set up LLM observability without a proxy\",\"image\":\"https://api.birchseek.com/m/N06JIFuT8YUKyFt7EdhzheVC2Qa5npSr.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/llm-observability-without-proxy#webpage\"},\"keywords\":[\"llm observability without a proxy\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/llm-observability-without-proxy#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q21708200\"},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\"},{\"@id\":\"https://www.wikidata.org/wiki/Q116758847\"},{\"@id\":\"https://www.wikidata.org/wiki/Q121366924\"},{\"@id\":\"https://www.wikidata.org/wiki/Q117340550\"},{\"@id\":\"https://www.wikidata.org/wiki/Q756100\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1966},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - llm observability
  - opentelemetry
  - ai agents
  - tracing
  - llm cost tracking
  - redaction
title: How to set up LLM observability without a proxy
---

**Yes, LLM observability without a proxy works: run [mcpd, a daemon](https://mcpd.sh) that receives OpenTelemetry, beside your agent and point `OTEL_EXPORTER_OTLP_ENDPOINT` and `OTEL_EXPORTER_OTLP_PROTOCOL` at it. Each span carries the prompt, completion, tokens, latency and cost. As the [mcpd README](https://github.com/loruorg/mcpd) puts it, nothing travels through mcpd to reach a model, so mcpd being slow or down cannot slow your agent or break it.**

A refund agent works on your laptop, then in production it repeats the same tool call until the bill jumps. You want the exact prompt, the answer and the per-step cost of that one run, and you want them without rerouting model traffic through a proxy.

After reading, you can trace that agent without changing how its model calls travel and find the run that looped.

> **Key Takeaways**
> - A usage API reports aggregates, so it can't find the one run that looped.
> - Redaction has to run before storage, because deleting a secret later leaves it written.
> - A blank cost for an unknown model keeps the gap visible; a zero would hide it in every total.
> - Without a proxy, caching, rate limiting, key management and routing move into your code and your provider settings.

## How do you set up LLM observability without a proxy?

You set up LLM observability without a proxy by pointing the agent's OpenTelemetry exporter at mcpd through environment variables, and the agent's code stays as it is. The setup takes four steps.

![Illustration for How do you set up LLM observability without a proxy?](/blog/llm-observability-without-proxy/image-1-dd4d85430923.webp)

1. Get a key, or build the daemon. For the hosted version, create a project at [mcpd.sh/app](https://mcpd.sh/app) and copy its key. To self-host, build from source at github.com/loruorg/mcpd with `make build` (Rust and Node are both needed), then run `./target/release/mcpd demo`. You've succeeded when the interface loads or your project page opens.

2. Export the OpenTelemetry variables. Put these in the agent's environment:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
# add your project key as the OTLP header described at https://mcpd.sh/docs/opentelemetry
```

The [OpenTelemetry OTLP exporter specification](https://opentelemetry.io/docs/specs/otel/protocol/exporter/) defines `OTEL_EXPORTER_OTLP_ENDPOINT` and `OTEL_EXPORTER_OTLP_PROTOCOL`, and lists `http/json` among the protocol values. Those two variables, plus the key header, are the entire change to the agent's environment.

On a self-hosted daemon, take the endpoint from the [OpenTelemetry docs page](https://mcpd.sh/docs/opentelemetry).

3. Run the agent unchanged. Existing OpenTelemetry and OpenInference instrumentation works as is. You've succeeded when the run appears as a waterfall, with model-call and tool-call spans nested under the root span.

4. Configure the same artefact (platform team). Redaction, retention, forwarding as OTLP to a backend you already run, and accounts with single sign-on on your own cluster are all configuration on the same build.

If no trace appears, check these in order:

- The key's scope includes ingest.
- The endpoint matches the one you built or signed up for.
- The protocol is `http/json`.

 The [quickstart](https://mcpd.sh/docs/quickstart) walks through the first trace end to end.

## Which route to LLM observability without a proxy captures what?

The four routes to LLM observability without a proxy (a vendor SDK, OpenTelemetry instrumentation, usage-API polling and a daemon beside the agent) differ in what reaches your backend and where they run.

| Route | Captures | Cannot capture | Where it runs |
| --- | --- | --- | --- |
| Vendor SDK | Spans, tokens, latency, tool calls, payloads, in that vendor's format | Calls outside the code you wrap | Inside the agent process |
| OpenTelemetry instrumentation | Model-call spans with tokens, latency, tool calls; payloads only if enabled | Price, unless something adds it | Inside the agent process |
| Usage-API polling | Tokens and cost per time bucket | One run's prompt, completion or tool calls | A scheduled job anywhere |
| Daemon or collector beside the agent | Whatever the instrumentation emits, plus price, redaction and storage | Anything the instrumentation doesn't emit | A separate process on the same host or network |

[LangSmith's documentation](https://docs.smith.langchain.com/observability/how_to_guides/annotate_code) wires tracing through its own SDK, using the `@traceable` decorator, so it's code you add to the agent. That makes it a good fit for LangChain code and a poor fit for a mixed fleet.

mcpd reads both families, so existing instrumentation works unchanged; [mcpd's integrating guide](https://mcpd.sh/docs/integrating) lists the other ways in.

A bucket sums many requests, so it can't show you which run looped or what a tool returned.

The daemon receives what the first two routes emit. It takes OTLP, prices the tokens, redacts and stores, and it records only what the instrumentation emits. According to the [mcpd repository](https://github.com/loruorg/mcpd), nothing travels through it to reach a provider.

Each route suits a different team:

- A solo operator: OpenTelemetry instrumentation into the daemon, hosted or local. You get payloads and per-step cost without a new dependency.
- A platform team with an existing backend: OpenTelemetry instrumentation, with the daemon or your own collector beside the agents. You keep one format across teams and add redaction before storage.
- A finance-only question: usage-API polling. It answers spend per day or hour and needs no code change.
- A team already all-in on one vendor: that vendor's SDK, accepting that its format is what you get.

## What happens to the agent when the observer is slow or down?

When a non-blocking observer is slow or down, the agent keeps working, because finished spans wait in a bounded queue and leave from a background worker. When the queue is full, the observer drops spans instead of waiting.

The agent's model call never waits on the export. A slow or unreachable observer costs you some traces and never a failed request.

A proxy sits in the call path:

- Your agent sends the request to the proxy, the proxy forwards it to the provider, and the answer returns the same way.
- If the proxy is slow, the model call is slow.
- If the proxy is down, the call fails.

The [OpenTelemetry SDK specification](https://opentelemetry.io/docs/specs/otel/trace/sdk/) describes the first piece, asynchronous batch export. Its batching span processor has a `maxQueueSize` setting, defined as "The maximum queue size. After the size is reached spans are dropped." Spans leave on a timer, `scheduledDelayMillis`, "The delay interval in milliseconds between two consecutive exports."

The second piece is the SDK itself. The [mcpd README](https://github.com/loruorg/mcpd) says mcpd's six native SDKs record a span without blocking, without throwing and without growing without bound. If mcpd is unreachable, the agent does not notice. A conformance suite checks that all six write structurally identical traces.

The third piece is where the daemon runs. It sits beside the agent, so nothing travels through it to reach a model, and the call to the provider never depends on it.

While the observer is down, you lose the traces from that window. To cover longer gaps, mcpd can run as a [relay, a collector beside your agents](https://mcpd.sh/docs/relay) that spools ingest requests and ships them on in order. The `/healthz` and `/readyz` probes show whether a daemon is up.

## How do you read the exact prompt and cost of one run?

You read the exact prompt and cost of one run by searching for what the model said, opening the run's waterfall and selecting the step that made the model call.

Say a customer writes that the refund agent promised money it had no right to give. [mcpd's home page](https://mcpd.sh) says search finds a run by what the model said. Paste a phrase from the agent's reply into [full-text search over the payload](https://mcpd.sh/docs/searching), which matches wording rather than labels.

The run opens in these views:

- The waterfall shows every step on one clock.
- The conversation view shows each tool call in order, and each step lists its own cost.
- The model-call step holds the prompt the model received and the completion it returned.

That step is an ordinary OpenTelemetry span. The values in this span's attributes are assumed:

```json
{
  "gen_ai.operation.name": "chat",
  "gen_ai.request.model": "example-model",
  "gen_ai.usage.input_tokens": 1200,
  "gen_ai.usage.output_tokens": 85
}
```

Two controls make this data safe to keep. The first is redaction, which [mcpd's privacy docs](https://mcpd.sh/docs/privacy) say "runs before the write, because a secret deleted afterwards was still written down." It applies to every signal in four modes (drop, mask, partial, keyed hash).

Retention is set in days, and erasure requests remove a person's data. With a default configuration nothing leaves the machine. The [security guide](https://mcpd.sh/docs/security) covers keys and access.

The second control is honest pricing. [OpenAI's chat completion object](https://platform.openai.com/docs/api-reference/chat/object) returns a `usage` object with `prompt_tokens` and `completion_tokens`, and [Anthropic's Messages response](https://docs.anthropic.com/en/api/messages) returns `usage` with `input_tokens` and `output_tokens`.

mcpd prices those provider-reported counts once, at ingest, per step, from a price book of per-million-token rates. The book handles cached tokens, long-prompt tiers and service tiers.

A model missing from the book gets no price. [mcpd's cost docs](https://mcpd.sh/docs/cost) state it plainly: "An unknown model has no cost, not a cost of zero." Borrowing another model's rate would put a wrong number into the spend report, so the step shows no cost until a rate exists. You can supply your own price book to add it.

## Where do caching, rate limits and keys go in LLM observability without a proxy?

Without a proxy, caching and routing go into your application, rate limits sit with the provider plus your own limiter, and keys go into a secrets manager.

[Modelmetry's write-up](https://modelmetry.com/blog/llm-proxies-friend-or-foe) describes proxies as "offering features like caching, rate limiting, and a unified API for multiple LLM providers." [Amplify IT](https://www.amplifyit.io/blog/no-llm-proxy-no-observability-hidden-costs) states the cost of skipping one: "you lose the control plane that makes AI systems governable."

Each of those functions becomes a design responsibility in your own stack:

- Caching and routing: your application or its framework decides when to reuse an answer and which model receives a request.
- Rate limits: the provider's limits apply, and a limiter in your application stops one busy service from using them all.
- Keys: a secrets manager holds them, and each service gets its own provider key, so you can revoke one without touching the rest.

mcpd observes and does not enforce. It never stops a request in flight, because mcpd is not a gateway, a proxy or a model router.

If you need one point that blocks a request before it reaches a provider, such as a hard spend cap or a cache shared across teams, choose a gateway. You can still run mcpd beside it for traces.

What mcpd stores, it forwards as OTLP to any endpoint you name, with presets for Langfuse, LangSmith, Braintrust, Arize, Phoenix, Datadog, Honeycomb, New Relic, Grafana, Sentry, Weave, Laminar, Helicone, Opik, Elastic and Dynatrace.

## Frequently asked questions

### Are the OpenTelemetry GenAI conventions stable enough to build on?

The specification page carries a status banner that declares the stability level, so read it before you pin to attribute names. [mcpd's OpenTelemetry docs](https://mcpd.sh/docs/opentelemetry) say it reads both gen_ai.* and OpenInference llm.* attributes, so either family ingests and a later rename costs you little.

### How do I keep trace volume down in production?

Set a [sampling mode in mcpd](https://mcpd.sh/docs/sampling): always, never, ratio, deterministic or tail. Tail sampling decides once a trace is complete, so it can keep the runs worth reading and drop the rest.

## Send your first proxyless trace to mcpd

Set `OTEL_EXPORTER_OTLP_ENDPOINT` and `OTEL_EXPORTER_OTLP_PROTOCOL` in the environment your agent already runs in, leave the agent's code alone, and trigger one run. Open that run and read the prompt, the completion and the cost of each step.

If you work alone, use the hosted version at [mcpd.sh/app](https://mcpd.sh/app) and point the exporter at the endpoint your project gives you. If your team keeps data on its own network, build the daemon from source at [github.com/loruorg/mcpd](https://github.com/loruorg/mcpd) and take the receiving address from the [OpenTelemetry docs](https://mcpd.sh/docs/opentelemetry).

Start free at [mcpd.sh/app](https://mcpd.sh/app).

## Sources

[mcpd · The unopinionated agent observatory.](https://mcpd.sh) · [loruorg/mcpd README](https://github.com/loruorg/mcpd) · [OpenTelemetry Protocol Exporter](https://opentelemetry.io/docs/specs/otel/protocol/exporter/) · [Annotate code for tracing | LangSmith](https://docs.smith.langchain.com/observability/how_to_guides/annotate_code) · [OpenTelemetry · mcpd](https://mcpd.sh/docs/integrating) · [OpenTelemetry Tracing SDK](https://opentelemetry.io/docs/specs/otel/trace/sdk/) · [Relay and regions · mcpd](https://mcpd.sh/docs/relay) · [Cost · mcpd](https://mcpd.sh/docs/cost). Every other source is linked where the article cites it.
