---
description: "Agent workflow state tracking records the cursor, retries, waits and payloads of each run. How to read them from OpenTelemetry traces in any framework."
faq:
  - answer: "Emit OpenTelemetry spans using the gen_ai.* conventions and point the OTLP exporter at a collector such as mcpd. Each run becomes a span tree with timings, tokens and cost. It works with any framework or language that emits OpenTelemetry."
    question: "How do I track agent workflow state in any framework?"
  - answer: "Observed state is the trace of what happened. Durable state is what the daemon holds between steps so the next one can run: the cursor, retries, timers and any wait_event."
    question: "What is the difference between observed state and durable state?"
  - answer: "The step's lease expires, and another worker claims the step from the run the daemon still holds. A wait_event stays with the daemon too, so a wait of hours or days isn't lost."
    question: "What happens to a workflow when a worker dies mid-step?"
  - answer: "Attach the no_tool_loop scorer, then search for what the model said. Open the flagged run and look for repeated sibling spans in its tree. A step-count divergence monitor tells you when a durable run takes far more steps than usual."
    question: "How do I find the run where my agent looped?"
  - answer: "It stores prompts, completions and tool results, because they are the payloads of each step. Redaction runs before storage (drop, mask, partial or hash), and retention, set in days, limits how long the rest stays."
    question: "Does state tracking store prompts and secrets, and how do I redact them?"
image: /blog/agent-workflow-state-tracking/featured-0eae7b23d646.webp
image_alt: "Illustration for Agent workflow state tracking: Observe any agent"
publishDate: "2026-11-01"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/agent-workflow-state-tracking#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q627335\",\"@type\":\"Thing\",\"description\":\"defined sequence of activities of an organizational entity, enabled by the systematic organization of resources into processes that transform materials, provide services, or process information\",\"name\":\"Workflow\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Workflow\",\"https://www.wikidata.org/wiki/Q627335\",\"https://www.google.com/search?kgmid=/m/0k5rb\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2283\",\"@type\":\"Organization\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]}],\"datePublished\":\"2026-11-01\",\"description\":\"Agent workflow state tracking records the cursor, retries, waits and payloads of each run. How to read them from OpenTelemetry traces in any framework.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Emit OpenTelemetry spans using the gen_ai.* conventions and point the OTLP exporter at a collector such as mcpd. Each run becomes a span tree with timings, tokens and cost. It works with any framework or language that emits OpenTelemetry.\"},\"name\":\"How do I track agent workflow state in any framework?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Observed state is the trace of what happened. Durable state is what the daemon holds between steps so the next one can run: the cursor, retries, timers and any wait_event.\"},\"name\":\"What is the difference between observed state and durable state?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The step's lease expires, and another worker claims the step from the run the daemon still holds. A wait_event stays with the daemon too, so a wait of hours or days isn't lost.\"},\"name\":\"What happens to a workflow when a worker dies mid-step?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Attach the no_tool_loop scorer, then search for what the model said. Open the flagged run and look for repeated sibling spans in its tree. A step-count divergence monitor tells you when a durable run takes far more steps than usual.\"},\"name\":\"How do I find the run where my agent looped?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"It stores prompts, completions and tool results, because they are the payloads of each step. Redaction runs before storage (drop, mask, partial or hash), and retention, set in days, limits how long the rest stays.\"},\"name\":\"Does state tracking store prompts and secrets, and how do I redact them?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q165194\",\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q20706915\",\"@type\":\"Thing\",\"description\":\"data storage paradigm designed for storing, retrieving, and managing associative arrays\",\"name\":\"Key–value database\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Key%E2%80%93value_database\",\"https://www.wikidata.org/wiki/Q20706915\",\"https://www.google.com/search?kgmid=/m/01319xfd\"]}],\"name\":\"Agent workflow state tracking: Observe any agent\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/5Mo1e-llHqD9fAPsuMg5O55eeqxhjXr5.webp\"},\"url\":\"https://mcpd.sh/blog/agent-workflow-state-tracking\"},{\"@id\":\"https://mcpd.sh/blog/agent-workflow-state-tracking#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q627335\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2283\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh\"},{\"@type\":\"CreativeWork\",\"name\":\"Microsoft Agent Framework Workflows - State | Microsoft Learn\",\"url\":\"https://learn.microsoft.com/en-us/agent-framework/concepts/workflows/state\"},{\"@type\":\"CreativeWork\",\"name\":\"Workflows · mcpd\",\"url\":\"https://mcpd.sh/docs/workflows\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry Protocol Exporter\",\"url\":\"https://opentelemetry.io/docs/specs/otel/protocol/exporter/\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenInference semantic conventions\",\"url\":\"https://github.com/Arize-ai/openinference/blob/main/spec/semantic_conventions.md\"},{\"@type\":\"CreativeWork\",\"name\":\"OTLP Specification\",\"url\":\"https://opentelemetry.io/docs/specs/otlp/\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"Microsoft Agent Framework: Checkpoints\",\"url\":\"https://learn.microsoft.com/en-us/agent-framework/workflows/checkpoints\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd runs\",\"url\":\"https://mcpd.sh/docs/runs\"},{\"@type\":\"CreativeWork\",\"name\":\"Microsoft Agent Framework: Workflows as Agents\",\"url\":\"https://learn.microsoft.com/en-us/agent-framework/workflows/as-agents\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd alerting docs\",\"url\":\"https://mcpd.sh/docs/alerting\"},{\"@type\":\"CreativeWork\",\"name\":\"Model Context Protocol Specification: Tools\",\"url\":\"https://modelcontextprotocol.io/specification/2025-06-18/server/tools\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd cost documentation\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd privacy documentation\",\"url\":\"https://mcpd.sh/docs/privacy\"}],\"dateModified\":\"2026-11-01\",\"datePublished\":\"2026-11-01\",\"description\":\"Agent workflow state tracking records the cursor, retries, waits and payloads of each run. How to read them from OpenTelemetry traces in any framework.\",\"headline\":\"Agent workflow state tracking: Observe any agent\",\"image\":\"https://api.birchseek.com/m/5Mo1e-llHqD9fAPsuMg5O55eeqxhjXr5.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/agent-workflow-state-tracking#webpage\"},\"keywords\":[\"agent workflow state tracking\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/agent-workflow-state-tracking#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q165194\"},{\"@id\":\"https://www.wikidata.org/wiki/Q364\"},{\"@id\":\"https://www.wikidata.org/wiki/Q20706915\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1814},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology company, a subsidiary of Alphabet Inc.\",\"name\":\"Google\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Google\",\"https://www.wikidata.org/wiki/Q95\",\"https://www.google.com/search?kgmid=/m/045c7b\"]},{\"@type\":\"Thing\",\"description\":\"defined sequence of activities of an organizational entity, enabled by the systematic organization of resources into processes that transform materials, provide services, or process information\",\"name\":\"Workflow\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Workflow\",\"https://www.wikidata.org/wiki/Q627335\",\"https://www.google.com/search?kgmid=/m/0k5rb\"]},{\"@type\":\"Thing\",\"description\":\"French AI company\",\"name\":\"Mistral AI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Mistral_AI\",\"https://www.wikidata.org/wiki/Q119718658\",\"https://www.google.com/search?kgmid=/g/11kqf7g_rz\"]},{\"@type\":\"Thing\",\"description\":\"collection of data, publication type\",\"name\":\"Data set\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Data_set\",\"https://www.wikidata.org/wiki/Q1172284\",\"https://www.google.com/search?kgmid=/m/02cck\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"benchmark in natural language understanding\",\"name\":\"General Language Understanding Evaluation benchmark\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q64711428\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"large language model company\",\"name\":\"LlamaIndex\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LlamaIndex\",\"https://www.wikidata.org/wiki/Q125446413\"]},{\"@type\":\"Thing\",\"description\":\"Chinese artificial intelligence company\",\"name\":\"DeepSeek\",\"sameAs\":[\"https://en.wikipedia.org/wiki/DeepSeek\",\"https://www.wikidata.org/wiki/Q131577453\",\"https://www.google.com/search?kgmid=/g/11wvrb0s91\"]},{\"@type\":\"Thing\",\"description\":\"language understanding across multiple domains\",\"name\":\"MMLU\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MMLU\",\"https://www.wikidata.org/wiki/Q123721276\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"family of multimodal artificial intelligence models developed by OpenAI\",\"name\":\"GPT-4o\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GPT-4o\",\"https://www.wikidata.org/wiki/Q125919502\",\"https://www.google.com/search?kgmid=/g/11vxhg1zhp\"]},{\"@type\":\"Thing\",\"description\":\"family of large language models developed by OpenAI\",\"name\":\"GPT-5\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GPT-5\",\"https://www.wikidata.org/wiki/Q135297698\"]},{\"@type\":\"Thing\",\"description\":\"a lightweight markup language with plain-text formatting syntax that is popularly used\",\"name\":\"Markdown\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Markdown\",\"https://www.wikidata.org/wiki/Q1193600\",\"https://www.google.com/search?kgmid=/m/0jt0gkj\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - agent observability
  - opentelemetry
  - durable workflows
  - ai agents
  - tracing
title: "Agent workflow state tracking: Observe any agent"
updatedDate: "2026-12-30"
---

Agent workflow state tracking records four things: the cursor (where the run is), retries and timers, waits for external events, and step payloads. You can observe all of them from outside the agent by exporting each run as an OpenTelemetry trace. Durable state, which lets a run continue after a crash, is a separate record and should stay separate.

An agent passes on your laptop, then in production it loops, stalls on a wait or hands a wrong value to the next step, and the only record is scattered logs. The sections below cover what each kind of state is, how to see it, how it survives a crash, and how to get from a failure to the run behind it.

## The four kinds of state

![Illustration for What is agent workflow state tracking?](/blog/agent-workflow-state-tracking/image-1-c27b59259fe9.webp)

- The cursor is which step the run is on and which steps are finished. Lose it and a restart repeats work or skips it.
- Retries and timers say how many attempts a step has used, when the next one is due, and when a sleep ends.
- Waits pause a run until an approval, a webhook or a reply arrives. That can take hours or days.
- Payloads are the prompt sent, the completion returned and the tool result. They are the largest values and the most sensitive.

They need different rules. The cursor changes at every step and must survive a crash. A payload is written once, read later by a person, and should expire.

### One framework's key-value answer

[Microsoft Agent Framework's state documentation](https://learn.microsoft.com/en-us/agent-framework/concepts/workflows/state) says that "State allows multiple executors within a workflow to access and modify common data." Its Python API is `WorkflowContext.set_state()` and `get_state()`, and its .NET API is `QueueStateUpdateAsync` and `ReadStateAsync`.

If you keep all four kinds as keys in one such store, they share one lifetime, one write path and one redaction rule. A cursor that must survive a crash sits beside a completion that should be deleted after 30 days, and nothing in the store says which key is which.

### Where each kind lives in mcpd

[mcpd](https://mcpd.sh/docs/workflows) keeps the cursor, retries, timers and waits in the durable run, which the daemon holds between steps. Payloads live on spans, the records of each model call, tool call and retrieval that make up the trace ([concepts](https://mcpd.sh/docs/concepts)). Replaying a trace never writes to durable state. If it did, model calls and tool calls would run twice.

## How do you track state from outside the agent?

Export each run as an OpenTelemetry trace. The cursor is the span you are inside, retries are repeated sibling spans, and payloads are span attributes. Nothing in the agent's framework or language changes.

1. Create a project and a key at [mcpd.sh/app](https://mcpd.sh/app), or run the daemon yourself with `docker run -p 4317:4317 ghcr.io/loruorg/mcpd`. A key from one project writes only to that project, so use a separate project for each environment.

2. Set the exporter variables in the agent's environment, then restart the process, because most SDKs read them once at start-up.

```shell
export OTEL_SERVICE_NAME=refund-agent
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

`OTEL_SERVICE_NAME` labels every run so you can filter by agent. The [OpenTelemetry exporter specification](https://opentelemetry.io/docs/specs/otel/protocol/exporter/) lists `http/json` as the value for JSON encoding. Add the project key to the exporter's headers as [mcpd's OpenTelemetry guide](https://mcpd.sh/docs/opentelemetry) describes, and leave any trailing path off the endpoint: the exporter appends its own.

3. Check the attribute names. Model calls carry `gen_ai.request.model`, and most framework instrumentation already writes it. mcpd also reads the [OpenInference conventions](https://github.com/Arize-ai/openinference/blob/main/spec/attributes/semantic-conventions.md), such as `llm.token_count.prompt`.

4. Run the agent and open the trace. A healthy run is a root span with the agent's steps nested under it, each with its prompt, completion, timing, tokens and cost. A run that's still going shows the spans it has finished so far, which is how you inspect a stuck one.

If a custom exporter's runs never appear, check the ids. The [OTLP specification](https://opentelemetry.io/docs/specs/otlp/) says trace and span IDs in JSON are hex strings and are "not base64-encoded like is defined in the standard Protobuf JSON Encoding".

The [integration guide](https://mcpd.sh/docs/integrating) compares this route with the HTTP API and the SDKs.

## What survives a crash?

| | Microsoft Agent Framework | mcpd |
| --- | --- | --- |
| Where state is held | Checkpoints saved by the framework | The daemon, outside your worker |
| What resumes | Workflow from a checkpoint | Run from its cursor |
| Unit of recovery | Superstep | One step under a lease |
| How a long wait is held | Not covered here | `wait_event` held by the daemon |

A trace is no use as a resume point, because replaying it repeats model calls and tool calls that already ran. A checkpoint is a poor debugging record: it has no timings, tokens or cost, so it can't tell you why a run looped. You want both.

[Microsoft's checkpoint documentation](https://learn.microsoft.com/en-us/agent-framework/workflows/checkpoints) describes saving the state of a workflow at specific points so it can resume from them later. Your process and the framework share one runtime, and you configure the checkpoint store yourself.

In mcpd, the [workflow definition](https://mcpd.sh/docs/workflows) uses nine constructs: task, agent, sleep, sleep_until, wait_event, parallel, foreach, loop and subworkflow. The daemon holds the cursor, and a worker claims one step at a time under a lease. During a wait of days, the run stays at its `wait_event` step until the event arrives. [Every durable run is also a trace](https://mcpd.sh/docs/runs), so you get the history as well.

### A crash in each model

In Microsoft Agent Framework, a workflow can be used as an agent. Its [workflows-as-agents documentation](https://learn.microsoft.com/en-us/agent-framework/workflows/as-agents) says a serialized session carries the inner workflow checkpoint, and inner agents must keep the same id and name when rehydrated. Rename an inner agent between deployments and the saved state no longer matches it.

In mcpd, the equivalent failure is a worker killed halfway through a step. Another worker claims the step once the lease expires, and the cursor is unchanged.

Microsoft Agent Framework suits teams that build the whole workflow in it and want recovery inside it. mcpd suits agents in any language or framework, where a daemon should hold the cursor and the long waits.

## How do you trace a looping or stuck agent to its run?

1. Set a `step_count_divergence` monitor for your durable runs. It is [evaluated every 60 s](https://mcpd.sh/docs/alerting), fires once, calls your webhook and resolves only on a real reading. A quiet hour with no runs does not clear it.

2. Score every run with `no_tool_loop`. A run that repeats the same tool call fails it, so you can filter on the runs themselves.

3. [Search by what the model said](https://mcpd.sh/). Take a phrase from the complaint or from the agent's last message, such as "let me check that order again". Labels usually miss the run, because a loop rarely carries one.

4. Read the span tree in the [runs view](https://mcpd.sh/docs/runs). A loop appears as repeated sibling spans, and a stuck wait as a span that never closes. For a wrong value, find the first span whose output holds it, then read the next step's input to confirm it was handed forward unchanged.

5. Keep the run as a test. The [testing guide](https://mcpd.sh/docs/testing) covers turning a production run into a regression case.

Suppose a refund agent calls `lookup_order` nine times for one customer. `no_tool_loop` marks the run as failed, and a search for the agent's final sentence returns it. Its tree shows nine sibling tool spans with the same input. The third span's output holds an empty order ID, which every later call retried. That is the thing to fix.

With `mcpd mcp`, another agent can do the same investigation through [Model Context Protocol tools](https://modelcontextprotocol.io/specification/2025-06-18/server/tools). A key with `read` scope can look but not change anything.

## What does it cost, and how do you keep it private?

The payloads are what cost tokens and what hold personal data.

Tokens grow when you pass the full history forward. Step 2 sends its own prompt plus the prompt and answer of step 1, and step 3 carries steps 1 and 2 as well. A large tool result is the usual culprit, since every later step sends it again. [mcpd prices each step](https://mcpd.sh/docs/cost) once, at ingest, so cost per step shows where the growing history got expensive. A model missing from the price book has no cost. Showing zero instead would pass a cost budget and hide the gap.

Redaction runs before the write, because a secret deleted afterwards was still written down. [mcpd's privacy documentation](https://mcpd.sh/docs/privacy) lists four modes, applied to every signal of the trace: `drop` removes the value, `mask` replaces it with a placeholder, `partial` keeps part of it, and `hash` replaces it with a keyed hash, so equal values still match across runs. The run store itself is not redacted, because later steps read those values back.

Retention is set in days, and mcpd handles erasure requests about a person. The [security documentation](https://mcpd.sh/docs/security) covers keys, scopes and who can read a payload.

## Frequently asked questions

### How do I track agent workflow state in any framework?

Emit OpenTelemetry spans using the `gen_ai.*` conventions and point the OTLP exporter at a collector such as mcpd. Each run becomes a span tree with timings, tokens and cost. It works with any framework or language that emits OpenTelemetry.

### What is the difference between observed state and durable state?

Observed state is the trace of what happened. Durable state is what the daemon holds between steps so the next one can run: the cursor, retries, timers and any `wait_event`.

### What happens to a workflow when a worker dies mid-step?

The step's lease expires, and another worker claims the step from the run the daemon still holds. A `wait_event` stays with the daemon too, so a wait of hours or days isn't lost.

### How do I find the run where my agent looped?

Attach the `no_tool_loop` scorer, then search for what the model said. Open the flagged run and look for repeated sibling spans in its tree. A step-count divergence monitor tells you when a durable run takes far more steps than usual.

### Does state tracking store prompts and secrets, and how do I redact them?

It stores prompts, completions and tool results, because they are the payloads of each step. [Redaction runs before storage](https://mcpd.sh/docs/privacy) (drop, mask, partial or hash), and retention, set in days, limits how long the rest stays.

## Where to start

Point your exporter at mcpd, run the agent once, and find the cursor, the retries and the payloads in the span tree. The [quickstart](https://mcpd.sh/docs/quickstart) takes about five minutes. Choose redaction modes and a retention period before sensitive payloads arrive.

## Sources

[Microsoft Agent Framework Workflows - State | Microsoft…](https://learn.microsoft.com/en-us/agent-framework/concepts/workflows/state) · [Workflows · mcpd](https://mcpd.sh/docs/workflows) · [OpenTelemetry Protocol Exporter](https://opentelemetry.io/docs/specs/otel/protocol/exporter/) · [OTLP Specification](https://opentelemetry.io/docs/specs/otlp/) · [Microsoft Agent Framework: Workflows as Agents](https://learn.microsoft.com/en-us/agent-framework/workflows/as-agents) · [mcpd · The unopinionated agent observatory.](https://mcpd.sh) · [mcpd privacy documentation](https://mcpd.sh/docs/privacy)

Facts checked on 30 December 2026 against 7 sources.
