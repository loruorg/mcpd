---
description: "Debug an MCP agent by finding the one bad run, then reading the prompt, tool arguments and result at each step. Wrong tools, ignored errors and loops."
faq:
  - answer: "Search for the run behind the complaint and open the step where the tool call first goes wrong. A server can be checked on its own by invoking its tools directly."
    question: "How do I debug an MCP agent instead of an MCP server?"
  - answer: "Because in the Inspector you choose the tool, and in the agent the model does. Open the model-call span and read the tool list and descriptions in the prompt beside the tool call in the completion."
    question: "Why does my server pass in the Inspector but the agent calls the wrong tool?"
  - answer: "It is deprecated as of protocol version 2026-07-28, so new work shouldn't depend on it. The MCP debugging guide points to stderr for the stdio transport and OpenTelemetry for all transports."
    question: "Does MCP logging over notifications/message still work?"
  - answer: "Yes. A daemon you run keeps prompts on your machine, and by default it sends nothing out: no update checks, usage reports or telemetry."
    question: "Can I debug an MCP agent without sending prompts to a third party?"
image: /blog/mcp-agent-debugging/featured-63814db8a6be.webp
image_alt: "Illustration for MCP agent debugging: Find the one run that failed"
publishDate: "2026-11-11"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/mcp-agent-debugging#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q133436854\",\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q193231\",\"@type\":\"Thing\",\"description\":\"computer program used to test and debug other programs\",\"name\":\"Debugger\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Debugger\",\"https://www.wikidata.org/wiki/Q193231\",\"https://www.google.com/search?kgmid=/m/0dbw4\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q19841877\",\"@type\":\"Thing\",\"description\":\"source code editor developed by Microsoft\",\"name\":\"Visual Studio Code\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Visual_Studio_Code\",\"https://www.wikidata.org/wiki/Q19841877\",\"https://www.google.com/search?kgmid=/m/0134xwrk\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q634179\",\"@type\":\"Thing\",\"description\":\"intentional stopping or pausing place in a program, used for debugging\",\"name\":\"Breakpoint\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Breakpoint\",\"https://www.wikidata.org/wiki/Q634179\",\"https://www.google.com/search?kgmid=/m/03dcln\"]}],\"dateModified\":\"2027-01-02\",\"datePublished\":\"2026-11-11\",\"description\":\"Debug an MCP agent by finding the one bad run, then reading the prompt, tool arguments and result at each step. Wrong tools, ignored errors and loops.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Search for the run behind the complaint and open the step where the tool call first goes wrong. A server can be checked on its own by invoking its tools directly.\"},\"name\":\"How do I debug an MCP agent instead of an MCP server?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Because in the Inspector you choose the tool, and in the agent the model does. Open the model-call span and read the tool list and descriptions in the prompt beside the tool call in the completion.\"},\"name\":\"Why does my server pass in the Inspector but the agent calls the wrong tool?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"It is deprecated as of protocol version 2026-07-28, so new work shouldn't depend on it. The MCP debugging guide points to stderr for the stdio transport and OpenTelemetry for all transports.\"},\"name\":\"Does MCP logging over notifications/message still work?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes. A daemon you run keeps prompts on your machine, and by default it sends nothing out: no update checks, usage reports or telemetry.\"},\"name\":\"Can I debug an MCP agent without sending prompts to a third party?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q8777\",\"@type\":\"Thing\",\"description\":\"application-layer protocol for transferring web resources\",\"name\":\"HTTP\",\"sameAs\":[\"https://en.wikipedia.org/wiki/HTTP\",\"https://www.wikidata.org/wiki/Q8777\",\"https://www.google.com/search?kgmid=/m/03hgt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2063\",\"@type\":\"Thing\",\"description\":\"text-based open standard designed for human-readable data interchange\",\"name\":\"JSON\",\"sameAs\":[\"https://en.wikipedia.org/wiki/JSON\",\"https://www.wikidata.org/wiki/Q2063\",\"https://www.google.com/search?kgmid=/m/05cntt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2283\",\"@type\":\"Organization\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q3206079\",\"@type\":\"Thing\",\"description\":\"software debugger\",\"name\":\"LLDB\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LLDB_(debugger)\",\"https://www.wikidata.org/wiki/Q3206079\",\"https://www.google.com/search?kgmid=/m/0c42380\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q949532\",\"@type\":\"Thing\",\"description\":\"chronological record of computer operations\",\"name\":\"Logging\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Logging_(computing)\",\"https://www.wikidata.org/wiki/Q949532\",\"https://www.google.com/search?kgmid=/m/02qxqnj\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q1192634\",\"@type\":\"Thing\",\"description\":\"currently used hierarchical file system directory associated with a running process in an operating system\",\"name\":\"Working directory\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Working_directory\",\"https://www.wikidata.org/wiki/Q1192634\",\"https://www.google.com/search?kgmid=/m/014_pk\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q978185\",\"@type\":\"Thing\",\"description\":\"programming language, superset of JavaScript that compiles to JavaScript\",\"name\":\"TypeScript\",\"sameAs\":[\"https://en.wikipedia.org/wiki/TypeScript\",\"https://www.wikidata.org/wiki/Q978185\",\"https://www.google.com/search?kgmid=/m/0n50hxv\"]}],\"name\":\"MCP agent debugging: Find the one run that failed\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/16p4cC0cn_PHxsSS_NwRwCHDlV0ujCih.webp\"},\"url\":\"https://mcpd.sh/blog/mcp-agent-debugging\"},{\"@id\":\"https://mcpd.sh/blog/mcp-agent-debugging#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q133436854\"},{\"@id\":\"https://www.wikidata.org/wiki/Q193231\"},{\"@id\":\"https://www.wikidata.org/wiki/Q19841877\"},{\"@id\":\"https://www.wikidata.org/wiki/Q634179\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Debugging - Model Context Protocol\",\"url\":\"https://modelcontextprotocol.io/docs/2026-07-28/tools/debugging\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory\",\"url\":\"https://mcpd.sh\"},{\"@type\":\"CreativeWork\",\"name\":\"Model Context Protocol (MCP) - LLDB\",\"url\":\"https://lldb.llvm.org/use/mcp.html\"},{\"@type\":\"CreativeWork\",\"name\":\"DebugMCP (MCP Server) - Empowering AI Agents with Operational Debugging Capabilities\",\"url\":\"https://github.com/microsoft/DebugMCP\"},{\"@type\":\"CreativeWork\",\"name\":\"Tools - Model Context Protocol\",\"url\":\"https://modelcontextprotocol.io/specification/2025-06-18/server/tools\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry Protocol Exporter\",\"url\":\"https://opentelemetry.io/docs/specs/otel/protocol/exporter/\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry GenAI attributes registry\",\"url\":\"https://opentelemetry.io/docs/specs/semconv/registry/attributes/gen-ai/\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd cost documentation\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"Alerting · mcpd\",\"url\":\"https://mcpd.sh/docs/alerting\"},{\"@type\":\"CreativeWork\",\"name\":\"Testing · mcpd\",\"url\":\"https://mcpd.sh/docs/testing\"},{\"@type\":\"CreativeWork\",\"name\":\"Evaluation · mcpd\",\"url\":\"https://mcpd.sh/docs/evaluation\"},{\"@type\":\"CreativeWork\",\"name\":\"Integrating · mcpd\",\"url\":\"https://mcpd.sh/docs/integrating\"},{\"@type\":\"CreativeWork\",\"name\":\"HTTP API · mcpd\",\"url\":\"https://mcpd.sh/docs/reference/api\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd security documentation\",\"url\":\"https://mcpd.sh/docs/security\"}],\"dateModified\":\"2027-01-02\",\"datePublished\":\"2026-11-11\",\"description\":\"Debug an MCP agent by finding the one bad run, then reading the prompt, tool arguments and result at each step. Wrong tools, ignored errors and loops.\",\"headline\":\"MCP agent debugging: Find the one run that failed\",\"image\":\"https://api.birchseek.com/m/16p4cC0cn_PHxsSS_NwRwCHDlV0ujCih.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/mcp-agent-debugging#webpage\"},\"keywords\":[\"mcp agent debugging\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/mcp-agent-debugging#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q8777\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2063\"},{\"@id\":\"https://www.wikidata.org/wiki/Q364\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2283\"},{\"@id\":\"https://www.wikidata.org/wiki/Q3206079\"},{\"@id\":\"https://www.wikidata.org/wiki/Q949532\"},{\"@id\":\"https://www.wikidata.org/wiki/Q1192634\"},{\"@id\":\"https://www.wikidata.org/wiki/Q978185\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1422},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology company, a subsidiary of Alphabet Inc.\",\"name\":\"Google\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Google\",\"https://www.wikidata.org/wiki/Q95\",\"https://www.google.com/search?kgmid=/m/045c7b\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"Chinese artificial intelligence company\",\"name\":\"DeepSeek\",\"sameAs\":[\"https://en.wikipedia.org/wiki/DeepSeek\",\"https://www.wikidata.org/wiki/Q131577453\",\"https://www.google.com/search?kgmid=/g/11wvrb0s91\"]},{\"@type\":\"Thing\",\"description\":\"French AI company\",\"name\":\"Mistral AI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Mistral_AI\",\"https://www.wikidata.org/wiki/Q119718658\",\"https://www.google.com/search?kgmid=/g/11kqf7g_rz\"]},{\"@type\":\"Thing\",\"description\":\"artificial intelligence tool for code autocompletion\",\"name\":\"GitHub Copilot\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub_Copilot\",\"https://www.wikidata.org/wiki/Q107435063\",\"https://www.google.com/search?kgmid=/g/11q83qbj3d\"]},{\"@type\":\"Thing\",\"description\":\"defined sequence of activities of an organizational entity, enabled by the systematic organization of resources into processes that transform materials, provide services, or process information\",\"name\":\"Workflow\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Workflow\",\"https://www.wikidata.org/wiki/Q627335\",\"https://www.google.com/search?kgmid=/m/0k5rb\"]},{\"@type\":\"Thing\",\"description\":\"maximum number of tokens that a large language model can process at one time\",\"name\":\"Context window\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Context_window\",\"https://www.wikidata.org/wiki/Q125619872\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"process in which information about the past or the present influences the same phenomenon in the present or future; it occurs when outputs of a system are routed back as inputs as part of a chain of cause-and-effect that forms a circuit or loop\",\"name\":\"Feedback\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Feedback\",\"https://www.wikidata.org/wiki/Q183635\",\"https://www.google.com/search?kgmid=/m/03232\"]},{\"@type\":\"Thing\",\"description\":\"chatbot developed by SpaceXAI\",\"name\":\"Grok\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Grok_(chatbot)\",\"https://www.wikidata.org/wiki/Q123361035\",\"https://www.google.com/search?kgmid=/g/11l6lp1dv3\"]},{\"@type\":\"Thing\",\"description\":\"data and measurements transferred from a remote location to receiving equipment for monitoring\",\"name\":\"Telemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Telemetry\",\"https://www.wikidata.org/wiki/Q209867\",\"https://www.google.com/search?kgmid=/g/121m7wmb\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - mcp
  - agent debugging
  - opentelemetry
  - tool calls
  - llm observability
  - tracing
title: "MCP agent debugging: Find the one run that failed"
updatedDate: "2027-01-02"
---

To debug an MCP agent, [find the one run that went wrong](https://mcpd.sh/blog/durable-workflow-debugging), then read the prompt, completion, tool arguments and tool result at each step. Start with the tool call: was it the wrong tool, wrong arguments, an ignored error or a loop? Breakpoints and the [MCP Inspector](https://modelcontextprotocol.io/docs/2026-07-28/tools/debugging) help with code and servers. For the model's decisions you need a recorded trace.

The usual start is a complaint: a wrong answer, a jump in the bill, or one tool called again and again, and no obvious run to open.

## How do you find the run?

![Illustration for How do you start MCP agent debugging from one bad run?](/blog/mcp-agent-debugging/image-1-9ac2c01e5a86.webp)

A code debugger reads a program while it runs. [LLDB's MCP support](https://lldb.llvm.org/use/mcp.html), for example, lets an agent "set breakpoints, inspect memory, step through code." A production run has already finished, so you search for its record. The steps below use mcpd ([concepts](https://mcpd.sh/docs/concepts)).

1. Write the symptom as a phrase: a sentence from the complaint, a tool name or an error string.
2. Paste it into search, which [matches prompts and completions](https://mcpd.sh). If nothing matches, shorten the phrase to its three or four most distinctive words.
3. Narrow by error, cost or latency until one run is left. For a cost spike, sort by cost.
4. Open the waterfall and note which step first goes wrong, not which step ends the run.
5. Read that step's prompt, completion, tool arguments and tool result. The cause is usually an earlier tool result that sits in this step's prompt.

Say your support agent promised a refund that never arrived. Search for "your refund has been issued" and open the match that has an error span. The refund tool step failed. In the next step's prompt, the tool result says so, yet the completion tells the user it succeeded.

## What went wrong with the tool call?

Compare two spans: the model call (the prompt with the tool list, and the completion with the tool call) and the tool execution (arguments and result).

First check which kind of failure you have. The [MCP tools specification](https://modelcontextprotocol.io/specification/2025-06-18/server/tools) says "Tools use two error reporting mechanisms". A protocol error is a JSON-RPC error, for cases such as an unknown tool or invalid arguments, so the call can fail before the tool runs. A tool execution error is reported inside the result with `isError` set to true, and the model reads it as data in its next prompt.

1. Wrong tool. The answer comes from the wrong source, for example a web search where a database lookup was needed. Read the tool list in the prompt. Usually two tools have overlapping descriptions, or the right one is missing.
2. Wrong arguments. Compare the arguments with the tool's input schema, field by field. A vague parameter description makes the model invent a field, drop a required one or send the wrong type.
3. An ignored tool error. The run ends with a confident answer that doesn't match the data. Find the result flagged with `isError`, then see whether the next completion noticed it. The fix belongs in the prompt, or in error text that says what to do next.
4. A loop. The same tool runs with the same arguments while the cost climbs. Usually the result never changes what the model knows, such as an empty list, and there is no step limit.

## How do you export traces from an MCP agent?

Point your existing OpenTelemetry instrumentation at an endpoint. The [MCP debugging guide](https://modelcontextprotocol.io/docs/2026-07-28/tools/debugging) itself lists "OpenTelemetry (all transports)" next to stderr for stdio servers.

1. Set the variables in the environment that starts the agent process, because the exporter reads them at startup.

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

 mcpd accepts all three protocol values in the [exporter specification](https://opentelemetry.io/docs/specs/otel/protocol/exporter/): `grpc`, `http/protobuf` and `http/json`.

2. Add your project key from [mcpd.sh/app](https://mcpd.sh/app), as the [OpenTelemetry docs](https://mcpd.sh/docs/opentelemetry) show. For your own daemon, run `docker run --rm -p 4317:4317 ghcr.io/loruorg/mcpd demo` and use `http://localhost:4317`.

3. Run the agent once and open the run. [Model calls and tool executions arrive as spans](https://mcpd.sh/blog/model-context-protocol-observability) with [`gen_ai.*` attributes](https://opentelemetry.io/docs/specs/semconv/gen-ai/gen-ai-spans/). mcpd reads OpenInference `llm.*` too.

[Nothing travels through mcpd](https://github.com/loruorg/mcpd) to reach a model, so if it is down you lose the traces for that period and the agent keeps working.

## What if the server can't connect or start?

Then the failure is before any tool runs, and it's usually one of three things.

Stray output on stdout. A stdio server keeps stdout for protocol messages. If it prints a banner at startup, the stream breaks:

```typescript
// Breaks the stdio connection: stdout carries only protocol messages
console.log("server ready");

// Safe: stderr is free for diagnostics
console.error("server ready");
```

Wrong directory or environment. A stdio server runs as a child process of the client and gets the directory and environment the client gives it. A relative path, or an API key that exists only in your shell, works when you start the server by hand and fails under the client.

A protocol version the other side doesn't speak. Compare the version each side runs.

Use the MCP Inspector here. The guide describes it as an "interactive, transport-agnostic testing UI" that connects to stdio or Streamable HTTP servers and invokes tools, prompts and resources. It doesn't have a real model choosing the tools, which is where traces take over.

## Where do MCP tools add tokens and cost?

In two places. Each tool's description travels in the prompt of every model call, and each result comes back as input on the next call. A long tool list or a chatty tool raises input tokens on every later step.

The counts are on the model-call span, as [`gen_ai.usage.input_tokens` and `gen_ai.usage.output_tokens`](https://opentelemetry.io/docs/specs/semconv/registry/attributes/gen-ai/). mcpd [prices each step from them](https://mcpd.sh/docs/cost) once, at ingest. An empty cost cell means the price book lacks that model.

Follow the input tokens down the model-call steps and find where they jump. Compare that step's prompt with the one before: you'll see the new tool result, or the tool list at the top. Then shorten a description, trim the list, or make the tool return less.

## How do you catch it next time?

1. Score runs with deterministic scorers such as `no_tool_loop`. None of them calls a model, so the same run always gets the same score.
2. Add a [monitor](https://mcpd.sh/docs/alerting) on `score_mean`, `error_rate` or `cost`, with a webhook, in the config file of a daemon you run. It is evaluated every 60 s, fires once, and resolves only on a real reading. An hour with no traffic doesn't clear it.
3. Save the failed run as a dataset case and run both agent versions against it ([testing documentation](https://mcpd.sh/docs/testing)).

## Can a coding agent read the traces for you?

Yes. `mcpd mcp` speaks MCP over stdio with three tools: `find_runs` finds runs that match what you describe, `get_run` returns one run with its steps, and `run_stats` returns statistics across runs. The [integration guide](https://mcpd.sh/docs/integrating) covers the setup.

For a complaint that a refund agent kept calling the same tool, your coding agent finds the run, reads the repeated call and its result, and summarises the loop. It gets only what its [key's scope](https://mcpd.sh/docs/reference/api) allows, so a read key lets it look and change nothing.

That complements a live debugger such as [DebugMCP](https://github.com/microsoft/DebugMCP), which lets "AI agents debug your code inside VS Code", for code you can run again.

## Frequently asked questions

### How do I debug an MCP agent instead of an MCP server?

Search for the run behind the complaint and open the step where the tool call first goes wrong. A server can be checked on its own by invoking its tools directly.

### Why does my server pass in the Inspector but the agent calls the wrong tool?

Because in the Inspector you choose the tool, and in the agent the model does. Open the model-call span and read the tool list and descriptions in the prompt beside the tool call in the completion.

### Does MCP logging over notifications/message still work?

It is deprecated as of protocol version 2026-07-28, so new work shouldn't depend on it. The MCP debugging guide points to stderr for the stdio transport and OpenTelemetry for all transports.

### Can I debug an MCP agent without sending prompts to a third party?

Yes. A daemon you run keeps prompts on your machine, and by default [it sends nothing out](https://mcpd.sh/docs/security): no update checks, usage reports or telemetry.

## Sources

[Debugging - Model Context Protocol](https://modelcontextprotocol.io/docs/2026-07-28/tools/debugging) · [mcpd · The unopinionated agent observatory](https://mcpd.sh) · [Model Context Protocol (MCP) - LLDB](https://lldb.llvm.org/use/mcp.html) · [Tools - Model Context Protocol](https://modelcontextprotocol.io/specification/2025-06-18/server/tools) · [mcpd cost documentation](https://mcpd.sh/docs/cost) · [Evaluation · mcpd](https://mcpd.sh/docs/evaluation) · [Alerting · mcpd](https://mcpd.sh/docs/alerting) · [DebugMCP (MCP Server) - Empowering AI Agents with…](https://github.com/microsoft/DebugMCP).
