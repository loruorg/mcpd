# Changelog

Notable changes to mcpd, newest first. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Two things are versioned separately and both appear here, labelled, because a
change can break one without touching the other:

- **The daemon**, `mcpd` itself.
- **The wire contract**, meaning `spec/mcpd.spec.json` and therefore the HTTP
  API and every generated SDK type. A change here is a change in six languages
  at once.

Each GitHub release also lists the merged pull requests.

## [Unreleased]

### Changed

- The account screen names the plan that opens single sign-on, SCIM and the audit
  log, in place of forms that a smaller plan cannot save.

## [0.1.0] - 2026-12-28

The first release. Before 1.0 a field of the wire contract can still be renamed
between minor versions. This file says so when one is.

### The daemon

- One static binary for Linux and macOS, with the storage and the web interface
  in it. A container image for `linux/amd64` and `linux/arm64`, and a Helm chart.
- Ingest over OTLP (HTTP and gRPC), Zipkin, Jaeger and the native JSON API, with
  `Idempotency-Key` on every door. It reads the `gen_ai.*` and `llm.*`
  conventions.
- Spans, logs, metrics, scores, feedback and aspect notes, joined by run, in
  SQLite, Postgres or ClickHouse.
- Full-text search over prompts and completions, filters on every dimension, and
  a live tail.
- Cost priced at ingest from a built-in price book, or your own.
- Redaction before anything is stored, retention, erasure of one person's data,
  and an audit log of every read of a stored payload.
- Forwarding to other OTLP backends, sampling, and `mcpd relay` for a collector
  beside your agents.
- `mcpd doctor` checks a deployment, `mcpd eval` stops a deploy when an
  experiment got worse, and `mcpd mcp` lets an agent read its own traces.

### Evaluation

- Code scorers and model judges, over stored runs, live traffic or a dataset.
- Datasets with frozen versions, experiments compared with confidence intervals,
  trajectories, and a review queue for people.
- Prompts as numbered versions with labels, linked to the steps that used them.
- Monitors and objectives that report a change once.

### Durable workflows

- The daemon holds the cursor, retries, timers and waits. Your workers run the
  steps, in any of the six languages. Run state lives in SQLite or Postgres.

### SDKs

- TypeScript, Python, Rust, Go, Kotlin and Elixir. Each one records every signal,
  reads model calls from the provider's response, redacts in the process, runs
  experiments and serves workflow steps. One conformance suite compares what all
  six store.

### Accounts

- Organisations, project roles, single sign-on over OpenID Connect, SCIM, quotas
  and keys that expire, on your own daemon or at mcpd.sh.
- Plans for the hosted version, billed by stored events. A daemon that you run
  has no plans and no limits from one.

[Unreleased]: https://github.com/loruorg/mcpd/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/loruorg/mcpd/releases/tag/v0.1.0
