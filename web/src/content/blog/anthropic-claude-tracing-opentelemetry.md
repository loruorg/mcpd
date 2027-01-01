---
description: Need Claude traces? Anthropic Claude tracing with OpenTelemetry works via SDK, API or Agent SDK spans. Compare the three routes and find the failing step.
faq:
  - answer: "Claude tracing is generally available on the Claude Platform, including Claude Platform on AWS and Anthropic-managed Claude models on Google Cloud. It works with any OpenTelemetry-compatible tool, and Anthropic's partners provide more than 20 setup guides, so you can keep a compatible backend that you already run."
    question: Does Claude tracing work on AWS and Google Cloud?
  - answer: "You can see each Claude request inside your application's own traces, linked to the user or feature that sent it. With the Anthropic SDK, start a span in your request handler and call Claude inside it, so the SDK's spans nest under yours. You can also track token usage and errors by end user."
    question: Can I link Claude spans to my app and users?
  - answer: The Claude API can trace Managed Agents sessions with OpenTelemetry, along with Messages API requests and tool uses. You can send Managed Agents traces to any OTel tool and follow each step your agent takes. Claude Platform tracing also covers Message Batches API requests and follows tool use into your MCP servers.
    question: Are Claude Managed Agents sessions traced?
image: /blog/anthropic-claude-tracing-opentelemetry/featured-d2c6307e4128.webp
image_alt: Illustration for How to set up anthropic claude OpenTelemetry tracing
publishDate: "2026-12-31"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/anthropic-claude-tracing-opentelemetry#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q118876059\",\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q116758847\",\"@type\":\"Organization\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]}],\"dateModified\":\"2027-01-01\",\"datePublished\":\"2026-12-31\",\"description\":\"Need Claude traces? Anthropic Claude tracing with OpenTelemetry works via SDK, API or Agent SDK spans. Compare the three routes and find the failing step.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Claude tracing is generally available on the Claude Platform, including Claude Platform on AWS and Anthropic-managed Claude models on Google Cloud. It works with any OpenTelemetry-compatible tool, and Anthropic's partners provide more than 20 setup guides, so you can keep a compatible backend that you already run.\"},\"name\":\"Does Claude tracing work on AWS and Google Cloud?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can see each Claude request inside your application's own traces, linked to the user or feature that sent it. With the Anthropic SDK, start a span in your request handler and call Claude inside it, so the SDK's spans nest under yours. You can also track token usage and errors by end user.\"},\"name\":\"Can I link Claude spans to my app and users?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The Claude API can trace Managed Agents sessions with OpenTelemetry, along with Messages API requests and tool uses. You can send Managed Agents traces to any OTel tool and follow each step your agent takes. Claude Platform tracing also covers Message Batches API requests and follows tool use into your MCP servers.\"},\"name\":\"Are Claude Managed Agents sessions traced?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q209867\",\"@type\":\"Thing\",\"description\":\"data and measurements transferred from a remote location to receiving equipment for monitoring\",\"name\":\"Telemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Telemetry\",\"https://www.wikidata.org/wiki/Q209867\",\"https://www.google.com/search?kgmid=/g/121m7wmb\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\",\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q133436854\",\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q138457287\",\"@type\":\"Thing\",\"description\":\"AI-based tool made by Anthropic\",\"name\":\"Claude Code\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_Code\",\"https://www.wikidata.org/wiki/Q138457287\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q18350420\",\"@type\":\"Organization\",\"description\":\"American technology company\",\"name\":\"Databricks\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Databricks\",\"https://www.wikidata.org/wiki/Q18350420\",\"https://www.google.com/search?kgmid=/m/0120wgnc\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\",\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q189053\",\"@type\":\"Thing\",\"description\":\"type of computer interface based on entering text commands and viewing text output\",\"name\":\"Command-line interface\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Command-line_interface\",\"https://www.wikidata.org/wiki/Q189053\",\"https://www.google.com/search?kgmid=/m/01yzs\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q8777\",\"@type\":\"Thing\",\"description\":\"application-layer protocol for transferring web resources\",\"name\":\"HTTP\",\"sameAs\":[\"https://en.wikipedia.org/wiki/HTTP\",\"https://www.wikidata.org/wiki/Q8777\",\"https://www.google.com/search?kgmid=/m/03hgt\"]}],\"name\":\"How to set up Anthropic Claude OpenTelemetry tracing\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/HvvxzUWvAJOy9InCcDLgQgTQk_VPVCRM.webp\"},\"url\":\"https://mcpd.sh/blog/anthropic-claude-tracing-opentelemetry\"},{\"@id\":\"https://mcpd.sh/blog/anthropic-claude-tracing-opentelemetry#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q118876059\"},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"},{\"@id\":\"https://www.wikidata.org/wiki/Q116758847\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Observability with OpenTelemetry - Claude Code Docs\",\"url\":\"https://code.claude.com/docs/en/agent-sdk/observability\"},{\"@type\":\"CreativeWork\",\"name\":\"Trace agents with OpenTelemetry on the Claude Platform\",\"url\":\"https://claude.com/resources/articles/agent-observability-on-the-claude-platform\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry tracing for the Claude API - Claude Platform Docs\",\"url\":\"https://platform.claude.com/docs/en/manage-claude/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"Set up OpenTelemetry with the Anthropic SDK - Claude Platform Docs\",\"url\":\"https://platform.claude.com/docs/en/manage-claude/opentelemetry/sdk\"},{\"@type\":\"CreativeWork\",\"name\":\"Send Claude traces to Azure Databricks with OpenTelemetry\",\"url\":\"https://learn.microsoft.com/en-us/azure/databricks/ai-gateway/trace-claude-requests\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd pricing\",\"url\":\"https://mcpd.sh/pricing\"}],\"dateModified\":\"2027-01-01\",\"datePublished\":\"2026-12-31\",\"description\":\"Need Claude traces? Anthropic Claude tracing with OpenTelemetry works via SDK, API or Agent SDK spans. Compare the three routes and find the failing step.\",\"headline\":\"How to set up Anthropic Claude OpenTelemetry tracing\",\"image\":\"https://api.birchseek.com/m/HvvxzUWvAJOy9InCcDLgQgTQk_VPVCRM.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/anthropic-claude-tracing-opentelemetry#webpage\"},\"keywords\":[\"anthropic claude tracing opentelemetry\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/anthropic-claude-tracing-opentelemetry#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q209867\"},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\"},{\"@id\":\"https://www.wikidata.org/wiki/Q133436854\"},{\"@id\":\"https://www.wikidata.org/wiki/Q138457287\"},{\"@id\":\"https://www.wikidata.org/wiki/Q18350420\"},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\"},{\"@id\":\"https://www.wikidata.org/wiki/Q189053\"},{\"@id\":\"https://www.wikidata.org/wiki/Q8777\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":2700},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"large language model company\",\"name\":\"LlamaIndex\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LlamaIndex\",\"https://www.wikidata.org/wiki/Q125446413\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - claude
  - opentelemetry
  - llm tracing
  - agent sdk
  - observability
title: How to set up Anthropic Claude OpenTelemetry tracing
updatedDate: "2027-01-01"
---

**Anthropic Claude tracing with OpenTelemetry has three routes. The [Anthropic SDK](https://platform.claude.com/docs/en/manage-claude/opentelemetry/sdk) emits client spans inside your application, which your exporter sends on, while the [Claude API](https://claude.com/resources/articles/agent-observability-on-the-claude-platform) can send traces of Messages API requests from Anthropic's side. The Agent SDK exports its own traces, metrics and log events.**

Your Claude agent gives a wrong answer in production, repeats a tool call or costs far more than usual. Your application log shows that something ran, but it doesn't show what the model received.

A Claude trace records [spans](https://platform.claude.com/docs/en/manage-claude/opentelemetry), each one a step such as a model request or tool use. Whether you're a solo operator chasing one bad run or a platform team whose data must stay on its own network, you can pick a route, export those spans and find the step that explains the failure.

> **Key Takeaways**
> - Claude Platform OpenTelemetry tracing is generally available as of 16 December 2026. [Agent SDK and Claude Code traces](https://code.claude.com/docs/en/agent-sdk/observability) are in beta and need `CLAUDE_CODE_ENHANCED_TELEMETRY_BETA=1`.
> - A trace holding only metadata can't explain a wrong answer, so check your content capture settings early.
> - When SDK and API spans describe the same request, count its tokens once.
> - For a private backend, start with SDK spans, which your own application exports.

## SDK, server or Agent SDK spans: which do you need?

Use Anthropic SDK spans to see requests inside your application's traces, Claude API server spans to trace from Anthropic's side, and Agent SDK or Claude Code telemetry to follow an agent's run.

![Illustration for SDK, server or Agent SDK spans: which do you need?](/blog/anthropic-claude-tracing-opentelemetry/image-1-429255e2738b.webp)

| Criterion | Anthropic SDK | Claude API destination | Agent SDK or Claude Code |
| --- | --- | --- | --- |
| Records | Requests, tool runner tool uses | Messages API requests, Managed Agents sessions | Tool calls, model requests, tokens, failures |
| Sends from | Your application | Anthropic's side | Your infrastructure |
| Signals | Spans | Spans | Traces, metrics, log events |
| Private-network backend | Yes, if your app reaches it | Needs outside access | Yes, if your agent's host reaches it |

Anthropic's [SDK setup page](https://platform.claude.com/docs/en/manage-claude/opentelemetry/sdk) says the SDK can emit "a span for each request that it sends and each tool use that the tool runner runs." Your application's OpenTelemetry exporter sends those spans to your backend. Choose this route to link each request to the code and feature that sent it.

For server-side tracing, the [Claude API tracing docs](https://platform.claude.com/docs/en/manage-claude/opentelemetry) list Messages API requests, tool uses and Managed Agents sessions as traceable through the API and SDK. A Claude API destination suits Managed Agents sessions best, provided Anthropic can reach your backend.

The [Agent SDK observability docs](https://code.claude.com/docs/en/agent-sdk/observability) describe exporting which tools the agent called, model request duration, tokens spent and failures. Agent SDK or Claude Code telemetry is the best fit for debugging which tools an agent ran and where it failed.

If your platform team keeps its backend on a private network, check the sending side first. SDK and Agent SDK telemetry leaves from your own systems. Claude API server spans come from Anthropic, so the receiving endpoint has to accept traffic from outside your network.

On availability, Anthropic's [December 16, 2026 update](https://claude.com/resources/articles/agent-observability-on-the-claude-platform) says OpenTelemetry tracing is generally available on the Claude Platform, "including Claude Platform on AWS and Claude Models on Google Cloud (Anthropic managed)." Check the tracing docs for the exact scope of your route.

## How do you set up Anthropic Claude tracing with OpenTelemetry in the SDK?

You set up Anthropic Claude tracing with OpenTelemetry in three moves. Run a backend that accepts OTLP (OpenTelemetry's export protocol), register an exporter in your app, then make one request.

 1. Start the mcpd daemon with `docker run --rm -p 4317:4317 ghcr.io/loruorg/mcpd`.

 The daemon is running when http://localhost:4317 opens in your browser.

2. Install the latest Anthropic SDK with `pip install --upgrade anthropic`, as [Anthropic's SDK tracing setup](https://platform.claude.com/docs/en/manage-claude/opentelemetry/sdk) describes. Then run `pip install opentelemetry-sdk opentelemetry-exporter-otlp-proto-http`. Both commands should finish without errors.

3. Set `OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4317`. Export your Anthropic API key as `ANTHROPIC_API_KEY` too.

4. Save this script, which registers the tracer provider and propagator before making one call:

```python
from anthropic import Anthropic
from opentelemetry import trace
from opentelemetry.propagate import set_global_textmap
from opentelemetry.trace.propagation.tracecontext import TraceContextTextMapPropagator
from opentelemetry.sdk.trace import TracerProvider
from opentelemetry.sdk.trace.export import BatchSpanProcessor
from opentelemetry.exporter.otlp.proto.http.trace_exporter import OTLPSpanExporter

provider = TracerProvider()
provider.add_span_processor(BatchSpanProcessor(OTLPSpanExporter()))
trace.set_tracer_provider(provider)
set_global_textmap(TraceContextTextMapPropagator())

client = Anthropic()
client.messages.create(
    model="claude-opus-5-6",
    max_tokens=200,
    messages=[{"role": "user", "content": "Name one prime number."}],
)
provider.shutdown()
```

5. Run the script. The SDK uses the tracer provider that the script registers, so you don't need a separate setting. Keep `provider.shutdown()` at the end so a short script sends its queued spans before it exits.

6. Open http://localhost:4317 and select the new run. You should see a client span for your `claude-opus-5-6` request.

For each Messages API request, SDK tracing shows "the model, latency, and token usage," according to [Microsoft's Databricks documentation](https://learn.microsoft.com/en-us/azure/databricks/ai-gateway/trace-claude-requests). To read the prompt and reply too, turn on content capture before you run the script.

To use hosted mcpd, set `OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh` and pass your project key through `OTEL_EXPORTER_OTLP_HEADERS`. The script's exporter sends HTTP protobuf, and you don't need an mcpd package. The [mcpd OpenTelemetry ingestion docs](https://mcpd.sh/docs/opentelemetry) cover the key header, port and path.

## How do you export server spans and Agent SDK telemetry?

You export Claude API server spans by adding a custom destination on Anthropic's side, and you export Agent SDK telemetry by setting environment variables on the process that runs the agent.

### Server spans from the Claude API

A custom destination holds the URL and authentication header that Anthropic uses to reach your backend.

1. Confirm that your role lets you add a destination in the Claude Console or through the Admin API. If it doesn't, ask an organisation admin.
2. Check your backend against the rules in the [Claude API tracing docs](https://platform.claude.com/docs/en/manage-claude/opentelemetry) for URL, reachability, TLS, OTLP protocol, encoding and authentication headers. A `localhost` address won't receive these spans.

3. Create the custom destination with that URL and header. The saved destination should show the values you entered.

4. Send the test span, then search your backend for it. If it's missing, recheck the header and encoding first.

Before you choose mcpd as the destination, compare its endpoint, TLS, encoding and key header with each requirement.

### Agent SDK and Claude Code

The [Agent SDK observability guide](https://code.claude.com/docs/en/agent-sdk/observability) says the SDK can send traces, metrics and log events to "any backend that accepts the OpenTelemetry Protocol (OTLP)". With mcpd as that backend, the setup takes four steps.

1. Create a project key in mcpd, or start a self-hosted daemon using the [mcpd setup docs](https://mcpd.sh/docs).
2. Put your key's authentication header in `MCPD_OTLP_HEADERS`, in the format mcpd documents.
3. Set the variables in the shell that starts your agent. For a self-hosted daemon, replace the endpoint with its address:

```shell
export CLAUDE_CODE_ENABLE_TELEMETRY=1
export CLAUDE_CODE_ENHANCED_TELEMETRY_BETA=1
export OTEL_TRACES_EXPORTER=otlp
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_HEADERS="$MCPD_OTLP_HEADERS"
```

4. Run one prompt that calls a tool. A new trace in mcpd should show the model request and the tool call. If none arrives, check both `CLAUDE_CODE` flags, then the endpoint and protocol.

### Partner platforms and second backends

If your team has already standardised on one of Anthropic's partner platforms, sending traces straight to it may serve you better. Anthropic's announcement cites [setup guides from more than 20 partners](https://claude.com/resources/articles/agent-observability-on-the-claude-platform).

You can also keep a second backend. To put a collector between your agents and their backends, follow the steps for [an OpenTelemetry collector for LLM traces](https://mcpd.sh/blog/opentelemetry-collector-llm-traces).

## Why are prompts and completions missing from your spans?

Prompts and completions are usually missing from your Claude spans because content capture is something you switch on. A metadata-only trace can show which model ran, how long it took and how many tokens it used, without the words that went in or came out.

Anthropic's [Agent SDK observability docs](https://code.claude.com/docs/en/agent-sdk/observability) state the default: "The content your agent reads and writes is not recorded by default." An empty prompt field is therefore expected until you change the setting for your route.

### Content modes for SDK and API spans

Anthropic SDK and Claude API spans have their own content mode setting. Choose it using Anthropic's [Claude API tracing docs](https://platform.claude.com/docs/en/manage-claude/opentelemetry), and keep it separate from the Agent SDK's `OTEL_LOG_*` variables.

### Agent SDK content switches

- `OTEL_LOG_USER_PROMPTS=1` adds prompt text to the `claude_code.interaction` span and `claude_code.user_prompt` events.
- `OTEL_LOG_TOOL_DETAILS=1` adds tool input arguments, such as file paths and shell commands, to `claude_code.tool_result` events.

```shell
export OTEL_LOG_USER_PROMPTS=1
export OTEL_LOG_TOOL_DETAILS=1
```

### Redaction when the data arrives

Your content settings decide what leaves for the backend. If that backend is mcpd, you get a second control: [redaction runs before the write](https://mcpd.sh/docs/privacy), so a matched secret is handled before it reaches storage.

For personal data and retention periods, follow the steps for [AI agent tracing for audit compliance](https://mcpd.sh/blog/ai-agent-tracing-audit-compliance).

## How do you find the span behind a wrong answer or a loop?

You find the span behind a wrong answer or a loop by opening the run's trace and reading its model requests and tool calls in order. A trace is the record of one request through your system, and [each span is one step](https://platform.claude.com/docs/en/manage-claude/opentelemetry) in it.

The spans you get depend on the route. The Anthropic SDK covers the requests it sends and the tools its tool runner runs, so a tool that your own code calls needs its own span. For an agent's run, the [Agent SDK observability guide](https://code.claude.com/docs/en/agent-sdk/observability) lists which tools ran, how long each model request took, token spend and failures.

### Wrong answer

Open the model request span that produced the answer. With content capture on, read its input, including every tool result, then read the output.

A stale or empty tool result points to the tool. If the input is correct and the output isn't, check the prompt and why the model stopped.

### Repeated tool call

Compare the tool name and arguments across sibling tool spans, meaning those under the same parent. For example, if `search_orders` appears 3 times with `{"order_id": "A17"}`, read the result of the first call and the input of the next model request.

An empty result, an error message or a missing result tells you where to start fixing the [agent tool call loop](https://mcpd.sh/blog/agent-tool-call-loop). Different arguments on each call suggest the agent is searching, so read what each result returned.

### Cost spike

Sort runs by cost, or by total tokens if your backend shows no cost. In the most expensive run, find the model request where input tokens jumped. Look at what was new in that request, such as a tool result that returned a whole file.

### Keep the failure as a test

Save the bad run's input and the behaviour you expected as a dataset entry. Run each new version of your agent against it in CI, and fail the job when the result is worse, for instance when the same tool call repeats.

## How do you count tokens and cost without double counting?

You count Claude tokens without double counting by taking usage from one span layer only, either the SDK's client spans or the API's server spans, and noting which one in your query or dashboard.

Both layers can describe the same request. Microsoft's Databricks documentation lists token usage among the data that [Anthropic SDK tracing](https://learn.microsoft.com/en-us/azure/databricks/ai-gateway/trace-claude-requests) shows for each Messages API request. Anthropic says you can use Claude's traces to [track token spend](https://platform.claude.com/docs/en/manage-claude/opentelemetry) too.

If both spans report 1,000 input tokens for one request, a sum over every span gives you 2,000. Filter to the layer that covers all the requests you're billing for, then add.

Keep input, output and cache tokens in separate columns. Cache tokens are prompt text stored for reuse, and compaction tokens come from summarising a long conversation to shrink it. Before adding either to a total, confirm in Anthropic's field definitions whether the input or output figure already includes it.

A missing count can also skew totals, so check [why input tokens go missing](https://mcpd.sh/blog/input-tokens-missing) if a request shows none.

To get money, multiply each token type by that model's rate, then add the results. Keep your rates in a price book (a table of rates per model) and price each request once. Leave an unlisted model's cost empty, because a zero would make it look free.

The Agent SDK can also report [token usage and cost in its response stream](https://code.claude.com/docs/en/agent-sdk/observability). Label that figure separately from your backend's calculation and don't add the two.

Set a spend limit for alerts and a budget for each run, then [trace an LLM cost spike](https://mcpd.sh/blog/llm-cost-spike-root-cause) to its requests. To try it on your own agent, [follow the mcpd quickstart](https://mcpd.sh/docs/quickstart).

## Why is your Anthropic Claude OpenTelemetry tracing missing spans?

Claude traces go missing when your code never creates the spans, never delivers them, or sends them somewhere that can't accept them. Check the causes in this order.

1. Check that your app registers a tracer provider with an exporter before the first Claude request. Anthropic's [SDK tracing setup](https://platform.claude.com/docs/en/manage-claude/opentelemetry/sdk) says "Your application's OpenTelemetry exporter sends them to your observability platform," so add a console exporter and look for a printed span. If spans appear but sit outside your own trace across services, register the same propagator on both sides.

2. Compare the endpoint, path and protocol your exporter uses with what your backend expects. Fix any mismatch between HTTP and gRPC. For mcpd, check your values against its [OpenTelemetry ingestion docs](https://mcpd.sh/docs/opentelemetry).

3. Look at how a script, job or function exits. In Python, call `provider.force_flush()` and then `provider.shutdown()` before the process ends. For Agent SDK runs, read the response stream to its end and try a shorter `OTEL_TRACES_EXPORT_INTERVAL`, such as `1000` milliseconds.

4. For Agent SDK or Claude Code traces, print the environment the agent process receives. Set `CLAUDE_CODE_ENABLE_TELEMETRY=1`, `CLAUDE_CODE_ENHANCED_TELEMETRY_BETA=1` and `OTEL_TRACES_EXPORTER=otlp` there.

5. Run `claude --debug`, search the debug log for OTLP or export errors, and confirm receipt in your backend. A clean terminal doesn't prove that the CLI delivered anything.

6. For server spans, check your destination against every requirement in the [Claude API tracing docs](https://platform.claude.com/docs/en/manage-claude/opentelemetry). Replace a `localhost` or private address with one that Anthropic's side can reach, since the export doesn't start on your machine.

## Frequently asked questions

### Does Claude tracing work on AWS and Google Cloud?

Tracing is generally available on the Claude Platform, including [Claude Platform on AWS](https://claude.com/resources/articles/agent-observability-on-the-claude-platform) and Anthropic-managed Claude models on Google Cloud. It works with any OpenTelemetry-compatible tool, and Anthropic's partners provide more than 20 setup guides, so you can keep a compatible backend that you already run.

### Can I link Claude spans to my app and users?

You can see each request inside [your application's own traces](https://platform.claude.com/docs/en/manage-claude/opentelemetry), linked to the user or feature that sent it. With the [Anthropic SDK](https://platform.claude.com/docs/en/manage-claude/opentelemetry/sdk), start a span in your request handler and call Claude inside it, so the SDK's spans nest under yours. You can also track token usage and errors by end user.

### Are Claude Managed Agents sessions traced?

The Claude API can trace Managed Agents sessions with OpenTelemetry, along with Messages API requests and tool uses. You can send Managed Agents traces to any OTel tool and follow each step your agent takes. Claude Platform tracing also covers Message Batches API requests and [follows tool use into your MCP servers](https://mcpd.sh/blog/model-context-protocol-observability).

## Send one Claude run to a backend and read it

Start with one route and one run. Pick SDK spans for code you own, Claude API server spans if an admin can add a destination, or Agent SDK telemetry to follow an agent's run.

Export that run and open one model request. Check that it shows tokens and a cost before you send more traffic.

Keep content capture off until you know what your data policy allows. Then turn on only that much, repeat the request and read what reached the backend.

With mcpd, self-hosting is free with every feature. The hosted version has paid plans and a Free plan: [$0 for 100,000 events a month](https://mcpd.sh/pricing), with data kept 30 days.

[Start free](https://mcpd.sh/app), create a project key and send that first run to your new project.

## Sources

[Trace agents with OpenTelemetry on the Claude Platform](https://claude.com/resources/articles/agent-observability-on-the-claude-platform) · [Observability with OpenTelemetry - Claude Code Docs](https://code.claude.com/docs/en/agent-sdk/observability) · [OpenTelemetry tracing for the Claude API - Claude Platform…](https://platform.claude.com/docs/en/manage-claude/opentelemetry) · [Set up OpenTelemetry with the Anthropic SDK - Claude…](https://platform.claude.com/docs/en/manage-claude/opentelemetry/sdk) · [Send Claude traces to Azure Databricks with OpenTelemetry](https://learn.microsoft.com/en-us/azure/databricks/ai-gateway/trace-claude-requests) · [Privacy · mcpd](https://mcpd.sh/docs/privacy) · [mcpd pricing](https://mcpd.sh/pricing)

Facts checked on 28 December 2026 against 7 sources.
