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

## [0.5.1] - 2027-01-02

### Security

- The app no longer runs a script that another server sends it. In 0.1.0 to 0.5.0, a
  link to the app with `?daemon=` and the address of a hostile server could run that
  server's script in the page, after one click on the single sign-on log-in, a payment
  button or the set-up of the two-step log-in. The script could read the log-in and the
  read key that the browser keeps for your own daemon.
- If you run mcpd yourself, replace the binary, the image or the chart with 0.5.1, then
  reload each open tab of the app. The app is part of the daemon, so a new SDK version
  alone does not bring the fix. mcpd.sh already runs it.
- Nothing logs such a case, so nobody can say whether it was used on your daemon. To end
  a log-in that somebody could have copied, change the password of the account, which
  ends its other sessions, or end them under "Sessions" in the account's settings.
  Replace the read key if you entered one in the app.

### Fixed

- A link to the run list that names a filter mcpd does not have opens the list without
  that filter.
- In the TypeScript SDK, an endpoint with a very long row of slashes in it no longer
  holds up the process.

## [0.5.0] - 2026-12-31

### Ingest

- A LangGraph or LangChain run shows its question and its answer again, in the run
  list, the conversation view and the judged scorers. 0.4.0 stored the messages as
  LangChain writes them, and `faithfulness` and `answer_relevance` declined each such
  run with "the run recorded no answer to grade". Runs that 0.4.0 stored are read too.
- The run list shows the last answer of a chat, also when the output is too long to
  read whole.
- An answer counts only when it follows the last question. A run that stopped before it
  spoke is no longer graded on an earlier turn.

### Coding agents

- `search_docs` returns code with its line breaks and tables with their cells apart.
- `find_runs` and `get_run` that find nothing name the other projects that have runs,
  and `mcpd check` does the same.
- `create_dataset` needs only a `name`.
- A step can fail without failing its run: send its `error` with the status `ok`. The
  step is marked as failed, and the run goes on. Claude Code's own OpenTelemetry
  export is read this way, so a turn in which a command exited with 1 and Claude
  Code went on is no longer a failed run.

### SDKs

- A client takes one key for each scope: `MCPD_READ_KEY`, `MCPD_WRITE_KEY`,
  `MCPD_EXECUTE_KEY` and `MCPD_WORKER_KEY`, or the option of the same name. Each
  request carries the key of the scope it needs, and `MCPD_API_KEY` where none is
  set. Experiments, scores, prompts and workers now work against the hosted mcpd,
  whose keys have one scope each.
- `mcpd eval` reads `MCPD_READ_KEY` and `MCPD_WRITE_KEY` before `MCPD_API_KEY`.

### Operations

- `--listen` with port 0 takes a free port, and the log names the port that it took.

## [0.4.0] - 2026-12-31

### Ingest

- OpenTelemetry spans show their prompt, answer, tool arguments and tool result from
  the current names: `gen_ai.input.messages`, `gen_ai.output.messages`,
  `gen_ai.system_instructions`, `gen_ai.tool.call.*` and `gen_ai.retrieval.*`. They
  are also read from the Vercel AI SDK's `ai.*` names, from names with an index such
  as `gen_ai.prompt.0.content`, and from span events. Search covers them.
- `gen_ai.provider.name` and the dotted token names, such as
  `gen_ai.usage.cache_read.input_tokens`, are read. A cached prompt is priced at its
  cached rate.
- An Anthropic call that writes to a prompt cache is no longer billed for that write
  twice. The SDKs send the total and its split by lifetime, and mcpd added them up.
- A cost that a gateway states on a model call is kept in place of an estimate.
- The token counts of an `invoke_agent` span no longer add to those of the model
  calls under it. A run from the Vercel AI SDK's `OpenTelemetry` integration counted
  each call twice.
- A Pydantic AI run shows its question and its final answer, and the AI SDK's older
  `ai.generateText` and `ai.toolCall` spans are an agent run and a tool call.
- A run whose root names no session, thread or user takes the one its steps agree on,
  so the turns of a conversation group when only the model call names the session.
- `user.id`, `enduser.id`, `gen_ai.user.id` and `llm.user` are hashed in a span's
  attributes, as `user_id` was. The field of the run was hashed before, and the
  attribute kept the id as it was sent.
- OpenRouter generations show their messages, tool calls, cost and time to first token,
  and carry the `trace_name` you send.
- Claude Code's own OpenTelemetry export shows your prompt, the tool's name and output,
  and the cost that Claude Code calculates.
- n8n runs and steps carry the names of the workflow and the node. Dify's span kinds,
  session, user and time to first token are read.

## [0.3.0] - 2026-12-30

Entries marked **wire** also added to the HTTP API and the SDK types.

### Coding agents

- `mcpd instructions` prints a guide for coding agents: install, connect, send and
  read runs, and the MCP server. It is the page at <https://mcpd.sh/docs/agents>.
- `mcpd signup` makes an account with no person and writes its keys to a file. The
  person takes the account over with a claim link. An account nobody claims is
  deleted with its data after 30 days. **wire**
- `mcpd check` says what an app still needs before its runs can be read, and how to
  do each step.
- `mcpd init` adds a short skill to a project, so its agents find the guide.
- `mcpd api` and `mcpd mcp` use `MCPD_READ_KEY`, `MCPD_WRITE_KEY` and the like for an
  endpoint of that scope, before `MCPD_API_KEY`.
- The MCP servers speak the stateless protocol of 2026-07-28 and 2025-11-25 as well
  as the older versions.
- An endpoint that does not exist answers with a JSON 404 that says how to list them.
  It answered with the 404 page of the interface.
- The `search_docs` tool names the page of each result.
- The daemon's log has no colour codes when it goes to a file or a pipe.

### Changed

- The built-in price book knows 57 more models, with the prices of 30 December 2026.
- The names `gemini-2.5-pro` and `gemini-2.5-flash` are priced as Google bills them since
  1 December 2026: at the rates of Gemini 3.8 Flash and 3.5 Flash-Lite.
- Image models on OpenRouter and the Vercel gateway are priced at their image rate, which
  is 4 to 20 times the text rate used before.

### Accounts

- Hosted mcpd takes one payment in crypto for 30 to 360 days of a plan. Nothing renews
  it, and storing stops at the plan's included events. **wire**
- Hosted mcpd sends one mail to somebody whose project is still empty three days after
  sign-up. Mails about usage have a one-click unsubscribe address.

## [0.2.0] - 2026-12-28

A database from 0.1.0 is migrated on the first start, which takes longer the more
it holds. Entries marked **wire** also added to the HTTP API and the SDK types.

### Changed

- Retention counts from when a run started. It counted from when a run arrived, so
  imported history now ends with the window of its project.
- A monitor on `score_mean` counts scores for `min_samples`. It counted runs.
- In Go and Rust, `SignalRun` and `signal_run` take a `Signal`.

### Security

- An organisation's single sign-on provider is reached at public addresses only, for
  every request to it. Its discovery document could name an address inside the
  daemon's own network. `allow_private_issuers` still permits one.

### Workflows

- Schedules: start runs on a cron expression in a time zone, or once at an instant,
  with a rule for runs that overlap and for fires missed while the daemon was down.
  **wire**
- Run a finished run again, from its first step or a later one. Steps before that
  point are copied and do not run twice. **wire**
- Start a run from a form, and answer an open wait with buttons or a form. A wait can
  carry a message and a JSON Schema for its answer. **wire**
- A step can suspend itself until somebody answers, and can write output that you
  watch while it runs. **wire**
- Child runs and waits work inside `parallel`, `foreach` and `loop`. **wire**
- Limits by key and a priority for each run, and a notice to a destination when a run
  ends. **wire**
- The interface draws each definition as a graph and shows how far a run has got.

### Alerts and settings

- Create monitors and objectives in the interface or over the API, and try them on
  the data you have before you save. A monitor can watch any metric, split by agent,
  tool or model, and recover at its own level. **wire**
- Send alerts to Slack, PagerDuty, email or a signed webhook. An alert is stored
  first and tried again for about 21 hours. **wire**
- Set the judge model of a project, with its key, in the interface. **wire**
- `--secret-key` encrypts the secrets a project saves. Without it the daemon refuses
  to save one.
- Keep each signal for its own time, with a `retention` block for the daemon or a
  project.

### Evaluation

- Edit datasets and cases, import CSV or JSON lines, check cases against a schema, and
  compare two versions. **wire**
- Give an experiment gates and thresholds. `mcpd eval --experiment` and each SDK's
  `assert_passed` fail a build on the verdict. **wire**
- Run a dataset through a workflow, score whole conversations, and mock tools in the
  SDK runners. **wire**
- Eight more judge rubrics, for steps, tools and conversations. **wire**
- Ask reviewers your own questions, and delete one score or one piece of feedback.
  **wire**

### Finding things

- Dashboards of numbers, lines, bars and tables. **wire**
- Read several projects at once: `project` takes a list, or `*`. **wire**
- Search runs and steps with and, or and not over every field and any metadata key.
  **wire**
- One query for counts, percentiles and trends of runs, steps, scores, feedback and
  metrics. **wire**
- A list of threads, with what each one read from memory and retrieval. **wire**
- Time to first token, finish reasons, tool versions, MCP servers and model settings
  as fields to filter and group by. **wire**

### Prompts

- A playground: run a version on typed values or on a dataset, and compare two side by
  side. **wire**
- Parts: `{{> tone@production}}` puts another prompt's text in its place. **wire**

### Tools

- `mcpd import langfuse` and `mcpd import langsmith` copy traces, scores and feedback.
- An MCP server for each project at `POST /mcp`, with ten tools. `mcpd mcp` serves the
  same ones over stdio.
- `mcpd api` calls any endpoint of a running daemon.

### Fixed

- SQLite writes slowed down as the file grew.
- ClickHouse: metric charts failed, lists had no next page, scores did not show on
  runs, and datasets counted 0 cases.
- A judge's own calls were scored and counted as runs of an experiment.
- A dataset case sent again with a stored id kept the old text on Postgres.
- Erasing a person missed the cases captured from their runs. Deleting a project left
  its datasets, prompts and rules.
- The journal of a running workflow did not update in the interface.
- A `judge` block with no `criteria` stopped the daemon from starting.
- A daemon on the public internet asks search engines not to index its copy of the
  documentation.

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

[Unreleased]: https://github.com/loruorg/mcpd/compare/v0.5.1...HEAD
[0.5.1]: https://github.com/loruorg/mcpd/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/loruorg/mcpd/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/loruorg/mcpd/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/loruorg/mcpd/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/loruorg/mcpd/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/loruorg/mcpd/releases/tag/v0.1.0
