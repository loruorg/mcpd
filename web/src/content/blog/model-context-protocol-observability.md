---
description: "MCP tool failures pass uptime checks, because isError results return HTTP 200. How to trace each call so one trace joins the server and the agent."
faq:
  - answer: "Point an OpenTelemetry exporter at a collector or at mcpd, record each tool call as a span with gen_ai.* attributes, carry traceparent from client to server, and mark isError results as errored spans."
    question: "How do I monitor an MCP server in production?"
  - answer: "Not with mcpd. It is a separate process, not a proxy, so nothing travels through it to reach a model or an MCP server."
    question: "Does observability add a failure point to the MCP path?"
  - answer: "mcpd mcp exposes find_runs, get_run and run_stats over stdio so an agent can read traces. Instrumenting MCP calls is the other direction: your spans go into mcpd."
    question: "What is the difference between mcpd mcp and instrumenting MCP calls?"
  - answer: "To standard error. The transports specification says the client may capture, forward or ignore them. Standard output is reserved for MCP messages."
    question: "Where do MCP server logs go over stdio?"
  - answer: "Yes. mcpd reads both gen_ai.* and OpenInference llm.* attributes, so you change only the exporter settings."
    question: "Can I use existing OpenTelemetry or OpenInference instrumentation?"
image: /blog/model-context-protocol-observability/featured-e4501582382a.webp
image_alt: "Illustration for Model context protocol observability: Trace MCP calls"
publishDate: "2026-11-10"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/model-context-protocol-observability#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q133436854\",\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]}],\"dateModified\":\"2027-01-02\",\"datePublished\":\"2026-11-10\",\"description\":\"MCP tool failures pass uptime checks, because isError results return HTTP 200. How to trace each call so one trace joins the server and the agent.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Point an OpenTelemetry exporter at a collector or at mcpd, record each tool call as a span with gen_ai.* attributes, carry traceparent from client to server, and mark isError results as errored spans.\"},\"name\":\"How do I monitor an MCP server in production?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Not with mcpd. It is a separate process, not a proxy, so nothing travels through it to reach a model or an MCP server.\"},\"name\":\"Does observability add a failure point to the MCP path?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"mcpd mcp exposes find_runs, get_run and run_stats over stdio so an agent can read traces. Instrumenting MCP calls is the other direction: your spans go into mcpd.\"},\"name\":\"What is the difference between mcpd mcp and instrumenting MCP calls?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"To standard error. The transports specification says the client may capture, forward or ignore them. Standard output is reserved for MCP messages.\"},\"name\":\"Where do MCP server logs go over stdio?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes. mcpd reads both gen_ai.* and OpenInference llm.* attributes, so you change only the exporter settings.\"},\"name\":\"Can I use existing OpenTelemetry or OpenInference instrumentation?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q28865\",\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q165194\",\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q1164443\",\"@type\":\"Thing\",\"description\":\"JSON-based wire protocol for remote procedure calls\",\"name\":\"JSON-RPC\",\"sameAs\":[\"https://en.wikipedia.org/wiki/JSON-RPC\",\"https://www.wikidata.org/wiki/Q1164443\",\"https://www.google.com/search?kgmid=/m/06wb0l\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q8777\",\"@type\":\"Thing\",\"description\":\"application-layer protocol for transferring web resources\",\"name\":\"HTTP\",\"sameAs\":[\"https://en.wikipedia.org/wiki/HTTP\",\"https://www.wikidata.org/wiki/Q8777\",\"https://www.google.com/search?kgmid=/m/03hgt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q978185\",\"@type\":\"Thing\",\"description\":\"programming language, superset of JavaScript that compiles to JavaScript\",\"name\":\"TypeScript\",\"sameAs\":[\"https://en.wikipedia.org/wiki/TypeScript\",\"https://www.wikidata.org/wiki/Q978185\",\"https://www.google.com/search?kgmid=/m/0n50hxv\"]}],\"name\":\"Model Context Protocol observability: Trace MCP calls\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/WtnGEZjjdZrt1Pk6fWFRbvZ1J-PPDHWg.webp\"},\"url\":\"https://mcpd.sh/blog/model-context-protocol-observability\"},{\"@id\":\"https://mcpd.sh/blog/model-context-protocol-observability#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q133436854\"},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"MCP Server Observability: Logging and Tracing Tool Calls\",\"url\":\"https://inference.net/content/mcp-server-observability/\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"Tools - Model Context Protocol specification\",\"url\":\"https://modelcontextprotocol.io/specification/2025-06-18/server/tools\"},{\"@type\":\"CreativeWork\",\"name\":\"Transports - Model Context Protocol\",\"url\":\"https://modelcontextprotocol.io/specification/2025-06-18/basic/transports\"},{\"@type\":\"CreativeWork\",\"name\":\"Logging - Model Context Protocol\",\"url\":\"https://modelcontextprotocol.io/specification/2025-06-18/server/utilities/logging\"},{\"@type\":\"CreativeWork\",\"name\":\"What is the Model Context Protocol (MCP)?\",\"url\":\"https://modelcontextprotocol.io/docs/2026-07-28/getting-started/intro\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"Trace Context | W3C Recommendation\",\"url\":\"https://www.w3.org/TR/trace-context/\"},{\"@type\":\"CreativeWork\",\"name\":\"Transports - Model Context Protocol\",\"url\":\"https://modelcontextprotocol.io/specification/2025-03-26/basic/transports\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh\"},{\"@type\":\"CreativeWork\",\"name\":\"MCP Inspector\",\"url\":\"https://modelcontextprotocol.io/docs/tools/inspector\"},{\"@type\":\"CreativeWork\",\"name\":\"Security · mcpd\",\"url\":\"https://mcpd.sh/docs/security\"},{\"@type\":\"CreativeWork\",\"name\":\"Alerting · mcpd\",\"url\":\"https://mcpd.sh/docs/alerting\"},{\"@type\":\"CreativeWork\",\"name\":\"Integrating · mcpd\",\"url\":\"https://mcpd.sh/docs/integrating\"}],\"dateModified\":\"2027-01-02\",\"datePublished\":\"2026-11-10\",\"description\":\"MCP tool failures pass uptime checks, because isError results return HTTP 200. How to trace each call so one trace joins the server and the agent.\",\"headline\":\"Model Context Protocol observability: Trace MCP calls\",\"image\":\"https://api.birchseek.com/m/WtnGEZjjdZrt1Pk6fWFRbvZ1J-PPDHWg.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/model-context-protocol-observability#webpage\"},\"keywords\":[\"model context protocol observability\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/model-context-protocol-observability#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q28865\"},{\"@id\":\"https://www.wikidata.org/wiki/Q165194\"},{\"@id\":\"https://www.wikidata.org/wiki/Q364\"},{\"@id\":\"https://www.wikidata.org/wiki/Q1164443\"},{\"@id\":\"https://www.wikidata.org/wiki/Q8777\"},{\"@id\":\"https://www.wikidata.org/wiki/Q978185\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1242},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology company, a subsidiary of Alphabet Inc.\",\"name\":\"Google\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Google\",\"https://www.wikidata.org/wiki/Q95\",\"https://www.google.com/search?kgmid=/m/045c7b\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"French AI company\",\"name\":\"Mistral AI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Mistral_AI\",\"https://www.wikidata.org/wiki/Q119718658\",\"https://www.google.com/search?kgmid=/g/11kqf7g_rz\"]},{\"@type\":\"Thing\",\"description\":\"Chinese artificial intelligence company\",\"name\":\"DeepSeek\",\"sameAs\":[\"https://en.wikipedia.org/wiki/DeepSeek\",\"https://www.wikidata.org/wiki/Q131577453\",\"https://www.google.com/search?kgmid=/g/11wvrb0s91\"]},{\"@type\":\"Thing\",\"description\":\"defined sequence of activities of an organizational entity, enabled by the systematic organization of resources into processes that transform materials, provide services, or process information\",\"name\":\"Workflow\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Workflow\",\"https://www.wikidata.org/wiki/Q627335\",\"https://www.google.com/search?kgmid=/m/0k5rb\"]},{\"@type\":\"Thing\",\"description\":\"maximum number of tokens that a large language model can process at one time\",\"name\":\"Context window\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Context_window\",\"https://www.wikidata.org/wiki/Q125619872\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"process in which information about the past or the present influences the same phenomenon in the present or future; it occurs when outputs of a system are routed back as inputs as part of a chain of cause-and-effect that forms a circuit or loop\",\"name\":\"Feedback\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Feedback\",\"https://www.wikidata.org/wiki/Q183635\",\"https://www.google.com/search?kgmid=/m/03232\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"chatbot developed by SpaceXAI\",\"name\":\"Grok\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Grok_(chatbot)\",\"https://www.wikidata.org/wiki/Q123361035\",\"https://www.google.com/search?kgmid=/g/11l6lp1dv3\"]},{\"@type\":\"Thing\",\"description\":\"collection of data, publication type\",\"name\":\"Data set\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Data_set\",\"https://www.wikidata.org/wiki/Q1172284\",\"https://www.google.com/search?kgmid=/m/02cck\"]},{\"@type\":\"Thing\",\"description\":\"data and measurements transferred from a remote location to receiving equipment for monitoring\",\"name\":\"Telemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Telemetry\",\"https://www.wikidata.org/wiki/Q209867\",\"https://www.google.com/search?kgmid=/g/121m7wmb\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - mcp
  - observability
  - opentelemetry
  - tracing
  - ai agents
  - tool calls
title: "Model Context Protocol observability: Trace MCP calls"
updatedDate: "2027-01-02"
---

Model Context Protocol observability means joining the server's view of a tool call with the agent's view in one trace. Record each tool call as a span with `gen_ai.*` attributes, carry W3C trace context from client to server, and treat `isError: true` results as errors.

Without that, an MCP-connected agent can return a wrong answer in production while the server dashboard stays green: requests return 200, uptime holds, latency looks normal.

## What does each side see?

![Illustration for What is model context protocol observability?](/blog/model-context-protocol-observability/image-1-2a9c37825500.webp)

[MCP describes itself](https://modelcontextprotocol.io/docs/2026-07-28/getting-started/intro) as "an open-source standard for connecting AI applications to external systems." Every tool call has two vantage points.

The server sees a `tools/call` request, the arguments that arrived and the result it returned. Its logs go to stderr over stdio, or to the client as [structured `notifications/message`](https://modelcontextprotocol.io/specification/2025-06-18/server/utilities/logging) with RFC 5424 severity levels.

The agent sees what led to the call: the prompt, the model's decision, the arguments it generated, and what it did with the result. [Inference's write-up](https://inference.net/content/mcp-server-observability/) asks, "Why did the agent pick that tool? What arguments did the model actually generate?", and says of the server: "by design it never will" know.

One trace id joins the two. Each model call and tool call is a span in the run's trace, and the id travels with the request, so the server's span lands in the same trace. The [mcpd concepts guide](https://mcpd.sh/docs/concepts) defines run, trace, span and step.

## Why do MCP tool failures pass an uptime check?

[The MCP specification](https://modelcontextprotocol.io/specification/2025-06-18/server/tools) defines two error channels. Protocol errors, such as an unknown tool, use the JSON-RPC `error` object. Tool execution errors are "Reported in tool results with isError: true", inside a successful response:

```json
{
  "jsonrpc": "2.0",
  "id": 4,
  "result": {
    "content": [
      {
        "type": "text",
        "text": "Failed to fetch weather data: API rate limit exceeded"
      }
    ],
    "isError": true
  }
}
```

A probe, a load balancer and an HTTP error-rate graph all count this as a success. The model reads the text and may retry, apologise or invent an answer.

So read the result where you record the span:

```typescript
const result = await client.callTool({ name, arguments: args });
if (result.isError) {
  span.setStatus({ code: SpanStatusCode.ERROR });
  span.setAttribute("error.type", "tool_error");
}
```

## How do you trace an MCP call?

Wrap the call in a span with the GenAI attributes, then send trace context to the server.

```python
from opentelemetry import trace, propagate
from opentelemetry.trace import SpanKind, Status, StatusCode

tracer = trace.get_tracer("agent")

def call_tool(send_request, name, arguments):
    with tracer.start_as_current_span(
        f"execute_tool {name}", kind=SpanKind.INTERNAL
    ) as span:
        span.set_attribute("gen_ai.operation.name", "execute_tool")
        span.set_attribute("gen_ai.tool.name", name)
        meta = {}
        propagate.inject(meta)  # writes traceparent
        result = send_request("tools/call", {
            "name": name, "arguments": arguments, "_meta": meta,
        })
        if result.get("isError"):
            span.set_status(Status(StatusCode.ERROR, "tool returned isError"))
        return result
```

1. Token counts belong on the model-call span that chose the tool, as `gen_ai.usage.input_tokens` and `gen_ai.usage.output_tokens`. The tool span has none of its own.

2. Send `traceparent` with the request. It has four dash-separated fields, as in the [W3C Trace Context](https://www.w3.org/TR/trace-context/) example `00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01`. Stdio has no headers, so write it into the request's `params._meta`.

3. On the server, read `params._meta`, rebuild the context and start the server span as its child. Don't use `Mcp-Session-Id` as a trace id: [the transport spec](https://modelcontextprotocol.io/specification/2025-03-26/basic/transports) defines it for the Streamable HTTP session, so it groups requests and can't link spans.

4. Map `isError` to an error status, or the span stays green.

5. Send the spans from both processes to one backend. mcpd [reads `gen_ai.*` and OpenInference names](https://mcpd.sh/docs/opentelemetry), including `openinference.span.kind` of `TOOL`. You should get one trace with the model span, the `execute_tool` span and the server span nested under it.

## How do you get a first trace into mcpd?

On the hosted version, create a project and a key at [mcpd.sh/app](https://mcpd.sh/app), then set these in the shell that launches your agent, with the key as the [quickstart](https://mcpd.sh/docs/quickstart) shows:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

To run it yourself, `docker run --rm -p 4317:4317 ghcr.io/loruorg/mcpd demo` starts it with a sample run at `http://localhost:4317`. To build from source you need Rust and Node:

```shell
git clone https://github.com/loruorg/mcpd
cd mcpd
make build
./target/release/mcpd demo
```

## What should you capture from a bad run?

| Evidence | What it shows |
|---|---|
| The arguments the model generated, the JSON it produced for the `tools/call` request | A malformed date or an invented ID, which the server log can't explain |
| The full tool result, including the `isError` flag | A failure with `isError: true` inside a successful response, visible only if you stored the body |
| The model's next step: a retry, a switch of tools or an answer that ignored the failure | Whether the error caused the wrong answer |

With these stored, you can [find the run by its content](https://mcpd.sh/blog/mcp-agent-debugging). If a user reports a wrong refund amount, [search](https://mcpd.sh) for the phrase the model used.

Arguments and results carry emails, tokens and customer data, so redact [before the write](https://mcpd.sh/docs/privacy). A keyed hash lets you match the same value across runs without keeping it. The [security documentation](https://mcpd.sh/docs/security) covers key scopes.

[MCP Inspector](https://modelcontextprotocol.io/docs/tools/inspector), "an interactive developer tool for testing and debugging MCP servers", is for the server you're building. It doesn't show the arguments real models generate for real users.

## How do you find a loop or a cost spike?

A loop: open the session that complained and look for one tool name repeating with near-identical arguments, such as `lookup_order` called again and again because its result never satisfies the model. The `no_tool_loop` scorer flags it.

A slow run: a wide tool span points at the server or the network, and a wide model span at prompt size or the provider. Don't compare the server's timings with client timings from another machine, because the clocks drift apart.

A [cost spike](https://mcpd.sh/blog/llm-cost-spike-root-cause): sort runs by cost and open the top one. Look for the tool result with the largest payload, because it becomes input tokens on the next model step. A step with no cost means the [price book](https://mcpd.sh/docs/cost) lacks that model.

Then add [monitors](https://mcpd.sh/docs/alerting) on `error_rate`, `latency_p95` and `cost` in the config file of a daemon you run. Each fires once, calls your webhook and resolves only on a real reading. The [documentation on runs](https://mcpd.sh/docs/runs) shows what each step holds.

## Frequently asked questions

### How do I monitor an MCP server in production?

Point an OpenTelemetry exporter at a collector or at mcpd, record each tool call as a span with `gen_ai.*` attributes, carry `traceparent` from client to server, and mark `isError` results as errored spans.

### Does observability add a failure point to the MCP path?

Not with mcpd. [It is a separate process, not a proxy](https://github.com/loruorg/mcpd), so nothing travels through it to reach a model or an MCP server.

### What is the difference between mcpd mcp and instrumenting MCP calls?

[`mcpd mcp`](https://mcpd.sh/docs/integrating) exposes `find_runs`, `get_run` and `run_stats` over stdio so an agent can read traces. Instrumenting MCP calls is the other direction: your spans go into mcpd.

### Where do MCP server logs go over stdio?

To standard error. [The transports specification](https://modelcontextprotocol.io/specification/2025-06-18/basic/transports) says the client may capture, forward or ignore them. Standard output is reserved for MCP messages.

### Can I use existing OpenTelemetry or OpenInference instrumentation?

Yes. mcpd reads both `gen_ai.*` and OpenInference `llm.*` attributes, so you change only the exporter settings.

## Sources

[Tools - Model Context Protocol specification](https://modelcontextprotocol.io/specification/2025-06-18/server/tools) · [MCP Server Observability: Logging and Tracing Tool Calls](https://inference.net/content/mcp-server-observability/) · [Privacy · mcpd](https://mcpd.sh/docs/privacy) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [Transports - Model Context Protocol](https://modelcontextprotocol.io/specification/2025-06-18/basic/transports) · [OpenTelemetry · mcpd](https://mcpd.sh/docs/opentelemetry) · [mcpd · The unopinionated agent observatory.](https://mcpd.sh) · [mcpd README](https://github.com/loruorg/mcpd).
