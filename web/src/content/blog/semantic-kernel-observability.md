---
description: Set up Semantic Kernel observability by enabling the GenAI diagnostics switch and setting an OTLP endpoint. Then trace a looping run to one span. Start free.
faq:
  - answer: "Trace-level logging is not the main route for seeing Semantic Kernel prompts. Semantic Kernel emits OpenTelemetry traces natively, and the sensitive GenAI diagnostics switch puts prompts and completions on the AI-connector spans, so Trace-level Microsoft.SemanticKernel logging isn't needed to see them."
    question: Do I still need Trace-level logging to see Semantic Kernel prompts?
  - answer: Semantic Kernel observability does not work in Java at the moment, because the official docs say it is not yet available for that language. The covered languages are .NET and Python. Java projects therefore fall outside the observability support the official documentation currently describes.
    question: Does Semantic Kernel observability work in Java?
  - answer: You can send the data to another backend, because mcpd forwards it as OTLP to any endpoint you choose. It ships with presets for Langfuse, LangSmith, Datadog, Honeycomb and Grafana. Those five presets cover specific backends, and the OTLP forwarding applies to any other endpoint as well.
    question: Can I send the data to another backend?
image: /blog/semantic-kernel-observability/featured-aec96806fc7b.webp
image_alt: Illustration for How to set up Semantic kernel observability with OTLP
publishDate: "2026-12-16"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/semantic-kernel-observability#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q135228377\",\"@type\":\"Thing\",\"description\":\"LLM integration library by Microsoft\",\"name\":\"Semantic Kernel\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q135228377\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q209867\",\"@type\":\"Thing\",\"description\":\"data and measurements transferred from a remote location to receiving equipment for monitoring\",\"name\":\"Telemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Telemetry\",\"https://www.wikidata.org/wiki/Q209867\",\"https://www.google.com/search?kgmid=/g/121m7wmb\"]}],\"datePublished\":\"2026-12-16\",\"description\":\"Set up Semantic Kernel observability by enabling the GenAI diagnostics switch and setting an OTLP endpoint. Then trace a looping run to one span. Start free.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Trace-level logging is not the main route for seeing Semantic Kernel prompts. Semantic Kernel emits OpenTelemetry traces natively, and the sensitive GenAI diagnostics switch puts prompts and completions on the AI-connector spans, so Trace-level Microsoft.SemanticKernel logging isn't needed to see them.\"},\"name\":\"Do I still need Trace-level logging to see Semantic Kernel prompts?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Semantic Kernel observability does not work in Java at the moment, because the official docs say it is not yet available for that language. The covered languages are .NET and Python. Java projects therefore fall outside the observability support the official documentation currently describes.\"},\"name\":\"Does Semantic Kernel observability work in Java?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can send the data to another backend, because mcpd forwards it as OTLP to any endpoint you choose. It ships with presets for Langfuse, LangSmith, Datadog, Honeycomb and Grafana. Those five presets cover specific backends, and the OTLP forwarding applies to any other endpoint as well.\"},\"name\":\"Can I send the data to another backend?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\",\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q949532\",\"@type\":\"Thing\",\"description\":\"chronological record of computer operations\",\"name\":\"Logging\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Logging_(computing)\",\"https://www.wikidata.org/wiki/Q949532\",\"https://www.google.com/search?kgmid=/m/02qxqnj\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2283\",\"@type\":\"Organization\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q117246174\",\"@type\":\"Thing\",\"description\":\"artificial intelligence model capable of generating content in response to a prompt\",\"name\":\"Generative AI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Generative_AI\",\"https://www.wikidata.org/wiki/Q117246174\",\"https://www.google.com/search?kgmid=/g/11khkg2rwf\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\",\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]}],\"name\":\"How to set up Semantic kernel observability with OTLP\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/g8qdezIflZ61C_DFtu-SfvroWPTk8dlI.webp\"},\"url\":\"https://mcpd.sh/blog/semantic-kernel-observability\"},{\"@id\":\"https://mcpd.sh/blog/semantic-kernel-observability#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q135228377\"},{\"@id\":\"https://www.wikidata.org/wiki/Q209867\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Semantic Kernel Observability - Monitor AI Orchestration\",\"url\":\"https://signoz.io/docs/semantic-kernel-observability/\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"Observability in Semantic Kernel | Microsoft Learn\",\"url\":\"https://learn.microsoft.com/en-us/semantic-kernel/concepts/enterprise-readiness/observability/telemetry-with-console\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd privacy docs\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"Alerting · mcpd\",\"url\":\"https://mcpd.sh/docs/alerting\"},{\"@type\":\"CreativeWork\",\"name\":\"Observability in Semantic Kernel | Microsoft Learn\",\"url\":\"https://learn.microsoft.com/en-us/semantic-kernel/concepts/enterprise-readiness/observability/\"},{\"@type\":\"CreativeWork\",\"name\":\"Forwarding · mcpd\",\"url\":\"https://mcpd.sh/docs/forwarding\"}],\"dateModified\":\"2026-12-16\",\"datePublished\":\"2026-12-16\",\"description\":\"Set up Semantic Kernel observability by enabling the GenAI diagnostics switch and setting an OTLP endpoint. Then trace a looping run to one span. Start free.\",\"headline\":\"How to set up Semantic kernel observability with OTLP\",\"image\":\"https://api.birchseek.com/m/g8qdezIflZ61C_DFtu-SfvroWPTk8dlI.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/semantic-kernel-observability#webpage\"},\"keywords\":[\"semantic kernel observability\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/semantic-kernel-observability#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\"},{\"@id\":\"https://www.wikidata.org/wiki/Q949532\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2283\"},{\"@id\":\"https://www.wikidata.org/wiki/Q117246174\"},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1153},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - semantic kernel
  - observability
  - opentelemetry
  - otlp
  - llm tracing
  - function calling
title: How to set up Semantic kernel observability with OTLP
---

**Semantic Kernel observability is an opt-in switch plus an OTLP endpoint. Enable the GenAI diagnostics switch, then set `OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh` with a project key, and each run appears in the mcpd interface as a span tree. Semantic Kernel's [OpenTelemetry logs, traces and metrics](https://signoz.io/docs/semantic-kernel-observability/) arrive with no mcpd package, vendor SDK or third-party instrumentor.**

A Semantic Kernel app that behaves in testing can give a wrong answer in production, loop on one plugin function or run up a larger bill. The console shows only fragments. It shows you the telemetry shape, but it can't find one bad run out of thousands.

With the switch on and the exporter configured, you can send a run to a backend and read its prompt, completion, tokens, latency and cost.

> **Key Takeaways**
> - Prompts and completions stay out of spans until you enable the [sensitive diagnostics switch](https://learn.microsoft.com/en-us/semantic-kernel/concepts/enterprise-readiness/observability/telemetry-with-console), `EnableOTelDiagnosticsSensitive` in. NET.
> - Full-text search finds a run by the model's words only if completions were captured.
> - Configure redaction and retention before you turn on the sensitive switch.

## What does Semantic Kernel observability emit without extra libraries?

Semantic Kernel emits traces, metrics and logs natively through OpenTelemetry: spans for kernel functions and AI model calls, metrics for function invocations and token usage, and log records. A backend that accepts OTLP shows those spans as a tree per run, with model, tokens and latency.

![Illustration for What does Semantic Kernel observability emit without extra libraries?](/blog/semantic-kernel-observability/image-1-cd54d1b011f8.webp)

The traces come from the activity source `Microsoft.SemanticKernel`, which [Microsoft's console walkthrough](https://learn.microsoft.com/en-us/semantic-kernel/concepts/enterprise-readiness/observability/telemetry-with-console) registers with `AddSource("Microsoft.SemanticKernel*")`.

AI-connector spans carry `gen_ai.*` attributes such as `gen_ai.operation.name`, `gen_ai.request.model` and `gen_ai.usage.input_tokens`.

In the backend, the run is the root. Function-invocation spans nest beneath it, and model-call spans sit under those. The [mcpd concepts page](https://mcpd.sh/docs/concepts) defines the run, trace and span vocabulary for reading the tree.

## How do you set up Semantic Kernel observability with OpenTelemetry?

Semantic Kernel observability with OpenTelemetry needs two things: the GenAI diagnostics switch turned on, and an OTLP exporter pointed at an endpoint that collects the spans.

1. **Enable the diagnostics.** You need Semantic Kernel with a chat connector and a project key from the hosted version at [mcpd.sh/app](https://mcpd.sh/app). In.NET, call `AppContext.SetSwitch("Microsoft.SemanticKernel.Experimental.GenAI.EnableOTelDiagnostics", true)` before you build the kernel, and add the `Microsoft.SemanticKernel*` source to your tracer. In Python, set `SEMANTICKERNEL_EXPERIMENTAL_GENAI_ENABLE_OTEL_DIAGNOSTICS=true`.

 Only the sensitive variants add prompts and completions. The [Microsoft Learn console page](https://learn.microsoft.com/en-us/semantic-kernel/concepts/enterprise-readiness/observability/telemetry-with-console) names `Microsoft.SemanticKernel.Experimental.GenAI.EnableOTelDiagnosticsSensitive` for. NET and `SEMANTICKERNEL_EXPERIMENTAL_GENAI_ENABLE_OTEL_DIAGNOSTICS_SENSITIVE` for Python. The step works when a console exporter prints model-call spans with `gen_ai.*` attributes.

2. **Point the OTLP exporter at the endpoint.** Both SDKs read the standard variables, so no mcpd package or vendor SDK is involved. Use `http/protobuf`, which the. NET and Python exporters both support, and add the project key header in `OTEL_EXPORTER_OTLP_HEADERS` exactly as the [mcpd OpenTelemetry docs](https://mcpd.sh/docs/opentelemetry) print it.

   ```shell
   export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
   export OTEL_EXPORTER_OTLP_PROTOCOL=http/protobuf
   export SEMANTICKERNEL_EXPERIMENTAL_GENAI_ENABLE_OTEL_DIAGNOSTICS=true
   ```

 In.NET, `AddOtlpExporter()` picks these up. In Python, register the exporter once at startup:

   ```python
   from opentelemetry import trace
   from opentelemetry.sdk.trace import TracerProvider
   from opentelemetry.sdk.trace.export import BatchSpanProcessor
   from opentelemetry.exporter.otlp.proto.http.trace_exporter import OTLPSpanExporter

   provider = TracerProvider()
   provider.add_span_processor(BatchSpanProcessor(OTLPSpanExporter()))
   trace.set_tracer_provider(provider)
   ```

 Run one prompt, and a new run appears in the project within seconds. If no run shows up, the header's usually wrong.

3. **Decide on sensitive data.** Turn the sensitive switch on only where you've configured redaction (drop, mask, partial or keyed hash) and a retention period in days. The [mcpd privacy docs](https://mcpd.sh/docs/privacy) give the reason: "Redaction runs before the write, because a secret deleted afterwards was still written down." To check, send a test prompt containing an email address: it should arrive masked.

4. **Open the run and read it.** The root span holds the whole run, and each model call is a child span. Read the exact prompt and completion on the step, the input and output token counts from `gen_ai.usage.*`, and latency from the span duration. Then search for a phrase the model said to confirm that full-text search finds the run.

The [mcpd quickstart](https://mcpd.sh/docs/quickstart) covers the same route from a blank project.

## How do you trace a function-calling loop or cost spike to one span?

You trace a function-calling loop or cost spike to one span by finding the run, reading its span tree, then reading the tokens and cost on each repeated model call.

A typical case: auto function invocation is on, and the agent has a plugin function called `get_order_status`. The model calls it again and again with the same arguments, then gives a wrong answer, and the run costs more than usual.

1. **Find the run.** Filter by cost or errors, or search the text of the wrong answer. Full-text search runs over the payload, so it finds a run by what the model said as well as by labels. It won't find anything if completions weren't captured, so enable the sensitive diagnostics switch first.

2. **Read the span tree.** Open the run and expand the auto-invocation span. The same `get_order_status` function-invocation span repeats as siblings.
 
3. **Read the tokens on each model call.** If every tool result is appended to the chat history, prompt tokens rise on each call. The last call in the loop is usually the most expensive.

4. **Read the cost.** An unknown model has no cost, not a cost of zero, so a blank cost means the model is missing from the price book. You can supply your own.

5. **Score the pattern.** The deterministic scorers `no_tool_loop` and `tool_efficiency` flag a looping run without a judge model.

To hear about the next loop first, set [mcpd monitors](https://mcpd.sh/docs/alerting) on `cost`, `error_rate` and `latency_p95`. They are evaluated every 60 seconds, latch, fire once, resolve only on a real reading and call your webhook.

When a user complaint arrives without a trace id, [finding one bad agent run](https://mcpd.sh/blog/find-one-bad-agent-run) walks through the search from the complaint to the run.

## Frequently asked questions

### Do I still need Trace-level logging to see Semantic Kernel prompts?

Not for prompts and completions. Semantic Kernel emits OpenTelemetry traces natively, and according to [Microsoft's observability docs](https://learn.microsoft.com/en-us/semantic-kernel/concepts/enterprise-readiness/observability/telemetry-with-console), the sensitive GenAI diagnostics switch puts prompts and completions on the AI-connector spans, so Trace-level `Microsoft.SemanticKernel` logging isn't needed to see them.

### Does Semantic Kernel observability work in Java?

No. The official docs say it is not yet available for Java, so. NET and Python are the covered languages.

### Can I send the data to another backend?

Yes. [mcpd forwarding](https://mcpd.sh/docs/forwarding) sends data as OTLP to any endpoint, with presets for Langfuse, LangSmith, Datadog, Honeycomb and Grafana.

## Send your first Semantic Kernel run to mcpd

Run one prompt with the diagnostics switch on and the exporter pointed at `https://api.mcpd.sh`, using the key from your project settings. Once that run opens, configure redaction and retention, then turn on the sensitive switch so search can find runs by what the model said.

Before the next release, add monitors on `cost` and `error_rate` so a looping plugin reaches your webhook before it reaches your bill.

## Sources

[Semantic Kernel Observability - Monitor AI Orchestration](https://signoz.io/docs/semantic-kernel-observability/) · [Observability in Semantic Kernel | Microsoft Learn](https://learn.microsoft.com/en-us/semantic-kernel/concepts/enterprise-readiness/observability/telemetry-with-console) · [mcpd privacy docs](https://mcpd.sh/docs/privacy) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [Alerting · mcpd](https://mcpd.sh/docs/alerting) · [Observability in Semantic Kernel | Microsoft Learn](https://learn.microsoft.com/en-us/semantic-kernel/concepts/enterprise-readiness/observability/) · [Forwarding · mcpd](https://mcpd.sh/docs/forwarding)
