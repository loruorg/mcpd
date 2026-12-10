---
description: "OpenAI Agents SDK vs LangGraph: which fits? Use the SDK if the model picks who acts next, LangGraph if you can draw the graph first. Compare tracing and cost."
faq:
  - answer: "Neither is better in general. Choose the OpenAI Agents SDK when the model decides the next step through handoffs and guardrails, and LangGraph when you want an explicit graph with typed state and checkpoints you can pause and resume. Both are MIT-licensed, so the licence won't settle it."
    question: Which is better, the OpenAI Agents SDK or LangGraph?
  - answer: You can use both in one system by running the LangGraph graph as a service and giving an OpenAI Agents SDK agent a tool that calls it. The model keeps the open-ended routing, and the graph keeps the steps you need to be fixed.
    question: Can I use both in one system?
  - answer: You can change your tracing backend without migrating frameworks, because OTLP export is independent of the agent code. Change OTEL_EXPORTER_OTLP_ENDPOINT and the SDK or LangGraph code stays as it is. The OpenTelemetry setup for mcpd uses the same two variables for either framework.
    question: Can I change my tracing backend without migrating frameworks?
image: /blog/openai-agents-sdk-vs-langgraph/featured-769397f002de.webp
image_alt: "Illustration for OpenAI agents SDK vs LangGraph: Which to pick?"
publishDate: "2026-12-10"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/openai-agents-sdk-vs-langgraph#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q21708200\",\"@type\":\"Organization\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q132393291\",\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"LangGraph\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393291\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q117340550\",\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]}],\"datePublished\":\"2026-12-10\",\"description\":\"OpenAI Agents SDK vs LangGraph: which fits? Use the SDK if the model picks who acts next, LangGraph if you can draw the graph first. Compare tracing and cost.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Neither is better in general. Choose the OpenAI Agents SDK when the model decides the next step through handoffs and guardrails, and LangGraph when you want an explicit graph with typed state and checkpoints you can pause and resume. Both are MIT-licensed, so the licence won't settle it.\"},\"name\":\"Which is better, the OpenAI Agents SDK or LangGraph?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can use both in one system by running the LangGraph graph as a service and giving an OpenAI Agents SDK agent a tool that calls it. The model keeps the open-ended routing, and the graph keeps the steps you need to be fixed.\"},\"name\":\"Can I use both in one system?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can change your tracing backend without migrating frameworks, because OTLP export is independent of the agent code. Change OTEL_EXPORTER_OTLP_ENDPOINT and the SDK or LangGraph code stays as it is. The OpenTelemetry setup for mcpd uses the same two variables for either framework.\"},\"name\":\"Can I change my tracing backend without migrating frameworks?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q467707\",\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\",\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q132393290\",\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q334661\",\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q5936775\",\"@type\":\"Thing\",\"description\":\"method, design principle\",\"name\":\"Human-in-the-loop\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Human-in-the-loop\",\"https://www.wikidata.org/wiki/Q5936775\",\"https://www.google.com/search?kgmid=/m/063yj3b\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q133436854\",\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]}],\"name\":\"OpenAI agents SDK vs LangGraph: Which to pick?\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/TgEom6hHZ-vZgmsA_jP_YbJtVZXvHCUj.webp\"},\"url\":\"https://mcpd.sh/blog/openai-agents-sdk-vs-langgraph\"},{\"@id\":\"https://mcpd.sh/blog/openai-agents-sdk-vs-langgraph#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q21708200\"},{\"@id\":\"https://www.wikidata.org/wiki/Q132393291\"},{\"@id\":\"https://www.wikidata.org/wiki/Q117340550\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"OpenAI Agents SDK vs LangGraph (2026): Opinionated SDK or state-graph ...\",\"url\":\"https://stacksandflows.com/compare/openai-agents-sdk-vs-langgraph/\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenAI Agents SDK vs LangGraph (2026) compared - xerj.org\",\"url\":\"https://xerj.org/compare/openai-agents-vs-langgraph-2026\"},{\"@type\":\"CreativeWork\",\"name\":\"Models - OpenAI Agents SDK\",\"url\":\"https://openai.github.io/openai-agents-python/models/\"},{\"@type\":\"CreativeWork\",\"name\":\"Interrupts | LangGraph\",\"url\":\"https://docs.langchain.com/oss/python/langgraph/interrupts\"},{\"@type\":\"CreativeWork\",\"name\":\"Human-in-the-loop | OpenAI Agents SDK\",\"url\":\"https://openai.github.io/openai-agents-python/human_in_the_loop/\"},{\"@type\":\"CreativeWork\",\"name\":\"Tracing - OpenAI Agents SDK\",\"url\":\"https://openai.github.io/openai-agents-python/tracing/\"},{\"@type\":\"CreativeWork\",\"name\":\"Trace with OpenTelemetry - LangSmith docs\",\"url\":\"https://docs.langchain.com/langsmith/trace-with-opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/security\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh\"}],\"dateModified\":\"2026-12-10\",\"datePublished\":\"2026-12-10\",\"description\":\"OpenAI Agents SDK vs LangGraph: which fits? Use the SDK if the model picks who acts next, LangGraph if you can draw the graph first. Compare tracing and cost.\",\"headline\":\"OpenAI agents SDK vs LangGraph: Which to pick?\",\"image\":\"https://api.birchseek.com/m/TgEom6hHZ-vZgmsA_jP_YbJtVZXvHCUj.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/openai-agents-sdk-vs-langgraph#webpage\"},\"keywords\":[\"openai agents sdk vs langgraph\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/openai-agents-sdk-vs-langgraph#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q467707\"},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\"},{\"@id\":\"https://www.wikidata.org/wiki/Q132393290\"},{\"@id\":\"https://www.wikidata.org/wiki/Q334661\"},{\"@id\":\"https://www.wikidata.org/wiki/Q5936775\"},{\"@id\":\"https://www.wikidata.org/wiki/Q364\"},{\"@id\":\"https://www.wikidata.org/wiki/Q133436854\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1826},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - openai agents sdk
  - langgraph
  - ai agents
  - agent tracing
  - opentelemetry
  - human in the loop
title: "OpenAI agents SDK vs LangGraph: Which to pick?"
---

**In the openai agents sdk vs langgraph choice, [choose the SDK for a Runner loop](https://stacksandflows.com/compare/openai-agents-sdk-vs-langgraph/) with handoffs and guardrails, and LangGraph for an explicit StateGraph with checkpointed state. If the model decides who acts next, use the SDK; if you can draw the graph before running it, use LangGraph. [Both are MIT-licensed](https://xerj.org/compare/openai-agents-vs-langgraph-2026), so the licence won't settle it.**

The choice starts to matter when an agent that worked on your laptop misbehaves in production. A tool call loops, a retry edge never exits, or a handoff chain doubles the bill, and the framework you picked shapes how you find out why.

After reading, you can pick a framework for your own workflow and read either framework's run as a tree of spans.

> **Key Takeaways**
> - LangGraph keeps a paused run in its checkpointer; the SDK hands a serialisable `RunState` to your code to store.
> - Loops, retries and handoffs each add model calls in either framework, so compare cost per step.
> - Both frameworks stop a runaway loop with an error once a turn or recursion limit is reached.
> - One OTLP exporter configuration serves either framework, so tracing is a separate decision.

## OpenAI Agents SDK vs LangGraph: how do the execution models differ?

The OpenAI Agents SDK runs a Runner loop in which the agent decides who acts next, while LangGraph executes a state graph whose control flow you spell out.

![Illustration for OpenAI Agents SDK vs LangGraph: how do the execution models differ?](/blog/openai-agents-sdk-vs-langgraph/image-1-e24c89d10f7d.webp)

| Criterion | OpenAI Agents SDK | LangGraph |
| --- | --- | --- |
| Maintainer | OpenAI | LangChain team |
| Control flow | Runner-centred agent loop | Explicit graph of nodes and edges |
| Built-in pieces | Tools, handoffs, guardrails, tracing | Nodes, edges, persistent state, time-travel debugging |
| Memory and resume | Sessions | Checkpoints and persistence |

[A stacksandflows comparison](https://stacksandflows.com/compare/openai-agents-sdk-vs-langgraph/) describes the SDK as an "Opinionated Python SDK from OpenAI" bundling "Agent + tools + handoffs + guardrails + tracing", and LangGraph as a framework from the LangChain team with "explicit control flow for stateful agents".

The SDK is a library you code against. It is not the Assistants API and not a hosted runtime.

[The SDK's models documentation](https://openai.github.io/openai-agents-python/models/) says it supports OpenAI models in two flavours, Responses and Chat Completions, and has a separate section for other LLM providers, so it isn't OpenAI-only.

Memory is where the two split. LangGraph treats persistence differently, in the comparison's words: "Graph edges, checkpoints, and persistence are first-class." That difference decides how you pause and resume long runs.

In the openai agents sdk vs langgraph comparison, a triage agent that routes requests to language specialists shows where the two part ways: the SDK agent lists specialist agents as handoffs, and the model picks one at run time.

To draw the same routing as a StateGraph, you add a router node and a conditional edge to two language nodes. The decision then sits in an edge you can read in the graph, outside the model's choices inside the loop.

The OpenAI Agents SDK fits a single agent or a short chain of agents that hand work to each other, where built-in guardrails and tracing save scaffolding.

LangGraph fits branching, stateful workflows that must pause, persist and resume, where you want every transition written down as an edge.

## How does each framework pause for approval and resume a run?

In the OpenAI Agents SDK, a tool that needs approval ends the run with pending interruptions, and you approve or reject each one on the serialisable `RunState` before resuming from it. In LangGraph, `interrupt()` pauses the graph, the checkpointer saves state under a thread ID, and you resume that thread with a `Command`.

The difference is where the paused run lives. The SDK's human-in-the-loop flow is built to [pause agent execution until a person approves](https://openai.github.io/openai-agents-python/human_in_the_loop/) or rejects sensitive tool calls.

The SDK hands the `RunState` to your code, so you decide where to store it. A database row or a queue message works for a reviewer who answers in two days.

LangGraph keeps the pause itself. [LangGraph's interrupts documentation](https://docs.langchain.com/oss/python/langgraph/interrupts) says interrupts allow you to pause graph execution at specific points and wait for external input before continuing.

Any process that can reach the same checkpointer can resume the thread. A run that waits days therefore needs a durable checkpointer, since an in-memory one is lost when the process exits.

A resumed run can still behave differently. Your state comes back intact, but the model call after the resume is a new request.

In a trace, find the first LLM span after the approval and compare its input messages with the last LLM span before the pause. If the prompts match and the answers differ, that is sampling. If the prompts differ, the restored state changed.

## What does a trace show when an agent loops, retries or hands off?

A trace shows a loop, retry or handoff as a sequence of spans, and each framework's structure decides what those spans are and how they nest.

[The Agents SDK's tracing docs](https://openai.github.io/openai-agents-python/tracing/) say it records "LLM generations, tool calls, handoffs, guardrails, and even custom events". A looping agent shows up as repeated generation and function-call spans under an agent span. A handoff chain shows up as a handoff span followed by the next agent's spans.

LangGraph records node executions instead. A conditional or retry edge that points backwards produces the same node span again and again.

You turn tracing off with `OPENAI_AGENTS_DISABLE_TRACING=1` or per run.

LangGraph traces go to LangSmith, which documents an [OpenTelemetry route in LangSmith](https://docs.langchain.com/langsmith/trace-with-opentelemetry).

Both frameworks cap a runaway loop with an error. [The SDK's running agents docs](https://openai.github.io/openai-agents-python/running_agents/) say it raises `MaxTurnsExceeded` when a run passes `max_turns`, and [LangGraph's Graph API docs](https://docs.langchain.com/oss/python/langgraph/graph-api) say it raises `GraphRecursionError` when a graph reaches its recursion limit.

If a tool keeps returning the same error, you see the same function-call span with identical arguments in the SDK, or the same node span in LangGraph, until the limit fires. Searching the [payload with full-text search](https://mcpd.sh/docs/searching) for that error text finds the run.

Both patterns multiply model calls, so cost per step is the comparison to make.

mcpd prices each step once at ingest from a price book, so the span in the trace that spent the money is the handoff or retry edge you can point to.

## How do you send traces from either framework to one backend?

You send traces from either framework to one backend by pointing a standard OpenTelemetry exporter at a single OTLP endpoint, so the framework choice and the observability choice stay separate. The setup is the same for both.

1. Create a project on the [hosted version at mcpd.sh/app](https://mcpd.sh/app), which you can start free, and copy its key. The [OpenTelemetry page](https://mcpd.sh/docs/opentelemetry) documents how the key is passed.
2. Set the exporter in the shell that launches your agent:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

3. Hook in the framework. For the Agents SDK, register a trace processor: [its tracing docs](https://openai.github.io/openai-agents-python/tracing/) say "add_trace_processor() lets you add an additional trace processor that will receive traces and spans as they are ready." For LangGraph, enable an OpenTelemetry or OpenInference instrumentation for LangChain. Neither route changes your agent code.
4. Run the agent once and open the interface. The first run appears with its prompt, completion and cost per step.

mcpd lists both frameworks as supported. [The mcpd README](https://github.com/loruorg/mcpd) says "Nothing travels through mcpd to reach a model, so mcpd being slow or down cannot slow your agent or break it."

For platform teams, the residency question is where spans are stored. [mcpd's security docs](https://mcpd.sh/docs/security) say redaction (drop, mask, partial or hash) runs before the write, because a secret deleted afterwards was still written down.

Retention is set in days, and API key scopes limit who can read. With the default configuration nothing leaves the machine. You can also build from source at github.com/loruorg/mcpd.

## OpenAI Agents SDK or LangGraph: which fits your workflow and budget?

The fit depends on who owns the next step, and the budget depends on how many model calls you can count before the run starts.

1. Pick the OpenAI Agents SDK when the next step is the model's decision, which is what handoffs, guardrails and sessions are for. [The stacksandflows comparison](https://stacksandflows.com/compare/openai-agents-sdk-vs-langgraph/) puts it this way: "Tracing, guardrails, and handoffs are built in." You take on model calls you can't count in advance, because every handoff and loop adds one.
2. Pick LangGraph when you can draw the steps, need typed state, and need durable checkpoints or time travel. You take on the graph itself, a checkpointer store, and retry edges that each need an exit condition.
3. Pick both when an open-ended agent has to hand one fixed procedure to something auditable. Run the procedure as a LangGraph service and let the SDK agent call it as a tool over MCP or HTTP. Forward the W3C `traceparent` header on that call so one trace spans both. You take on two deployments and two dependency sets.

Price the choice in five categories rather than one number:

- Inference: the model calls, including the extra ones from handoffs, loops and retries.
- Infrastructure: where the process runs.
- Persistence: the checkpointer store and session storage.
- Observability: where traces are kept and read.
- Hosted runtime: LangGraph's hosted platform, if you choose it.

Read each rate from the vendor's current pricing page, since the openai agents sdk vs langgraph choice changes which of these lines grows fastest. Observability is the one line you can price separately, since either framework can export to the same OTLP backend, as the [mcpd integration guide](https://mcpd.sh/docs/integrating) shows.

## Frequently asked questions

### Which is better, the OpenAI Agents SDK or LangGraph?

Neither is better in general. The deciding questions are whether the model or your code owns the next step, and how much paused state you need to keep between runs.

### Can I use both in one system?

You can, by running the LangGraph graph as a service and giving an SDK agent a tool that calls it. The model keeps the open-ended routing, and the graph keeps the steps you need to be fixed.

### Can I change my tracing backend without migrating frameworks?

You can, because OTLP export is independent of the agent code. Change `OTEL_EXPORTER_OTLP_ENDPOINT` and the SDK or LangGraph code stays as it is. The [OpenTelemetry setup for mcpd](https://mcpd.sh/docs/opentelemetry) uses the same two variables for either framework.

## How do you test OpenAI Agents SDK vs LangGraph on your own workflow?

Run the same task through each framework with the exporter settings above, then open both runs side by side and compare the steps each one took.

In [mcpd's interface](https://mcpd.sh) you read the prompt, the completion and the cost of each step, so you compare your own workflow instead of a feature table.

Self-hosting from source at github.com/loruorg/mcpd is the same product.

## Sources

[OpenAI Agents SDK vs LangGraph (2026): Opinionated SDK or…](https://stacksandflows.com/compare/openai-agents-sdk-vs-langgraph/) · [OpenAI Agents SDK vs LangGraph (2026) compared - xerj.org](https://xerj.org/compare/openai-agents-vs-langgraph-2026) · [Models - OpenAI Agents SDK](https://openai.github.io/openai-agents-python/models/) · [Human-in-the-loop | OpenAI Agents SDK](https://openai.github.io/openai-agents-python/human_in_the_loop/) · [Interrupts | LangGraph](https://docs.langchain.com/oss/python/langgraph/interrupts) · [Tracing - OpenAI Agents SDK](https://openai.github.io/openai-agents-python/tracing/) · [Trace with OpenTelemetry - LangSmith docs](https://docs.langchain.com/langsmith/trace-with-opentelemetry) · [mcpd README](https://github.com/loruorg/mcpd). Every other source is linked where the article cites it.
