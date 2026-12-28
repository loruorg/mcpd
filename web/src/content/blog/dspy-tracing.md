---
description: "Set up DSPy tracing with two OpenInference instrumentors and two OTLP variables, and see each module, tool and LM call with its prompt, tokens and cost."
faq:
  - answer: "dspy, not dspy-ai, plus the two OpenInference instrumentors."
    question: "Which package do I install?"
  - answer: "Yes. A daemon you run forwards stored traces as OTLP, with presets for Phoenix and Langfuse, so you can keep your backend."
    question: "Can traces also go to Phoenix or Langfuse?"
  - answer: "Model calls don't pass through mcpd, because it is a daemon beside the program, not a proxy. The instrumentors and exporter do run inside your process, which is why the setup above uses a batch span processor."
    question: "Can tracing slow or break my program?"
  - answer: "The model isn't in the price book, so mcpd leaves the step unpriced. On a daemon you run, you can supply your own book."
    question: "Why does a step show no cost?"
image: /blog/dspy-tracing/featured-c429313a9ffe.webp
image_alt: Illustration for How to set up DSPy tracing with OpenTelemetry
publishDate: "2026-12-05"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/dspy-tracing#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q133755245\",\"@type\":\"Thing\",\"name\":\"DSPy\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q133755245\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q3621696\",\"@type\":\"Thing\",\"description\":\"probabilistic model of a natural or formal language, or generally of elements of signal sequences\",\"name\":\"Language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Language_model\",\"https://www.wikidata.org/wiki/Q3621696\",\"https://www.google.com/search?kgmid=/m/065lv0\"]}],\"datePublished\":\"2026-12-05\",\"description\":\"Set up DSPy tracing with two OpenInference instrumentors and two OTLP variables, and see each module, tool and LM call with its prompt, tokens and cost.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"dspy, not dspy-ai, plus the two OpenInference instrumentors.\"},\"name\":\"Which package do I install?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes. A daemon you run forwards stored traces as OTLP, with presets for Phoenix and Langfuse, so you can keep your backend.\"},\"name\":\"Can traces also go to Phoenix or Langfuse?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Model calls don't pass through mcpd, because it is a daemon beside the program, not a proxy. The instrumentors and exporter do run inside your process, which is why the setup above uses a batch span processor.\"},\"name\":\"Can tracing slow or break my program?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The model isn't in the price book, so mcpd leaves the step unpriced. On a daemon you run, you can supply your own book.\"},\"name\":\"Why does a step show no cost?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q21708200\",\"@type\":\"Organization\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\",\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\",\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q127602360\",\"@type\":\"Thing\",\"description\":\"small multimodal large language model in OpenAI's GPT-4o family\",\"name\":\"GPT-4o mini\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q127602360\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]}],\"name\":\"How to set up DSPy tracing with OpenTelemetry\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/v44UcH_jLJ09w9DYRR143ulRA5GRI_2N.webp\"},\"url\":\"https://mcpd.sh/blog/dspy-tracing\"},{\"@id\":\"https://mcpd.sh/blog/dspy-tracing#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q133755245\"},{\"@id\":\"https://www.wikidata.org/wiki/Q3621696\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"dspy.ReAct - DSPy\",\"url\":\"https://dspy.ai/current/tutorials/observability/\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: Searching\",\"url\":\"https://mcpd.sh/docs/searching\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: Regression testing\",\"url\":\"https://mcpd.sh/docs/testing\"},{\"@type\":\"CreativeWork\",\"name\":\"DSPy Tracing - Phoenix - arize.com\",\"url\":\"https://arize.com/docs/phoenix/integrations/python/dspy/dspy-tracing\"}],\"dateModified\":\"2026-12-05\",\"datePublished\":\"2026-12-05\",\"description\":\"Set up DSPy tracing with two OpenInference instrumentors and two OTLP variables, and see each module, tool and LM call with its prompt, tokens and cost.\",\"headline\":\"How to set up DSPy tracing with OpenTelemetry\",\"image\":\"https://api.birchseek.com/m/v44UcH_jLJ09w9DYRR143ulRA5GRI_2N.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/dspy-tracing#webpage\"},\"keywords\":[\"dspy tracing\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/dspy-tracing#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q21708200\"},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\"},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\"},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"},{\"@id\":\"https://www.wikidata.org/wiki/Q127602360\"},{\"@id\":\"https://www.wikidata.org/wiki/Q364\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":947},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - dspy
  - tracing
  - opentelemetry
  - llm observability
  - litellm
  - react agents
title: "How to set up DSPy tracing with OpenTelemetry"
---

DSPy tracing takes two instrumentors and an exporter setting. Install `openinference-instrumentation-dspy` and `openinference-instrumentation-litellm` beside `dspy`, then set `OTEL_EXPORTER_OTLP_ENDPOINT` and `OTEL_EXPORTER_OTLP_PROTOCOL`. Each module, retriever, tool and LM call becomes a span with its prompt, completion and tokens. The DSPy program itself stays unchanged.

You need this once `inspect_history` stops being enough. A [`dspy.ReAct` module](https://dspy.ai/current/tutorials/observability/) takes a signature, a list of tools and `max_iters`, so one prediction can mean several model calls. When it answers with a confident, out-of-date fact, the last few prompts won't tell you which step supplied it.

## How do you set it up?

![Illustration for How do you set up DSPy tracing over OpenTelemetry?](/blog/dspy-tracing/image-1-41dd6b9423d3.webp)

1. Install `dspy` (not the older `dspy-ai`), the two instrumentors and the OpenTelemetry exporter.
2. Set the two OTLP variables. For hosted mcpd, create a project at [mcpd.sh/app](https://mcpd.sh/app) and add its key as the [OpenTelemetry docs](https://mcpd.sh/docs/opentelemetry) show. For a daemon you run, use its address.

```shell
pip install dspy openinference-instrumentation-dspy openinference-instrumentation-litellm opentelemetry-sdk opentelemetry-exporter-otlp

export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

3. Call both instrumentors before the first prediction, then configure the model.

```python
import dspy
from opentelemetry.sdk.trace import TracerProvider
from opentelemetry.sdk.trace.export import BatchSpanProcessor
from opentelemetry.exporter.otlp.proto.http.trace_exporter import OTLPSpanExporter
from openinference.instrumentation.dspy import DSPyInstrumentor
from openinference.instrumentation.litellm import LiteLLMInstrumentor

provider = TracerProvider()
provider.add_span_processor(BatchSpanProcessor(OTLPSpanExporter()))
DSPyInstrumentor().instrument(tracer_provider=provider)
LiteLLMInstrumentor().instrument(tracer_provider=provider)

dspy.configure(lm=dspy.LM("openai/gpt-4o-mini"))
print(dspy.Predict("question -> answer")(question="What is 17 * 3?").answer)
```

4. Run the script, then open the run. The module span shows its input and output, and the LLM span beneath it holds the prompt and completion.

You need both instrumentors. The DSPy one gives module, retriever and tool spans (OpenInference span kinds such as `RETRIEVER` and `TOOL`) and the LM calls. `dspy.LM` makes its calls through LiteLLM, so token counts, and therefore cost, come from the LiteLLM one. Without it, the structure appears with no tokens.

## What does tracing show that inspect_history doesn't?

`dspy.inspect_history` prints the most recent prompts and completions as a flat list in call order. For a single `dspy.Predict`, that's enough.

For a ReAct agent with a retriever and two tools, a stale fact could come from the retriever, a tool result or the model's own reasoning. DSPy's [observability tutorial](https://dspy.ai/current/tutorials/observability/) says that without transparency the prediction process "can easily become a black box".

| What you need to see | `inspect_history` | DSPy tracing |
| --- | --- | --- |
| Prompts and completions sent to the model | Yes | Yes |
| Retriever, tool and module steps | No | Yes |
| Parent-child links between steps | No | Yes |
| Timings | No | Yes |
| Cost per step | No | Yes |

DSPy also has a `BaseCallback` interface. It hands you events, and storing and searching them is your job.

## How do you debug a wrong answer?

Take a ReAct agent that stated a stale fact.

1. Paste the stale sentence into search. mcpd's [full-text search](https://mcpd.sh/docs/searching) finds a run by what the model said.
2. Open the run and find the iteration whose output contains the sentence.
3. Open the `RETRIEVER` span. Read the query, then the documents it returned. If the agent got a date wrong, look for that date inside a returned document.
4. Open the LLM span that follows. If the prompt holds the stale passage and the completion repeats it, the model quoted its source faithfully and the fault is in retrieval. Rewriting the signature instructions won't help.

A loop looks different: a run that ends at the `max_iters` limit, with the same tool called again and again, shows as a column of identical spans. The `no_tool_loop` scorer marks it.

Either way, keep the run. mcpd's [regression testing](https://mcpd.sh/docs/testing) page covers turning failed production runs into test cases for the next version.

## How do you control cost, volume and privacy?

mcpd prices each step once at ingest from a price book of per-million-token rates. [An unknown model has no cost](https://mcpd.sh/docs/cost), not a cost of zero, and you can supply your own book.

Compiling multiplies volume. [Phoenix's DSPy documentation](https://arize.com/docs/phoenix/integrations/python/dspy/dspy-tracing) says DSPy "compiles these modules using 'teleprompters' that optimize the module for a particular task." If you compile against 200 examples and the optimiser tries 10 candidates, that can mean up to 2,000 program runs, each with its own spans. Send the compile job to its own project with a low sampling rate, or leave the instrumentors off for it, and keep everything in production.

Prompts can carry personal data. [mcpd redacts before the write](https://mcpd.sh/docs/privacy), with four modes: drop, mask, partial and hash. A customer's email address is cleaned before it reaches storage, so there is no copy to chase later. The [security documentation](https://mcpd.sh/docs/security) covers keys and access.

## Frequently asked questions

### Which package do I install?

`dspy`, not `dspy-ai`, plus the two OpenInference instrumentors.

### Can traces also go to Phoenix or Langfuse?

Yes. A daemon you run forwards stored traces as OTLP, with presets for Phoenix and Langfuse, so you can keep your backend.

### Can tracing slow or break my program?

Model calls don't pass through mcpd, because it is a daemon beside the program, not a proxy. The instrumentors and exporter do run inside your process, which is why the setup above uses a batch span processor.

### Why does a step show no cost?

The model isn't in the price book, so mcpd leaves the step unpriced. On a daemon you run, you can supply your own book.

## Try it on one prediction

`docker run --rm -p 4317:4317 ghcr.io/loruorg/mcpd demo` starts a local daemon with sample data, and the [quickstart](https://mcpd.sh/docs/quickstart) covers the first trace. Because the setup is plain OpenTelemetry, the same two variables point at another backend if you move.

## Sources

[dspy.ReAct - DSPy](https://dspy.ai/current/tutorials/observability/) · [Privacy · mcpd](https://mcpd.sh/docs/privacy) · [mcpd docs: Searching](https://mcpd.sh/docs/searching) · [mcpd docs: Regression testing](https://mcpd.sh/docs/testing) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [DSPy Tracing - Phoenix - arize.com](https://arize.com/docs/phoenix/integrations/python/dspy/dspy-tracing)
