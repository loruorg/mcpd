---
description: "Set up Haystack pipeline tracing without a vendor SDK: enable the tracer, turn on content tracing, set an OTLP endpoint and read the exact prompt."
faq:
  - answer: "mcpd is not a gateway or proxy, so nothing travels through it to reach the model. If mcpd is down, your pipeline carries on."
    question: "Can tracing slow down or break my Haystack pipeline?"
  - answer: "No. Haystack's own OpenTelemetry tracer and the standard OTLP environment variables are enough."
    question: "Do I need a vendor package to trace Haystack?"
  - answer: "Yes. A daemon you run forwards what it stores as OTLP to any endpoint you name."
    question: "Can I send the same trace to another backend?"
image: /blog/haystack-pipeline-tracing/featured-974f8964f9f9.webp
image_alt: Illustration for Set up haystack pipeline tracing without a vendor SDK
publishDate: "2026-12-11"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/haystack-pipeline-tracing#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q5687249\",\"@type\":\"Thing\",\"description\":\"software\",\"name\":\"Haystack\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Haystack_(software)\",\"https://www.wikidata.org/wiki/Q5687249\",\"https://www.google.com/search?kgmid=/m/0b6jk74\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]}],\"datePublished\":\"2026-12-11\",\"description\":\"Set up Haystack pipeline tracing without a vendor SDK: enable the tracer, turn on content tracing, set an OTLP endpoint and read the exact prompt.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"mcpd is not a gateway or proxy, so nothing travels through it to reach the model. If mcpd is down, your pipeline carries on.\"},\"name\":\"Can tracing slow down or break my Haystack pipeline?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. Haystack's own OpenTelemetry tracer and the standard OTLP environment variables are enough.\"},\"name\":\"Do I need a vendor package to trace Haystack?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes. A daemon you run forwards what it stores as OTLP to any endpoint you name.\"},\"name\":\"Can I send the same trace to another backend?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q28865\",\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q121362277\",\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2063\",\"@type\":\"Thing\",\"description\":\"text-based open standard designed for human-readable data interchange\",\"name\":\"JSON\",\"sameAs\":[\"https://en.wikipedia.org/wiki/JSON\",\"https://www.wikidata.org/wiki/Q2063\",\"https://www.google.com/search?kgmid=/m/05cntt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q115818762\",\"@type\":\"Thing\",\"description\":\"German natural language processing startup\",\"name\":\"Deepset\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Deepset\",\"https://www.wikidata.org/wiki/Q115818762\"]}],\"name\":\"Set up Haystack pipeline tracing without a vendor SDK\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/Qp2jFduYLoKFaFYfRrtli9RIGEyKf33y.webp\"},\"url\":\"https://mcpd.sh/blog/haystack-pipeline-tracing\"},{\"@id\":\"https://mcpd.sh/blog/haystack-pipeline-tracing#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q5687249\"},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Tracing - Haystack Documentation\",\"url\":\"https://docs.haystack.deepset.ai/docs/tracing\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd privacy documentation\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory\",\"url\":\"https://mcpd.sh/docs/searching\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"}],\"dateModified\":\"2026-12-11\",\"datePublished\":\"2026-12-11\",\"description\":\"Set up Haystack pipeline tracing without a vendor SDK: enable the tracer, turn on content tracing, set an OTLP endpoint and read the exact prompt.\",\"headline\":\"Set up Haystack pipeline tracing without a vendor SDK\",\"image\":\"https://api.birchseek.com/m/Qp2jFduYLoKFaFYfRrtli9RIGEyKf33y.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/haystack-pipeline-tracing#webpage\"},\"keywords\":[\"haystack pipeline tracing\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/haystack-pipeline-tracing#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q28865\"},{\"@id\":\"https://www.wikidata.org/wiki/Q121362277\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2063\"},{\"@id\":\"https://www.wikidata.org/wiki/Q115818762\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":817},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - haystack
  - tracing
  - opentelemetry
  - rag
  - observability
title: "Set up Haystack pipeline tracing without a vendor SDK"
---

Haystack pipeline tracing needs no vendor SDK. Enable Haystack's own tracer, set `HAYSTACK_CONTENT_TRACING_ENABLED=true`, and point the standard OpenTelemetry variables at an endpoint. Content tracing is off by default, and without it a trace holds no prompts or completions.

You want this when a RAG pipeline that answered every question in the notebook returns a confident, wrong answer in production. The retriever may have returned nothing, or the prompt may have been cut short, and only the payload shows which.

## How do you set it up?

![Illustration for How do you set up Haystack pipeline tracing without a vendor SDK?](/blog/haystack-pipeline-tracing/image-1-501ea4613fce.webp)

1. Enable the tracer once at startup. [Haystack's tracing documentation](https://docs.haystack.deepset.ai/docs/tracing) says Haystack "provides out-of-the-box support for several backends". Copy the OpenTelemetry snippet from that page and pass its tracer to `haystack.tracing.enable_tracing`.
2. Set `HAYSTACK_CONTENT_TRACING_ENABLED=true` in the environment before the process starts, so it is in place before `haystack` is imported.
3. Set the OTLP variables, with a project key from [mcpd.sh/app](https://mcpd.sh/app). The [OpenTelemetry docs for mcpd](https://mcpd.sh/docs/opentelemetry) describe where the key goes. If you [run mcpd yourself](https://github.com/loruorg/mcpd), use your own address.
4. Run the pipeline and open the run. Expect a span per component, with the prompt and the completion on the generator's span.

```shell
export HAYSTACK_CONTENT_TRACING_ENABLED=true
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
python rag_pipeline.py
```

If you see timings but empty prompts, step 2 ran too late. Restart the process with the variable already exported.

## Why is content tracing off by default?

[Haystack's documentation](https://docs.haystack.deepset.ai/docs/tracing) says it is off "to prevent sensitive information from being sent to the tracing backend." Without content tracing, the generator span records only that the call ran and how long it took, so you can't tell whether the retrieved documents never reached the prompt or the model ignored them.

You can also set it in Python, before the import:

```python
import os
os.environ["HAYSTACK_CONTENT_TRACING_ENABLED"] = "true"

from haystack import tracing
```

If Haystack is already imported, set the flag directly: `tracing.tracer.is_content_tracing_enabled = True`.

Captured prompts carry user questions and document text, which may include names, account numbers or keys. Decide what happens to those first. mcpd can drop a value, mask it, keep a few characters, or replace it with a hash, and it does so [before the write](https://mcpd.sh/docs/privacy), "because a secret deleted afterwards was still written down." Retention sets how many days traces stay. The [security documentation](https://mcpd.sh/docs/security) covers both.

## How do you read a trace?

A Haystack trace has one root span for the pipeline run and one child span per component. In a RAG pipeline those are typically the embedder, the retriever, the prompt builder and the generator, in run order. The [concepts guide](https://mcpd.sh/docs/concepts) defines trace, span and step.

1. Check the root span's duration to see whether the run is slow at all.
2. Find the slowest component span. Gaps between spans are time spent outside any component.
3. Read the generator span's prompt and completion.

## How do you trace a wrong answer back to retrieval?

1. Copy one distinctive sentence from the user's complaint into [search](https://mcpd.sh/docs/searching), and open the run it finds.
2. Read the retriever span's output. An empty list, or documents unrelated to the question, means the generator had nothing to ground its answer on.
3. Check the prompt builder's output for a context block with nothing inside it.
4. Read the prompt the generator received. If no documents reached it, you have found the cause.
5. Keep the run as a test case, as the [regression testing docs](https://mcpd.sh/docs/testing) describe.

A metadata filter on the retriever that matches nothing produces exactly this. The retriever returns an empty list, the prompt has an empty context block, and the generator answers a question about the refund window by stating a number of days with full confidence.

## What does each step cost?

Multiply the token usage on the generator span by the model's rate. The counts come from the `gen_ai.usage.*` attributes on that span. [mcpd does this once](https://mcpd.sh/docs/cost), at ingest, from a price book that handles cached tokens, long-prompt tiers and service tiers. If the book holds no rate for a model, the step shows no cost, and you can add the rate to your own book.

## Frequently asked questions

### Can tracing slow down or break my Haystack pipeline?

[mcpd](https://github.com/loruorg/mcpd) is not a gateway or proxy, so nothing travels through it to reach the model. If mcpd is down, your pipeline carries on.

### Do I need a vendor package to trace Haystack?

No. Haystack's own OpenTelemetry tracer and the standard OTLP environment variables are enough.

### Can I send the same trace to another backend?

Yes. A daemon you run forwards what it stores as OTLP to any endpoint you name.

## Next step

Rerun a question that returned a wrong answer, then read the retriever span and the generator prompt side by side. The [mcpd quickstart](https://mcpd.sh/docs/quickstart) covers the hosted version and running a daemon of your own.

## Sources

[Tracing - Haystack Documentation](https://docs.haystack.deepset.ai/docs/tracing) · [mcpd privacy documentation](https://mcpd.sh/docs/privacy) · [mcpd · The unopinionated agent observatory](https://mcpd.sh/docs/searching) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [mcpd README](https://github.com/loruorg/mcpd) · [OpenTelemetry · mcpd](https://mcpd.sh/docs/opentelemetry)
