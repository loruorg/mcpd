<div align="center">

# mcpd

Observability, evaluation and durable workflows for AI agents, in one Rust binary.

[Hosted](https://mcpd.sh/app) ·
[Documentation](https://mcpd.sh/docs) ·
[Quickstart](https://mcpd.sh/docs/quickstart) ·
[Deploy](https://mcpd.sh/deploy) ·
[Pricing](https://mcpd.sh/pricing)

</div>

mcpd records what an agent does: every model call, tool call and retrieval, with
the exact prompt, the exact completion, the latency and the cost. It works with
any framework, language and model provider, because it receives OpenTelemetry.
Nothing travels through it to reach a model, so your agent keeps working when
mcpd is down.

It also scores runs, watches them, stores prompts and datasets, and holds durable
workflows between their steps while your own process does the work.

## Key facts

- What it is: An open-source daemon for AI agents. It records every model call,
  tool call and retrieval, scores the runs, and runs durable workflows.
- Price: Free to host yourself, with every feature. Hosted at mcpd.sh: free up
  to 100,000 events a month, with no card, then Pro at $49 a month.
- Start: Sign up at https://mcpd.sh/app, or run
  `docker run --rm -p 4317:4317 ghcr.io/loruorg/mcpd demo` and open
  http://localhost:4317.
- Main difference: One Rust binary with its storage built in. It receives
  OpenTelemetry from any framework and language, and no model call passes
  through it.

A coding agent starts at <https://mcpd.sh/docs/agents.md>.

## Start

Run it with a sample run in it, then open <http://localhost:4317>:

```shell
docker run --rm -p 4317:4317 ghcr.io/loruorg/mcpd demo
```

Without Docker, this installs the binary for Linux or macOS:

```shell
curl -fsSL https://mcpd.sh/install.sh | sh
mcpd demo
```

Homebrew has it too: `brew install loruorg/tap/mcpd`.

The hosted version at <https://mcpd.sh/app> needs no install.

To keep your data, run the daemon with a volume and two keys. The
[deploy page](https://mcpd.sh/deploy) has the Compose file, the Kubernetes
manifests and the Helm chart:

```shell
export INGEST_KEY=$(openssl rand -hex 32) READ_KEY=$(openssl rand -hex 32)
docker run -d --name mcpd -p 4317:4317 -v mcpd-data:/data \
  -e MCPD_INGEST_KEYS="$INGEST_KEY" -e MCPD_READ_KEYS="$READ_KEY" \
  ghcr.io/loruorg/mcpd
```

## Send it something

An agent that already emits OpenTelemetry needs two variables:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4317
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

mcpd reads both conventions in use, OpenTelemetry's `gen_ai.*` and
OpenInference's `llm.*`. It also accepts Zipkin and Jaeger.

There are six SDKs. Each one records traces and serves workflow steps:

| Language | Package |
| --- | --- |
| TypeScript | `npm install mcpd-sdk` |
| Python | `pip install mcpd-sdk` |
| Rust | `cargo add mcpd-sdk` |
| Go | `go get github.com/loruorg/mcpd/sdks/go` |
| Kotlin | `implementation("sh.mcpd:mcpd-kotlin:0.4.0")` |
| Elixir | `{:mcpd, "~> 0.2"}` |

Recording a span never blocks, never throws and never grows without bound. One
conformance suite runs all six against a live daemon and compares what each of
them stored.

## What it does

- Records spans, logs, metrics, scores, feedback and notes, joined by the run
  that produced them. Search them, chart them, and keep the charts on a dashboard.
- Prices each model call from a built-in price book, and shows cost by model,
  user or version.
- Scores stored runs with built-in checks or with a model of your choice, live or
  over a dataset, and compares two versions with confidence intervals.
- Watches thresholds and error budgets, and tells Slack, PagerDuty, email or a
  webhook once.
- Versions prompts, with labels to release and roll back, and a playground to try
  them.
- Runs durable workflows, on demand or on a schedule. The daemon holds the cursor,
  the retries, the timers and the waits, and your workers do the steps in any of the
  six languages.
- Removes secrets before a signal is written, keeps projects apart with scoped
  keys, and logs who read what.
- Answers an agent about its own traces over the Model Context Protocol, at `/mcp`
  or with `mcpd mcp`.
- Copies your history from Langfuse or LangSmith with `mcpd import`.

## Running it for other people

The same binary serves a laptop and a company. Single sign-on, SCIM, roles, the
audit log and per-project limits are settings, with no licence key and no second
edition. It stores in SQLite, Postgres or ClickHouse, and all three are tested in
CI against real servers. `mcpd doctor` checks a deployment and names the setting
that fixes each fault it finds.

A daemon that you run sends nothing anywhere unless you configure it to.

## Contributing

Read [`AGENTS.md`](AGENTS.md) first: it says what else has to change with each kind
of change. [`CONTRIBUTING.md`](CONTRIBUTING.md) has the toolchains and the tests.

```shell
make dev      # a daemon with sample data, plus the site
make check    # everything CI runs
```

Questions and bugs go to [issues](https://github.com/loruorg/mcpd/issues).
Vulnerabilities go to hi@mcpd.sh, as [`SECURITY.md`](SECURITY.md) says.

## Star history

<a href="https://gitdebt.com/loruorg/mcpd?ref=readme">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.gitdebt.com/api/repos/loruorg/mcpd/chart.svg?theme=dark&animate=1" />
    <img alt="Cumulative GitHub stars for loruorg/mcpd over time" src="https://api.gitdebt.com/api/repos/loruorg/mcpd/chart.svg?theme=light&animate=1" />
  </picture>
</a>

## Contributors

<a href="https://gitdebt.com/loruorg/mcpd?ref=readme">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.gitdebt.com/api/repos/loruorg/mcpd/stats/contributors.svg?theme=dark&animate=1" />
    <img alt="Everyone who has landed commits in loruorg/mcpd, ranked by commit count" src="https://api.gitdebt.com/api/repos/loruorg/mcpd/stats/contributors.svg?theme=light&animate=1" />
  </picture>
</a>

## Licence

[Apache-2.0](LICENSE). Copyright Internet Technology Services LLC.
