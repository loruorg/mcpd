---
description: "How to calculate LLM cost per project: price each call from its usage fields, sum the runs, compare with traces and the invoice, then cap the spend."
faq:
  - answer: "Read input, cached and output token counts from each call's usage fields, multiply each by its per-million-token rate, and add the results across every call in every run. Then compare the total with spend read from traces."
    question: "How do I calculate LLM cost per project?"
  - answer: "They cost the output rate. OpenAI's reasoning guide says they are billed as output tokens even though the API doesn't show them, so a call's output count can exceed the length of the visible answer."
    question: "Do reasoning tokens cost extra?"
  - answer: "Only if you add them to the call count by hand. A tool such as IdeaPlan's LLM cost calculator multiplies the planned number of calls by average tokens, so loop iterations and growing context are missing too."
    question: "Does an LLM cost calculator include retries?"
  - answer: "mcpd records no cost for that step, not a cost of zero. A zero would quietly lower the project total, while a missing cost shows which model needs a rate."
    question: "What happens if a model has no price in the price book?"
image: /blog/llm-cost-per-project/featured-a2fa057f9894.webp
image_alt: "Illustration for LLM cost per project: Formula and run-level checks"
publishDate: "2026-11-05"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/llm-cost-per-project#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q165194\",\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q115305900\",\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]}],\"datePublished\":\"2026-11-05\",\"description\":\"How to calculate LLM cost per project: price each call from its usage fields, sum the runs, compare with traces and the invoice, then cap the spend.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Read input, cached and output token counts from each call's usage fields, multiply each by its per-million-token rate, and add the results across every call in every run. Then compare the total with spend read from traces.\"},\"name\":\"How do I calculate LLM cost per project?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"They cost the output rate. OpenAI's reasoning guide says they are billed as output tokens even though the API doesn't show them, so a call's output count can exceed the length of the visible answer.\"},\"name\":\"Do reasoning tokens cost extra?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Only if you add them to the call count by hand. A tool such as IdeaPlan's LLM cost calculator multiplies the planned number of calls by average tokens, so loop iterations and growing context are missing too.\"},\"name\":\"Does an LLM cost calculator include retries?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"mcpd records no cost for that step, not a cost of zero. A zero would quietly lower the project total, while a missing cost shows which model needs a rate.\"},\"name\":\"What happens if a model has no price in the price book?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q118876059\",\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q21708200\",\"@type\":\"Organization\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q116758847\",\"@type\":\"Organization\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q95\",\"@type\":\"Organization\",\"description\":\"American multinational technology company, a subsidiary of Alphabet Inc.\",\"name\":\"Google\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Google\",\"https://www.wikidata.org/wiki/Q95\",\"https://www.google.com/search?kgmid=/m/045c7b\"]}],\"name\":\"LLM cost per project: Formula and run-level checks\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/fFaYfEXtAqjCtbjk8ahmkl-QEgKCgEzM.webp\"},\"url\":\"https://mcpd.sh/blog/llm-cost-per-project\"},{\"@id\":\"https://mcpd.sh/blog/llm-cost-per-project#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q165194\"},{\"@id\":\"https://www.wikidata.org/wiki/Q115305900\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Prompt caching | OpenAI API\",\"url\":\"https://platform.openai.com/docs/guides/prompt-caching\"},{\"@type\":\"CreativeWork\",\"name\":\"Alerting · mcpd\",\"url\":\"https://mcpd.sh/docs/alerting\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost accounting · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"Prompt caching | Anthropic\",\"url\":\"https://docs.anthropic.com/en/docs/build-with-claude/prompt-caching\"},{\"@type\":\"CreativeWork\",\"name\":\"Reasoning models | OpenAI API\",\"url\":\"https://platform.openai.com/docs/guides/reasoning\"},{\"@type\":\"CreativeWork\",\"name\":\"Gemini Developer API pricing | Google AI for Developers\",\"url\":\"https://ai.google.dev/gemini-api/docs/pricing\"},{\"@type\":\"CreativeWork\",\"name\":\"Messages examples - Anthropic\",\"url\":\"https://docs.anthropic.com/en/api/messages-examples\"},{\"@type\":\"CreativeWork\",\"name\":\"CostPerPrompt — Live AI API Pricing \\u0026 LLM Cost Calculators\",\"url\":\"https://costperprompt.com/\"},{\"@type\":\"CreativeWork\",\"name\":\"Batch API | OpenAI API\",\"url\":\"https://platform.openai.com/docs/guides/batch\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/integrating\"},{\"@type\":\"CreativeWork\",\"name\":\"LLM Cost Calculator 2026: Compare 10+ Model Prices\",\"url\":\"https://www.ideaplan.io/tools/llm-cost-estimator\"}],\"dateModified\":\"2026-11-05\",\"datePublished\":\"2026-11-05\",\"description\":\"How to calculate LLM cost per project: price each call from its usage fields, sum the runs, compare with traces and the invoice, then cap the spend.\",\"headline\":\"LLM cost per project: Formula and run-level checks\",\"image\":\"https://api.birchseek.com/m/fFaYfEXtAqjCtbjk8ahmkl-QEgKCgEzM.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/llm-cost-per-project#webpage\"},\"keywords\":[\"llm cost per project\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/llm-cost-per-project#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q118876059\"},{\"@id\":\"https://www.wikidata.org/wiki/Q21708200\"},{\"@id\":\"https://www.wikidata.org/wiki/Q116758847\"},{\"@id\":\"https://www.wikidata.org/wiki/Q95\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1553},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"defined sequence of activities of an organizational entity, enabled by the systematic organization of resources into processes that transform materials, provide services, or process information\",\"name\":\"Workflow\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Workflow\",\"https://www.wikidata.org/wiki/Q627335\",\"https://www.google.com/search?kgmid=/m/0k5rb\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology company, a subsidiary of Alphabet Inc.\",\"name\":\"Google\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Google\",\"https://www.wikidata.org/wiki/Q95\",\"https://www.google.com/search?kgmid=/m/045c7b\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"collection of data, publication type\",\"name\":\"Data set\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Data_set\",\"https://www.wikidata.org/wiki/Q1172284\",\"https://www.google.com/search?kgmid=/m/02cck\"]},{\"@type\":\"Thing\",\"description\":\"benchmark in natural language understanding\",\"name\":\"General Language Understanding Evaluation benchmark\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q64711428\"]},{\"@type\":\"Thing\",\"description\":\"French AI company\",\"name\":\"Mistral AI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Mistral_AI\",\"https://www.wikidata.org/wiki/Q119718658\",\"https://www.google.com/search?kgmid=/g/11kqf7g_rz\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"large language model company\",\"name\":\"LlamaIndex\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LlamaIndex\",\"https://www.wikidata.org/wiki/Q125446413\"]},{\"@type\":\"Thing\",\"description\":\"language understanding across multiple domains\",\"name\":\"MMLU\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MMLU\",\"https://www.wikidata.org/wiki/Q123721276\"]},{\"@type\":\"Thing\",\"description\":\"a lightweight markup language with plain-text formatting syntax that is popularly used\",\"name\":\"Markdown\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Markdown\",\"https://www.wikidata.org/wiki/Q1193600\",\"https://www.google.com/search?kgmid=/m/0jt0gkj\"]},{\"@type\":\"Thing\",\"description\":\"artificial intelligence chatbot developed by Google\",\"name\":\"Google Gemini\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Google_Gemini\",\"https://www.wikidata.org/wiki/Q116698014\",\"https://www.google.com/search?kgmid=/g/11ts49p01g\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - llm cost
  - token pricing
  - prompt caching
  - agent observability
  - cost monitoring
  - opentelemetry
title: "LLM cost per project: Formula and run-level checks"
---

LLM cost per project is the sum of every priced step across its runs: uncached input tokens × input rate, plus cached input tokens × cached rate, plus output tokens × output rate, with rates per million tokens. Take the counts from the provider's usage fields. Loops, retries, fan-out and growing context push real cost above an estimate, so check the estimate against traces.

A calculator multiplies planned calls by a flat average, and that average can't see the one run that looped.

## The formula

![Illustration for How do you calculate LLM cost per project?](/blog/llm-cost-per-project/image-1-098e521f2866.webp)

```text
cost = (T_in x R_in + T_cached x R_cached + T_out x R_out) / 1,000,000
```

`T_in` is uncached input tokens, `T_cached` is cached input tokens, `T_out` is output tokens, and each `R` is a per-million-token rate from the provider's pricing page.

Providers name the cached part differently. OpenAI returns it as [`cached_tokens` inside the usage object](https://platform.openai.com/docs/guides/prompt-caching), and Anthropic as [`cache_read_input_tokens`](https://docs.anthropic.com/en/docs/build-with-claude/prompt-caching). OpenAI's count is part of the prompt total, so subtract it from the input count before applying `R_in`, or you charge those tokens twice. Check each provider's usage reference for this.

Reasoning tokens need no extra term. OpenAI says they are [billed as output tokens](https://platform.openai.com/docs/guides/reasoning), and Google's pricing page labels Gemini output as ["including thinking tokens"](https://ai.google.dev/gemini-api/docs/pricing).

If a usage object reports 12,000 input tokens, 8,000 of them cached, and 600 output tokens, then `T_in` is 4,000:

```text
cost = (4,000 x R_in + 8,000 x R_cached + 600 x R_out) / 1,000,000
```

Rates change, so keep the variables in your code and the numbers in a table you can update.

A run's cost is the sum of every model call in its trace, including retries and each pass of an agent loop. A project's cost is the sum of its runs. Use a tokenizer to estimate before a call, and the usage fields to measure after it.

## Why is it higher than calls times average?

Because each call is priced on a history that keeps growing. [Anthropic's documentation](https://docs.anthropic.com/en/api/messages-examples) says "The Messages API is stateless, which means that you always send the full conversational history to the API."

Assume the system prompt and task take 2,000 input tokens, and each step adds 1,500 tokens of tool result and reply. Step 1 sends 2,000 input tokens, step 2 sends 3,500, and step 10 sends 15,500. The 10 steps total 87,500. Multiplying 10 calls by the first call's 2,000 gives 20,000.

Loops, retries and parallel tool calls then multiply the number of calls, each with the same history. If a tool keeps returning an error and the agent keeps retrying, after 30 steps the last call alone sends 45,500 input tokens, and the run totals 712,500, about eight times the healthy 10-step run.

An average over thousands of runs barely moves when that happens. Group the totals by run and the looping one sits far above the rest. Its steps explain it: the same tool span failing, the same model span following, and input tokens climbing at each repeat ([runs guide](https://mcpd.sh/docs/runs)).

## Which levers lower it?

Prompt caching moves repeated input to the cached rate. [Anthropic's docs](https://docs.anthropic.com/en/docs/build-with-claude/prompt-caching) price a 5-minute cache write at "1.25 times the base input tokens price", and set a minimum cacheable prompt length that varies by model. Put the stable prefix first (system prompt, tool schemas), because a cache matches on the start of the prompt.

Batch tiers trade latency for price. [OpenAI's Batch API](https://platform.openai.com/docs/guides/batch) offers "50% lower costs" with a "24-hour turnaround time". That suits evaluation sets, backfills and nightly enrichment.

Model tiering sends classification, extraction and formatting to a smaller model and keeps the larger one for planning. [CostPerPrompt](https://costperprompt.com/) lists Claude Opus 5 at $5.00 input and $25.00 output per million tokens, and Claude Sonnet 5 at $2.00 and $10.00.

Shorter context pays off at every later call. Trim history, truncate tool output and summarise old turns. Long prompts can also change the rate: [Google's Gemini pricing](https://ai.google.dev/gemini-api/docs/pricing) lists separate rates around "200k tokens".

A lower thinking setting cuts output tokens on every call that uses it.

Judge each one by [cost per run](https://mcpd.sh/docs/cost) before and after. A lower rate that triggers more retries, or a shorter prompt that sends an agent round another loop, can raise the cost of a run.

## How do you work out cost per run, session and user?

1. Price each step, with each token type at its own rate. mcpd does this once at ingest from a [price book](https://mcpd.sh/docs/cost), so a later price change does not reprice old runs.

2. Sum steps into a run, loop turns and retries included. A run with 40 model calls where you planned for 6 is already explained.

3. Sum runs into sessions and users. Tag each run with its session and user at the source, so there is something to group on. The [concepts docs](https://mcpd.sh/docs/concepts) define the vocabulary.

4. Check for gaps before you trust a total. In mcpd, a model that isn't in the price book has no cost, so a step without a price is visible. Add its rates to your own book.

5. Read the p50 and the tail. If 99 of 100 runs cost $0.02 each and one looping run costs $4.00, the mean is $0.0598, about three times the typical run, while the p50 stays at $0.02. Multiply the p50 by expected volume, and budget the tail separately.

## How do you check the estimate against actual spend?

1. Point the exporter at mcpd, in the environment of any agent. Add the project key from [mcpd.sh/app](https://mcpd.sh/app) as a header ([OpenTelemetry docs](https://mcpd.sh/docs/opentelemetry)), or run your own daemon from `ghcr.io/loruorg/mcpd`. Calls still go straight to the model provider.

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

2. Check that each model call has the model name, the input, output and cached tokens, the run and session ids, the user and the environment. mcpd reads `gen_ai.*` and OpenInference `llm.*`. If you have no instrumentation yet, the [integrating guide](https://mcpd.sh/docs/integrating) compares the routes.

3. Tag the environment on every service. A staging agent without one lands in the production total.

4. Sum the priced steps by project and environment, for the same dates and time zone as the invoice. The invoice covers every call made with your key, staging included, while your estimate covers production.

5. Put the estimate, the traced total and the invoice side by side:

| Result | Likely cause | Next check |
| --- | --- | --- |
| Traced total above the estimate | Loops, retries or context growing at each step | Sort that period's runs by cost and open the top one |
| Traced total below the invoice | Some calls are not instrumented, or a model has no price | Check instrumentation and the price book |

A good result is a traced total within a few percent of the invoice, and a short list of runs that explain the gap to the estimate.

## How do you turn the estimate into a guardrail?

1. Set a per-run ceiling from a typical successful run, plus headroom. Don't use the average of all runs, because the runaway ones are in it.

2. Score runs with `cost_budget` against that ceiling, and filter for the failures.

3. Add a [cost monitor](https://mcpd.sh/docs/alerting) for the project in the config file of a daemon you run, with a webhook to your pager or chat. It is evaluated every 60 s and fires once. Without that, a spike lasting an hour would page you 60 times.

4. Don't treat silence as recovery. The monitor resolves only on a real reading back under the threshold, so an outage that stops traffic doesn't clear it.

Assume a normal run costs $0.05, the ceiling is $0.25, and a looping tool call pushes project spend over the threshold at 14:03. The next evaluation calls your webhook once, and the failed `cost_budget` scores point you to the run that did it.

## Frequently asked questions

### How do I calculate LLM cost per project?

Read input, cached and output token counts from each call's usage fields, multiply each by its per-million-token rate, and add the results across every call in every run. Then compare the total with spend read from traces.

### Do reasoning tokens cost extra?

They cost the output rate. [OpenAI's reasoning guide](https://platform.openai.com/docs/guides/reasoning) says they are billed as output tokens even though the API doesn't show them, so a call's output count can exceed the length of the visible answer.

### Does an LLM cost calculator include retries?

Only if you add them to the call count by hand. A tool such as [IdeaPlan's LLM cost calculator](https://www.ideaplan.io/tools/llm-cost-estimator) multiplies the planned number of calls by average tokens, so loop iterations and growing context are missing too.

### What happens if a model has no price in the price book?

mcpd records no cost for that step, not a cost of zero. A zero would quietly lower the project total, while a missing cost shows which model needs a rate.

## Where to start

Trace one agent, compare the formula's estimate with the summed cost of its runs, and open the most expensive one. The [quickstart](https://mcpd.sh/docs/quickstart) gets you to the first trace.

## Sources

[Alerting · mcpd](https://mcpd.sh/docs/alerting) · [Prompt caching | OpenAI API](https://platform.openai.com/docs/guides/prompt-caching) · [Prompt caching | Anthropic](https://docs.anthropic.com/en/docs/build-with-claude/prompt-caching) · [Reasoning models | OpenAI API](https://platform.openai.com/docs/guides/reasoning) · [Gemini Developer API pricing | Google AI for Developers](https://ai.google.dev/gemini-api/docs/pricing) · [Messages examples - Anthropic](https://docs.anthropic.com/en/api/messages-examples) · [Batch API | OpenAI API](https://platform.openai.com/docs/guides/batch) · [Cost accounting · mcpd](https://mcpd.sh/docs/cost).
