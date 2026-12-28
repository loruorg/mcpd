---
description: "Compare LLM runs on your own traffic: send one task through two versions and read quality, cost, latency and step count together. How to set it up."
faq:
  - answer: "Send the same input from your own traffic through both versions, export both runs over OpenTelemetry, and read quality scores, cost per step, latency and step count together."
    question: "How do I set up an LLM run comparison?"
  - answer: "No. They don't cover your prompts, tools or retrieval. Use them for a shortlist, then confirm the pick on your own runs."
    question: "Are benchmark scores enough to choose a model?"
  - answer: "No, it means unknown. The model has no rate in the price book. Leave that run out of cost totals until you add one."
    question: "Does a blank cost mean the run was free?"
  - answer: "Neither. mcpd is a daemon, not a proxy, so nothing in your request path changes."
    question: "Do I need to change my framework or add a gateway?"
  - answer: "A score is a machine's evaluation and feedback is a person's. mcpd never averages one into the other, so a disagreement between them stays visible."
    question: "Why do scores and feedback stay separate?"
image: /blog/llm-run-comparison/featured-93ff10e44cda.webp
image_alt: Four stylized obelisks with different colored accents stand in a large, modern data center.
publishDate: "2026-11-07"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/llm-run-comparison#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q115305900\",\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q21708200\",\"@type\":\"Organization\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]}],\"datePublished\":\"2026-11-07\",\"description\":\"Compare LLM runs on your own traffic: send one task through two versions and read quality, cost, latency and step count together. How to set it up.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Send the same input from your own traffic through both versions, export both runs over OpenTelemetry, and read quality scores, cost per step, latency and step count together.\"},\"name\":\"How do I set up an LLM run comparison?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. They don't cover your prompts, tools or retrieval. Use them for a shortlist, then confirm the pick on your own runs.\"},\"name\":\"Are benchmark scores enough to choose a model?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No, it means unknown. The model has no rate in the price book. Leave that run out of cost totals until you add one.\"},\"name\":\"Does a blank cost mean the run was free?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Neither. mcpd is a daemon, not a proxy, so nothing in your request path changes.\"},\"name\":\"Do I need to change my framework or add a gateway?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"A score is a machine's evaluation and feedback is a person's. mcpd never averages one into the other, so a disagreement between them stays visible.\"},\"name\":\"Why do scores and feedback stay separate?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q125619872\",\"@type\":\"Thing\",\"description\":\"maximum number of tokens that a large language model can process at one time\",\"name\":\"Context window\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Context_window\",\"https://www.wikidata.org/wiki/Q125619872\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q6654550\",\"@type\":\"Thing\",\"name\":\"LiveBench\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LiveBench\",\"https://www.wikidata.org/wiki/Q6654550\",\"https://www.google.com/search?kgmid=/m/027q44x\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]}],\"name\":\"LLM run comparison: Cost, latency and quality\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/Sg3koNPdRHwH9p67ZQsIbDNeD1XXyYUW.webp\"},\"url\":\"https://mcpd.sh/blog/llm-run-comparison\"},{\"@id\":\"https://mcpd.sh/blog/llm-run-comparison#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q115305900\"},{\"@id\":\"https://www.wikidata.org/wiki/Q21708200\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"loruorg/mcpd on GitHub\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"AI Model Comparison - llm-stats.com\",\"url\":\"https://llm-stats.com/models/compare\"},{\"@type\":\"CreativeWork\",\"name\":\"Evaluation · mcpd\",\"url\":\"https://mcpd.sh/docs/evaluation\"},{\"@type\":\"CreativeWork\",\"name\":\"LLM Benchmarks — Open-Model Leaderboards \\u0026 Scores | llmrun\",\"url\":\"https://llmrun.dev/benchmark\"},{\"@type\":\"CreativeWork\",\"name\":\"Reasoning models guide, OpenAI\",\"url\":\"https://platform.openai.com/docs/guides/reasoning\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd cost documentation\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"Artificial Analysis Models Leaderboard\",\"url\":\"https://artificialanalysis.ai/leaderboards/models\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"Alerting · mcpd\",\"url\":\"https://mcpd.sh/docs/alerting\"},{\"@type\":\"CreativeWork\",\"name\":\"Finding a run · mcpd\",\"url\":\"https://mcpd.sh/docs/searching\"}],\"dateModified\":\"2026-11-07\",\"datePublished\":\"2026-11-07\",\"description\":\"Compare LLM runs on your own traffic: send one task through two versions and read quality, cost, latency and step count together. How to set it up.\",\"headline\":\"LLM run comparison: Cost, latency and quality\",\"image\":\"https://api.birchseek.com/m/Sg3koNPdRHwH9p67ZQsIbDNeD1XXyYUW.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/llm-run-comparison#webpage\"},\"keywords\":[\"llm run comparison\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/llm-run-comparison#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q125619872\"},{\"@id\":\"https://www.wikidata.org/wiki/Q6654550\"},{\"@id\":\"https://www.wikidata.org/wiki/Q364\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1348},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology company, a subsidiary of Alphabet Inc.\",\"name\":\"Google\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Google\",\"https://www.wikidata.org/wiki/Q95\",\"https://www.google.com/search?kgmid=/m/045c7b\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"French AI company\",\"name\":\"Mistral AI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Mistral_AI\",\"https://www.wikidata.org/wiki/Q119718658\",\"https://www.google.com/search?kgmid=/g/11kqf7g_rz\"]},{\"@type\":\"Thing\",\"description\":\"defined sequence of activities of an organizational entity, enabled by the systematic organization of resources into processes that transform materials, provide services, or process information\",\"name\":\"Workflow\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Workflow\",\"https://www.wikidata.org/wiki/Q627335\",\"https://www.google.com/search?kgmid=/m/0k5rb\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"Chinese artificial intelligence company\",\"name\":\"DeepSeek\",\"sameAs\":[\"https://en.wikipedia.org/wiki/DeepSeek\",\"https://www.wikidata.org/wiki/Q131577453\",\"https://www.google.com/search?kgmid=/g/11wvrb0s91\"]},{\"@type\":\"Thing\",\"description\":\"collection of data, publication type\",\"name\":\"Data set\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Data_set\",\"https://www.wikidata.org/wiki/Q1172284\",\"https://www.google.com/search?kgmid=/m/02cck\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"maximum number of tokens that a large language model can process at one time\",\"name\":\"Context window\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Context_window\",\"https://www.wikidata.org/wiki/Q125619872\"]},{\"@type\":\"Thing\",\"description\":\"benchmark in natural language understanding\",\"name\":\"General Language Understanding Evaluation benchmark\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q64711428\"]},{\"@type\":\"Thing\",\"description\":\"chatbot developed by SpaceXAI\",\"name\":\"Grok\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Grok_(chatbot)\",\"https://www.wikidata.org/wiki/Q123361035\",\"https://www.google.com/search?kgmid=/g/11l6lp1dv3\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - llm run comparison
  - llm observability
  - opentelemetry
  - cost per run
  - agent evaluation
  - benchmarks
title: "LLM run comparison: Cost, latency and quality"
---

An LLM run comparison sends the same task through two models, prompts or agent versions and reads quality, cost, latency and step count together. Do it on your own traffic, because a public leaderboard doesn't use your prompts, tools or retrieval. If both versions emit OpenTelemetry, a tool like [mcpd](https://github.com/loruorg/mcpd) can show the runs side by side without touching your request path.

The usual reason is a swap that went wrong. You moved to a cheaper or newer model because it looked strong on a leaderboard, and now the agent is slower, the bill went up, or the answers are wrong.

## What do you compare?

Whole runs of the same task. A run is a trace, and each model call, tool call or retrieval in it is a step you can open.

![Illustration for What does an LLM run comparison actually compare?](/blog/llm-run-comparison/image-1-a2924e2fae30.webp)

The two versions can be two models behind the same prompt and tools, two prompt versions (mcpd [links each step to the prompt version](https://mcpd.sh/docs/prompts) that wrote it), or two versions of the agent's code, tools or retrieval.

Take 40 production runs as a dataset and replay them through your current version and a candidate. You get 40 pairs, and each pair starts from the same input. Read all four measures, because a model that answers better but takes more steps buys its quality with cost and time.

## Why isn't a public benchmark enough?

GPQA, LiveBench and ARC-AGI each score every model against a fixed set of questions. Your agent sends its own system prompt, calls tools with your schemas and reads documents from your index. A model that answers a benchmark question in one call may take six steps on your task because it retries a tool.

Public tables are useful for a shortlist. [llm-stats](https://llm-stats.com/models/compare) lets you "compare leading AI models side by side across benchmarks, price, context window, speed, latency, modality, and license." Be more careful with composites: [llmrun](https://llmrun.dev/benchmark) calls its own "One open-ended quality index for open and proprietary LLMs, fitted across every public leaderboard we track", and a single figure no longer tells you which questions produced it. When you quote a benchmark, name its edition and date.

## How do you get cost per run from price per token?

Price each step from its own token counts and add them up. If a model charges $1 per million input tokens and $4 per million output tokens, a step that sends 20,000 tokens and gets 500 back costs $0.022. Five such steps cost $0.11, and more once each step re-sends a longer conversation.

Long answers cost more than the input rate suggests. So does reasoning: [OpenAI says](https://platform.openai.com/docs/guides/reasoning) reasoning tokens are "billed as output tokens".

mcpd does this at ingest from a [price book](https://mcpd.sh/docs/cost) that handles cached tokens, long-prompt tiers and service tiers. If you edit the book later, recorded runs keep their cost, so last week's comparison still shows last week's numbers.

## How is each measure defined?

Agree on this first, because the same word means different things on different pages. [Artificial Analysis](https://artificialanalysis.ai/leaderboards/models), for example, uses "latency as time to first answer token".

| Measure | Definition | Input |
|---|---|---|
| Time to first token | From the start of a model-call span to the first output token. A step with no first-token timestamp, such as a non-streamed call, has no first-token time. | First-token timestamp on the same clock as the span |
| Latency per step | The span's end time minus its start time | Both timestamps read from one clock |
| Latency per run | The root span's end time minus its start time, including waits between steps and tool calls as well as model time | Root span timestamps |
| Input tokens | The count the provider reports for the prompt | `gen_ai.usage.input_tokens` span attribute |
| Output tokens | The count the provider reports for the completion | `gen_ai.usage.output_tokens` span attribute |
| Cost per step | Input and output tokens multiplied by the model's rates in the price book | The two token attributes and the model name on the span |
| Cost per run | The sum of cost per step across the run | Cost per step |

A model with a fast first token can still lose on run latency if it takes more steps.

## What if a price or latency is missing?

Treat it as unknown, keep it out of means and totals, and compare only the runs where both versions have the value. llm-stats does the same: "Missing live measurements are left blank rather than estimated."

If your price book has a rate for model A but not for model B, and B's missing price is read as 0, B wins on cost every time. mcpd [leaves it blank](https://mcpd.sh/docs/cost). A step with no end time has no duration either, so it can't pass as the fastest.

Say how many runs you excluded. Then fill the gap: add the model to your price book, or find out why the span never closed.

## How do you set it up in mcpd?

1. Get a project key at [mcpd.sh/app](https://mcpd.sh/app), or run the daemon yourself from `ghcr.io/loruorg/mcpd`.

2. Point your exporter at it, with the key in the header format on the [OpenTelemetry docs page](https://mcpd.sh/docs/opentelemetry). mcpd reads `gen_ai.*` and OpenInference `llm.*`.

   ```shell
   export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
   export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
   ```

3. Send the same input to version A and to version B. With different inputs, you can't attribute a difference to the version.

4. Open both runs ([runs guide](https://mcpd.sh/docs/runs)) and read the waterfall, the conversation with its tool calls, the prompt and completion at each step, and the cost of each step.

5. Find the step where they diverge.

6. Repeat over a dataset from production traffic, and run it as an experiment. The [testing docs](https://mcpd.sh/docs/testing) describe both.

If the runs show no tokens or cost, check that your instrumentation puts token counts on the model-call spans.

## Why can a cheaper model cost more per run?

Because it takes more steps, and each step sends the whole conversation again. Say model A answers a refund question in 3 steps. Model B, at half the rate per token, calls the same lookup tool with the same arguments 9 times before answering. Its input grows to more than twice A's, so its run costs more.

The [`no_tool_loop` scorer](https://mcpd.sh/docs/evaluation) flags that repeat, and [search](https://mcpd.sh/docs/searching) finds the affected runs by the phrase the model repeats before each retry. A looping run can still end with an answer a reviewer approves. Keep the score and the feedback apart and you see both. A [monitor](https://mcpd.sh/docs/alerting) on `cost` or on the `score_mean` of `no_tool_loop` tells you when it starts happening across the fleet.

## Frequently asked questions

### How do I set up an LLM run comparison?

Send the same input from your own traffic through both versions, export both runs over OpenTelemetry, and read quality scores, cost per step, latency and step count together.

### Are benchmark scores enough to choose a model?

No. They don't cover your prompts, tools or retrieval. Use them for a shortlist, then confirm the pick on your own runs.

### Does a blank cost mean the run was free?

No, it means unknown. The model has no rate in the [price book](https://mcpd.sh/docs/cost). Leave that run out of cost totals until you add one.

### Do I need to change my framework or add a gateway?

Neither. [mcpd](https://github.com/loruorg/mcpd) is a daemon, not a proxy, so nothing in your request path changes.

### Why do scores and feedback stay separate?

A score is a machine's evaluation and feedback is a person's. [mcpd never averages one into the other](https://mcpd.sh/docs/evaluation), so a disagreement between them stays visible.

## Start with one pair

Send one task through both versions and find the step where they diverge. The [quickstart](https://mcpd.sh/docs/quickstart) gets the first trace in. After that, build the dataset.

## Sources

[loruorg/mcpd on GitHub](https://github.com/loruorg/mcpd) · [AI Model Comparison - llm-stats.com](https://llm-stats.com/models/compare) · [LLM Benchmarks - Open-Model Leaderboards & Scores | llmrun](https://llmrun.dev/benchmark) · [Evaluation · mcpd](https://mcpd.sh/docs/evaluation) · [Reasoning models guide, OpenAI](https://platform.openai.com/docs/guides/reasoning) · [mcpd cost documentation](https://mcpd.sh/docs/cost) · [Artificial Analysis Models Leaderboard](https://artificialanalysis.ai/leaderboards/models) · [OpenTelemetry · mcpd](https://mcpd.sh/docs/opentelemetry).
