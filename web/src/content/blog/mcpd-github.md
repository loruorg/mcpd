---
description: "The mcpd GitHub repo, loruorg/mcpd, is open source observability for AI agents. How to run it, send an OpenTelemetry trace and find bad runs."
faq:
  - answer: "Open source observability for AI agents: a daemon that records each model call, tool call and retrieval with its prompt, completion and cost. It is unrelated to the other projects with that name."
    question: "Which mcpd is at github.com/loruorg/mcpd?"
  - answer: "Use the published image: docker run --rm -p 4317:4317 ghcr.io/loruorg/mcpd demo, then open http://localhost:4317. You can also install the binary with curl -fsSL https://mcpd.sh/install.sh | sh, or clone the repository and run make build."
    question: "How do I run mcpd from GitHub?"
  - answer: "No. A standard OpenTelemetry exporter is enough. If you want an SDK, there are packages for TypeScript, Python, Rust, Go, Kotlin and Elixir."
    question: "Do I need to install an mcpd package to send traces?"
  - answer: "Self-hosting is free under Apache-2.0, with every feature and no limits. The hosted version is free up to 100,000 events a month, and paid plans start at $49."
    question: "Is mcpd free, and which licence does it use?"
  - answer: "No. It isn't a gateway or a proxy, so a slow or stopped daemon can't slow or break your agent."
    question: "Does mcpd sit between my agent and the model?"
image: /blog/mcpd-github/featured-baa4a3430320.webp
image_alt: A developer in a hoodie sits at a desk with two monitors in a modern, moody loft at night.
publishDate: "2026-11-25"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/mcpd-github#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q133436854\",\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q286306\",\"@type\":\"Thing\",\"description\":\"command line tool and library for transferring data with URL syntax\",\"name\":\"CURL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/CURL\",\"https://www.wikidata.org/wiki/Q286306\",\"https://www.google.com/search?kgmid=/m/02kxj5\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]}],\"datePublished\":\"2026-11-25\",\"description\":\"The mcpd GitHub repo, loruorg/mcpd, is open source observability for AI agents. How to run it, send an OpenTelemetry trace and find bad runs.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Open source observability for AI agents: a daemon that records each model call, tool call and retrieval with its prompt, completion and cost. It is unrelated to the other projects with that name.\"},\"name\":\"Which mcpd is at github.com/loruorg/mcpd?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Use the published image: docker run --rm -p 4317:4317 ghcr.io/loruorg/mcpd demo, then open http://localhost:4317. You can also install the binary with curl -fsSL https://mcpd.sh/install.sh | sh, or clone the repository and run make build.\"},\"name\":\"How do I run mcpd from GitHub?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. A standard OpenTelemetry exporter is enough. If you want an SDK, there are packages for TypeScript, Python, Rust, Go, Kotlin and Elixir.\"},\"name\":\"Do I need to install an mcpd package to send traces?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Self-hosting is free under Apache-2.0, with every feature and no limits. The hosted version is free up to 100,000 events a month, and paid plans start at $49.\"},\"name\":\"Is mcpd free, and which licence does it use?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. It isn't a gateway or a proxy, so a slow or stopped daemon can't slow or break your agent.\"},\"name\":\"Does mcpd sit between my agent and the model?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q2063\",\"@type\":\"Thing\",\"description\":\"text-based open standard designed for human-readable data interchange\",\"name\":\"JSON\",\"sameAs\":[\"https://en.wikipedia.org/wiki/JSON\",\"https://www.wikidata.org/wiki/Q2063\",\"https://www.google.com/search?kgmid=/m/05cntt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q165194\",\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q189248\",\"@type\":\"Thing\",\"description\":\"GNU Project implementation of the standard Unix shell\",\"name\":\"Bash\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Bash_(Unix_shell)\",\"https://www.wikidata.org/wiki/Q189248\",\"https://www.google.com/search?kgmid=/m/01g7l\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\",\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q965769\",\"@type\":\"Thing\",\"description\":\"software development practice based on frequent submission of granular changes\",\"name\":\"Continuous integration\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Continuous_integration\",\"https://www.wikidata.org/wiki/Q965769\",\"https://www.google.com/search?kgmid=/m/05vvqy\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q756100\",\"@type\":\"Thing\",\"description\":\"JavaScript runtime environment\",\"name\":\"Node.js\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Node.js\",\"https://www.wikidata.org/wiki/Q756100\",\"https://www.google.com/search?kgmid=/m/0bbxf89\"]}],\"name\":\"mcpd on GitHub: Install, run and trace your first agent\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/zRV71ybCB2Y3sph0fI1Mbui4SB9YlFLD.webp\"},\"url\":\"https://mcpd.sh/blog/mcpd-github\"},{\"@id\":\"https://mcpd.sh/blog/mcpd-github#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q133436854\"},{\"@id\":\"https://www.wikidata.org/wiki/Q286306\"},{\"@id\":\"https://www.wikidata.org/wiki/Q364\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh\"},{\"@type\":\"CreativeWork\",\"name\":\"GitHub - loruorg/mcpd\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"Security · mcpd\",\"url\":\"https://mcpd.sh/docs/security\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"Integrating · mcpd\",\"url\":\"https://mcpd.sh/docs/integrating\"},{\"@type\":\"CreativeWork\",\"name\":\"Running it · mcpd\",\"url\":\"https://mcpd.sh/docs/operations\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh/\"},{\"@type\":\"CreativeWork\",\"name\":\"Runs · mcpd\",\"url\":\"https://mcpd.sh/docs/runs\"},{\"@type\":\"CreativeWork\",\"name\":\"Alerting · mcpd\",\"url\":\"https://mcpd.sh/docs/alerting\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh/docs/searching\"},{\"@type\":\"CreativeWork\",\"name\":\"Regression testing · mcpd\",\"url\":\"https://mcpd.sh/docs/testing\"},{\"@type\":\"CreativeWork\",\"name\":\"Apache License, Version 2.0\",\"url\":\"https://www.apache.org/licenses/LICENSE-2.0\"},{\"@type\":\"CreativeWork\",\"name\":\"Transports - Model Context Protocol\",\"url\":\"https://modelcontextprotocol.io/specification/2025-06-18/basic/transports\"}],\"dateModified\":\"2026-11-25\",\"datePublished\":\"2026-11-25\",\"description\":\"The mcpd GitHub repo, loruorg/mcpd, is open source observability for AI agents. How to run it, send an OpenTelemetry trace and find bad runs.\",\"headline\":\"mcpd on GitHub: Install, run and trace your first agent\",\"image\":\"https://api.birchseek.com/m/zRV71ybCB2Y3sph0fI1Mbui4SB9YlFLD.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/mcpd-github#webpage\"},\"keywords\":[\"mcpd github\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/mcpd-github#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q2063\"},{\"@id\":\"https://www.wikidata.org/wiki/Q165194\"},{\"@id\":\"https://www.wikidata.org/wiki/Q189248\"},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\"},{\"@id\":\"https://www.wikidata.org/wiki/Q965769\"},{\"@id\":\"https://www.wikidata.org/wiki/Q756100\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1223},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology company, a subsidiary of Alphabet Inc.\",\"name\":\"Google\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Google\",\"https://www.wikidata.org/wiki/Q95\",\"https://www.google.com/search?kgmid=/m/045c7b\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"creation or optimization of a prompt to be given to an artificial intelligence model\",\"name\":\"Prompt engineering\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Prompt_engineering\",\"https://www.wikidata.org/wiki/Q108941486\",\"https://www.google.com/search?kgmid=/g/11p6kpgt_n\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - mcpd
  - agent observability
  - opentelemetry
  - open source
  - self-hosting
  - mcp
title: "mcpd on GitHub: Install, run and trace your first agent"
---

The mcpd GitHub repository is [loruorg/mcpd](https://github.com/loruorg/mcpd). It holds [open source observability for AI agents](https://mcpd.sh): a daemon that records each model call, tool call and retrieval with its prompt, completion and cost. To try it, run `docker run --rm -p 4317:4317 ghcr.io/loruorg/mcpd demo` and open http://localhost:4317.

You'd want it when an agent that worked on your laptop repeats one tool call in production until it gives up, or the bill jumps overnight, and you need the one bad run out of thousands.

## Which mcpd is it?


Other projects share the name and do different jobs, including one that serves MCP tools over HTTP. Their commands don't apply here.

mcpd is a separate process beside your agent. The [README](https://github.com/loruorg/mcpd) says nothing travels through it to reach a model, so your agent keeps working when mcpd is down. It works with any framework, language and model provider.

Four words come up everywhere in it ([concepts](https://mcpd.sh/docs/concepts)):

- A run is one execution of your agent, from request to final answer.
- A trace is the stored record of one run, with every span on one clock.
- A span is one timed unit of work inside a trace.
- A step is a span for a model call, tool call or retrieval, with the prompt, the completion, the tokens and the cost.

## How do you run it?

With Docker, use the command above. To keep your data, give it a volume: `docker run -p 4317:4317 -v mcpd-data:/data ghcr.io/loruorg/mcpd`.

Without Docker, `curl -fsSL https://mcpd.sh/install.sh | sh` installs the binary for Linux or macOS, and `mcpd demo` starts it with sample data. For Kubernetes there is a Helm chart at `oci://ghcr.io/loruorg/charts/mcpd`.

To build from source you need Rust and Node, because the web interface is compiled into the binary:

```shell
git clone https://github.com/loruorg/mcpd.git
cd mcpd
rustc --version && node --version
make build
./target/release/mcpd demo
```

Open http://localhost:4317 and open a run. You see a waterfall of its steps, the conversation with its tool calls, and the cost. The [operations guide](https://mcpd.sh/docs/operations) covers health probes, backups and upgrades for an instance that stays up.

The [hosted version](https://mcpd.sh/app) has the same interface and nothing to install. It is free up to 100,000 events a month.

## How do you send a first trace?

1. Set the endpoint and the protocol in the shell that starts your agent:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

 Those values are for the hosted version. Create a project there and pass its key the way the [OpenTelemetry page](https://mcpd.sh/docs/opentelemetry) describes. For your own daemon, the endpoint is `http://localhost:4317`: it serves the interface, the API and OTLP on one port.

2. Check that your instrumentation writes model-call spans with `gen_ai.*` or OpenInference `llm.*` names. mcpd reads both. It also accepts OTLP over gRPC, Zipkin and Jaeger.

3. Run the agent once, with a prompt that makes it call the model and one tool.

4. Open the run and click the model-call step. If nothing appears, check that the protocol variable matches what your exporter sends. If a step has no cost, the [price book](https://mcpd.sh/docs/cost) lacks that model.

If you'd rather instrument in code, there are six SDKs: `npm install mcpd-sdk`, `pip install mcpd-sdk` (import `mcpd`), `cargo add mcpd-sdk`, `go get github.com/loruorg/mcpd/sdks/go`, `sh.mcpd:mcpd-kotlin` on Maven and `mcpd` on Hex. The [integrating guide](https://mcpd.sh/docs/integrating) compares the routes, and the [Go page](https://mcpd.sh/docs/sdks/go) shows one in detail.

## How do you find the run behind a loop or a cost spike?

1. Paste a phrase from the user's message or the model's reply into [search](https://mcpd.sh/docs/searching). Don't filter by a label first, because a label you never set matches nothing.
2. Open the [waterfall](https://mcpd.sh/docs/runs) and find the step that repeats or stands out.
3. Read its prompt and completion. In a loop, compare the tool result inside each repeated prompt.
4. Add [monitors](https://mcpd.sh/docs/alerting) on `cost`, `error_rate` and `latency_p95` in the config file. They are evaluated every 60 s, fire once and call your webhook.

Suppose a user reports that a refund "keeps checking the same order". Searching that phrase opens the run, and the waterfall shows one `lookup_order` span repeated down the page. Each repeated prompt carries the same result, and each completion asks for the lookup again. You can then turn the run into a [regression test](https://mcpd.sh/docs/testing).

## What is in the repository?

One daemon, six SDKs and the web interface. The daemon is a single static Rust binary with storage built in. It writes to one SQLite file by default, and the same binary runs a team on Postgres or ClickHouse, with `--accounts` for organisations, roles and single sign-on.

The `sdks/` directory holds TypeScript, Python, Go, Kotlin and Elixir, and the Rust one is in `crates/mcpd-sdk`. A conformance suite runs all six against a live daemon and compares what they stored.

A daemon you run forwards what it stores, as OTLP, to any endpoint you name, with presets for Langfuse, LangSmith, Braintrust, Arize, Phoenix, Datadog, Honeycomb, New Relic, Grafana and others.

The licence is [Apache-2.0](https://www.apache.org/licenses/LICENSE-2.0).

## Is a self-hosted mcpd safe by default?

Only on a laptop. Before the port reaches a network:

1. Set keys. With none, [anyone who can reach the port](https://mcpd.sh/docs/security) can write traces and read every prompt.
2. Give agents the ingest scope only. The others are read, write, execute, worker and admin. An ingest key that leaks from a container or a CI log can't expose prompts.
3. Set retention in days. Without it, prompts that contain personal data stay for as long as the file does.

Redaction is on by default, and the daemon sends nothing out: no update check, no usage reporting and no telemetry.

## Can a coding agent read the traces?

Yes. `mcpd mcp` is a Model Context Protocol server over [stdio](https://modelcontextprotocol.io/specification/2025-06-18/basic/transports), so your agent client starts it itself. It has three tools. `find_runs` returns the runs that match a query, `get_run` returns one run with each step's prompt and completion, and `run_stats` returns aggregate figures. Key scopes apply here too.

A coding agent fixing a failing test can find the failing run and read what the model received while it edits the code.

## Frequently asked questions

### Which mcpd is at github.com/loruorg/mcpd?

[Open source observability for AI agents](https://mcpd.sh): a daemon that records each model call, tool call and retrieval with its prompt, completion and cost. It is unrelated to the other projects with that name.

### How do I run mcpd from GitHub?

Use the published image: `docker run --rm -p 4317:4317 ghcr.io/loruorg/mcpd demo`, then open http://localhost:4317. You can also install the binary with `curl -fsSL https://mcpd.sh/install.sh | sh`, or clone [the repository](https://github.com/loruorg/mcpd) and run `make build`.

### Do I need to install an mcpd package to send traces?

No. A standard OpenTelemetry exporter is enough. If you want an SDK, there are packages for TypeScript, Python, Rust, Go, Kotlin and Elixir.

### Is mcpd free, and which licence does it use?

Self-hosting is free under Apache-2.0, with every feature and no limits. The hosted version is free up to 100,000 events a month, and paid plans start at $49.

### Does mcpd sit between my agent and the model?

No. It isn't a gateway or a proxy, so a slow or stopped daemon can't slow or break your agent.

## Sources

[mcpd · The unopinionated agent observatory.](https://mcpd.sh) · [GitHub - loruorg/mcpd](https://github.com/loruorg/mcpd) · [OpenTelemetry · mcpd](https://mcpd.sh/docs/opentelemetry) · [Security · mcpd](https://mcpd.sh/docs/security) · [Integrating · mcpd](https://mcpd.sh/docs/integrating) · [Running it · mcpd](https://mcpd.sh/docs/operations) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [Transports - Model Context Protocol](https://modelcontextprotocol.io/specification/2025-06-18/basic/transports).
