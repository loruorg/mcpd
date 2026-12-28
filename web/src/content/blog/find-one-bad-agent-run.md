---
description: "Find one bad agent run with no trace id: filter by errors, cost, latency or step count, or search the text, then read the first step that diverged."
faq:
  - answer: "No. Tail sampling suits this job, because the runs you want are the unusual ones."
    question: "Do I need to keep every run to find the bad one?"
  - answer: "No. Deterministic scorers such as no_tool_loop, cost_budget and latency_budget read the recorded run. Only a judge model you configure yourself makes calls."
    question: "Does ranking runs with deterministic scorers cost model calls?"
  - answer: "No. If it's unreachable, the agent carries on."
    question: "Does mcpd sit in the request path of my agent?"
  - answer: "Yes, either one. The mcpd OpenTelemetry docs describe ingestion of OTLP, Zipkin and Jaeger."
    question: "Can I send Jaeger or Zipkin traces instead of OTLP?"
  - answer: "It can do the first pass. mcpd mcp speaks the Model Context Protocol over stdio with three tools, find_runs, get_run and run_stats, under the same key scopes, so give it a read key. You still review the candidates and decide the cause. The integrating guide covers the options."
    question: "Can a coding agent help me find the run?"
image: /blog/find-one-bad-agent-run/featured-929516d98abe.webp
image_alt: Illustration for How to find one bad agent run without a trace id
publishDate: "2026-12-13"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/find-one-bad-agent-run#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q165194\",\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]}],\"datePublished\":\"2026-12-13\",\"description\":\"Find one bad agent run with no trace id: filter by errors, cost, latency or step count, or search the text, then read the first step that diverged.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. Tail sampling suits this job, because the runs you want are the unusual ones.\"},\"name\":\"Do I need to keep every run to find the bad one?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. Deterministic scorers such as no_tool_loop, cost_budget and latency_budget read the recorded run. Only a judge model you configure yourself makes calls.\"},\"name\":\"Does ranking runs with deterministic scorers cost model calls?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. If it's unreachable, the agent carries on.\"},\"name\":\"Does mcpd sit in the request path of my agent?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes, either one. The mcpd OpenTelemetry docs describe ingestion of OTLP, Zipkin and Jaeger.\"},\"name\":\"Can I send Jaeger or Zipkin traces instead of OTLP?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"It can do the first pass. mcpd mcp speaks the Model Context Protocol over stdio with three tools, find_runs, get_run and run_stats, under the same key scopes, so give it a read key. You still review the candidates and decide the cause. The integrating guide covers the options.\"},\"name\":\"Can a coding agent help me find the run?\"}],\"name\":\"How to find one bad agent run without a trace id\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/I-clW1LChGGuEmGcsm0IHM58wW2Zz0Cw.webp\"},\"url\":\"https://mcpd.sh/blog/find-one-bad-agent-run\"},{\"@id\":\"https://mcpd.sh/blog/find-one-bad-agent-run#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q165194\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"How to find the root cause of a failed long-horizon AI agent run in 2026\",\"url\":\"https://bonfiresystems.com/blog/agent-failure-root-cause-analysis\"},{\"@type\":\"CreativeWork\",\"name\":\"The chat completion object | OpenAI API Reference\",\"url\":\"https://platform.openai.com/docs/api-reference/chat/object\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"Prompts · mcpd\",\"url\":\"https://mcpd.sh/docs/prompts\"},{\"@type\":\"CreativeWork\",\"name\":\"Sampling · mcpd\",\"url\":\"https://mcpd.sh/docs/sampling\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh/\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry Tracing API\",\"url\":\"https://opentelemetry.io/docs/specs/otel/trace/api/\"},{\"@type\":\"CreativeWork\",\"name\":\"Finding a run · mcpd\",\"url\":\"https://mcpd.sh/docs/searching\"},{\"@type\":\"CreativeWork\",\"name\":\"Alerting · mcpd\",\"url\":\"https://mcpd.sh/docs/alerting\"},{\"@type\":\"CreativeWork\",\"name\":\"Regression testing · mcpd\",\"url\":\"https://mcpd.sh/docs/testing\"},{\"@type\":\"CreativeWork\",\"name\":\"Transports - Model Context Protocol\",\"url\":\"https://mcpd.sh/docs/integrating\"}],\"dateModified\":\"2026-12-13\",\"datePublished\":\"2026-12-13\",\"description\":\"Find one bad agent run with no trace id: filter by errors, cost, latency or step count, or search the text, then read the first step that diverged.\",\"headline\":\"How to find one bad agent run without a trace id\",\"image\":\"https://api.birchseek.com/m/I-clW1LChGGuEmGcsm0IHM58wW2Zz0Cw.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/find-one-bad-agent-run#webpage\"},\"keywords\":[\"how to find one bad agent run\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/find-one-bad-agent-run#webpage\"},\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1183},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - agent debugging
  - observability
  - opentelemetry
  - tracing
  - llm evaluation
  - regression testing
title: "How to find one bad agent run without a trace id"
---

To find one bad agent run without a trace id, filter on signals every run already carries (errors, cost, latency, step count) or search the text of the prompt or completion. Then read the run from the first step that diverged.

This is for the day a user reports a wrong answer, or the provider bill jumps overnight, and you hold thousands of runs with no id to match against.

## What must a trace carry?

The exact model id, the prompt version, tool arguments, raw tool results, tokens and cost. Search can't find what wasn't recorded.

![Illustration for What must a trace carry, and how do you send it?](/blog/find-one-bad-agent-run/image-1-57b392ced723.webp)

1. Point an OpenTelemetry exporter at mcpd. Create a project key at [mcpd.sh/app](https://mcpd.sh/app), then set two variables. The [OpenTelemetry page](https://mcpd.sh/docs/opentelemetry) names the header that carries the key.

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

2. Check one model-call span. It should carry `gen_ai.operation.name`, `gen_ai.request.model`, `gen_ai.response.model` and the `gen_ai.usage.*` token counts, or the OpenInference `llm.*` equivalents.

 If you request a model by alias, `gen_ai.request.model` holds the alias. `gen_ai.response.model` holds the `model` field of the response, which [OpenAI's API reference](https://platform.openai.com/docs/api-reference/chat/object) describes as "The model used for the chat completion." Record both.

3. Add the prompt version, tool arguments and raw tool results. mcpd can [link each step](https://mcpd.sh/docs/prompts) to the prompt version that wrote it, and prices each step once at ingest.

Run the agent once and open the run, so you know what a healthy one looks like before you need to find a bad one.

## How do you find the run?

1. Filter by hard signals: runs with errors, and runs above your own cost or latency budget. A tool that returns nothing but finishes with status ok passes the error filter, so don't stop here if the list is empty.

2. Sort by cost, duration or step count, highest first. [An unknown model has no cost](https://mcpd.sh/docs/cost), so a run with a blank cost isn't a cheap one.

3. Filter to runs that failed a deterministic scorer such as `no_tool_loop` or `answered`. These never call a model, so scoring thousands of runs adds nothing to the bill.

4. If all you have is words, search them. Take a phrase from the wrong answer. mcpd's [search finds a run by what the model said](https://mcpd.sh/), and the [searching docs](https://mcpd.sh/docs/searching) list the filters you can combine with it.

An empty search can mean the data was never stored. [Redaction runs before the write](https://mcpd.sh/docs/privacy), so a phrase that was dropped or masked can't match. Search the words around it. [Sampling](https://mcpd.sh/docs/sampling) can also remove the run. A tail rule decides after the run finishes and keeps the failed, slow and expensive ones.

## How do you read it to find the step that broke?

Open the run in the [waterfall and conversation view](https://mcpd.sh/docs/runs).

1. Find the first step that diverged. Read from the top. [Bonfire's root-cause write-up](https://bonfiresystems.com/blog/agent-failure-root-cause-analysis) tells you to find "the earliest failure that matters". An early error may be a retry that recovered, so check that your candidate explains the last output. If the final answer would still be wrong with that step removed, the break sits later in the run.

2. Look at the tool call there. Write down what was asked (the arguments), what returned (the raw result) and what the model concluded from it. Don't stop at span status: a call can end `ok` with an empty result that the model then states as fact.

3. Compare with a good run of the same task. Note the differences in tool arguments, prompt version, response model id and step count.

If a span took a correct input and produced a wrong output, look at the tool. If the output was right and the model read it wrongly, look at the prompt or the model.

When you write it up, name the span, the payload and the conclusion the model drew, not a person.

## What does a bad run look like in a real payload?

Often every span finishes normally, and the wrong answer comes from how the model read an empty result. You can reproduce it with a stub `search_orders` tool whose filter bug drops every row.

The tool span's input:

```json
{
  "gen_ai.operation.name": "execute_tool",
  "gen_ai.tool.name": "search_orders",
  "gen_ai.tool.call.arguments": {"customer_id": "c_1042", "status": "delivered"}
}
```

Its output, with status Unset:

```json
{"gen_ai.tool.call.result": {"results": []}}
```

The model span that followed wrote this sentence:

```json
{
  "gen_ai.operation.name": "chat",
  "gen_ai.output.messages": "I found no orders for this account, so the refund is not eligible."
}
```

An errors-only filter skips this run. [The OpenTelemetry trace API](https://opentelemetry.io/docs/specs/otel/trace/api/) keeps Error for an operation that contains an error, and an empty list isn't one. But a complaint quoting "not eligible" lands on this model span, because [the answer text is searchable](https://mcpd.sh).

In a second variant, the agent won't accept the empty result and repeats the identical `search_orders` call. `no_tool_loop` flags that run, and cost per run climbs. Because cost is priced per step, the spike points to the repeating step.

## How do you stop it coming back?

1. Save the run as a dataset item and run the next version against it. The [testing docs](https://mcpd.sh/docs/testing) cover this, and experiments that compare two versions with sample sizes and deltas.

2. Add a scorer for the pattern: `no_tool_loop` for a repeated call, `answered` for an empty reply.

3. Add a monitor on the matching signal, with a threshold from your own baseline. A looping agent moves `cost`, and a failing scorer moves `score_mean`. [Monitors](https://mcpd.sh/docs/alerting) are set in the config file of a daemon you run. Each is evaluated every 60 s, fires once, calls your webhook, and stays open until a real reading comes back in range.

## Frequently asked questions

### Do I need to keep every run to find the bad one?

No. [Tail sampling](https://mcpd.sh/docs/sampling) suits this job, because the runs you want are the unusual ones.

### Does ranking runs with deterministic scorers cost model calls?

No. [Deterministic scorers](https://mcpd.sh/docs/evaluation) such as `no_tool_loop`, `cost_budget` and `latency_budget` read the recorded run. Only a judge model you configure yourself makes calls.

### Does mcpd sit in the request path of my agent?

No. If it's unreachable, the agent carries on.

### Can I send Jaeger or Zipkin traces instead of OTLP?

Yes, either one. The [mcpd OpenTelemetry docs](https://mcpd.sh/docs/opentelemetry) describe ingestion of OTLP, Zipkin and Jaeger.

### Can a coding agent help me find the run?

It can do the first pass. `mcpd mcp` speaks the Model Context Protocol over stdio with three tools, `find_runs`, `get_run` and `run_stats`, under the same key scopes, so give it a read key. You still review the candidates and decide the cause. The [integrating guide](https://mcpd.sh/docs/integrating) covers the options.

## Try it on your worst run

Send your agent's traces to mcpd, sort by cost, then by step count, and read the top run from its first step. A looping run tends to stand out there. The [quickstart](https://mcpd.sh/docs/quickstart) covers both the hosted version and a daemon of your own:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

## Sources

[How to find the root cause of a failed long-horizon AI…](https://bonfiresystems.com/blog/agent-failure-root-cause-analysis) · [OpenTelemetry · mcpd](https://mcpd.sh/docs/opentelemetry) · [The chat completion object | OpenAI API Reference](https://platform.openai.com/docs/api-reference/chat/object) · [Prompts · mcpd](https://mcpd.sh/docs/prompts) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [mcpd · The unopinionated agent observatory.](https://mcpd.sh/) · [Sampling · mcpd](https://mcpd.sh/docs/sampling) · [Alerting · mcpd](https://mcpd.sh/docs/alerting).
