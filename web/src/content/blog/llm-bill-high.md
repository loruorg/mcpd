---
description: Why is my LLM bill so high? Loops, resent context and per-class token rates inflate it. Find the run and step that spent the tokens, then fix the cause.
faq:
  - answer: "You can see cost per step by sending OpenTelemetry to mcpd, using the instrumentation you already have. Set OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh, and mcpd reads both gen_ai.* and OpenInference llm.* attributes from any framework or provider. It is not a gateway or proxy, so no traffic passes through it."
    question: Can I see per-step cost without changing my code or adopting a framework?
  - answer: "A run shows no cost for a model because mcpd has no price for that model. An unknown model has no cost, not a cost of zero, so a silent gap never passes as a cheap run. Supplying your own price book with that model's per-million-token rates lets mcpd price the step at ingest."
    question: Why does a run show no cost for one of my models?
  - answer: "mcpd does not sit between your app and your provider, because it is not a gateway or proxy and no traffic passes through it. It receives OpenTelemetry data sent to the endpoint https://api.mcpd.sh, and reads both gen_ai.* and OpenInference llm.* attributes from any framework or provider."
    question: Does mcpd sit between my app and the LLM provider like a proxy?
image: /blog/llm-bill-high/featured-23d8a3c8f40a.webp
image_alt: A person in a beanie sits at a desk, looking stressed, next to multiple computers showing abstract data flows.
publishDate: "2026-11-29"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/llm-bill-high#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q165194\",\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]}],\"datePublished\":\"2026-11-29\",\"description\":\"Why is my LLM bill so high? Loops, resent context and per-class token rates inflate it. Find the run and step that spent the tokens, then fix the cause.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can see cost per step by sending OpenTelemetry to mcpd, using the instrumentation you already have. Set OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh, and mcpd reads both gen_ai.* and OpenInference llm.* attributes from any framework or provider. It is not a gateway or proxy, so no traffic passes through it.\"},\"name\":\"Can I see per-step cost without changing my code or adopting a framework?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"A run shows no cost for a model because mcpd has no price for that model. An unknown model has no cost, not a cost of zero, so a silent gap never passes as a cheap run. Supplying your own price book with that model's per-million-token rates lets mcpd price the step at ingest.\"},\"name\":\"Why does a run show no cost for one of my models?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"mcpd does not sit between your app and your provider, because it is not a gateway or proxy and no traffic passes through it. It receives OpenTelemetry data sent to the endpoint https://api.mcpd.sh, and reads both gen_ai.* and OpenInference llm.* attributes from any framework or provider.\"},\"name\":\"Does mcpd sit between my app and the LLM provider like a proxy?\"}],\"name\":\"Why is my LLM bill so high? Trace it to one step\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/18dycJg0e4VAIrbUQHWaTWl2OgtjXfcD.webp\"},\"url\":\"https://mcpd.sh/blog/llm-bill-high\"},{\"@id\":\"https://mcpd.sh/blog/llm-bill-high#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q165194\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"Alerting · mcpd\",\"url\":\"https://mcpd.sh/docs/alerting\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"Your LLM Bill Is Too High. Here's How to Fix It (Part 1)\",\"url\":\"https://www.zhang-liz.com/blog/your-llm-bill-is-too-high-heres-how\"},{\"@type\":\"CreativeWork\",\"name\":\"Regression testing · mcpd\",\"url\":\"https://mcpd.sh/docs/testing\"}],\"dateModified\":\"2026-11-29\",\"datePublished\":\"2026-11-29\",\"description\":\"Why is my LLM bill so high? Loops, resent context and per-class token rates inflate it. Find the run and step that spent the tokens, then fix the cause.\",\"headline\":\"Why is my LLM bill so high? Trace it to one step\",\"image\":\"https://api.birchseek.com/m/18dycJg0e4VAIrbUQHWaTWl2OgtjXfcD.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/llm-bill-high#webpage\"},\"keywords\":[\"why is my llm bill so high\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/llm-bill-high#webpage\"},\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1406},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"AI-based tool made by Anthropic\",\"name\":\"Claude Code\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_Code\",\"https://www.wikidata.org/wiki/Q138457287\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - llm cost
  - agent loops
  - token pricing
  - context growth
  - opentelemetry
  - observability
title: Why is my LLM bill so high? Trace it to one step
---

**Why is my LLM bill so high? Your bill is tokens per step, times steps per run, times runs, with each token priced by its class: input, output or cached. Agent loops, retries, resent context, reasoning tokens and an oversized model each inflate one of those factors, and only cost priced per step and per run shows which one moved.**

It's for the engineer whose invoice jumped while the agent code looks unchanged and the provider dashboard shows a single number for the month.

You'll be able to go from that invoice to the one run, and the exact step inside it, that spent the tokens, then read its prompt and completion as evidence.

> **Key Takeaways**
> - One tool span repeated many times means a loop; input tokens rising at every step mean history is being resent.
> - A single blended rate misprices a run, because output and cache hits each carry their own rate.
> - Cap loops and retries first, then trim context, cache, change models and batch.
> - Turn the expensive run into a regression test and rerun it after every fix.

## Why is my LLM bill so high? Find the run behind the spend

Finding the run behind a high bill means reading cost per step and per run, because a monthly total adds every loop, long prompt and heavy model into one number. One run that repeated a tool call and a slow rise in traffic can produce the same total, and they need different fixes.

![An illustration showing a worker shining a light on a mechanical cog connected to a money flow in a data network.](/blog/llm-bill-high/image-1-32b41eb50fa5.webp)

The [OpenTelemetry route](https://mcpd.sh/docs/opentelemetry) needs no package and works with any framework or provider. Set two variables and add a project key from the hosted version:

```shell
OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

mcpd reads the `gen_ai.*` usage attributes your instrumentation already emits, and prices each step once at ingest from a [price book](https://mcpd.sh/docs/cost). Then walk from the invoice to the run:

1. Sort runs by cost. The costliest run should sit far above the rest. If you only remember what the agent said, [search the payload text](https://mcpd.sh/docs/searching) instead.
2. Open the waterfall. Look for one step repeated many times, or one step far wider than its neighbours.
3. Open the costliest step and read its model, its token counts and its cost.
4. Read the exact prompt and completion. A tool result pasted in whole, or the same question asked again, is visible in the payload.
5. Compare input tokens with the previous step. Input that climbs by roughly the previous output means history is being resent. Identical steps with flat input point to a loop.

40 identical lookup steps in one run point to a loop rather than a pricing change.

 To wire up an existing agent, see the [integration options](https://mcpd.sh/docs/integrating), or [start free](https://mcpd.sh/app).

## Why is my LLM bill so high when agents loop or context grows?

Agent loops cause a spike by repeating one tool call and its model call until something stops the run, and growing context causes one by resending every earlier message on each call.

A loop is the same action repeated with no new result. When a refund agent calls an order lookup tool and the tool returns an error, the model reads the error, calls the tool again, gets the same error and calls the model once more. Nothing crashes, so the run keeps billing until something stops it.

In the waterfall, a loop is one root span with the same tool span repeated beneath it, each followed by a model step. If the lookup repeats 30 times, you pay for 30 model calls on one refund. The page on [tracing step failures in runs](https://mcpd.sh/docs/runs) shows how to read that tree.

Context grows because a typical agent loop appends each answer and tool result to the message list and sends the whole list on the next call. Input tokens per step therefore climb through the run. Retrieved documents pasted into the prompt are resent the same way.

If the first call sends 2,000 input tokens and each round adds 500, step 10 sends 6,500. Ten steps then bill 42,500 input tokens, against 20,000 if the context stayed flat.

To check for it, open the run and read input tokens down the model steps. A healthy run stays flat or rises slowly, while a run that resends its history climbs on every step. A loop multiplies steps, and growth multiplies the tokens in each one.

## Why is my LLM bill so high compared with my token estimate?

A bill runs higher than a token estimate when the estimate applies one rate to every token, because each class of token carries its own rate.

The classes are input, output and cached input. Reasoning tokens, long-prompt tiers and service tiers add more on the providers that offer them. Take the rates from each provider's own pricing page, and the counts from the `usage` object on each response.

Assume input costs $1 per million tokens and output costs $4 per million. A run of 900,000 input and 100,000 output tokens then looks like 1,000,000 tokens at $1, or $1.00. Priced by class, it's $0.90 for input plus $0.40 for output, which comes to $1.30.

Caching moves the figure the other way. If 600,000 of those input tokens are cache hits at $0.25 per million, input costs $0.30 plus $0.15, and the run costs $0.85.

A missing rate is the other gap in an estimate. mcpd's [cost documentation](https://mcpd.sh/docs/cost) says an unknown model has no cost, not a cost of zero, so a missing rate never passes as a cheap run. Each priced step hangs off a span, as described in [how mcpd models traces and spans](https://mcpd.sh/docs/concepts).

## Which fixes come first, and how do you catch the next spike?

Fix what the trace shows, starting with loop limits and ending with batch pricing, then add scorers and a cost monitor so the next spike reaches you before the invoice does.

1. Cap loops and retries. When the same tool span repeats inside one run, cap iterations and retries per run, so a bad tool result ends the run instead of triggering another model call.
2. Trim context. When input tokens rise at every step, summarise or drop old turns and send only the passages the step needs.
3. Cache the prompt prefix. When a large, stable prefix (system prompt, tool definitions) is resent unchanged, put it first and use the provider's cached-input rate.
4. Change the model. When routing or extraction steps run on the larger model, move them to a smaller one and check the answer holds.
5. Batch background work. When work nobody waits for, such as nightly evals, is billed at the standard rate, use the provider's Batch API. [Liz Zhang lists](https://www.zhang-liz.com/blog/your-llm-bill-is-too-high-heres-how) Batch and Flex among pricing modes, so read each provider's Batch API documentation for the price difference and service-tier options.

Turn the failed run into a test case with [mcpd's regression testing](https://mcpd.sh/docs/testing), then rerun it after each fix to confirm cost falls and the answer stays the same.

[mcpd monitors](https://mcpd.sh/docs/alerting) run every 60 s, latch, fire once and resolve only on a real reading, so a spike surfaces within one interval.

## Frequently asked questions

### Can I see per-step cost without changing my code or adopting a framework?

Yes. Send [OpenTelemetry](https://mcpd.sh/docs/opentelemetry) to mcpd by setting `OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh`, and mcpd reads both `gen_ai.*` and OpenInference `llm.*` attributes from any framework or provider.

### Why does a run show no cost for one of my models?

mcpd has no rate for that model, so the step carries no cost instead of a cost of zero. Supply your own [price book](https://mcpd.sh/docs/cost) with that model's per-million-token rates, and mcpd prices the step at ingest.

## Trace your next expensive run to its step

Point your agent's exporter at `https://api.mcpd.sh` with a key from your project and let it run. Sort the runs by cost, open the top one and read its most expensive step: the prompt, the completion and the token counts.

If you're asking "why is my LLM bill so high", the answer's usually in that step. If it repeats, cap the loop. If its input keeps climbing, trim the context. Then save the run as a regression test before you change anything else.

[Start free](https://mcpd.sh/app) on the hosted version, or follow the [quickstart for your first trace](https://mcpd.sh/docs/quickstart) and read that step's payload yourself.

## Sources

[OpenTelemetry · mcpd](https://mcpd.sh/docs/opentelemetry) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [Your LLM Bill Is Too High. Here's How to Fix It (Part 1)](https://www.zhang-liz.com/blog/your-llm-bill-is-too-high-heres-how) · [Regression testing · mcpd](https://mcpd.sh/docs/testing) · [Alerting · mcpd](https://mcpd.sh/docs/alerting)
