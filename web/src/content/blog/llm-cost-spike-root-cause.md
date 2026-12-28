---
description: What is the LLM cost spike root cause? Usually one run. Learn to go from the invoice to that run in five steps and read its prompt. Start with a cost monitor.
faq:
  - answer: An LLM cost spike comes from more calls, more input tokens per call, more output tokens or a pricier model. Find when the cost rose, split tokens by class and model, then open the costliest run and read its prompt and completion. That run shows which of the four caused it.
    question: What is the root cause of an LLM cost spike?
  - answer: "You do not need to install a package to see token usage in mcpd. Pointing an OpenTelemetry exporter at https://api.mcpd.sh is enough. mcpd reads both the gen_ai.* attributes and the OpenInference llm.* attributes, so whichever convention your instrumentation already uses can supply the data."
    question: Do I need to install a package to see token usage?
  - answer: Reading real prompts is safe because redaction runs before storage. The redaction modes are drop, mask, partial and hash. Redacting first avoids the problem that a secret deleted afterwards was still written down. You also set retention in days, which controls how long stored data is kept.
    question: Is it safe to read real prompts during an investigation?
  - answer: "mcpd does not sit between your agent and the model, because it is not a gateway or proxy and nothing travels through it to reach a model. If mcpd is slow or down, your agent is not slowed or broken. Your agent's calls reach the model without passing through mcpd."
    question: Does mcpd sit between my agent and the model?
image: /blog/llm-cost-spike-root-cause/featured-812f186c46ab.webp
image_alt: Illustration for How to find the root cause of an LLM cost spike
publishDate: "2026-12-28"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/llm-cost-spike-root-cause#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q21708200\",\"@type\":\"Organization\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]}],\"datePublished\":\"2026-12-28\",\"description\":\"What is the LLM cost spike root cause? Usually one run. Learn to go from the invoice to that run in five steps and read its prompt. Start with a cost monitor.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"An LLM cost spike comes from more calls, more input tokens per call, more output tokens or a pricier model. Find when the cost rose, split tokens by class and model, then open the costliest run and read its prompt and completion. That run shows which of the four caused it.\"},\"name\":\"What is the root cause of an LLM cost spike?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You do not need to install a package to see token usage in mcpd. Pointing an OpenTelemetry exporter at https://api.mcpd.sh is enough. mcpd reads both the gen_ai.* attributes and the OpenInference llm.* attributes, so whichever convention your instrumentation already uses can supply the data.\"},\"name\":\"Do I need to install a package to see token usage?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Reading real prompts is safe because redaction runs before storage. The redaction modes are drop, mask, partial and hash. Redacting first avoids the problem that a secret deleted afterwards was still written down. You also set retention in days, which controls how long stored data is kept.\"},\"name\":\"Is it safe to read real prompts during an investigation?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"mcpd does not sit between your agent and the model, because it is not a gateway or proxy and nothing travels through it to reach a model. If mcpd is slow or down, your agent is not slowed or broken. Your agent's calls reach the model without passing through mcpd.\"},\"name\":\"Does mcpd sit between my agent and the model?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q116758847\",\"@type\":\"Organization\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]}],\"name\":\"How to find the root cause of an LLM cost spike\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/hoHRhkTCd77XlX_ROJ7IByAovmp7gYVw.webp\"},\"url\":\"https://mcpd.sh/blog/llm-cost-spike-root-cause\"},{\"@id\":\"https://mcpd.sh/blog/llm-cost-spike-root-cause#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q21708200\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: cost\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: alerting\",\"url\":\"https://mcpd.sh/docs/alerting\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: privacy\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"},{\"@type\":\"CreativeWork\",\"name\":\"Prompt caching - OpenAI API\",\"url\":\"https://platform.openai.com/docs/guides/prompt-caching\"},{\"@type\":\"CreativeWork\",\"name\":\"Prompt caching - Anthropic\",\"url\":\"https://docs.anthropic.com/en/docs/build-with-claude/prompt-caching\"},{\"@type\":\"CreativeWork\",\"name\":\"Why Your LLM Costs Spiked 10x Overnight and A Root Cause Diagnostic Guide\",\"url\":\"https://pithycyborg.substack.com/p/why-your-llm-costs-spiked-10x-overnight\"}],\"dateModified\":\"2026-12-28\",\"datePublished\":\"2026-12-28\",\"description\":\"What is the LLM cost spike root cause? Usually one run. Learn to go from the invoice to that run in five steps and read its prompt. Start with a cost monitor.\",\"headline\":\"How to find the root cause of an LLM cost spike\",\"image\":\"https://api.birchseek.com/m/hoHRhkTCd77XlX_ROJ7IByAovmp7gYVw.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/llm-cost-spike-root-cause#webpage\"},\"keywords\":[\"llm cost spike root cause\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/llm-cost-spike-root-cause#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q116758847\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1875},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"large language model company\",\"name\":\"LlamaIndex\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LlamaIndex\",\"https://www.wikidata.org/wiki/Q125446413\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - llm costs
  - cost spike
  - agent observability
  - opentelemetry
  - token usage
  - prompt caching
title: How to find the root cause of an LLM cost spike
---

**The llm cost spike root cause is one run, and you reach it from the invoice: pin the start time, split input, output and cached tokens, break cost down by model, then by run and step, and read the costliest run's prompt and completion. In agents, that run usually shows context growth, retried structural failures, a tool loop, a model switch or a fan-out.**

Your model provider's invoice jumped overnight, and the dashboard shows only totals: spend per day, maybe per key. The engineer running one agent alone and the platform team running dozens face the same gap between that total and the request behind it: the LLM cost spike root cause.

After reading, you can go from the invoice to the one run out of thousands that produced the cost, and read its real prompt and completion.

> **Key Takeaways**
> - Chat APIs are stateless: each call resends the history, so cumulative conversation cost grows faster than linearly.
> - [An unknown model](https://mcpd.sh/docs/cost) has no cost, not a cost of zero, so a flat cost graph can hide a growing bill.
> - [mcpd monitors](https://mcpd.sh/docs/alerting) latch and fire once; set each threshold from your own baseline.

## How do you trace an LLM cost spike from the invoice to one run?

Every LLM cost spike root cause sits in one run, reached in five narrowing steps: the hour it started, the token class, the model, the run and step, then the payload. You don't need a package, because mcpd reads standard OpenTelemetry spans. [mcpd's README](https://github.com/loruorg/mcpd) notes that nothing travels through mcpd to reach a model, so the exporter adds nothing to the request path.

![Illustration for How do you trace an LLM cost spike from the invoice to one run?](/blog/llm-cost-spike-root-cause/image-1-2f2d60c3cd9e.webp)

Create a project at [mcpd.sh/app](https://mcpd.sh/app), point your exporter at it and add the project key as the exporter's auth header:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

mcpd also reads OpenInference `llm.*` attributes. Its [concepts page](https://mcpd.sh/docs/concepts) defines run, trace, span and step.

1. Pin the start time. Plot cost over time and find the first hour above baseline, so you're working from a timestamp instead of a whole day.

2. Split input, output and cached tokens. One class will have grown: input growth points to resent history, output growth to longer completions.

3. Break cost down by model. One model identifier should carry the rise. If the graph doesn't move while the invoice grows, check the price book for a missing model.

4. Break cost down by run, then by step. Sort runs by cost and open the top one. You'll see either many steps or one step with a very large input.

5. Read the prompt and completion of the worst run, then search a phrase from that completion. [mcpd's search](https://mcpd.sh/) finds a run by what the model said, so one sentence returns every run that looks like it. [mcpd's privacy docs](https://mcpd.sh/docs/privacy) say redaction runs before the write, so the payloads you read have already passed your masking rules.

For a support agent whose bill rose at 02:00, steps 1 to 3 would show input tokens on one model climbing from that hour. Step 4 ranks the runs, and step 5 shows the prompt that grew.

The [quickstart](https://mcpd.sh/docs/quickstart) gets the first trace in about five minutes.

## Is the LLM cost spike root cause more traffic or heavier runs?

A cost spike is volume-driven when more runs arrive and density-driven when each run does more work, and five numbers read side by side tell you which: trace count, steps per run, average input tokens, average output tokens and cost per model.

- Trace count up, steps per run and average tokens flat: volume. More users or more jobs arrive, and each run's the same as last week.
- Trace count flat, with steps per run, average input tokens or average output tokens up: density. The same number of runs arrive, each one heavier.
- Cost per model moving: a model change, whatever the other four numbers say.

[mcpd's cost documentation](https://mcpd.sh/docs/cost) says it shows cost per run, per model and per project. When volume is the answer, the per-project view shows whether one product or one environment owns the growth. The formula and run-level checks are in [LLM cost per project](https://mcpd.sh/blog/llm-cost-per-project).

The cost graph can mislead in one case. mcpd prices each step once, at ingest, from a price book of per-million-token rates.

When a new model identifier isn't in the book, its steps carry no price. The cost graph then stays flat while tokens and the provider bill keep growing.

If token counts rise and cost doesn't, look for steps that carry a model name and no cost. Then supply your own price book with a rate for that identifier.

## Why does resent history make every call cost more?

Resent history makes every call cost more because chat APIs are stateless: each request carries the whole conversation so far, and the provider bills all of it as input.

If every turn adds 500 tokens, call 1 sends 500 input tokens and call 10 sends 5,000. Call n carries n turns of history, so the 10 calls together send 27,500 input tokens, the sum of 1 + 2 + ... + 10 turns.

That's linear growth per call, and the cumulative cost grows faster.

Caching lowers the cost of the repeated part, but only while the prefix stays identical. OpenAI reports hits in `usage.prompt_tokens_details.cached_tokens`.

Anthropic reports `cache_creation_input_tokens` (written to the cache) and `cache_read_input_tokens` (read from it). According to [Anthropic's prompt caching docs](https://docs.anthropic.com/en/docs/build-with-claude/prompt-caching), its default cache lifetime is 5 minutes.

A timestamp, request ID or user ID at the front changes the first bytes, so nothing after it can match. Put stable instructions first and variable content last.

In mcpd, a broken prefix shows up as cached tokens near zero on steps that should share one. Open one of those steps and read the first lines of its prompt.

## What is the usual LLM cost spike root cause in agents?

Agent cost spikes usually come from five patterns: unbounded context growth, retried structural failures, tool loops, a model switch on a new code path and a user-triggered fan-out. Each leaves its own fingerprint in the spans.

[A published root cause diagnostic guide](https://pithycyborg.substack.com/p/why-your-llm-costs-spiked-10x-overnight) lists unbounded context accumulation, retry loops on failed requests and accidental deployment of more expensive premium models among the common causes.

1. Unbounded context growth. Input tokens rise step by step inside one run, because every call resends the history. Read `gen_ai.usage.input_tokens` down the steps of a single run to confirm it, then open the prompt of the last step in the worst run. Trim or summarise history and bound what you resend.

2. Retried structural failures. Identical steps repeat with the same invalid output or the same error, visible as consecutive sibling spans with matching names and matching failures. The completion of the worst run shows what the model got wrong. Cap retries, then repair the schema or the prompt.

3. Tool loops. The same tool is called with the same arguments, and the step count is high. The `no_tool_loop` scorer flags it on a single run. Find the completion that asked for the repeated call, then add a step cap in your agent framework.

4. A model switch on a new code path. Cost per model shifts as trace count rises, while steps per run stay flat. Group one day's spans by `gen_ai.request.model` to confirm it, and read a completion from the new path. Route deliberately and pin a dated snapshot.

5. A user-triggered fan-out. One trace holds many sibling child spans from a single request. Count the children under the root span of the largest trace, and read the user input that started it. Cap fan-out per request in your code.

Without a step cap, a looping graph keeps calling the model and the tool until something else stops it, and each pass is billed.

## How do you cap a runaway agent before the next invoice?

You cap a runaway agent with limits in its own code first, and monitors and scorers tell you when one didn't hold. mcpd watches from beside the agent, so nothing in the request path enforces a limit for you.

1. Add three caps to the loop: a step cap, a per-run token budget and an output limit on every call. Output tokens are billed, so this ceiling bounds the output cost of each call.

```python
MAX_STEPS = 12          # longest legitimate run in your traces, plus headroom
TOKEN_BUDGET = 60_000   # input + output, from your own baseline

used = 0
for step in range(MAX_STEPS):
    resp = call_model(messages, max_tokens=1024)
    used += resp.usage.input_tokens + resp.usage.output_tokens
    if resp.done or used > TOKEN_BUDGET:
        break
    messages += run_tools(resp)
```

The budget sums input and output tokens. Counting only output misses the resent history, which is where most of the growth sits.

2. Create monitors on `cost`, `trace_count` and step-count divergence. [The mcpd alerting docs](https://mcpd.sh/docs/alerting) describe monitors that are evaluated every 60 s, latch, fire once, resolve only on a real reading and call your webhook. Set the cost-per-hour and traces-per-hour thresholds to your own baseline plus a margin. The webhook setup is in [how to set up an AI agent cost budget alert](https://mcpd.sh/blog/ai-agent-cost-budget-alert).

3. Score every run with `cost_budget` and `no_tool_loop`. A failing score points you to the run that got past your caps.

4. Forward to your existing tooling when the alert must reach another system. mcpd forwards what it stores as OTLP to any endpoint you name.

With these in place, a looping run stops at step 12 or at the token budget, the monitor fires once, and the scorer flags the trace.

## Frequently asked questions

### How do I find the LLM cost spike root cause?

An LLM cost spike comes from more calls, more input tokens per call, more output tokens or a pricier model. Find when the cost rose, split tokens by class and model, then open the costliest run and read its prompt and completion. That run shows which of the four caused it.

### Do I need to install a package to see token usage?

You don't need one: an OpenTelemetry exporter pointed at `https://api.mcpd.sh` is enough, and mcpd reads `gen_ai.*` and OpenInference `llm.*` attributes.

### Is it safe to read real prompts during an investigation?

[mcpd's privacy docs](https://mcpd.sh/docs/privacy) say redaction (drop, mask, partial or hash) runs before storage, because a secret deleted afterwards was still written down. You set retention in days.

### Does mcpd sit between my agent and the model?

mcpd is not a gateway or proxy, so nothing travels through it to reach a model, as its [README](https://github.com/loruorg/mcpd) states. If mcpd is slow or down, your agent isn't slowed or broken.

## Send your first spans and set a cost monitor

Start by setting `OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh` and `OTEL_EXPORTER_OTLP_PROTOCOL=http/json` in your agent's environment, with a key from your project. Your next run arrives with its `gen_ai.*` token attributes.

Then add a cost monitor and give it a webhook URL. The next spike arrives as a single alert that leads to a single run, where you read the prompt and the completion.

To run it on your own machine, build mcpd from source at [github.com/loruorg/mcpd](https://github.com/loruorg/mcpd). Otherwise, [start free at mcpd.sh/app](https://mcpd.sh/app).

## Sources

[mcpd docs: cost](https://mcpd.sh/docs/cost) · [mcpd docs: alerting](https://mcpd.sh/docs/alerting) · [mcpd README](https://github.com/loruorg/mcpd) · [mcpd](https://mcpd.sh/) · [mcpd docs: privacy](https://mcpd.sh/docs/privacy) · [Prompt caching - OpenAI API](https://platform.openai.com/docs/guides/prompt-caching) · [Prompt caching - Anthropic](https://docs.anthropic.com/en/docs/build-with-claude/prompt-caching) · [Why Your LLM Costs Spiked 10x Overnight and A Root Cause…](https://pithycyborg.substack.com/p/why-your-llm-costs-spiked-10x-overnight)

Facts checked on 25 December 2026 against 8 sources.
