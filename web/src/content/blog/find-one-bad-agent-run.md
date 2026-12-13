---
description: "Learn how to find one bad agent run with no trace id: filter by errors, cost, latency or step count, or search the text, then read the first diverged step."
faq:
  - answer: "You don't need to keep every run to find the bad one. The mcpd sampling docs list five modes: always, never, ratio, deterministic and tail. Tail sampling suits this job, because the runs you are looking for are the unusual ones."
    question: Do I need to keep every run to find the bad one?
  - answer: Deterministic scorers cost no model calls. Built-in ones such as no_tool_loop, cost_budget and latency_budget read the recorded run, so ranking thousands of runs adds nothing to your provider bill. Only a judge model you configure yourself makes calls.
    question: Does ranking runs with deterministic scorers cost model calls?
  - answer: "mcpd does not sit in the request path of your agent. It is not a gateway or a proxy, so nothing travels through it to reach a model and your agent's calls reach the model without it. If mcpd is unreachable, the agent doesn't notice."
    question: Does mcpd sit in the request path of my agent?
  - answer: You can send either Jaeger or Zipkin traces to mcpd instead of OTLP. The mcpd OpenTelemetry docs describe ingestion of OTLP, Zipkin and Jaeger, so an existing exporter can keep its format. Converting your current Jaeger or Zipkin output to OTLP before sending it is therefore unnecessary.
    question: Can I send Jaeger or Zipkin traces instead of OTLP?
  - answer: "A coding agent can do the first pass. mcpd mcp speaks the Model Context Protocol over stdio with three tools, find_runs, get_run and run_stats, under the same key scopes, so give it a read key. It narrows candidates for you to review and doesn't decide the cause; the integrating guide covers the options."
    question: Can a coding agent help me find the run?
image: /blog/find-one-bad-agent-run/featured-929516d98abe.webp
image_alt: Illustration for How to find one bad agent run without a trace id
publishDate: "2026-12-13"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/find-one-bad-agent-run#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q165194\",\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]}],\"datePublished\":\"2026-12-13\",\"description\":\"Learn how to find one bad agent run with no trace id: filter by errors, cost, latency or step count, or search the text, then read the first diverged step.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You don't need to keep every run to find the bad one. The mcpd sampling docs list five modes: always, never, ratio, deterministic and tail. Tail sampling suits this job, because the runs you are looking for are the unusual ones.\"},\"name\":\"Do I need to keep every run to find the bad one?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Deterministic scorers cost no model calls. Built-in ones such as no_tool_loop, cost_budget and latency_budget read the recorded run, so ranking thousands of runs adds nothing to your provider bill. Only a judge model you configure yourself makes calls.\"},\"name\":\"Does ranking runs with deterministic scorers cost model calls?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"mcpd does not sit in the request path of your agent. It is not a gateway or a proxy, so nothing travels through it to reach a model and your agent's calls reach the model without it. If mcpd is unreachable, the agent doesn't notice.\"},\"name\":\"Does mcpd sit in the request path of my agent?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can send either Jaeger or Zipkin traces to mcpd instead of OTLP. The mcpd OpenTelemetry docs describe ingestion of OTLP, Zipkin and Jaeger, so an existing exporter can keep its format. Converting your current Jaeger or Zipkin output to OTLP before sending it is therefore unnecessary.\"},\"name\":\"Can I send Jaeger or Zipkin traces instead of OTLP?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"A coding agent can do the first pass. mcpd mcp speaks the Model Context Protocol over stdio with three tools, find_runs, get_run and run_stats, under the same key scopes, so give it a read key. It narrows candidates for you to review and doesn't decide the cause; the integrating guide covers the options.\"},\"name\":\"Can a coding agent help me find the run?\"}],\"name\":\"How to find one bad agent run without a trace id\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/I-clW1LChGGuEmGcsm0IHM58wW2Zz0Cw.webp\"},\"url\":\"https://mcpd.sh/blog/find-one-bad-agent-run\"},{\"@id\":\"https://mcpd.sh/blog/find-one-bad-agent-run#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q165194\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"How to find the root cause of a failed long-horizon AI agent run in 2026\",\"url\":\"https://bonfiresystems.com/blog/agent-failure-root-cause-analysis\"},{\"@type\":\"CreativeWork\",\"name\":\"The chat completion object | OpenAI API Reference\",\"url\":\"https://platform.openai.com/docs/api-reference/chat/object\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"Prompts · mcpd\",\"url\":\"https://mcpd.sh/docs/prompts\"},{\"@type\":\"CreativeWork\",\"name\":\"Sampling · mcpd\",\"url\":\"https://mcpd.sh/docs/sampling\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh/\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry Tracing API\",\"url\":\"https://opentelemetry.io/docs/specs/otel/trace/api/\"},{\"@type\":\"CreativeWork\",\"name\":\"Finding a run · mcpd\",\"url\":\"https://mcpd.sh/docs/searching\"},{\"@type\":\"CreativeWork\",\"name\":\"Alerting · mcpd\",\"url\":\"https://mcpd.sh/docs/alerting\"},{\"@type\":\"CreativeWork\",\"name\":\"Regression testing · mcpd\",\"url\":\"https://mcpd.sh/docs/testing\"},{\"@type\":\"CreativeWork\",\"name\":\"Transports - Model Context Protocol\",\"url\":\"https://mcpd.sh/docs/integrating\"}],\"dateModified\":\"2026-12-13\",\"datePublished\":\"2026-12-13\",\"description\":\"Learn how to find one bad agent run with no trace id: filter by errors, cost, latency or step count, or search the text, then read the first diverged step.\",\"headline\":\"How to find one bad agent run without a trace id\",\"image\":\"https://api.birchseek.com/m/I-clW1LChGGuEmGcsm0IHM58wW2Zz0Cw.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/find-one-bad-agent-run#webpage\"},\"keywords\":[\"how to find one bad agent run\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/find-one-bad-agent-run#webpage\"},\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1994},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - agent debugging
  - observability
  - opentelemetry
  - tracing
  - llm evaluation
  - regression testing
title: How to find one bad agent run without a trace id
---

Learning how to find one bad agent run comes down to two moves: filter on signals each run already carries (errors, cost, latency, step count) or search the text of the prompt or completion, then read from the first step that diverged.

A user reports a wrong answer, or the provider bill jumps overnight. You hold thousands of runs and no trace id or user id to match against.

This way of learning how to find one bad agent run suits solo operators and small teams who read code first. You'll go from a vague complaint to a single run, read it in a fixed order, and keep it as a regression case. It doesn't need a new tool on day one, just traces that carry enough detail to search.

> **Key Takeaways**
> - A tool call can end with span status ok and still return nothing useful, so an error filter alone skips that run.
> - [The earliest error in time](https://bonfiresystems.com/blog/agent-failure-root-cause-analysis) may not be the one that caused the final failure. Read for the first step that changed the outcome.
> - Save each bad run as a dataset item, then add a scorer and a monitor, so the next version is checked against it.

## What must a trace carry, and how do you send it?

A trace has to carry the exact model id, the prompt version, tool arguments, raw tool results, tokens and cost, because search can't find what wasn't recorded. Three steps get it there.

![Illustration for What must a trace carry, and how do you send it?](/blog/find-one-bad-agent-run/image-1-57b392ced723.webp)

1. Point an OpenTelemetry exporter at mcpd. Create a project key in the hosted version at [mcpd.sh/app](https://mcpd.sh/app), then set two variables.

 No mcpd package is installed. Pass the key as the app shows it; the [mcpd OpenTelemetry page](https://mcpd.sh/docs/opentelemetry) names the header that carries it.

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

2. Check one model-call span. It should carry `gen_ai.operation.name`, `gen_ai.request.model`, `gen_ai.response.model` and the `gen_ai.usage.*` token counts.

 mcpd also reads the OpenInference `llm.*` attributes, so existing instrumentation works unchanged.

 Record the response model, not the alias. If you request an alias, `gen_ai.request.model` holds the alias. `gen_ai.response.model` holds the `model` field of the response, which [OpenAI's API reference](https://platform.openai.com/docs/api-reference/chat/object) describes as "The model used for the chat completion."

3. Add the rest: the prompt version, tool arguments, raw tool results, tokens and cost. [mcpd links each step](https://mcpd.sh/docs/prompts) to the prompt version that wrote it. It also prices each step once at ingest, so a cost spike points to a single step.

Run the agent once. The run appears in the interface with its steps, and each model-call step shows the model id that answered. Open that run now, so you know what a healthy one looks like before you need to find a bad one.

## How do you find one bad agent run when you have no trace id?

To find one bad agent run without a trace id, filter on signals every run already carries, rank the results so the outlier rises, and fall back to searching what the model said.

1. Filter by hard signals. Keep runs with errors, runs above your own cost or latency budget, and runs whose step count diverges from the usual. Thousands of runs become a short list. A tool that returns nothing but finishes with status ok passes the error filter, so don't stop here if the list is empty.

2. Sort by those signals. Order the list by cost per run, duration or step count, highest first, and the outlier ranks itself at the top. [An unknown model has no cost, not a cost of zero](https://mcpd.sh/docs/cost), so a run with a blank cost isn't a cheap one.

3. Add the deterministic scorer marks. They never call a model, so scoring thousands of runs costs no model calls and gives the same result twice. Filter to runs that failed `no_tool_loop` or `answered`.

4. Search the words when the complaint is only words. Take a phrase the user quoted, or a phrase from the wrong answer, and search the prompt and completion text. mcpd's home page says its [search finds a run by what the model said](https://mcpd.sh/), which closes the gap when no identifier exists.

 The [searching docs](https://mcpd.sh/docs/searching) give the exact filter syntax. Expect a handful of runs, with the matching one near the top.

An empty search can mean the data was never stored. [Redaction runs before the write](https://mcpd.sh/docs/privacy), so a phrase that was dropped or masked can't match. Search a phrase the redaction left alone, such as the question around it.

Sampling can also remove the run. The [sampling modes](https://mcpd.sh/docs/sampling) are always, never, ratio, deterministic and tail. Tail sampling decides after the run finishes, so it keeps the bad ones.

Try these four steps on your own runs by [starting free at mcpd.sh/app](https://mcpd.sh/app).

## How do you read one bad agent run to find the step that broke it?

Once you know how to find one bad agent run, reading it takes three passes: find the first step that diverged, inspect the tool boundary there, then compare that step with a good run of the same task.

Open the run in the waterfall and conversation view described in the [mcpd runs docs](https://mcpd.sh/docs/runs). Every step sits on one clock beside the full conversation with its tool calls.

1. Find the first step that diverged. Read the run from the top, not from the final answer. [Bonfire's root-cause write-up](https://bonfiresystems.com/blog/agent-failure-root-cause-analysis) tells you to find "the earliest failure that matters" instead of picking the first bad-looking step.

 An early error may be a retry that recovered, so check that your candidate explains the last output. If the final answer would still be wrong with that step removed, the real break sits later in the run.

2. Inspect the tool boundary. For the candidate span, write down what was asked (the arguments), what returned (the raw result) and what the model concluded from it. Don't stop at span status: a call can end `ok` with an empty result that the model then states as fact.

3. Compare against a good run. Open a successful run of the same task and note the differences in tool arguments, prompt version, response model id and step count. Each step carries its prompt version and response model id, so the comparison is exact.

The break takes one of two shapes. If one span took a correct input and produced a wrong output, look at the tool. If the output was right and the model read it wrongly, look at the prompt or the model. Either way, you now know which part of the code to open first.

Write the finished record without blame. Name the span, the payload and the conclusion the model drew, not a person. A record like that is easy to reuse the next time someone asks how to find one bad agent run in the same part of the system.

## What does a bad run look like in a real payload?

A bad run in a real payload is one where every span finishes normally and the wrong answer comes from how the model read an empty result. You can reproduce it with a stub `search_orders` tool whose filter bug drops every row.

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

The tool finished normally, so its span status is not Error. [The OpenTelemetry trace API](https://opentelemetry.io/docs/specs/otel/trace/api/) describes Ok as an operation "validated by an application developer or Operator to have completed successfully", leaves Unset as the default, and keeps Error for an operation that contains an error.

An empty list is not an error by that definition, so an errors-only filter skips this run.

Two signals flag it. The answer text is [searchable in mcpd](https://mcpd.sh), so a complaint quoting "not eligible" lands on this model span. Scorer marks and step count also diverge from good runs of the same task, which show a non-empty `results` before the answer.

In a second variant, the stub keeps returning an error-free result the model won't accept, and the agent repeats the identical `search_orders` call. The `no_tool_loop` scorer flags that run, and cost per run climbs.

Because cost is priced per step at ingest, the spike points to the repeating step rather than the whole run. The [searching docs](https://mcpd.sh/docs/searching) cover filtering by scorer marks.

## How do you stop the same bad run coming back?

Once you know how to find one bad agent run, you stop it coming back by turning it into a regression case, a scorer and a monitor, in that order.

1. Save the run as a dataset item. Open the run you found and add it to a dataset. The [mcpd testing docs](https://mcpd.sh/docs/testing) describe failed production runs becoming test cases, and experiments then compare two versions with sample sizes and deltas. Replay the item against the next version and check it no longer takes the failing step.

2. Add a deterministic scorer for the pattern. Pick the built-in that matches what you saw: `no_tool_loop` for a repeated call, `answered` for an empty reply.

3. Add a monitor on the matching signal. A looping agent moves cost and step count, while a failing scorer moves score_mean. Set the threshold from your own baseline.

The alerting docs say a monitor is evaluated every 60 s, latches, fires once, resolves only on a real reading and calls your webhook. Silence is not recovery: a monitor that receives no data hasn't seen the problem fixed, so it stays latched until a real reading arrives.

## Frequently asked questions

### Do I need to keep every run to find the bad one?

You don't need to keep every run. Tail sampling, one of the modes in the [mcpd sampling docs](https://mcpd.sh/docs/sampling), suits this job because the runs you want are the unusual ones.

### Does ranking runs with deterministic scorers cost model calls?

[Deterministic scorers](https://mcpd.sh/docs/evaluation) cost no model calls. Built-in ones such as `no_tool_loop`, `cost_budget` and `latency_budget` read the recorded run, so ranking thousands of runs adds nothing to your provider bill. Only a judge model you configure yourself makes calls.

### Does mcpd sit in the request path of my agent?

It doesn't. If it's unreachable, the agent doesn't notice.

### Can I send Jaeger or Zipkin traces instead of OTLP?

You can send either one. The [mcpd OpenTelemetry docs](https://mcpd.sh/docs/opentelemetry) describe ingestion of OTLP, Zipkin and Jaeger, so an existing exporter can keep its format.

### Can a coding agent help me find the run?

A coding agent can do the first pass. `mcpd mcp` speaks the Model Context Protocol over stdio with three tools, `find_runs`, `get_run` and `run_stats`, under the same key scopes, so give it a read key. It narrows candidates for you to review and doesn't decide the cause; the [integrating guide](https://mcpd.sh/docs/integrating) covers the options.

## Send one trace today and find your worst run

Set two environment variables, add the project key your exporter needs, and run your agent once:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

When the next complaint arrives, that run and every one after it are already in the interface. Start from errors, cost, latency and step count, or search the words the model wrote.

If you're unsure where to begin, sort by cost and step count first, because a looping run tends to stand out there. Then read the top run from its first step, not its last. That's how to find one bad agent run when all you've got is a complaint.

[Start free on the hosted version](https://mcpd.sh/app) and send your first trace today. To build from source at github.com/loruorg/mcpd instead, or to follow the five-minute guide, use the [mcpd quickstart](https://mcpd.sh/docs/quickstart), which walks through both.

## Sources

[How to find the root cause of a failed long-horizon AI…](https://bonfiresystems.com/blog/agent-failure-root-cause-analysis) · [OpenTelemetry · mcpd](https://mcpd.sh/docs/opentelemetry) · [The chat completion object | OpenAI API Reference](https://platform.openai.com/docs/api-reference/chat/object) · [Prompts · mcpd](https://mcpd.sh/docs/prompts) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [mcpd · The unopinionated agent observatory.](https://mcpd.sh/) · [Sampling · mcpd](https://mcpd.sh/docs/sampling) · [Alerting · mcpd](https://mcpd.sh/docs/alerting). Every other source is linked where the article cites it.
