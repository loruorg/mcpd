---
description: "A high LLM bill usually comes from loops, resent context or an oversized model. Find the run and the step that spent the tokens, then fix the cause."
faq:
  - answer: "Yes, if your agent already emits OpenTelemetry. Set OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh, and mcpd reads both gen_ai.* and OpenInference llm.* attributes from any framework or provider."
    question: "Can I see per-step cost without changing my code or adopting a framework?"
  - answer: "mcpd has no rate for that model. On a daemon you run, supply your own price book with its per-million-token rates, and mcpd prices new steps as they arrive."
    question: "Why does a run show no cost for one of my models?"
  - answer: "No. Your app calls the provider directly and sends spans to mcpd on the side."
    question: "Does mcpd sit between my app and the LLM provider like a proxy?"
image: /blog/llm-bill-high/featured-23d8a3c8f40a.webp
image_alt: A person in a beanie sits at a desk, looking stressed, next to multiple computers showing abstract data flows.
publishDate: "2026-11-29"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/llm-bill-high#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q165194\",\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]}],\"dateModified\":\"2027-01-01\",\"datePublished\":\"2026-11-29\",\"description\":\"Why is my LLM bill so high? Loops, resent context and per-class token rates inflate it. Find the run and step that spent the tokens, then fix the cause.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can see cost per step by sending OpenTelemetry to mcpd, using the instrumentation you already have. Set OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh, and mcpd reads both gen_ai.* and OpenInference llm.* attributes from any framework or provider. It is not a gateway or proxy, so no traffic passes through it.\"},\"name\":\"Can I see per-step cost without changing my code or adopting a framework?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"A run shows no cost for a model because mcpd has no price for that model. An unknown model has no cost, not a cost of zero, so a silent gap never passes as a cheap run. Supplying your own price book with that model's per-million-token rates lets mcpd price the step at ingest.\"},\"name\":\"Why does a run show no cost for one of my models?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"mcpd does not sit between your app and your provider, because it is not a gateway or proxy and no traffic passes through it. It receives OpenTelemetry data sent to the endpoint https://api.mcpd.sh, and reads both gen_ai.* and OpenInference llm.* attributes from any framework or provider.\"},\"name\":\"Does mcpd sit between my app and the LLM provider like a proxy?\"}],\"name\":\"Why is my LLM bill so high? Trace it to one step\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/18dycJg0e4VAIrbUQHWaTWl2OgtjXfcD.webp\"},\"url\":\"https://mcpd.sh/blog/llm-bill-high\"},{\"@id\":\"https://mcpd.sh/blog/llm-bill-high#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q165194\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"}],\"dateModified\":\"2027-01-01\",\"datePublished\":\"2026-11-29\",\"description\":\"Why is my LLM bill so high? Loops, resent context and per-class token rates inflate it. Find the run and step that spent the tokens, then fix the cause.\",\"headline\":\"Why is my LLM bill so high? Trace it to one step\",\"image\":\"https://api.birchseek.com/m/18dycJg0e4VAIrbUQHWaTWl2OgtjXfcD.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/llm-bill-high#webpage\"},\"keywords\":[\"why is my llm bill so high\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/llm-bill-high#webpage\"},\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":926},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"large language model company\",\"name\":\"LlamaIndex\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LlamaIndex\",\"https://www.wikidata.org/wiki/Q125446413\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - llm cost
  - agent loops
  - token pricing
  - context growth
  - opentelemetry
  - observability
title: "Why is my LLM bill so high? Trace it to one step"
updatedDate: "2027-01-01"
---

Your LLM bill is tokens per step, times steps per run, times runs, with each token priced by its class: input, output or cached. Agent loops, retries, resent context, reasoning tokens and an oversized model each inflate one of those. To see which, you need [cost per step and per run](https://mcpd.sh/blog/llm-cost-per-project), which a provider's monthly total doesn't give you.

## How do you find the run behind the spend?

One run that repeated a tool call and a slow rise in traffic can produce the same monthly total, and they need different fixes.

![An illustration showing a worker shining a light on a mechanical cog connected to a money flow in a data network.](/blog/llm-bill-high/image-1-32b41eb50fa5.webp)

Send your agent's OpenTelemetry spans to a tool that prices each step. With mcpd that takes [two variables](https://mcpd.sh/docs/opentelemetry) and a project key:

```shell
OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

mcpd reads the usage attributes your instrumentation already emits, and prices each step once at ingest from a [price book](https://mcpd.sh/docs/cost). Then:

1. Sort runs by cost. The costliest run should sit far above the rest. If you only remember what the agent said, [search the text](https://mcpd.sh/docs/searching).
2. Open the waterfall. Look for one step repeated many times, or one far wider than its neighbours.
3. Open the costliest step and read its model, token counts and cost.
4. Read the prompt and completion. A tool result pasted in whole, or the same question asked again, is visible there.
5. Compare input tokens with the previous step. Input that climbs by roughly the previous output means history is being resent. Identical steps with flat input point to a loop.

If your agent isn't instrumented yet, see the [integration options](https://mcpd.sh/docs/integrating).

## What do loops and growing context cost?

In a loop, a refund agent calls an order lookup tool, the tool returns an error, the model reads the error and calls the tool again. Nothing crashes, so the run keeps billing until something stops it. If the lookup repeats 30 times, you pay for 30 model calls on one refund. In the waterfall it is the same tool span repeated under one root, each followed by a model step ([how to read it](https://mcpd.sh/docs/runs)).

Context grows because a typical agent appends each answer and tool result to the message list and sends the whole list on the next call. Retrieved documents pasted into the prompt are resent the same way. If the first call sends 2,000 input tokens and each round adds 500, step 10 sends 6,500. Ten steps then bill 42,500 input tokens, against 20,000 if the context stayed flat.

## Why is the bill higher than my token estimate?

Usually because the estimate applies one rate to every token. Input, output and cached input each have their own rate, and some providers add reasoning tokens, long-prompt tiers and service tiers. Take the rates from the provider's pricing page and the counts from the `usage` object on each response.

Assume input costs $1 per million tokens and output costs $4 per million. A run of 900,000 input and 100,000 output tokens looks like 1,000,000 tokens at $1, or $1.00. Priced by class, it's $0.90 for input plus $0.40 for output, which comes to $1.30.

Caching moves the figure the other way. If 600,000 of those input tokens are cache hits at $0.25 per million, input costs $0.30 plus $0.15, and the run costs $0.85.

Check for missing rates too. In mcpd [an unknown model has no cost](https://mcpd.sh/docs/cost), not a cost of zero, so it can't pass as a cheap run. The [concepts page](https://mcpd.sh/docs/concepts) explains how steps and spans fit together.

## Which fixes come first?

1. Cap loops and retries per run, so a bad tool result ends the run instead of triggering another model call.
2. Trim context. Summarise or drop old turns and send only the passages the step needs.
3. Cache the prompt prefix. Put the stable part (system prompt, tool definitions) first and use the provider's cached-input rate.
4. Move routing or extraction steps to a smaller model, and check the answers hold.
5. Batch work nobody waits for, such as nightly evals. [Liz Zhang lists](https://www.zhang-liz.com/blog/your-llm-bill-is-too-high-heres-how) Batch and Flex among pricing modes. Read your provider's Batch API documentation for the price difference.

Save the expensive run as a [regression test](https://mcpd.sh/docs/testing) before you change anything, then rerun it after each fix to confirm cost falls and the answer stays the same.

To hear about the next spike before the invoice, put a [cost monitor](https://mcpd.sh/docs/alerting) on a daemon you run. It checks every 60 s, fires once and calls your webhook.

## Frequently asked questions

### Can I see per-step cost without changing my code or adopting a framework?

Yes, if your agent already emits [OpenTelemetry](https://mcpd.sh/docs/opentelemetry). Set `OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh`, and mcpd reads both `gen_ai.*` and OpenInference `llm.*` attributes from any framework or provider.

### Why does a run show no cost for one of my models?

mcpd has no rate for that model. On a daemon you run, supply your own [price book](https://mcpd.sh/docs/cost) with its per-million-token rates, and mcpd prices new steps as they arrive.

### Does mcpd sit between my app and the LLM provider like a proxy?

No. Your app calls the provider directly and sends spans to mcpd on the side.

## Start with the top run

Let the agent run for a day, sort by cost and read the most expensive step of the top run. If it repeats, cap the loop. If its input keeps climbing, trim the context. You can use the [hosted version](https://mcpd.sh/app), free up to 100,000 events a month, or follow the [quickstart](https://mcpd.sh/docs/quickstart) to run mcpd yourself.

## Sources

[OpenTelemetry · mcpd](https://mcpd.sh/docs/opentelemetry) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [Your LLM Bill Is Too High. Here's How to Fix It (Part 1)](https://www.zhang-liz.com/blog/your-llm-bill-is-too-high-heres-how) · [Regression testing · mcpd](https://mcpd.sh/docs/testing) · [Alerting · mcpd](https://mcpd.sh/docs/alerting)
