---
description: "Set up Haystack pipeline tracing without a vendor SDK: enable the tracer, turn on content tracing, set an OTLP endpoint. Read the exact prompt. Start free."
faq:
  - answer: Tracing does not slow down or break your Haystack pipeline because it sits outside the request path. mcpd is not a gateway or proxy, so nothing travels through it to reach the model, and recording a span never blocks or throws. If mcpd is down, your pipeline carries on.
    question: Can tracing slow down or break my Haystack pipeline?
  - answer: "You do not need a vendor package to trace Haystack with mcpd. Haystack's own OpenTelemetry tracer and the standard OTLP environment variables are enough to send spans to mcpd, and that setup requires no change at all to your existing pipeline code."
    question: Do I need a vendor package to trace Haystack?
  - answer: You can send the same trace to another backend, since mcpd forwards stored data to any OTLP endpoint you name. mcpd reads gen_ai.* and OpenInference llm.* attributes and forwards what it stores as OTLP, so the trace is not locked in.
    question: Can I send the same trace to another backend?
image: /blog/haystack-pipeline-tracing/featured-974f8964f9f9.webp
image_alt: Illustration for Set up haystack pipeline tracing without a vendor SDK
publishDate: "2026-12-11"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/haystack-pipeline-tracing#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q5687249\",\"@type\":\"Thing\",\"description\":\"software\",\"name\":\"Haystack\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Haystack_(software)\",\"https://www.wikidata.org/wiki/Q5687249\",\"https://www.google.com/search?kgmid=/m/0b6jk74\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]}],\"datePublished\":\"2026-12-11\",\"description\":\"Set up Haystack pipeline tracing without a vendor SDK: enable the tracer, turn on content tracing, set an OTLP endpoint. Read the exact prompt. Start free.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Tracing does not slow down or break your Haystack pipeline because it sits outside the request path. mcpd is not a gateway or proxy, so nothing travels through it to reach the model, and recording a span never blocks or throws. If mcpd is down, your pipeline carries on.\"},\"name\":\"Can tracing slow down or break my Haystack pipeline?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You do not need a vendor package to trace Haystack with mcpd. Haystack's own OpenTelemetry tracer and the standard OTLP environment variables are enough to send spans to mcpd, and that setup requires no change at all to your existing pipeline code.\"},\"name\":\"Do I need a vendor package to trace Haystack?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can send the same trace to another backend, since mcpd forwards stored data to any OTLP endpoint you name. mcpd reads gen_ai.* and OpenInference llm.* attributes and forwards what it stores as OTLP, so the trace is not locked in.\"},\"name\":\"Can I send the same trace to another backend?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q28865\",\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q121362277\",\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2063\",\"@type\":\"Thing\",\"description\":\"text-based open standard designed for human-readable data interchange\",\"name\":\"JSON\",\"sameAs\":[\"https://en.wikipedia.org/wiki/JSON\",\"https://www.wikidata.org/wiki/Q2063\",\"https://www.google.com/search?kgmid=/m/05cntt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q115818762\",\"@type\":\"Thing\",\"description\":\"German natural language processing startup\",\"name\":\"Deepset\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Deepset\",\"https://www.wikidata.org/wiki/Q115818762\"]}],\"name\":\"Set up haystack pipeline tracing without a vendor SDK\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/Qp2jFduYLoKFaFYfRrtli9RIGEyKf33y.webp\"},\"url\":\"https://mcpd.sh/blog/haystack-pipeline-tracing\"},{\"@id\":\"https://mcpd.sh/blog/haystack-pipeline-tracing#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q5687249\"},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Tracing - Haystack Documentation\",\"url\":\"https://docs.haystack.deepset.ai/docs/tracing\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd privacy documentation\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory\",\"url\":\"https://mcpd.sh/docs/searching\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"}],\"dateModified\":\"2026-12-11\",\"datePublished\":\"2026-12-11\",\"description\":\"Set up Haystack pipeline tracing without a vendor SDK: enable the tracer, turn on content tracing, set an OTLP endpoint. Read the exact prompt. Start free.\",\"headline\":\"Set up haystack pipeline tracing without a vendor SDK\",\"image\":\"https://api.birchseek.com/m/Qp2jFduYLoKFaFYfRrtli9RIGEyKf33y.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/haystack-pipeline-tracing#webpage\"},\"keywords\":[\"haystack pipeline tracing\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/haystack-pipeline-tracing#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q28865\"},{\"@id\":\"https://www.wikidata.org/wiki/Q121362277\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2063\"},{\"@id\":\"https://www.wikidata.org/wiki/Q115818762\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1598},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - haystack
  - tracing
  - opentelemetry
  - rag
  - observability
title: Set up haystack pipeline tracing without a vendor SDK
---

**Haystack pipeline tracing needs no vendor SDK. Content tracing is off by default, so without the variable a trace holds no prompts or completions.**

Your RAG pipeline answered every question in the notebook. In production it returns a confident, wrong answer, and you can't see what the generator received: the retriever may have returned nothing, or the prompt may have been cut short.

With tracing in place, you can capture prompts and completions, read a trace, find the one bad run among thousands, price each step and reach the exact prompt the generator received.

> **Key Takeaways**
> - An empty retrieval span means the generator's prompt held no documents, so the model answered without context.
> - Captured prompts can carry names, account numbers or keys, so redaction has to run before the trace is stored.
> - Search for a phrase from the wrong answer to find the run; a failed run can then become a regression test case.
> - A model with no rate in the price book shows no cost, so a missing price can't pass as a free call.

## How do you set up Haystack pipeline tracing without a vendor SDK?

You set up Haystack pipeline tracing without a vendor SDK by enabling Haystack's own tracer in your startup code and pointing the standard OpenTelemetry environment variables at an endpoint. Nothing else in the pipeline changes, and no new package enters your pipeline code.

![Illustration for How do you set up Haystack pipeline tracing without a vendor SDK?](/blog/haystack-pipeline-tracing/image-1-501ea4613fce.webp)

1. Enable the tracer once at startup. [Haystack's tracing documentation](https://docs.haystack.deepset.ai/docs/tracing) says Haystack "provides out-of-the-box support for several backends". Copy the OpenTelemetry snippet from that page and pass its tracer to `haystack.tracing.enable_tracing`. You should see no output and no error yet.
2. Turn on content tracing. Set `HAYSTACK_CONTENT_TRACING_ENABLED=true` in the environment before the process starts, so it is in place before `haystack` is imported.
3. Set the OTLP variables. Use the hosted endpoint and a project key from [mcpd.sh/app](https://mcpd.sh/app). The [OpenTelemetry docs for mcpd](https://mcpd.sh/docs/opentelemetry) describe where the key goes. To run it yourself, build mcpd from source at github.com/loruorg/mcpd and use your own endpoint instead.
4. Run the pipeline and open the run. Expect one run with a span per component, and the generator's span holding the prompt and the completion.

```shell
export HAYSTACK_CONTENT_TRACING_ENABLED=true
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
python rag_pipeline.py
```

To check a known failure, rerun a question that returned a wrong answer after step 4. Open the run, read the retriever span's output, then read the generator span's prompt. An empty retrieval and an ungrounded answer now sit in the same view.

Timings but empty prompts? Step 2 ran too late. Restart the process with the variable already exported, then run the same question again.

[Start free](https://mcpd.sh/app) and send your first run in a few minutes.

## Why is content tracing off by default in Haystack, and when should you turn it on?

[Haystack's tracing documentation](https://docs.haystack.deepset.ai/docs/tracing) gives the reason for the default: content tracing is off "to prevent sensitive information from being sent to the tracing backend." Turn it on when you need to debug answers, and decide what happens to the captured data first.

Without content tracing, the generator span records that the call ran and how long it took. The prompt and the completion are absent.

A wrong answer then can't be diagnosed. You can't tell whether the retrieved documents never reached the prompt or the model ignored them.

Set `HAYSTACK_CONTENT_TRACING_ENABLED` to `true` before Haystack is imported, or set `tracing.tracer.is_content_tracing_enabled` in code. In Python, that looks like this:

```python
import os
os.environ["HAYSTACK_CONTENT_TRACING_ENABLED"] = "true"

from haystack import tracing
```

If Haystack is already imported, set the flag directly instead: `tracing.tracer.is_content_tracing_enabled = True`.

Captured prompts carry user questions and document text, which may include names, account numbers or keys. Redaction rewrites those fields: it can drop a value, mask it, keep a few characters, or replace it with a hash.

Redaction has to run before the trace is stored. [The mcpd privacy docs](https://mcpd.sh/docs/privacy) put the reason in one line: "Redaction runs before the write, because a secret deleted afterwards was still written down."

Retention then sets how many days stored traces stay. Both settings are covered in mcpd's [security and privacy documentation](https://mcpd.sh/docs/security).

## What does haystack pipeline tracing record, and how do you read a trace?

A Haystack trace is a tree: one root span for the whole pipeline run and one child span per component, so you read it from the top down. [Haystack's tracing documentation](https://docs.haystack.deepset.ai/docs/tracing) says traces help you "understand the execution order of your pipeline components and analyze where your pipeline spends the most time."

In a RAG pipeline the children are typically the embedder, the retriever, the prompt builder and the generator, in run order. Each child has its own start time and duration.

Latency per component is the width of that span. The gaps between spans show time spent outside any component. The vocabulary of trace, span and step is defined in mcpd's [concepts guide](https://mcpd.sh/docs/concepts).

The generator span carries the evidence. With content tracing on, it holds the prompt the model received and the completion it returned. With content tracing off, you get timings only.

Token counts belong on the same span.

Multiply each step's tokens by that model's rate and you get cost per step.

Read a trace in this order:

1. Check the root span's duration to see whether the run is slow at all.
2. Find the slowest component span, and note whether the time sits in the embedder, the retriever or the generator.
3. Read the generator span's prompt and completion. If the documents section of the prompt is empty, the retriever returned nothing and the answer was ungrounded.

## How do you trace a wrong RAG answer back to its retrieval span?

You trace a wrong RAG answer to its retrieval span by starting from the answer itself: search for a phrase the model said, open the run, and read the retriever, prompt builder and generator spans in order.

1. Search for a phrase from the answer. Copy one distinctive sentence from the user's complaint into the run search. The [full-text search over what the model said](https://mcpd.sh/docs/searching) finds the one run among thousands, where a label filter would not.
2. Open the retriever span and read its output. An empty list of documents, or documents unrelated to the question, shows the generator had nothing to ground its answer on. If the span shows timings but no payload, content tracing was off when Haystack was imported.
3. Open the prompt builder span. Check its output for a context block with nothing inside it.
4. Open the generator span and read the prompt it received. If no documents reached it, the completion is plausible but ungrounded, and you have found the cause.
5. Keep the run. The failed run can become a test case, as the [regression testing docs](https://mcpd.sh/docs/testing) describe.

Each link in that chain needs content tracing on, because the documents, the prompt and the completion are payloads that only content tracing records. [Haystack's own tracer](https://docs.haystack.deepset.ai/docs/tracing) records the component spans, so you wrap no component by hand.

A metadata filter on the retriever that matches nothing produces this pattern. The retriever span's output is an empty list of documents, and the prompt builder's output holds a context block with no text in it.

The generator then answers a support question about a refund window by stating a number of days with full confidence. 

## How does haystack pipeline tracing show what each step costs?

You work out what each step of a Haystack run costs by multiplying the token usage on the generator span by a per-model rate. The token counts come from the `gen_ai.usage.*` attributes on that span: the input and output tokens of the call.

[mcpd's cost docs](https://mcpd.sh/docs/cost) state the rule: cost is priced once at ingest, per step, from a price book of per-million-token rates. The price book handles cached tokens, long-prompt tiers and service tiers, and you can supply your own book.

An unknown model has no cost, not a cost of zero. If the price book holds no rate for a model name, the step shows no cost, so you see the gap and add the rate to your own book.

## Frequently asked questions

### Can tracing slow down or break my Haystack pipeline?

Tracing sits outside the request path. The [mcpd README](https://github.com/loruorg/mcpd) says mcpd is not a gateway or proxy, so nothing travels through it to reach the model, and recording a span never blocks or throws. If mcpd is down, your pipeline carries on.

### Do I need a vendor package to trace Haystack?

You don't need one. Haystack's own OpenTelemetry tracer and the standard OTLP environment variables are enough to send spans to mcpd, with [no change to your pipeline code](https://mcpd.sh/docs/opentelemetry).

### Can I send the same trace to another backend?

You can. mcpd reads `gen_ai.*` and OpenInference `llm.*` attributes and forwards what it stores as OTLP to any endpoint you name, so the trace is not locked in.

## Send your first Haystack trace to mcpd

Haystack pipeline tracing takes one run to check. Export `HAYSTACK_CONTENT_TRACING_ENABLED=true` and `OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh`, run the pipeline once, then open the trace and read the prompt on the generator span.

Two routes work today. The hosted version at [mcpd.sh/app](https://mcpd.sh/app) gives you a project and a key for the exporter. To keep everything on your own machine, build mcpd from source at [github.com/loruorg/mcpd](https://github.com/loruorg/mcpd).

The [mcpd quickstart](https://mcpd.sh/docs/quickstart) covers the first-trace path step by step.

[Start free](https://mcpd.sh/app) and send your first Haystack trace to mcpd.

## Sources

[Tracing - Haystack Documentation](https://docs.haystack.deepset.ai/docs/tracing) · [mcpd privacy documentation](https://mcpd.sh/docs/privacy) · [mcpd · The unopinionated agent observatory](https://mcpd.sh/docs/searching) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [mcpd README](https://github.com/loruorg/mcpd) · [OpenTelemetry · mcpd](https://mcpd.sh/docs/opentelemetry)
