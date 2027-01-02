---
description: "Start tracing AI agents free: set two OpenTelemetry variables and a project key, run your agent, and see each prompt, answer and cost."
faq:
  - answer: "Sign up at mcpd.sh/app, create a project key, and set the two exporter variables and the key in your agent's environment. Run the agent once. The free plan covers 100,000 events a month. Or run mcpd yourself, free and without limits."
    question: "How do I start tracing AI agents for free?"
  - answer: "No. An agent that already exports OpenTelemetry spans needs only the exporter settings. The OpenTelemetry guide lists the supported conventions."
    question: "Do I need an SDK or to change my framework?"
  - answer: "No. mcpd sits beside your agent. If the daemon is slow or down, your agent's model calls run the same way."
    question: "Can mcpd slow down or break my agent?"
  - answer: "Your agent sends spans only to the address in OTEL_EXPORTER_OTLP_ENDPOINT. With https://api.mcpd.sh, they go to your project there, prompts included. To keep them local, run your own daemon and point the exporter at it. It sends nothing out by default."
    question: "Is my prompt data sent anywhere by default?"
  - answer: "Yes. A daemon you run forwards what it stores as OTLP to any endpoint you name, and your agent's instrumentation doesn't change."
    question: "Can I move my traces to another tool later?"
publishDate: "2026-10-30"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/start-tracing-ai-agents-free#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q125446413\",\"@type\":\"Organization\",\"description\":\"large language model company\",\"name\":\"LlamaIndex\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LlamaIndex\",\"https://www.wikidata.org/wiki/Q125446413\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q165194\",\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q21708200\",\"@type\":\"Organization\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]}],\"dateModified\":\"2027-01-02\",\"datePublished\":\"2026-10-30\",\"description\":\"Start tracing AI agents free: set two OpenTelemetry variables and a project key, run your agent, and see each prompt, answer and cost.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Sign up at mcpd.sh/app, create a project key, and set the two exporter variables and the key in your agent's environment. Run the agent once. The free plan covers 100,000 events a month. Or run mcpd yourself, free and without limits.\"},\"name\":\"How do I start tracing AI agents for free?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. An agent that already exports OpenTelemetry spans needs only the exporter settings. The OpenTelemetry guide lists the supported conventions.\"},\"name\":\"Do I need an SDK or to change my framework?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. mcpd sits beside your agent. If the daemon is slow or down, your agent's model calls run the same way.\"},\"name\":\"Can mcpd slow down or break my agent?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Your agent sends spans only to the address in OTEL_EXPORTER_OTLP_ENDPOINT. With https://api.mcpd.sh, they go to your project there, prompts included. To keep them local, run your own daemon and point the exporter at it. It sends nothing out by default.\"},\"name\":\"Is my prompt data sent anywhere by default?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes. A daemon you run forwards what it stores as OTLP to any endpoint you name, and your agent's instrumentation doesn't change.\"},\"name\":\"Can I move my traces to another tool later?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q117340550\",\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q141164091\",\"@type\":\"Organization\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\",\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q116758847\",\"@type\":\"Organization\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q56069184\",\"@type\":\"Organization\",\"description\":\"San Francisco based cloud computing company\",\"name\":\"Vercel\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Vercel\",\"https://www.wikidata.org/wiki/Q56069184\",\"https://www.google.com/search?kgmid=/g/11jclfls71\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q107381687\",\"@type\":\"Thing\",\"description\":\"Python library for data parsing and validation using Python type hints\",\"name\":\"pydantic\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381687\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q124636097\",\"@type\":\"Thing\",\"description\":\"software for running large language models (LLMs) on a local computer or in the cloud\",\"name\":\"Ollama\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Ollama\",\"https://www.wikidata.org/wiki/Q124636097\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q37033\",\"@type\":\"Thing\",\"description\":\"main international standards organization for the World Wide Web\",\"name\":\"World Wide Web Consortium\",\"sameAs\":[\"https://en.wikipedia.org/wiki/World_Wide_Web_Consortium\",\"https://www.wikidata.org/wiki/Q37033\",\"https://www.google.com/search?kgmid=/m/082bb\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q119718658\",\"@type\":\"Organization\",\"description\":\"French AI company\",\"name\":\"Mistral AI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Mistral_AI\",\"https://www.wikidata.org/wiki/Q119718658\",\"https://www.google.com/search?kgmid=/g/11kqf7g_rz\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q126050137\",\"@type\":\"Organization\",\"description\":\"American artificial intelligence company\",\"name\":\"Groq\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Groq\",\"https://www.wikidata.org/wiki/Q126050137\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q139761640\",\"@type\":\"Thing\",\"description\":\"open-source artificial intelligence agent framework\",\"name\":\"CrewAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/CrewAI\",\"https://www.wikidata.org/wiki/Q139761640\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q137793309\",\"@type\":\"Thing\",\"description\":\"open-source software for large language model inference\",\"name\":\"VLLM\",\"sameAs\":[\"https://en.wikipedia.org/wiki/VLLM\",\"https://www.wikidata.org/wiki/Q137793309\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q116698014\",\"@type\":\"Thing\",\"description\":\"artificial intelligence chatbot developed by Google\",\"name\":\"Google Gemini\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Google_Gemini\",\"https://www.wikidata.org/wiki/Q116698014\",\"https://www.google.com/search?kgmid=/g/11ts49p01g\"]}],\"name\":\"Start tracing AI agents free: Setup in 5 minutes\",\"url\":\"https://mcpd.sh/blog/start-tracing-ai-agents-free\"},{\"@id\":\"https://mcpd.sh/blog/start-tracing-ai-agents-free#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"},{\"@id\":\"https://www.wikidata.org/wiki/Q125446413\"},{\"@id\":\"https://www.wikidata.org/wiki/Q364\"},{\"@id\":\"https://www.wikidata.org/wiki/Q165194\"},{\"@id\":\"https://www.wikidata.org/wiki/Q21708200\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"mcpd.sh\",\"url\":\"https://mcpd.sh\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"Tracking distributed tracing for AI agents: how to follow one request across services\",\"url\":\"https://www.braintrust.dev/articles/distributed-tracing-ai-agents\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry Protocol Exporter\",\"url\":\"https://opentelemetry.io/docs/specs/otel/protocol/exporter/\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"Evaluation · mcpd\",\"url\":\"https://mcpd.sh/docs/evaluation\"},{\"@type\":\"CreativeWork\",\"name\":\"Trace Context, W3C Recommendation\",\"url\":\"https://www.w3.org/TR/trace-context/\"},{\"@type\":\"CreativeWork\",\"name\":\"Testing · mcpd\",\"url\":\"https://mcpd.sh/docs/testing\"},{\"@type\":\"CreativeWork\",\"name\":\"Alerting · mcpd\",\"url\":\"https://mcpd.sh/docs/alerting\"}],\"dateModified\":\"2027-01-02\",\"datePublished\":\"2026-10-30\",\"description\":\"Start tracing AI agents free: set two OpenTelemetry variables and a project key, run your agent, and see each prompt, answer and cost.\",\"headline\":\"Start tracing AI agents free: Setup in 5 minutes\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/start-tracing-ai-agents-free#webpage\"},\"keywords\":[\"start tracing ai agents free\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/start-tracing-ai-agents-free#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q117340550\"},{\"@id\":\"https://www.wikidata.org/wiki/Q141164091\"},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\"},{\"@id\":\"https://www.wikidata.org/wiki/Q116758847\"},{\"@id\":\"https://www.wikidata.org/wiki/Q56069184\"},{\"@id\":\"https://www.wikidata.org/wiki/Q107381687\"},{\"@id\":\"https://www.wikidata.org/wiki/Q124636097\"},{\"@id\":\"https://www.wikidata.org/wiki/Q37033\"},{\"@id\":\"https://www.wikidata.org/wiki/Q119718658\"},{\"@id\":\"https://www.wikidata.org/wiki/Q126050137\"},{\"@id\":\"https://www.wikidata.org/wiki/Q139761640\"},{\"@id\":\"https://www.wikidata.org/wiki/Q137793309\"},{\"@id\":\"https://www.wikidata.org/wiki/Q116698014\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1215},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology company, a subsidiary of Alphabet Inc.\",\"name\":\"Google\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Google\",\"https://www.wikidata.org/wiki/Q95\",\"https://www.google.com/search?kgmid=/m/045c7b\"]},{\"@type\":\"Thing\",\"description\":\"defined sequence of activities of an organizational entity, enabled by the systematic organization of resources into processes that transform materials, provide services, or process information\",\"name\":\"Workflow\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Workflow\",\"https://www.wikidata.org/wiki/Q627335\",\"https://www.google.com/search?kgmid=/m/0k5rb\"]},{\"@type\":\"Thing\",\"description\":\"French AI company\",\"name\":\"Mistral AI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Mistral_AI\",\"https://www.wikidata.org/wiki/Q119718658\",\"https://www.google.com/search?kgmid=/g/11kqf7g_rz\"]},{\"@type\":\"Thing\",\"description\":\"collection of data, publication type\",\"name\":\"Data set\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Data_set\",\"https://www.wikidata.org/wiki/Q1172284\",\"https://www.google.com/search?kgmid=/m/02cck\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"benchmark in natural language understanding\",\"name\":\"General Language Understanding Evaluation benchmark\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q64711428\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"large language model company\",\"name\":\"LlamaIndex\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LlamaIndex\",\"https://www.wikidata.org/wiki/Q125446413\"]},{\"@type\":\"Thing\",\"description\":\"Chinese artificial intelligence company\",\"name\":\"DeepSeek\",\"sameAs\":[\"https://en.wikipedia.org/wiki/DeepSeek\",\"https://www.wikidata.org/wiki/Q131577453\",\"https://www.google.com/search?kgmid=/g/11wvrb0s91\"]},{\"@type\":\"Thing\",\"description\":\"language understanding across multiple domains\",\"name\":\"MMLU\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MMLU\",\"https://www.wikidata.org/wiki/Q123721276\"]},{\"@type\":\"Thing\",\"description\":\"family of multimodal artificial intelligence models developed by OpenAI\",\"name\":\"GPT-4o\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GPT-4o\",\"https://www.wikidata.org/wiki/Q125919502\",\"https://www.google.com/search?kgmid=/g/11vxhg1zhp\"]},{\"@type\":\"Thing\",\"description\":\"family of large language models developed by OpenAI\",\"name\":\"GPT-5\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GPT-5\",\"https://www.wikidata.org/wiki/Q135297698\"]},{\"@type\":\"Thing\",\"description\":\"a lightweight markup language with plain-text formatting syntax that is popularly used\",\"name\":\"Markdown\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Markdown\",\"https://www.wikidata.org/wiki/Q1193600\",\"https://www.google.com/search?kgmid=/m/0jt0gkj\"]},{\"@type\":\"Thing\",\"description\":\"data and measurements transferred from a remote location to receiving equipment for monitoring\",\"name\":\"Telemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Telemetry\",\"https://www.wikidata.org/wiki/Q209867\",\"https://www.google.com/search?kgmid=/g/121m7wmb\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - ai agents
  - tracing
  - opentelemetry
  - observability
  - llm cost
title: "Start tracing AI agents free: Setup in 5 minutes"
updatedDate: "2027-01-02"
---

To start tracing AI agents free, sign up at [mcpd.sh/app](https://mcpd.sh/app), create a project, and set two OpenTelemetry variables and the project's key in your agent's environment. Run the agent, and each model call, tool call and retrieval appears with its prompt, answer and cost. The hosted version is free up to 100,000 events a month. If you run mcpd yourself, it is free with no limits.

You need this when a refund agent that worked on your laptop calls the same tool again and again in production, or the [model bill spikes overnight](https://mcpd.sh/blog/llm-cost-spike-root-cause), and the logs don't say which run did it.

## The five-minute setup

1. Sign up at [mcpd.sh/app](https://mcpd.sh/app).
2. Create a project and copy its key. Store it in your secret manager or an untracked `.env` file.
3. Export the variables in the shell or service environment that launches the agent:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
# add the project key exactly as https://mcpd.sh/docs/opentelemetry shows
```

They are [standard OpenTelemetry variables](https://opentelemetry.io/docs/specs/otel/protocol/exporter/). The [OpenTelemetry documentation](https://mcpd.sh/docs/opentelemetry) shows how to pass the key.

4. Start the agent. Exporters read these variables at startup, so restart a process that was already running.
5. Open your project. The newest run is at the top.

It works with any framework whose instrumentation emits OTLP: LangChain, LangGraph, LlamaIndex, CrewAI, the Vercel AI SDK, the OpenAI Agents SDK or Pydantic AI. The model can come from OpenAI, Anthropic, Google Gemini, Mistral, Azure OpenAI, Groq, Ollama or vLLM. If your agent emits no OpenTelemetry yet, mcpd has six SDKs and an [HTTP API](https://mcpd.sh/docs/reference/api). The [integration guide](https://mcpd.sh/docs/integrating) compares them.

## Hosted or your own?

| Criterion | Hosted at mcpd.sh/app | Your own daemon |
| --- | --- | --- |
| What you need | A sign-up and a project key | Docker, or the binary |
| Address | `https://api.mcpd.sh` | `http://localhost:4317` |
| Where data lives | Your hosted project | One SQLite file by default |
| Account | Yes | None |
| Price | Free up to 100,000 events a month, 30 days of data. Paid plans start at $49 | Free, every feature, no limits |

An event is one stored span, log line, metric point or score, so a run with ten steps is about ten events.

For your own daemon, `docker run -p 4317:4317 -v mcpd-data:/data ghcr.io/loruorg/mcpd` is enough. `curl -fsSL https://mcpd.sh/install.sh | sh` installs the binary for Linux or macOS. The code is [Apache-2.0 on GitHub](https://github.com/loruorg/mcpd). A team points the same binary at Postgres or ClickHouse and turns on accounts, single sign-on and an audit log ([operations guide](https://mcpd.sh/docs/operations)).

## What does the trace contain?

A tree of spans, one per model call, tool call and retrieval, each with its prompt, completion, token counts, latency and cost. If users report that a refund agent never finishes, filter for the slow runs and open one in the [runs view](https://mcpd.sh/docs/runs):

```text
agent run (root span)
  model call   prompt, completion, tokens, latency, cost
  tool call    lookup_order
  model call
  tool call    lookup_order
  retrieval    refund policy
```

Here the same lookup repeats. Open the last model span: the prompt holds the tool result, and the completion asks for the same lookup again.

If you don't know which run to open, [search for a phrase the agent said](https://mcpd.sh). Logs, metrics, scores and human feedback join the run too ([concepts](https://mcpd.sh/docs/concepts)).

## How do you keep an API, a queue and a worker in one trace?

Pass the W3C `traceparent` header along at every hop. The [recommendation](https://www.w3.org/TR/trace-context/) gives the example `00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01`: version, trace id, parent id and flags. The trace id names the whole run, and the parent id names the span that made the call.

A queue has no HTTP request to carry the header, so put it in the message:

```shell
# API side: store the current context in the job
MSG=$(jq -n --arg tp "00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01" \
  '{job:"refund", order:"A-1042", traceparent:$tp}')

# Worker side: read it back before starting any span
echo "$MSG" | jq -r .traceparent
```

In an instrumented worker, the propagator reads that value and starts its span under the same trace id. Without it, the worker starts a new trace, and nothing links the failed tool call to the request that caused it. [Braintrust's article on distributed tracing](https://www.braintrust.dev/articles/distributed-tracing-ai-agents) describes the same failure.

## What should you set before production?

1. Redaction. It is on by default for common secrets and [runs before the write](https://mcpd.sh/docs/privacy). Add rules for your own fields, with one of four modes: drop, mask, partial or keyed hash.
2. Sampling, only if volume forces it. Tail sampling decides after a run is complete, so it keeps the failing and slow ones.
3. Retention in days. An erasure request removes what is stored about one person.
4. Key scopes. There are [six](https://mcpd.sh/docs/security): ingest, read, write, execute, worker and admin. With an ingest-only key, a leaked agent credential can't read prompts back. A daemon with no keys set is open, which is for a laptop only.

A failed tracer can't break the agent. [Nothing travels through mcpd](https://github.com/loruorg/mcpd) to reach a model.

## How is cost worked out?

[Each step is priced once](https://mcpd.sh/docs/cost), when its span arrives, from a price book that handles cached tokens, long-prompt tiers and service tiers. A model the book doesn't list has no cost, so it can't pass for a free call. On a daemon you run, you can supply your own book.

When spend jumps, open the project, then the model, then the most expensive run, and find the step whose token usage grew. The `cost_budget` scorer checks each run against a limit without calling a model ([testing guide](https://mcpd.sh/docs/testing)). On a daemon you run, a [cost monitor](https://mcpd.sh/docs/alerting) checks the total every 60 seconds and calls your webhook once when it crosses your line.

## Frequently asked questions

### How do I start tracing AI agents for free?

Sign up at mcpd.sh/app, create a project key, and set the two exporter variables and the key in your agent's environment. Run the agent once. The free plan covers 100,000 events a month. Or run mcpd yourself, free and without limits.

### Do I need an SDK or to change my framework?

No. An agent that already exports OpenTelemetry spans needs only the exporter settings. The [OpenTelemetry guide](https://mcpd.sh/docs/opentelemetry) lists the supported conventions.

### Can mcpd slow down or break my agent?

No. mcpd sits beside your agent. If the daemon is slow or down, your agent's model calls run the same way.

### Is my prompt data sent anywhere by default?

Your agent sends spans only to the address in OTEL_EXPORTER_OTLP_ENDPOINT. With https://api.mcpd.sh, they go to your project there, prompts included. To keep them local, run your own daemon and point the exporter at it. It sends nothing out by default.

### Can I move my traces to another tool later?

Yes. A daemon you run forwards what it stores as OTLP to any endpoint you name, and your agent's instrumentation doesn't change.

## After the first trace

Find a failing run by a phrase the model said, and read the step where it went wrong. Then add `no_tool_loop` as a scorer. The [quickstart](https://mcpd.sh/docs/quickstart) covers the first run in more detail.

## Sources

[mcpd.sh](https://mcpd.sh) · [mcpd README](https://github.com/loruorg/mcpd) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [Tracking distributed tracing for AI agents: how to follow…](https://www.braintrust.dev/articles/distributed-tracing-ai-agents) · [Privacy · mcpd](https://mcpd.sh/docs/privacy) · [OpenTelemetry · mcpd](https://mcpd.sh/docs/opentelemetry) · [Evaluation · mcpd](https://mcpd.sh/docs/evaluation) · [Alerting · mcpd](https://mcpd.sh/docs/alerting).
