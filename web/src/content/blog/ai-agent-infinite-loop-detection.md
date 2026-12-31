---
description: "AI agent infinite loop detection: fingerprint each tool call and flag a repeat only when the result is unchanged. How to set it up with OpenTelemetry."
faq:
  - answer: "A LangChain AgentExecutor reached its max_iterations or max_execution_time before the agent produced a final answer, so it stopped and returned its early-stop outcome (Inkog's glossary). The message doesn't say which call repeated, so check the trace for the repeating span."
    question: "What does \"agent stopped due to iteration limit or time limit\" mean?"
  - answer: "Yes. A tool error, an ambiguous result or a missing stop condition leaves the model with nothing new to act on, so it repeats the same call. Give each task an explicit finish condition."
    question: "Can an agent loop when my instructions are correct?"
  - answer: "Not when it reads recorded spans. mcpd is an observer, not a gateway or a proxy. Nothing travels through it to reach a model, and recording a span never blocks or throws."
    question: "Does loop detection slow my agent down?"
  - answer: "You need them for fingerprinting, so store them redacted. mcpd redacts before the write, with four modes: drop, mask, partial or keyed hash. A keyed hash still lets you compare repeated calls without keeping the raw value."
    question: "Should I store tool arguments?"
image: /blog/ai-agent-infinite-loop-detection/featured-02c623520f91.webp
image_alt: Illustration for How to set up AI agent infinite loop detection
publishDate: "2026-11-28"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/ai-agent-infinite-loop-detection#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q862372\",\"@type\":\"Thing\",\"description\":\"programming idiom\",\"name\":\"Infinite loop\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Infinite_loop\",\"https://www.wikidata.org/wiki/Q862372\",\"https://www.google.com/search?kgmid=/m/0c9qt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q107383183\",\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"retry\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107383183\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q117340550\",\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]}],\"datePublished\":\"2026-11-28\",\"description\":\"AI agent infinite loop detection: fingerprint each tool call and flag a repeat only when the result is unchanged. How to set it up with OpenTelemetry.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"A LangChain AgentExecutor reached its max_iterations or max_execution_time before the agent produced a final answer, so it stopped and returned its early-stop outcome (Inkog's glossary). The message doesn't say which call repeated, so check the trace for the repeating span.\"},\"name\":\"What does \\\"agent stopped due to iteration limit or time limit\\\" mean?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes. A tool error, an ambiguous result or a missing stop condition leaves the model with nothing new to act on, so it repeats the same call. Give each task an explicit finish condition.\"},\"name\":\"Can an agent loop when my instructions are correct?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Not when it reads recorded spans. mcpd is an observer, not a gateway or a proxy. Nothing travels through it to reach a model, and recording a span never blocks or throws.\"},\"name\":\"Does loop detection slow my agent down?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You need them for fingerprinting, so store them redacted. mcpd redacts before the write, with four modes: drop, mask, partial or keyed hash. A keyed hash still lets you compare repeated calls without keeping the raw value.\"},\"name\":\"Should I store tool arguments?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q183427\",\"@type\":\"Thing\",\"description\":\"type of function that maps data of arbitrary size to data of fixed size\",\"name\":\"Hash function\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Hash_function\",\"https://www.wikidata.org/wiki/Q183427\",\"https://www.google.com/search?kgmid=/m/03l5h\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q140795851\",\"@type\":\"Organization\",\"description\":\"artificial intelligence model routing platform\",\"name\":\"OpenRouter\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenRouter\",\"https://www.wikidata.org/wiki/Q140795851\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\",\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q132393291\",\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"LangGraph\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393291\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\",\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q183635\",\"@type\":\"Thing\",\"description\":\"process in which information about the past or the present influences the same phenomenon in the present or future; it occurs when outputs of a system are routed back as inputs as part of a chain of cause-and-effect that forms a circuit or loop\",\"name\":\"Feedback\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Feedback\",\"https://www.wikidata.org/wiki/Q183635\",\"https://www.google.com/search?kgmid=/m/03232\"]}],\"name\":\"How to set up AI agent infinite loop detection\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/92FY3yiAFoy3ui-XERpzNsbUEgz5y8e6.webp\"},\"url\":\"https://mcpd.sh/blog/ai-agent-infinite-loop-detection\"},{\"@id\":\"https://mcpd.sh/blog/ai-agent-infinite-loop-detection#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q862372\"},{\"@id\":\"https://www.wikidata.org/wiki/Q107383183\"},{\"@id\":\"https://www.wikidata.org/wiki/Q117340550\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"AI Agent Infinite Loop: Why It Happens and Fixes\",\"url\":\"https://futureagi.com/blog/loop-engineering/ai-agent-stuck-in-loop/\"},{\"@type\":\"CreativeWork\",\"name\":\"AI Agent Infinite Loop Detection \\u0026 Prevention\",\"url\":\"https://inkog.io/glossary/infinite-loop-ai-agent\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"How to Stop an AI Agent Stuck in an Infinite Loop\",\"url\":\"https://openrouter.ai/blog/tutorials/ai-agent-infinite-loop/\"},{\"@type\":\"CreativeWork\",\"name\":\"AI Agent Infinite Loop Detection: A Technical Guide\",\"url\":\"https://trussed.ai/resources/ai-agent-infinite-loop-detection-a-technical-guide\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"Evaluation · mcpd\",\"url\":\"https://mcpd.sh/docs/evaluation\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"Alerting · mcpd\",\"url\":\"https://mcpd.sh/docs/alerting\"}],\"dateModified\":\"2026-11-28\",\"datePublished\":\"2026-11-28\",\"description\":\"AI agent infinite loop detection: fingerprint each tool call and flag a repeat only when the result is unchanged. How to set it up with OpenTelemetry.\",\"headline\":\"How to set up AI agent infinite loop detection\",\"image\":\"https://api.birchseek.com/m/92FY3yiAFoy3ui-XERpzNsbUEgz5y8e6.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/ai-agent-infinite-loop-detection#webpage\"},\"keywords\":[\"ai agent infinite loop detection\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/ai-agent-infinite-loop-detection#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q183427\"},{\"@id\":\"https://www.wikidata.org/wiki/Q140795851\"},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\"},{\"@id\":\"https://www.wikidata.org/wiki/Q132393291\"},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\"},{\"@id\":\"https://www.wikidata.org/wiki/Q183635\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1694},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"AI-based tool made by Anthropic\",\"name\":\"Claude Code\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_Code\",\"https://www.wikidata.org/wiki/Q138457287\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - ai agents
  - loop detection
  - opentelemetry
  - observability
  - langgraph
  - monitoring
title: How to set up AI agent infinite loop detection
updatedDate: "2026-12-31"
---

To detect an infinite loop, fingerprint each tool call (tool name plus canonicalised arguments) and count a repeat only when its result is unchanged. A step or cost cap, as [Future AGI's loop guide](https://futureagi.com/blog/loop-engineering/ai-agent-stuck-in-loop/) puts it, is a backstop, not a detector. You need both, plus a record of past runs to search. mcpd [keeps that record through OpenTelemetry](https://github.com/loruorg/mcpd), beside the agent.

A typical start is a LangGraph run that ends in a `GraphRecursionError`, or a monthly bill bigger than traffic explains. The cap fired and the run stopped, but nothing says which tool call repeated or what each repeat cost.

## How does detection differ from a step cap?

![Illustration for How does AI agent infinite loop detection differ from a step cap?](/blog/ai-agent-infinite-loop-detection/image-1-d8c4df444952.webp)

There are three jobs, and they belong in different places:

- Live detection reads each call as it happens and flags a repeat while the run is still going. It runs beside the agent.
- Post-hoc search [finds the one looped run among thousands](https://mcpd.sh/blog/mcp-agent-debugging) already recorded, with full-text search and deterministic scorers such as `no_tool_loop`. It belongs in the trace store.
- Containment ends the run with `max_iterations`, a recursion limit or a cost ceiling. It belongs inside the framework. Raising that limit without knowing the cause only lets the same stuck agent run longer.

Loops come in a few shapes. [OpenRouter's loop guide](https://openrouter.ai/blog/tutorials/ai-agent-infinite-loop/) describes the most common one as a model that "keeps calling a tool that fails, usually with the same arguments". [Trussed's technical guide](https://trussed.ai/resources/ai-agent-infinite-loop-detection-a-technical-guide) describes circular delegation, where "Agent A cannot proceed until Agent B responds, and Agent B is waiting on Agent A". In a stalled state, calls vary but the agent's state stops changing. [Inkog's glossary](https://inkog.io/glossary/infinite-loop-ai-agent) files them all under OWASP LLM10:2025 Unbounded Consumption.

## What counts as the same tool call?

The same tool name and the same canonicalised arguments, compared inside a single run. Canonicalising means sorting object keys, collapsing whitespace and normalising types, then hashing the result. Without it, `{"q": "refund", "limit": 5}` and `{"limit": "5", "q": " refund "}` hash differently although they ask for the same thing.

```python
import hashlib, json, re

def norm(v):
    if isinstance(v, dict):
        return {k: norm(v[k]) for k in sorted(v)}
    if isinstance(v, list):
        return [norm(x) for x in v]
    if isinstance(v, str):
        s = re.sub(r"\s+", " ", v).strip()
        return int(s) if s.isdigit() else s
    return v

def fingerprint(tool, args):
    blob = json.dumps([tool, norm(args)], separators=(",", ":"))
    return hashlib.sha256(blob.encode()).hexdigest()
```

Keep the set of fingerprints per run, because the same search in two different runs is not a loop. Add a fingerprint only when its result comes back, so two identical calls issued in parallel aren't flagged.

A hash comparison misses three patterns:

- Rephrased calls. A model asks for "refund policy", then "policy for refunds". Normalise free-text fields (lowercase, sorted tokens) before hashing, or compare them by similarity.
- Volatile arguments. A timestamp, request ID or page cursor changes on every call. Drop volatile fields from the fingerprint, and treat a cursor that never advances as the signal.
- Cycles. Calls to tools A, B, A, B, or A, B, C, A, B, C, never repeat the previous call. Compare sequences: if the last N fingerprints equal the N before them, for N of 2 or 3, the run is repeating a pattern.

## Is it a loop, or a retry or poll that is meant to repeat?

Look at the result, never at the count alone.

1. A retry after a 503 with backoff is healthy. The gap between attempts grows and the status eventually changes. Flag it only when the 503 outlasts the retry budget.

2. A repeated 400 with identical arguments is a loop. The request itself was rejected, so sending it again can't succeed.

3. Polling a job status repeats by design, and the result should move: queued, running, done. Flag it when the status sits unchanged for longer than the job should take, or when polling continues after the terminal state.

4. The same read tool called again, with an identical result and no write in between, is a loop. A re-read after a write is a legitimate check.

Twelve polls with a moving status are fine. Three identical 400s with identical arguments are not.

## What does a looping run look like in a trace?

Sibling `execute_tool` spans share a tool name and arguments, the run has several times the usual number of steps, and each model span carries more input tokens than the last. OpenRouter's guide explains the last part: "Each retry resends the whole conversation, so every turn costs more than the last."

Three repeats of a `search_orders` call have this shape:

```text
chat           gen_ai.usage.input_tokens: lowest in the run
execute_tool   gen_ai.tool.name: search_orders, same arguments
chat           gen_ai.usage.input_tokens: higher
execute_tool   gen_ai.tool.name: search_orders, same arguments
chat           gen_ai.usage.input_tokens: higher again
execute_tool   gen_ai.tool.name: search_orders, same arguments
```

mcpd prices each step once, at ingest, so the step price also rises down the list. Check the result of each call before you call it a loop: if the results differ, the agent is polling.

## How do you find the one looping run among thousands?

Search the recorded payload for the text that repeats: a tool error such as "invalid date format", or the sentence the model kept writing. Then score the stored runs with `no_tool_loop` and `tool_efficiency`, which read the recorded tool calls with plain code and never call a model.

Human feedback sits beside those scores. [mcpd keeps them](https://mcpd.sh/docs/evaluation) as two signals and never averages one into the other, so a run can score badly on `tool_efficiency` and still carry a thumbs-up.

Recorded tool arguments can hold secrets. [mcpd redacts before the write](https://mcpd.sh/docs/privacy), "because a secret deleted afterwards was still written down." The [security guide](https://mcpd.sh/docs/security) covers the controls around stored data.

Once you've found the run, turn it into a test case. The [regression testing guide](https://mcpd.sh/docs/testing) shows how to compare two agent versions on it.

## How do you set it up with OpenTelemetry?

If you already emit `gen_ai.*` or `llm.*` spans, this changes no agent code.

1. Point an OTLP exporter at mcpd. Create a project at [mcpd.sh/app](https://mcpd.sh/app), copy its key, and set these variables. Add the key the way the [OpenTelemetry page](https://mcpd.sh/docs/opentelemetry) describes.

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

To self-host, run [mcpd](https://github.com/loruorg/mcpd) from the image `ghcr.io/loruorg/mcpd` and use your own daemon's address.

2. Run the agent once with a task that needs two or three tools, then open the interface. You should see one trace, a model span per step and a tool-call span per call, each with its input. A custom loop needs spans created by an OpenTelemetry library or one of the [mcpd integration routes](https://mcpd.sh/docs/integrating).

3. Set the framework cap. Inkog's glossary lists an [AgentExecutor with `max_iterations=None` and no time limit, and LangGraph cycles that rely only on the recursion limit](https://inkog.io/glossary/infinite-loop-ai-agent), among common causes of runaway loops.

| Framework | Setting | What it does when hit |
|---|---|---|
| LangChain `AgentExecutor` | `max_iterations` | Stops after that many agent steps |
| LangChain `AgentExecutor` | `max_execution_time` | Stops after that much wall-clock time |
| LangChain `AgentExecutor` | `early_stopping_method` | Chooses what the executor returns when it stops early |
| LangGraph | `recursion_limit` | Raises `GraphRecursionError` |
| OpenAI Agents SDK | `max_turns` | Raises `MaxTurnsExceeded` |
| CrewAI | `max_iter` | Limits iterations per agent |

Catch the error so a cap firing is logged:

```python
try:
    graph.invoke(inputs, {"recursion_limit": 25})
except GraphRecursionError:
    log.error("step cap reached")
```

The `25` is an example, not a framework default. Set it just above the step count of a normal run from step 2.

When the cap fires, the end of the trace shows why the run stopped. The cause is in the middle: the same tool-call span repeating with identical input.

## When should an alert fire and resolve?

Watch the share of runs that fail `no_tool_loop`, the cost, and the trace count. In mcpd these are [monitors](https://mcpd.sh/docs/alerting) in the daemon's config file, on `score_mean`, `cost` and `trace_count`.

A fixed step number fits one agent and misfires on another: a research agent may legitimately take 40 steps where a lookup agent never passes 6. For durable runs, mcpd has `step_count_divergence`, which compares each run with the usual shape of its own definition. It reads the run store, so it doesn't cover plain OpenTelemetry traces.

A cost monitor catches ten slow loops that each stay under a per-run budget but together drain the bill. A sudden rise in `trace_count` can mean an agent is re-triggering itself or a client is retrying in a storm. A fall to zero means no spans are arriving, which is a different problem.

A monitor fires once and calls your webhook, so a loop that runs for an hour is one page. It resolves only on a real reading back within its threshold. If someone kills the agent, or the exporter breaks, it stays open until a run reports normal numbers.

## Frequently asked questions

### What does "agent stopped due to iteration limit or time limit" mean?

A LangChain AgentExecutor reached its `max_iterations` or `max_execution_time` before the agent produced a final answer, so it stopped and returned its early-stop outcome ([Inkog's glossary](https://inkog.io/glossary/infinite-loop-ai-agent)). The message doesn't say which call repeated, so check the trace for the repeating span.

### Can an agent loop when my instructions are correct?

Yes. A tool error, an ambiguous result or a missing stop condition leaves the model with nothing new to act on, so it repeats the same call. Give each task an explicit finish condition.

### Does loop detection slow my agent down?

Not when it reads recorded spans. mcpd is an observer, not a gateway or a proxy. Nothing travels through it to reach a model, and [recording a span never blocks or throws](https://github.com/loruorg/mcpd).

### Should I store tool arguments?

You need them for fingerprinting, so store them redacted. [mcpd redacts before the write](https://mcpd.sh/docs/privacy), with four modes: drop, mask, partial or keyed hash. A keyed hash still lets you compare repeated calls without keeping the raw value.

## Sources

[AI Agent Infinite Loop: Why It Happens and Fixes](https://futureagi.com/blog/loop-engineering/ai-agent-stuck-in-loop/) · [mcpd README](https://github.com/loruorg/mcpd) · [AI Agent Infinite Loop Detection & Prevention](https://inkog.io/glossary/infinite-loop-ai-agent) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [How to Stop an AI Agent Stuck in an Infinite Loop](https://openrouter.ai/blog/tutorials/ai-agent-infinite-loop/) · [AI Agent Infinite Loop Detection: A Technical Guide](https://trussed.ai/resources/ai-agent-infinite-loop-detection-a-technical-guide) · [Privacy · mcpd](https://mcpd.sh/docs/privacy) · [Alerting · mcpd](https://mcpd.sh/docs/alerting).
