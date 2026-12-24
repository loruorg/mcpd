---
description: "Is gen_ai.usage.input_tokens missing from your spans? Four causes: streaming without usage, wrong token keys, old names, or no setter. Learn how to fix each."
faq:
  - answer: "The span never received a usage object. A reported LangChain case has gen_ai.usage.input_tokens and output_tokens missing whenever streaming is enabled. Open the span payload and look for usage in the streamed response. If it's absent, the provider option never reached the underlying call."
    question: Why does a LangChain streaming run show no token counts?
  - answer: In mcpd, spans with the old attribute names still count, because it reads both the gen_ai.* and OpenInference llm.* conventions. A dashboard that reads one name shows the other as blank. OpenInference carries the input count in the llm.token_count.prompt attribute.
    question: Do spans with the old attribute names still count?
  - answer: The names have changed before, and another change is possible. The registry now points to the GenAI semantic conventions repository. Query for both names, the gen_ai.* convention and the OpenInference llm.* convention, so spans using either one still show up in your results.
    question: Will the attribute names change again?
publishDate: "2026-12-24"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/input-tokens-missing#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q116758847\",\"@type\":\"Organization\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q21708200\",\"@type\":\"Organization\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q117246174\",\"@type\":\"Thing\",\"description\":\"artificial intelligence model capable of generating content in response to a prompt\",\"name\":\"Generative AI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Generative_AI\",\"https://www.wikidata.org/wiki/Q117246174\",\"https://www.google.com/search?kgmid=/g/11khkg2rwf\"]}],\"datePublished\":\"2026-12-24\",\"description\":\"Is gen_ai.usage.input_tokens missing from your spans? Four causes: streaming without usage, wrong token keys, old names, or no setter. Learn how to fix each.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The span never received a usage object. A reported LangChain case has gen_ai.usage.input_tokens and output_tokens missing whenever streaming is enabled. Open the span payload and look for usage in the streamed response. If it's absent, the provider option never reached the underlying call.\"},\"name\":\"Why does a LangChain streaming run show no token counts?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"In mcpd, spans with the old attribute names still count, because it reads both the gen_ai.* and OpenInference llm.* conventions. A dashboard that reads one name shows the other as blank. OpenInference carries the input count in the llm.token_count.prompt attribute.\"},\"name\":\"Do spans with the old attribute names still count?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The names have changed before, and another change is possible. The registry now points to the GenAI semantic conventions repository. Query for both names, the gen_ai.* convention and the OpenInference llm.* convention, so spans using either one still show up in your results.\"},\"name\":\"Will the attribute names change again?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q117340550\",\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q280943\",\"@type\":\"Thing\",\"description\":\"reduction of the effective value or usefulness of an old item, which remains valid and usable as is, but which is no longer recommended and should be avoided in new usages\",\"name\":\"Deprecation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Deprecation\",\"https://www.wikidata.org/wiki/Q280943\",\"https://www.google.com/search?kgmid=/m/01bb2y\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q118876059\",\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q125525849\",\"@type\":\"Thing\",\"description\":\"log aggregator software\",\"name\":\"Splunk\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q125525849\"]}],\"name\":\"How to fix a missing gen_ai.usage.input_tokens\",\"url\":\"https://mcpd.sh/blog/input-tokens-missing\"},{\"@id\":\"https://mcpd.sh/blog/input-tokens-missing#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q116758847\"},{\"@id\":\"https://www.wikidata.org/wiki/Q21708200\"},{\"@id\":\"https://www.wikidata.org/wiki/Q117246174\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"Gen AI - OpenTelemetry\",\"url\":\"https://opentelemetry.io/docs/specs/semconv/registry/attributes/gen-ai/\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry GenAI attributes were renamed, and a dashboard that reads only one name shows blank\",\"url\":\"https://dev.to/uncoil/opentelemetry-genai-attributes-were-renamed-and-a-dashboard-that-reads-only-one-name-shows-blank-1jal\"},{\"@type\":\"CreativeWork\",\"name\":\"gen_ai.usage.input_tokens - semconv.com\",\"url\":\"https://semconv.com/attributes/gen_ai.usage.input_tokens/\"},{\"@type\":\"CreativeWork\",\"name\":\"Anthropic LLM spans are missing gen_ai.usage.input_tokens / output_tokens\",\"url\":\"https://github.com/dapr/dapr-agents/issues/934\"},{\"@type\":\"CreativeWork\",\"name\":\"Anthropic docs: Streaming Messages\",\"url\":\"https://docs.anthropic.com/en/docs/build-with-claude/streaming\"},{\"@type\":\"CreativeWork\",\"name\":\"Prompt caching - Anthropic\",\"url\":\"https://docs.anthropic.com/en/docs/build-with-claude/prompt-caching\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"[Bug] gen_ai.usage.input_tokens and output_tokens missing when LLM streaming is used #126\",\"url\":\"https://github.com/signalfx/splunk-otel-python-contrib/issues/126\"}],\"dateModified\":\"2026-12-24\",\"datePublished\":\"2026-12-24\",\"description\":\"Is gen_ai.usage.input_tokens missing from your spans? Four causes: streaming without usage, wrong token keys, old names, or no setter. Learn how to fix each.\",\"headline\":\"How to fix a missing gen_ai.usage.input_tokens\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/input-tokens-missing#webpage\"},\"keywords\":[\"gen_ai.usage.input_tokens missing\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/input-tokens-missing#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q117340550\"},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"},{\"@id\":\"https://www.wikidata.org/wiki/Q280943\"},{\"@id\":\"https://www.wikidata.org/wiki/Q364\"},{\"@id\":\"https://www.wikidata.org/wiki/Q118876059\"},{\"@id\":\"https://www.wikidata.org/wiki/Q125525849\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1183},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"large language model company\",\"name\":\"LlamaIndex\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LlamaIndex\",\"https://www.wikidata.org/wiki/Q125446413\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - opentelemetry
  - genai
  - token usage
  - llm observability
  - streaming
  - cost tracking
title: How to fix a missing gen_ai.usage.input_tokens
---

**A missing `gen_ai.usage.input_tokens` traces back to one of four causes: streaming without the usage option, the wrong provider vocabulary (`prompt_tokens` versus `input_tokens`), deprecated attribute names on the span, or an instrumentation that never sets the attribute. Open the span, read its attributes and the payload, and compare them against the provider's usage object.**

Your cost chart drops on the day of a deploy, or one streaming agent shows an empty cost column while its model calls clearly ran. Both are `gen_ai.usage.input_tokens` missing from the spans. With no count, cost reads as zero or absent, and budgets and monitors go blind.

When you find `gen_ai.usage.input_tokens` missing, a single span is enough: you can tell which of the four causes applies, fix it at the call site and confirm the count arrives. You don't need to patch the instrumentation to do it.

> **Key Takeaways**
> - [The renamed GenAI attributes](https://dev.to/uncoil/opentelemetry-genai-attributes-were-renamed-and-a-dashboard-that-reads-only-one-name-shows-blank-1jal): `gen_ai.usage.input_tokens` and `output_tokens` replace `prompt_tokens` and `completion_tokens`. `gen_ai.provider.name` replaces `gen_ai.system`.
> - [`gen_ai.usage.input_tokens`](https://semconv.com/attributes/gen_ai.usage.input_tokens/) should include cached tokens, so a provider count that leaves them out under-counts.
> - A missing count is unknown, not zero: [mcpd's cost model](https://mcpd.sh/docs/cost) gives an unknown model no cost.
> - The GenAI attributes now live in the [OpenTelemetry GenAI semantic conventions](https://opentelemetry.io/docs/specs/semconv/registry/attributes/gen-ai/) repository.

## Why is gen_ai.usage.input_tokens missing from a span?

When you see `gen_ai.usage.input_tokens` missing on a span, it's for one of four reasons, and the attributes and raw payload of a single run with no cost show which. Check them in this order, from most to least likely.

1. **Streaming without the usage option.** Look in the payload for a usage object. Anthropic sends usage in `message_delta` events, and [Anthropic's streaming docs](https://docs.anthropic.com/en/docs/build-with-claude/streaming) say those counts "are cumulative".

 An instrumentation that reads only the final response object can miss those counts. A streaming OpenAI chat completion without the option ends at `[DONE]` with no usage, so the span has no input count even though the call ran. Fix: set `stream_options={"include_usage": True}` on the call.

2. **Wrong provider vocabulary.** Compare the usage keys in the payload (`prompt_tokens` and `completion_tokens`, or `input_tokens` and `output_tokens`) with the keys your instrumentation reads. [A Dapr Agents issue](https://github.com/dapr/dapr-agents/issues/934) reports Anthropic spans that "carry gen_ai.usage.cache_* but no gen_ai.usage.input_tokens / gen_ai.usage.output_tokens". Fix: set the attributes on the span yourself from the response.

3. **Deprecated names on the span.** Look for `gen_ai.usage.prompt_tokens`, `gen_ai.usage.completion_tokens` or `gen_ai.system` where `input_tokens`, `output_tokens` and `gen_ai.provider.name` belong. [One write-up on the rename](https://dev.to/uncoil/opentelemetry-genai-attributes-were-renamed-and-a-dashboard-that-reads-only-one-name-shows-blank-1jal) shows two spans with counts where a reader of the new name alone found `None` on the older one. Fix: upgrade the instrumentation, or read both names.

4. **Nothing populates it.** If no usage attribute of any name exists, the instrumentation never sets it. [The GenAI convention](https://semconv.com/attributes/gen_ai.usage.input_tokens/) says "Instrumentations SHOULD make a best effort to populate this value", so absence is allowed. Fix: set `gen_ai.usage.input_tokens` and `gen_ai.usage.output_tokens` yourself.

## How do you fix the token count without patching the instrumentation?

You fix `gen_ai.usage.input_tokens` missing from a span without patching the instrumentation: take the provider's usage numbers and write them onto the active span yourself, under the current attribute names. If you can add a few lines of code at the call site, the [mcpd guide to integrating agents](https://mcpd.sh/docs/integrating) compares the other routes.

1. Request usage on OpenAI streams. Pass `stream_options={"include_usage": True}` on the streaming call. You'll know it worked when the last chunk you read has a non-null `usage` field.

2. Read Anthropic's cumulative usage. Take `usage` from the last `message_delta` event, not from the first `message_start`. You'll know it worked when `output_tokens` is the final count for the whole reply.

3. Set the attributes on the active span before it ends, because a closed span ignores changes. Use `gen_ai.provider.name`, not the deprecated `gen_ai.system`.

4. Reopen the span. Find the run in your backend and confirm both counts appear among the span attributes.

A raw copy goes wrong on cached tokens. [The GenAI convention](https://semconv.com/attributes/gen_ai.usage.input_tokens/) says `gen_ai.usage.input_tokens` "SHOULD include all types of input tokens, including cached tokens." Anthropic reports them apart: [its prompt caching documentation](https://docs.anthropic.com/en/docs/build-with-claude/prompt-caching) gives "total_input_tokens = cache_read_input_tokens + cache_creation_input_tokens + input_tokens".

If a call returns `input_tokens` of 12, a cache read of 18,000 and a cache creation of 0, a raw copy puts 12 on the span. The correct value is 18,012. That's why the code below sums all three before it writes the attribute.

```python
from opentelemetry import trace

span = trace.get_current_span()
span.set_attribute("gen_ai.provider.name", "anthropic")
span.set_attribute("gen_ai.usage.input_tokens", u.input_tokens + u.cache_read_input_tokens + u.cache_creation_input_tokens)
span.set_attribute("gen_ai.usage.output_tokens", u.output_tokens)
span.set_attribute("gen_ai.usage.cache_read.input_tokens", u.cache_read_input_tokens)
span.set_attribute("gen_ai.usage.cache_creation.input_tokens", u.cache_creation_input_tokens)
```

## What happens with gen_ai.usage.input_tokens missing from a span?

A missing `gen_ai.usage.input_tokens` leaves a step with nothing to price, so its cost is absent and every cost budget and cost monitor loses its reading. Cost is token counts multiplied by per-million-token rates from a price book. With no count, there's no product, so the step can't be priced.

mcpd reads both the `gen_ai.*` and OpenInference `llm.*` names, as the [mcpd OpenTelemetry ingest docs](https://mcpd.sh/docs/opentelemetry) describe. It prices each step once at ingest from the price book, and per the [mcpd cost docs](https://mcpd.sh/docs/cost) an unknown model has no cost, not a cost of zero.

Before you rely on the cost of a step, check four things on its span:

- The current attribute names are on the span, not `prompt_tokens` or `completion_tokens`.
- `gen_ai.provider.name` is set rather than `gen_ai.system`.
- `gen_ai.usage.input_tokens` includes cache read and cache creation tokens.
- The model name is present, so the price book can match it.

To test this, point the exporter at `OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh` with `OTEL_EXPORTER_OTLP_PROTOCOL=http/json`. This span has no usage attributes (IDs and times are placeholders):

```json
{"resourceSpans":[{"scopeSpans":[{"spans":[{
  "traceId":"5b8efff798038103d269b633813fc60c","spanId":"eee19b7ec3c1b174",
  "name":"chat your-model-name","kind":3,
  "startTimeUnixNano":"1700000000000000000","endTimeUnixNano":"1700000001000000000",
  "attributes":[
    {"key":"gen_ai.provider.name","value":{"stringValue":"openai"}},
    {"key":"gen_ai.request.model","value":{"stringValue":"your-model-name"}}
  ]}]}]}]}
```

The same call with the counts (placeholder values):

```json
{"resourceSpans":[{"scopeSpans":[{"spans":[{
  "traceId":"5b8efff798038103d269b633813fc60c","spanId":"eee19b7ec3c1b174",
  "name":"chat your-model-name","kind":3,
  "startTimeUnixNano":"1700000000000000000","endTimeUnixNano":"1700000001000000000",
  "attributes":[
    {"key":"gen_ai.provider.name","value":{"stringValue":"openai"}},
    {"key":"gen_ai.request.model","value":{"stringValue":"your-model-name"}},
    {"key":"gen_ai.usage.input_tokens","value":{"intValue":"100"}},
    {"key":"gen_ai.usage.output_tokens","value":{"intValue":"50"}}
  ]}]}]}]}
```

Send your own span to the [hosted version of mcpd](https://mcpd.sh/app) and compare the cost shown on the step.

## Frequently asked questions

### Why does a LangChain streaming run show no token counts?

The span didn't receive a usage object, so `gen_ai.usage.input_tokens` is missing from it. [A reported LangChain case](https://github.com/signalfx/splunk-otel-python-contrib/issues/126) has `gen_ai.usage.input_tokens` and `output_tokens` missing whenever streaming is enabled. If the streamed response in the span payload has no usage, the provider option never reached the underlying call.

### Do spans with the old attribute names still count?

In mcpd they do, because [mcpd's OpenTelemetry ingest](https://mcpd.sh/docs/opentelemetry) reads both the `gen_ai.*` and OpenInference `llm.*` conventions. [A dashboard that reads one name](https://dev.to/uncoil/opentelemetry-genai-attributes-were-renamed-and-a-dashboard-that-reads-only-one-name-shows-blank-1jal) shows the other as blank.

### Will the attribute names change again?

They have changed before, and [the OpenTelemetry registry](https://opentelemetry.io/docs/specs/semconv/registry/attributes/gen-ai/) now points to the GenAI semantic conventions repository. Query for both names.

## Send one span to mcpd and compare the counts

Send the span from your run with no cost to mcpd, then send the same call with usage attributes, and compare the two steps. Set `OTEL_EXPORTER_OTLP_ENDPOINT` to `https://api.mcpd.sh` and use a key from your project.

If the second step shows a cost and the first does not, the fix belongs at the call site: request usage on streams, add the cache tokens and write the current names before the span ends.

## Sources

[OpenTelemetry GenAI attributes were renamed, and a…](https://dev.to/uncoil/opentelemetry-genai-attributes-were-renamed-and-a-dashboard-that-reads-only-one-name-shows-blank-1jal) · [gen_ai.usage.input_tokens - semconv.com](https://semconv.com/attributes/gen_ai.usage.input_tokens/) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [Gen AI - OpenTelemetry](https://opentelemetry.io/docs/specs/semconv/registry/attributes/gen-ai/) · [Anthropic docs: Streaming Messages](https://docs.anthropic.com/en/docs/build-with-claude/streaming) · [Anthropic LLM spans are missing gen_ai.usage.input_tokens /…](https://github.com/dapr/dapr-agents/issues/934) · [Prompt caching - Anthropic](https://docs.anthropic.com/en/docs/build-with-claude/prompt-caching) · [OpenTelemetry · mcpd](https://mcpd.sh/docs/opentelemetry). Every other source is linked where the article cites it.

Facts checked on 21 December 2026 against 9 sources.
