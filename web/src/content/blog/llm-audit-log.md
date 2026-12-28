---
description: "An LLM audit log for agents is one trace per run, with every model call, tool call and cost. How to record, redact, retain and restrict it."
faq:
  - answer: "They hold the same data. Tracing finds the bad run. An audit log must also show that the record was retained, redacted and access-controlled."
    question: "What is an LLM audit log, and how is it different from LLM tracing?"
  - answer: "Keep event metadata for as long as your obligations require, and prompt and completion content for a shorter, configured number of days. Article 19 of the EU AI Act covers how long providers of high-risk AI systems keep automatically generated logs, and GDPR limits how long personal data stays identifiable."
    question: "How long should you keep an LLM audit log?"
  - answer: "No. Content capture is opt-in in the OpenTelemetry GenAI conventions. Redact or drop what you don't need before it is written, and keep the event metadata either way."
    question: "Do I have to store prompts and completions?"
  - answer: "Not when it runs beside the agent. Nothing travels through mcpd to reach a model. The trade-off is that a response can return before its record is stored."
    question: "Can the audit log slow down or break my agent?"
  - answer: "Yes. A daemon you run forwards what it stores as OTLP to any endpoint you name, including the collector in front of your SIEM."
    question: "Can I send the audit log to my existing SIEM?"
image: /blog/llm-audit-log/featured-c775ca3f6f9e.webp
image_alt: "Illustration for LLM audit log: Record, redact and retain agent runs"
publishDate: "2026-11-02"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/llm-audit-log#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"datePublished\":\"2026-11-02\",\"description\":\"An LLM audit log for agents is one trace per run, with every model call, tool call and cost. How to record, redact, retain and restrict it.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"They hold the same data. Tracing finds the bad run. An audit log must also show that the record was retained, redacted and access-controlled.\"},\"name\":\"What is an LLM audit log, and how is it different from LLM tracing?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Keep event metadata for as long as your obligations require, and prompt and completion content for a shorter, configured number of days. Article 19 of the EU AI Act covers how long providers of high-risk AI systems keep automatically generated logs, and GDPR limits how long personal data stays identifiable.\"},\"name\":\"How long should you keep an LLM audit log?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. Content capture is opt-in in the OpenTelemetry GenAI conventions. Redact or drop what you don't need before it is written, and keep the event metadata either way.\"},\"name\":\"Do I have to store prompts and completions?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Not when it runs beside the agent. Nothing travels through mcpd to reach a model. The trade-off is that a response can return before its record is stored.\"},\"name\":\"Can the audit log slow down or break my agent?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes. A daemon you run forwards what it stores as OTLP to any endpoint you name, including the collector in front of your SIEM.\"},\"name\":\"Can I send the audit log to my existing SIEM?\"}],\"name\":\"LLM audit log: Record, redact and retain agent runs\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/01gEVWtDZ29dAHcGTWDdOfYmcFhMsN49.webp\"},\"url\":\"https://mcpd.sh/blog/llm-audit-log\"},{\"@id\":\"https://mcpd.sh/blog/llm-audit-log#article\",\"@type\":\"BlogPosting\",\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"Arize-ai/openinference\",\"url\":\"https://github.com/Arize-ai/openinference\"},{\"@type\":\"CreativeWork\",\"name\":\"Trace Context | W3C Recommendation\",\"url\":\"https://www.w3.org/TR/trace-context/\"},{\"@type\":\"CreativeWork\",\"name\":\"datetime — Basic date and time types | Python documentation\",\"url\":\"https://docs.python.org/3/library/datetime.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Security · mcpd\",\"url\":\"https://mcpd.sh/docs/security\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh/\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"Integrating · mcpd\",\"url\":\"https://mcpd.sh/docs/integrating\"},{\"@type\":\"CreativeWork\",\"name\":\"LLM Audit Logging Best Practices: Building Records That Survive a ...\",\"url\":\"https://www.deepinspect.ai/blog/llm-audit-logging-best-practices\"},{\"@type\":\"CreativeWork\",\"name\":\"Operations · mcpd\",\"url\":\"https://mcpd.sh/docs/operations\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd alerting docs\",\"url\":\"https://mcpd.sh/docs/alerting\"},{\"@type\":\"CreativeWork\",\"name\":\"OWASP Top 10 for LLM Applications\",\"url\":\"https://genai.owasp.org/llm-top-10/\"},{\"@type\":\"CreativeWork\",\"name\":\"Regulation (EU) 2024/1689 (Artificial Intelligence Act), EUR-Lex\",\"url\":\"https://aidefense.dev/posts/llm-audit-logging-what-to-log/\"}],\"dateModified\":\"2026-11-02\",\"datePublished\":\"2026-11-02\",\"description\":\"An LLM audit log for agents is one trace per run, with every model call, tool call and cost. How to record, redact, retain and restrict it.\",\"headline\":\"LLM audit log: Record, redact and retain agent runs\",\"image\":\"https://api.birchseek.com/m/01gEVWtDZ29dAHcGTWDdOfYmcFhMsN49.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/llm-audit-log#webpage\"},\"keywords\":[\"llm audit log\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/llm-audit-log#webpage\"},\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1599},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology company, a subsidiary of Alphabet Inc.\",\"name\":\"Google\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Google\",\"https://www.wikidata.org/wiki/Q95\",\"https://www.google.com/search?kgmid=/m/045c7b\"]},{\"@type\":\"Thing\",\"description\":\"defined sequence of activities of an organizational entity, enabled by the systematic organization of resources into processes that transform materials, provide services, or process information\",\"name\":\"Workflow\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Workflow\",\"https://www.wikidata.org/wiki/Q627335\",\"https://www.google.com/search?kgmid=/m/0k5rb\"]},{\"@type\":\"Thing\",\"description\":\"French AI company\",\"name\":\"Mistral AI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Mistral_AI\",\"https://www.wikidata.org/wiki/Q119718658\",\"https://www.google.com/search?kgmid=/g/11kqf7g_rz\"]},{\"@type\":\"Thing\",\"description\":\"collection of data, publication type\",\"name\":\"Data set\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Data_set\",\"https://www.wikidata.org/wiki/Q1172284\",\"https://www.google.com/search?kgmid=/m/02cck\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"benchmark in natural language understanding\",\"name\":\"General Language Understanding Evaluation benchmark\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q64711428\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"large language model company\",\"name\":\"LlamaIndex\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LlamaIndex\",\"https://www.wikidata.org/wiki/Q125446413\"]},{\"@type\":\"Thing\",\"description\":\"Chinese artificial intelligence company\",\"name\":\"DeepSeek\",\"sameAs\":[\"https://en.wikipedia.org/wiki/DeepSeek\",\"https://www.wikidata.org/wiki/Q131577453\",\"https://www.google.com/search?kgmid=/g/11wvrb0s91\"]},{\"@type\":\"Thing\",\"description\":\"language understanding across multiple domains\",\"name\":\"MMLU\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MMLU\",\"https://www.wikidata.org/wiki/Q123721276\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"family of multimodal artificial intelligence models developed by OpenAI\",\"name\":\"GPT-4o\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GPT-4o\",\"https://www.wikidata.org/wiki/Q125919502\",\"https://www.google.com/search?kgmid=/g/11vxhg1zhp\"]},{\"@type\":\"Thing\",\"description\":\"family of large language models developed by OpenAI\",\"name\":\"GPT-5\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GPT-5\",\"https://www.wikidata.org/wiki/Q135297698\"]},{\"@type\":\"Thing\",\"description\":\"a lightweight markup language with plain-text formatting syntax that is popularly used\",\"name\":\"Markdown\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Markdown\",\"https://www.wikidata.org/wiki/Q1193600\",\"https://www.google.com/search?kgmid=/m/0jt0gkj\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - llm audit log
  - opentelemetry
  - ai agents
  - data retention
  - redaction
  - access control
title: "LLM audit log: Record, redact and retain agent runs"
---

An LLM audit log for an agent is one trace per run. Each model call, tool call and retrieval is a nested span with the exact prompt, completion, tokens, latency and cost under one trace id. Redact the content before storage, keep it for fewer days than the event metadata, and restrict who can read it.

You need it when a refund tool was called in a loop overnight and a finance lead or an auditor wants an exact account: which step ran, with what input, at what cost. A chat log of single completions can't say which call belonged to which run.

## What does it need to record?

![Illustration for What does an LLM audit log need to record for an agent run?](/blog/llm-audit-log/image-1-ccf6f1de7a68.webp)

The structure as well as the text. One run has this shape ([concepts](https://mcpd.sh/docs/concepts)):

```text
trace_id: <one id for the whole run>
invoke_agent refund-agent            (root span)
├─ chat <response model>             model call 1
├─ execute_tool lookup_order         tool call
├─ retrieval refund-policy           retrieval
├─ chat <response model>             model call 2
├─ execute_tool issue_refund         tool call, input X
├─ chat <response model>             model call 3
└─ execute_tool issue_refund         tool call, input X again
```

Each model span carries `gen_ai.system_instructions`, `gen_ai.input.messages` and `gen_ai.output.messages`, plus `gen_ai.request.model`, `gen_ai.response.model`, `gen_ai.usage.input_tokens` and `gen_ai.usage.output_tokens`. Record the model name the provider returns, not a version string you've typed.

[mcpd](https://mcpd.sh/docs/opentelemetry) also reads `llm.*` attributes from OpenInference, which [Arize describes](https://github.com/Arize-ai/openinference) as "a set of conventions and plugins that is complementary to OpenTelemetry to enable tracing of AI applications."

Cost goes on the span as well. [mcpd prices each step](https://mcpd.sh/docs/cost) once at ingest from a price book. A missing cost means the model isn't in the book, not that the call was free.

## How do you set it up with OpenTelemetry?

This works with LangChain, LangGraph, LlamaIndex, CrewAI, Vercel AI SDK, OpenAI Agents SDK, Pydantic AI or your own loop, and with [any model provider](https://mcpd.sh/).

1. Choose where the record goes. For the hosted version, create a project and a key at [mcpd.sh/app](https://mcpd.sh/app). To keep it on your own network, run `ghcr.io/loruorg/mcpd` with a volume and use its address, `http://localhost:4317` on your own machine.

2. Set the exporter variables in the environment of the process that runs your agent:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
# send the project key as the exporter header, in the form shown at
# https://mcpd.sh/docs/opentelemetry
```

3. Switch on content capture with the setting your instrumentation library documents. Until you do, a run shows only metadata. The [GenAI span conventions](https://opentelemetry.io/docs/specs/semconv/gen-ai/gen-ai-spans/) warn that these attributes can hold sensitive information, so configure redaction first.

4. Stamp custom audit fields, such as an approval or a ticket number, as span attributes with a timezone-aware time:

```python
from datetime import datetime, timezone
from opentelemetry import trace

span = trace.get_current_span()
span.set_attribute("audit.approved_at", datetime.now(timezone.utc).isoformat())
```

 Avoid `datetime.utcnow()`, which the [Python documentation](https://docs.python.org/3/library/datetime.html) marks as deprecated.

5. Run the agent once and open the trace. If it's empty, check the protocol and the key header. When agents call each other across services, the [W3C traceparent header](https://www.w3.org/TR/trace-context/) carries the trace id, so both sides land in one run.

The [quickstart](https://mcpd.sh/docs/quickstart) walks through a first trace.

## Should it sit in the request path or beside the agent?

| Property | Proxy in the request path | mcpd beside the agent |
| --- | --- | --- |
| Write path | Model traffic passes through it | OpenTelemetry sent to a separate daemon |
| Recorder failure | Can stop the model call | Agent doesn't notice |
| Commit before response | Yes, by design | No |

If no response may exist without its record, use a proxy. [One audit-logging guide](https://www.deepinspect.ai/blog/llm-audit-logging-best-practices) advises you to "route sanctioned calls through an independent enforcement point and commit the record before the model response returns."

If the agent must stay up whatever happens to the recorder, put it beside the agent. [Nothing travels through mcpd](https://github.com/loruorg/mcpd) to reach a model, and its [SDKs](https://mcpd.sh/docs/integrating) never block and never throw. The price is that a response can return before its log entry exists.

For agents in several places, a [relay](https://mcpd.sh/docs/relay) beside them spools the spans and ships them on.

## How do you find the run an auditor is asking about?

Start from the complaint, such as a customer who says the agent refunded twice.

1. Search for words the agent used. [Search](https://mcpd.sh) matches the payload, so a run with a missing or wrong user tag still turns up.
2. Open the waterfall and read the conversation with its tool calls. Each step shows its cost, and logs link to the exact span. The [runs documentation](https://mcpd.sh/docs/runs) covers tracing step failures.
3. Read the scores. `no_tool_loop` and `cost_budget` flag a loop or an overspend without calling a model, so the verdict is repeatable.
4. Check whether a [monitor](https://mcpd.sh/docs/alerting) on cost or error rate fired, and when. Each transition is logged and sent to its webhook.

For the double refund, the search returns one run. Its waterfall shows the refund tool span repeating, with the cost of each repeat, and `no_tool_loop` failed on it. One trace id now answers what the model saw and what it did.

## How do you redact prompts before they are stored?

With rules that run [before the write](https://mcpd.sh/docs/security), because a value deleted afterwards was still stored. The OWASP Top 10 for LLM Applications lists [LLM02:2025 Sensitive Information Disclosure](https://genai.owasp.org/llm-top-10/) and LLM07:2025 System Prompt Leakage, so cover system prompts too.

1. List what is sensitive: prompts, completions, tool arguments and system instructions. The same card number often appears in a prompt and in a tool call.
2. Pick a mode per field:
 - drop, for a value you never need
 - mask, when you only need to know a value was there
 - partial, when a person must recognise the value, for example from the last characters of an account number
 - keyed hash, for identifiers you join on: the same value gives the same digest across runs
3. Apply the rules to every signal. A user ID in a log line leaks as easily as one in a prompt.
4. Test with a fake secret. Send one run containing a made-up key, then search for it. You should get no match.

By default a daemon you run sends nothing anywhere: no update checks, usage reporting or telemetry.

## How long should you keep it?

Keep the event record for months and the content for days, because they fall under different rules. [Article 12 of Regulation (EU) 2024/1689](https://aidefense.dev/posts/llm-audit-logging-what-to-log/) says high-risk AI systems "shall technically allow for the automatic recording of events (logs) over the lifetime of the system". GDPR pulls the other way for personal data, and a prompt can hold a name or an order number.

| Part of the record | What it holds | Kept for |
| --- | --- | --- |
| Event | trace id, span names, model, token counts, cost, timestamps | N months (at least 6 under Article 19, if it applies to you) |
| Content | prompts, completions, tool arguments | M days, with M shorter than the event period |

mcpd has one retention period per project, in days. To give the two parts different periods, set it to the shorter one and [forward](https://mcpd.sh/docs/forwarding) a copy without payloads (`drop_payloads`) to the store that keeps the event record. An [erasure request](https://mcpd.sh/docs/security) about a person deletes their runs at once.

This is not legal advice. Whether Articles 12 and 19 apply depends on your system's risk class and your role.

## Who can read it, and who audits the readers?

mcpd's API keys carry one of [six scopes](https://mcpd.sh/docs/security): ingest, read, write, execute, worker or admin. Give the agent an ingest-only key, so it can add to the history without reading it back. `mcpd mcp` follows the same rules, so a support agent reading traces through it gets only what its key grants. With no keys set, ingest and reads are open, which suits a laptop only.

A team can add accounts, with the roles viewer, member, admin and owner, plus single sign-on and SCIM. mcpd's own audit log then records who opened which stored payload, what was deleted, and changes to access. All of this is included when you self-host. On the hosted version, single sign-on, SCIM and the audit log start with Scale.

## Frequently asked questions

### What is an LLM audit log, and how is it different from LLM tracing?

They hold the same data. Tracing finds the bad run. An audit log must also show that the record was retained, redacted and access-controlled.

### How long should you keep an LLM audit log?

Keep event metadata for as long as your obligations require, and prompt and completion content for a shorter, configured number of days. Article 19 of the EU AI Act covers how long providers of high-risk AI systems keep automatically generated logs, and GDPR limits how long personal data stays identifiable.

### Do I have to store prompts and completions?

No. Content capture is opt-in in the OpenTelemetry GenAI conventions. Redact or drop what you don't need before it is written, and keep the event metadata either way.

### Can the audit log slow down or break my agent?

Not when it runs beside the agent. Nothing travels through mcpd to reach a model. The trade-off is that a response can return before its record is stored.

### Can I send the audit log to my existing SIEM?

Yes. A daemon you run forwards what it stores as OTLP to any endpoint you name, including the collector in front of your SIEM.

## Sources

[mcpd · The unopinionated agent observatory.](https://mcpd.sh) · [Privacy · mcpd](https://mcpd.sh/docs/privacy) · [OpenTelemetry · mcpd](https://mcpd.sh/docs/opentelemetry) · [Arize-ai/openinference](https://github.com/Arize-ai/openinference) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [mcpd README](https://github.com/loruorg/mcpd) · [Operations · mcpd](https://mcpd.sh/docs/operations) · [Security · mcpd](https://mcpd.sh/docs/security).
