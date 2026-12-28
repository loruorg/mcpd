---
description: Need LangChain tracing without LangSmith? Turn its tracer off and send OpenTelemetry spans to a backend you choose, self-hosted or hosted. Get the 5 steps.
faq:
  - answer: You can trace LangChain without LangSmith by adding the OpenInference LangChain instrumentor and pointing an OTLP exporter at a backend you choose. Leave LANGSMITH_TRACING unset or false. Set the endpoint and headers to the values your backend documents, and pick the HTTP or gRPC exporter that matches its protocol.
    question: How do you trace LangChain without LangSmith?
  - answer: "You don't need a LangSmith account or API key to run LangChain. LangSmith tracing is controlled by configuration such as LANGSMITH_TRACING, so leave that unset or false. To keep a record of runs anyway, add the OpenInference LangChain instrumentor and point an OTLP exporter at a backend you choose."
    question: Do you need a LangSmith API key to run LangChain?
  - answer: This setup works with any backend that accepts standard OTLP, since the instrumentor and exporter need no mcpd package. Change the endpoint and headers to the values your backend documents. Pick the HTTP or gRPC exporter to match the protocol it accepts.
    question: Does this OTLP setup work with backends besides mcpd?
image: /blog/langchain-tracing-without-langsmith/featured-d8f08f4fea8d.webp
image_alt: Illustration for How to run LangChain tracing without LangSmith
publishDate: "2026-12-28"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/langchain-tracing-without-langsmith#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q117340550\",\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q165194\",\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]}],\"datePublished\":\"2026-12-28\",\"description\":\"Need LangChain tracing without LangSmith? Turn its tracer off and send OpenTelemetry spans to a backend you choose, self-hosted or hosted. Get the 5 steps.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can trace LangChain without LangSmith by adding the OpenInference LangChain instrumentor and pointing an OTLP exporter at a backend you choose. Leave LANGSMITH_TRACING unset or false. Set the endpoint and headers to the values your backend documents, and pick the HTTP or gRPC exporter that matches its protocol.\"},\"name\":\"How do you trace LangChain without LangSmith?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You don't need a LangSmith account or API key to run LangChain. LangSmith tracing is controlled by configuration such as LANGSMITH_TRACING, so leave that unset or false. To keep a record of runs anyway, add the OpenInference LangChain instrumentor and point an OTLP exporter at a backend you choose.\"},\"name\":\"Do you need a LangSmith API key to run LangChain?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"This setup works with any backend that accepts standard OTLP, since the instrumentor and exporter need no mcpd package. Change the endpoint and headers to the values your backend documents. Pick the HTTP or gRPC exporter to match the protocol it accepts.\"},\"name\":\"Does this OTLP setup work with backends besides mcpd?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q28865\",\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q4781495\",\"@type\":\"Thing\",\"description\":\"unique user identifier\",\"name\":\"API key\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API_key\",\"https://www.wikidata.org/wiki/Q4781495\",\"https://www.google.com/search?kgmid=/m/05s_jbn\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2005\",\"@type\":\"Thing\",\"description\":\"high-level programming language\",\"name\":\"JavaScript\",\"sameAs\":[\"https://en.wikipedia.org/wiki/JavaScript\",\"https://www.wikidata.org/wiki/Q2005\",\"https://www.google.com/search?kgmid=/m/02p97\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q845566\",\"@type\":\"Thing\",\"description\":\"process of finding and resolving defects or problems within a computer program\",\"name\":\"Debugging\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Debugging\",\"https://www.wikidata.org/wiki/Q845566\",\"https://www.google.com/search?kgmid=/m/01vtxk\"]}],\"name\":\"How to run LangChain tracing without LangSmith\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/4L6yVvK5ZQi85DzZ8jtD7J-nJbPsuM_3.webp\"},\"url\":\"https://mcpd.sh/blog/langchain-tracing-without-langsmith\"},{\"@id\":\"https://mcpd.sh/blog/langchain-tracing-without-langsmith#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q117340550\"},{\"@id\":\"https://www.wikidata.org/wiki/Q165194\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"OpenInference LangChain Instrumentation\",\"url\":\"https://github.com/Arize-ai/openinference/tree/main/python/instrumentation/openinference-instrumentation-langchain\"},{\"@type\":\"CreativeWork\",\"name\":\"Trace without setting environment variables - Docs by LangChain\",\"url\":\"https://docs.langchain.com/langsmith/trace-without-env-vars\"},{\"@type\":\"CreativeWork\",\"name\":\"How do I disable or toggle LangSmith tracing during execution?\",\"url\":\"https://kb.langchain.com/articles/2491399069-how-do-i-disable-or-toggle-langsmith-tracing-during-execution\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd docs\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd docs\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"Pricing · mcpd\",\"url\":\"https://mcpd.sh/pricing\"},{\"@type\":\"CreativeWork\",\"name\":\"Trace LangChain agents (Python and JS/TS)\",\"url\":\"https://docs.langchain.com/langsmith/trace-with-langchain\"}],\"dateModified\":\"2026-12-28\",\"datePublished\":\"2026-12-28\",\"description\":\"Need LangChain tracing without LangSmith? Turn its tracer off and send OpenTelemetry spans to a backend you choose, self-hosted or hosted. Get the 5 steps.\",\"headline\":\"How to run LangChain tracing without LangSmith\",\"image\":\"https://api.birchseek.com/m/4L6yVvK5ZQi85DzZ8jtD7J-nJbPsuM_3.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/langchain-tracing-without-langsmith#webpage\"},\"keywords\":[\"langchain tracing without langsmith\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/langchain-tracing-without-langsmith#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q28865\"},{\"@id\":\"https://www.wikidata.org/wiki/Q4781495\"},{\"@id\":\"https://www.wikidata.org/wiki/Q364\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2005\"},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"},{\"@id\":\"https://www.wikidata.org/wiki/Q845566\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1238},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"large language model company\",\"name\":\"LlamaIndex\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LlamaIndex\",\"https://www.wikidata.org/wiki/Q125446413\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - langchain
  - llm tracing
  - opentelemetry
  - openinference
  - self-hosting
title: How to run LangChain tracing without LangSmith
---

**For LangChain tracing without LangSmith, leave `LANGSMITH_TRACING` and the older `LANGCHAIN_TRACING_V2` unset or `false`, instrument your app with [`openinference-instrumentation-langchain`](https://github.com/Arize-ai/openinference/tree/main/python/instrumentation/openinference-instrumentation-langchain), and export OTLP spans to a self-hosted or hosted backend you choose. You don't need a LangSmith account or API key, because the OpenTelemetry exporter sends each trace straight to that backend.**

Your LangChain or LangGraph agent loops on one tool, or a run costs more than you expected. You need to see what the model received at each step, but you don't want another vendor account, or your prompts can't leave your network.

With the setup below running, you can open the step that explains a failure and read its input, output, tokens and cost. A platform team can record the same run on a backend inside its own network.

> **Key Takeaways**
> - Check deployment config and `.env` files for `LANGCHAIN_` variables as well as `LANGSMITH_` ones, since older settings are easy to miss.
> - Flush the OpenTelemetry tracer provider before a script or other short-lived process exits, or you can lose buffered spans.
> - Prompts and completions can contain personal data and secrets, so decide on redaction and retention before you store them.

## How to set up LangChain tracing without LangSmith

To set up LangChain tracing without LangSmith, turn LangSmith's tracer off and send OpenTelemetry spans to an OTLP backend. You need Python, plus Docker for the self-hosted route.

![Illustration for How to set up LangChain tracing without LangSmith](/blog/langchain-tracing-without-langsmith/image-1-fc35d88c9b74.webp)

1. Turn LangSmith tracing off. LangSmith's documentation lists [`LANGSMITH_TRACING` and `LANGSMITH_API_KEY`](https://docs.langchain.com/langsmith/trace-without-env-vars) among its tracing variables. Clear the older `LANGCHAIN_` names too:

   ```shell
   export LANGSMITH_TRACING=false
   export LANGCHAIN_TRACING_V2=false
   unset LANGSMITH_API_KEY LANGCHAIN_API_KEY
   ```

 Code can also turn tracing on, so search yours for `LangChainTracer` and `tracing_context(enabled=True)`. LangChain's support site recommends the [tracing context manager](https://kb.langchain.com/articles/2491399069-how-do-i-disable-or-toggle-langsmith-tracing-during-execution) for toggling tracing at runtime.

2. Start a backend and install the packages. This runs mcpd on your machine:

   ```shell
   docker run --rm -d -p 4317:4317 -v mcpd-data:/data ghcr.io/loruorg/mcpd
   pip install langchain-core openinference-instrumentation-langchain opentelemetry-sdk opentelemetry-exporter-otlp-proto-http
   export OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4317
   ```

 You should see the interface at `http://localhost:4317`.

 For hosted storage, create a project key at `https://mcpd.sh/app` and use `https://api.mcpd.sh` as the endpoint. Put the key header in `OTEL_EXPORTER_OTLP_HEADERS` as `name=value`. The [mcpd OpenTelemetry setup docs](https://mcpd.sh/docs/opentelemetry) cover the header.

3. Save this as `app.py`. It calls one tool, so you can test tracing without a model key:

   ```python
   from openinference.instrumentation.langchain import LangChainInstrumentor
   from opentelemetry.exporter.otlp.proto.http.trace_exporter import OTLPSpanExporter
   from opentelemetry.sdk.trace import TracerProvider
   from opentelemetry.sdk.trace.export import BatchSpanProcessor
   from langchain_core.tools import tool

   provider = TracerProvider()
   provider.add_span_processor(BatchSpanProcessor(OTLPSpanExporter()))
   LangChainInstrumentor().instrument(tracer_provider=provider)

   @tool
   def multiply(a: int, b: int) -> int:
       """Multiply two numbers."""
       return a * b

   print(multiply.invoke({"a": 6, "b": 7}))
   provider.force_flush()
   ```

 The imported exporter uses HTTP with protobuf. The final line sends any batched spans before the script exits.

4. Run `python app.py`. It prints `42`, and a `multiply` tool span appears in the interface. If the span is missing, check these in order:

 - **Endpoint:** `OTEL_EXPORTER_OTLP_ENDPOINT` is set in the same shell that runs `app.py`.
 - **Protocol:** the backend accepts HTTP with protobuf, which this exporter sends.
 - **Authentication:** the key header is present if your backend needs one.
 - **Export errors:** the terminal shows no failed export after the script runs.

5. Replace the tool call with your agent's `invoke` once the test span arrives.

## Where do the spans go, and what does a looping run show?

Your spans go to the mcpd daemon your OTLP exporter points at, self-hosted or hosted, and a looping run shows the same tool span repeating under one trace.

A span is a timed record of one step, like one line on an itemised receipt. Open the run at `http://localhost:4317` if you self-host, or in the hosted app.

When an agent calls a `search` tool again and again, work through the trace in this order:

1. Expand the nested model and tool spans.
2. Compare the inputs of the repeated `search` spans.
3. Read the model completion before each one to see why it asked again.
4. Check duration, tokens and cost to find where the spike starts.

If you don't know which run failed, you can [find the bad agent run](https://mcpd.sh/blog/find-one-bad-agent-run) by filtering or searching.

For blank token counts, see [why input tokens go missing](https://mcpd.sh/blog/input-tokens-missing). A blank cost can mean the price book lacks your model: mcpd's cost docs say [an unknown model has no cost](https://mcpd.sh/docs/cost), which differs from zero.

Set up redaction before you send real prompts. mcpd's privacy docs say [redaction runs before the write](https://mcpd.sh/docs/privacy), and you can drop, mask, partially hide or hash values with a key. Set retention in days too.

Self-hosting is free, according to [mcpd's pricing page](https://mcpd.sh/pricing). The hosted Free plan costs $0 for 100,000 events a month, with data kept 30 days. [Read the quickstart](https://mcpd.sh/docs/quickstart) to send your first run.

## Which kind of LangChain tracing without LangSmith do you need?

The kind of LangChain tracing without LangSmith you need depends on what you want to keep: console output suits quick local debugging, and OpenTelemetry export suits searchable production traces.

| Option | Where the output goes | What you still have to handle |
| --- | --- | --- |
| `set_debug`, verbose mode or `ConsoleCallbackHandler` | Your terminal, while you watch | No stored, searchable record of last night's looping tool call |
| Custom handler built on `BaseCallbackHandler` | Your own code, as callback events | Storage, a way to view runs, and redaction |
| OpenTelemetry export | The OTLP backend you choose | Backend choice, retention and redaction settings |

A custom handler makes most sense when you already have somewhere to store and view runs.

OpenTelemetry sends spans to another system. Search, retention and redaction then depend on the backend and how you configure it. Our comparison of [open-source LangSmith alternatives](https://mcpd.sh/blog/langsmith-alternative-open-source) covers the choices.

You can also turn tracing off altogether, but a failed production run then leaves no LangSmith trace to open. To pause LangSmith only around certain code, use the [tracing context manager](https://kb.langchain.com/articles/2491399069-how-do-i-disable-or-toggle-langsmith-tracing-during-execution) that LangChain's support article recommends for toggling it at run time.

LangSmith is the better choice if your team wants tracing from LangChain's own vendor, with [native LangChain integration](https://docs.langchain.com/langsmith/trace-with-langchain) for Python and JavaScript.

## Frequently asked questions

### Do you need a LangSmith API key to run LangChain?

LangChain runs without a LangSmith account or API key. LangSmith tracing is controlled by [configuration such as `LANGSMITH_TRACING`](https://docs.langchain.com/langsmith/trace-without-env-vars), so leave that unset or `false`. To keep a record of runs anyway, add the OpenInference LangChain instrumentor and an OTLP exporter.

### Does this OTLP setup work with backends besides mcpd?

This setup works with any backend that accepts standard OTLP, since the instrumentor and exporter need no mcpd package. Change the endpoint and headers to the values your backend documents. Pick the HTTP or gRPC exporter to match the protocol it accepts.

## Record your first LangChain run on your own backend

[Start free](https://mcpd.sh/app) on the hosted version of mcpd, or self-host the daemon if prompts must stay inside your network. For a shared cluster, follow the steps for [LLM tracing on Kubernetes](https://mcpd.sh/blog/llm-tracing-kubernetes).

Then work through one bad run:

1. Run the agent that misbehaves with the OpenInference instrumentor enabled.
2. Open its slowest or most expensive run.
3. Find the step where the time or money goes.
4. Read the exact input that step received.

Change the prompt or tool behind that step, run the agent again with tracing still on, and compare the two traces.

## Sources

[OpenInference LangChain Instrumentation](https://github.com/Arize-ai/openinference/tree/main/python/instrumentation/openinference-instrumentation-langchain) · [Trace without setting environment variables - Docs by…](https://docs.langchain.com/langsmith/trace-without-env-vars) · [How do I disable or toggle LangSmith tracing during…](https://kb.langchain.com/articles/2491399069-how-do-i-disable-or-toggle-langsmith-tracing-during-execution) · [Cost · mcpd docs](https://mcpd.sh/docs/cost) · [Privacy · mcpd docs](https://mcpd.sh/docs/privacy) · [Pricing · mcpd](https://mcpd.sh/pricing) · [Trace LangChain agents (Python and JS/TS)](https://docs.langchain.com/langsmith/trace-with-langchain)

Facts checked on 28 December 2026 against 7 sources.
