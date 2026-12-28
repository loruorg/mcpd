---
description: Go from the invoice to the run that caused an LLM cost spike in five steps, see what the five common causes look like in a trace, and cap the next one.
faq:
- answer: No. An OpenTelemetry exporter is enough. mcpd reads the gen_ai.* attributes of OpenTelemetry and the llm.* attributes of OpenInference.
  question: Do I need to install a package to see token usage?
- answer: mcpd can drop, mask or hash what matches your rules before anything is stored, and it deletes data after the number of days you set. Its audit log records who read a stored prompt.
  question: Is it safe to read real prompts during an investigation?
- answer: No. Nothing travels through mcpd to reach a model. Use a limit in your code, or a gateway, and use mcpd to find the run that needs one.
  question: Can mcpd block a call that is too expensive?
image: /blog/llm-cost-spike-root-cause/featured-812f186c46ab.webp
image_alt: Illustration for How to find the root cause of an LLM cost spike
publishDate: "2026-12-28"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/llm-cost-spike-root-cause#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q21708200\",\"@type\":\"Organization\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]}],\"datePublished\":\"2026-12-28\",\"description\":\"Go from the invoice to the run that caused an LLM cost spike in five steps, see what the five common causes look like in a trace, and cap the next one.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. An OpenTelemetry exporter is enough. mcpd reads the gen_ai.* attributes of OpenTelemetry and the llm.* attributes of OpenInference.\"},\"name\":\"Do I need to install a package to see token usage?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"mcpd can drop, mask or hash what matches your rules before anything is stored, and it deletes data after the number of days you set. Its audit log records who read a stored prompt.\"},\"name\":\"Is it safe to read real prompts during an investigation?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. Nothing travels through mcpd to reach a model. Use a limit in your code, or a gateway, and use mcpd to find the run that needs one.\"},\"name\":\"Can mcpd block a call that is too expensive?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q116758847\",\"@type\":\"Organization\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]}],\"name\":\"How to find the root cause of an LLM cost spike\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/hoHRhkTCd77XlX_ROJ7IByAovmp7gYVw.webp\"},\"url\":\"https://mcpd.sh/blog/llm-cost-spike-root-cause\"},{\"@id\":\"https://mcpd.sh/blog/llm-cost-spike-root-cause#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q21708200\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: cost\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: alerting\",\"url\":\"https://mcpd.sh/docs/alerting\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: privacy\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"},{\"@type\":\"CreativeWork\",\"name\":\"Prompt caching - OpenAI API\",\"url\":\"https://platform.openai.com/docs/guides/prompt-caching\"},{\"@type\":\"CreativeWork\",\"name\":\"Prompt caching - Anthropic\",\"url\":\"https://docs.anthropic.com/en/docs/build-with-claude/prompt-caching\"},{\"@type\":\"CreativeWork\",\"name\":\"Why Your LLM Costs Spiked 10x Overnight and A Root Cause Diagnostic Guide\",\"url\":\"https://pithycyborg.substack.com/p/why-your-llm-costs-spiked-10x-overnight\"}],\"dateModified\":\"2026-12-28\",\"datePublished\":\"2026-12-28\",\"description\":\"Go from the invoice to the run that caused an LLM cost spike in five steps, see what the five common causes look like in a trace, and cap the next one.\",\"headline\":\"How to find the root cause of an LLM cost spike\",\"image\":\"https://api.birchseek.com/m/hoHRhkTCd77XlX_ROJ7IByAovmp7gYVw.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/llm-cost-spike-root-cause#webpage\"},\"keywords\":[\"llm cost spike root cause\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/llm-cost-spike-root-cause#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q116758847\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":976},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"large language model company\",\"name\":\"LlamaIndex\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LlamaIndex\",\"https://www.wikidata.org/wiki/Q125446413\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
- llm costs
- cost spike
- agent observability
- opentelemetry
- token usage
- prompt caching
title: How to find the root cause of an LLM cost spike
---

A cost spike usually comes from one kind of run. To find it, pin the hour the cost rose, see which token class grew, break the cost down by model and then by run, and read the prompt of the most expensive run. In agents, that prompt mostly shows one of five things: history that keeps growing, a retry that cannot succeed, a tool loop, a dearer model, or one request that fanned out.

A provider's invoice shows totals by day or by key, so you need a trace of each run. The examples here use mcpd, which reads the spans of any OpenTelemetry instrumentation.

## How do you get from the invoice to one run?

![Illustration for How do you trace an LLM cost spike from the invoice to one run?](/blog/llm-cost-spike-root-cause/image-1-2f2d60c3cd9e.webp)

1. Plot cost over time and find the first hour above normal.
2. Split input, output and cached tokens for that hour. More input points to resent history. More output points to longer answers.
3. Break the cost down by model. One model should carry the rise.
4. Sort the runs by cost and open the first one. It has either many steps, or one step with a very large input.
5. Read the prompt and the completion of that step. Then [search](https://mcpd.sh/docs/searching) for a phrase from it, to see how many other runs look the same.

If your agent is not traced yet, create a project at [mcpd.sh/app](https://mcpd.sh/app) and point your exporter at it. The [OpenTelemetry page](https://mcpd.sh/docs/opentelemetry) shows how to send the key:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

## Is it more traffic, or heavier runs?

Compare the number of runs, the steps in a run, the average input and output tokens, and the cost of each model.

| What moved | What it means |
| --- | --- |
| Runs up, tokens for each run flat | More traffic. The view by project shows whose |
| Runs flat, steps or tokens for each run up | Each run does more work |
| The share of one model up | A code path changed its model |
| Tokens up, cost flat | A model has no price in the book |

The last case hides a spike. mcpd [prices each step](https://mcpd.sh/docs/cost) when it arrives, and a model that is missing from the price book gets no cost at all. Look for steps with a model name and no cost, then add the model's rate to your own price book.

## Why does a long conversation cost so much?

A chat API keeps no state, so each request sends the whole conversation again. If every turn adds 500 tokens, call 1 sends 500 input tokens and call 10 sends 5,000. The ten calls together send 27,500.

A prompt cache makes the repeated part cheaper while the start of the prompt stays identical. OpenAI reports the hits in `usage.prompt_tokens_details.cached_tokens`. Anthropic reports `cache_creation_input_tokens` and `cache_read_input_tokens`, and [its default cache lifetime is 5 minutes](https://docs.anthropic.com/en/docs/build-with-claude/prompt-caching). A timestamp or a request ID at the top of the prompt breaks the match for everything after it, so put the stable instructions first.

## What do the five common causes look like in a trace?

| Cause | In the trace | Fix |
| --- | --- | --- |
| History grows without a limit | Input tokens rise from step to step in one run | Trim or summarise the history |
| A failure is retried unchanged | The same step repeats with the same error | Cap the retries, then repair the schema or the prompt |
| A tool loop | One tool, the same arguments, many steps | Add a step limit in your framework |
| A dearer model | The cost of one model rises, steps for each run stay flat | Pin the model on that code path |
| One request fans out | Many sibling spans under one root | Limit the children of a request |

A [public diagnostic guide](https://pithycyborg.substack.com/p/why-your-llm-costs-spiked-10x-overnight) names the same first two causes and the change of model.

## How do you stop the next one?

Put the limit in the agent's own code. mcpd receives a copy of what happened, so it can warn you and cannot stop a call.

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

Count input tokens in the budget as well as output, because the resent history is input.

Then let a [monitor](https://mcpd.sh/docs/alerting) watch the cost of an hour and the number of runs, with thresholds above your normal values. The scorers `cost_budget` and `no_tool_loop` mark the single run that got past your limits. [How to set up an AI agent cost budget alert](https://mcpd.sh/blog/ai-agent-cost-budget-alert) has the settings.

## Frequently asked questions

### Do I need to install a package to see token usage?

No. An OpenTelemetry exporter is enough. mcpd reads the `gen_ai.*` attributes of OpenTelemetry and the `llm.*` attributes of OpenInference.

### Is it safe to read real prompts during an investigation?

mcpd can drop, mask or hash what matches your rules before anything is stored, and it deletes data after the number of days you set. Its audit log records who read a stored prompt.

### Can mcpd block a call that is too expensive?

No. Nothing travels through mcpd to reach a model. Use a limit in your code, or a gateway, and use mcpd to find the run that needs one.

## Sources

[Prompt caching, OpenAI](https://platform.openai.com/docs/guides/prompt-caching) · [Prompt caching, Anthropic](https://docs.anthropic.com/en/docs/build-with-claude/prompt-caching) · [Why your LLM costs spiked 10x overnight](https://pithycyborg.substack.com/p/why-your-llm-costs-spiked-10x-overnight). Every other source is linked where the article cites it.
