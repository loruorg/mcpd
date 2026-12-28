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

### Added and fixed

- **Schedules.** Start runs of a definition on a cron expression, in a
  timezone, or once at an instant. A schedule says what a fire does while a run
  is still running and what happens to fires that passed while the daemon was
  down: one catch-up run, or none. Each fire is claimed in the transaction
  that starts its run, so replicas start one run for one fire. Pause, resume,
  run now and read the history over the API, in all six SDKs and in the new
  Schedules view. The timezone database is compiled in. Wire contract: eight
  `/v1/api/schedules` endpoints, `Run.schedule_id` and
  `ErasureResult.schedules_erased` added.
- **Run a run again.** Start a new run from one that has ended, from its first
  step or from a later one, with the same or a new input and version. The
  attempts and outputs before the chosen step are copied, so nothing before it
  runs twice. A version whose earlier steps differ is refused, and so is a rerun
  that would run a started `at_most_once` step again, until the caller says
  so. In all six SDKs, over the API and on the run itself in the interface.
  Wire contract: `POST /v1/api/runs/{run_id}/rerun`, `Run.rerun_of`,
  `Run.rerun_from`, `StepAttempt.state`, `StepAttempt.copied_from`, the step
  kind `subworkflow` and the `rerun_of` filter of the run list added.
- **Bring the history you have.** `mcpd import langfuse --since 30d` and
  `mcpd import langsmith` copy traces, scores and feedback into a running
  daemon. `--dry-run` counts without storing, `--resume` goes on after a stop,
  and a second import adds nothing twice.
- **Try a prompt before you release it.** On the Prompts screen, run a stored
  version on values you type or on cases of a dataset, and compare two versions
  side by side with their answers, tokens, cost and time. The calls use the
  project's own model and are recorded as runs tagged `playground`. Wire
  contract: `POST /v1/api/prompts/{name}/run`.
- **Monitors and objectives in the product.** Create, change and delete them on
  the Monitors screen or over the API; the ones in the configuration file stay
  and are read only there. A monitor can filter what it counts, alert for each
  agent, tool or model by itself, recover at a level of its own, and watch any
  stored metric at any percentile or any number a query answers. Try it on the data you have before you save
  it. The condition is stored, so a restart no longer sends a standing alert
  again. Wire contract: thirteen endpoints and their types, fields on `Monitor`,
  `MonitorState` and `Slo`, `Monitor.z_bound`, and the watches `metric`
  and `measure`.
- **Alerts to Slack, PagerDuty, email and signed webhooks.** A project's admin
  adds destinations and sends a test. An alert is stored before it is sent, tried
  again for about 21 hours when the receiver is down, and listed with the reason
  when mcpd gave up. The webhooks in the configuration file go the same way, and
  their body gained `id`, `type` and `summary`. On a daemon with accounts a
  destination must be on the public internet.
- **A model for each project.** An admin sets an OpenAI-shaped URL, a model and
  a key under Evaluations, and the project's judged and live scores use it
  in place of the daemon's `judge` block. The key is encrypted and never
  returned. Wire contract: four `/v1/api/model-settings` endpoints.
- **`score_mean` counts scores.** A monitor's `min_samples` is the number of
  scores in the window for this watch, not the number of runs.
- **The definition as a graph.** An open run shows its steps and how far each
  one has got, live. A new Definitions view draws every stored definition and
  lists what changed between two versions.
- **Find a run by who it was for.** The run list also filters by user, session,
  resource, when a run started, its parent run and its schedule. Wire contract:
  `user_id`, `session_id`, `resource_id`, `from`, `to`, `parent_run_id` and
  `schedule_id` on `GET /v1/api/runs` added.
- **Prompts made of parts.** Write `{{> tone@production}}` in a prompt and a
  reader gets the text of the prompt `tone` in its place, so moving one label
  releases a shared rule to every prompt that names it. The daemon puts parts in
  when a prompt is read, so no SDK changes. A part that is missing, or that
  names itself through others, is refused when the prompt is stored. Wire
  contract: `Prompt.parts` and the `resolve` query parameter added.
- **`mcpd api <endpoint_id> '{json}'`** calls any endpoint of a running daemon,
  and puts each argument in the path, the query or the body. `mcpd api --list`
  shows every endpoint, and `mcpd api --list get_trace` the arguments of one.
- **An MCP server for each project, at `POST /mcp`.** Point a client at the
  daemon's URL with a read key; nothing to install. The tools grew from three to
  ten, and `mcpd mcp` serves the same ones over stdio: steps, scores,
  experiments, durable workflow runs, the cause of a failed step, prompts, and a
  search over this documentation that works with no internet access. Wire
  contract: one endpoint added.
- **A thread list, and what each thread looked up.** `GET /v1/api/threads` lists
  every thread with its runs, failures, tokens, cost, users and last activity,
  filtered, sorted and paged. The Threads screen reads it, so it shows every
  thread a project holds, and each thread has a view of its memory and
  retrieval steps with the passages they returned and their scores, for the
  thread or for all threads of its resource. Wire-contract change: one endpoint
  and two types.
- **Search runs and steps with and, or and not.** `POST /v1/api/traces/query`
  and `POST /v1/api/spans/query` take one filter over every field, any metadata
  or attribute key, and, with `some_span` and `in_trace`, the steps of a run or
  the run of a step. The run, step and thread lists take the same filter in
  their `filter` parameter. Each SDK has functions that build one
  (`search.where`, `all_of`, `some_span` and the rest) and calls for the
  searches, the thread list and the analytics query below. Wire-contract change:
  two endpoints, two types and a query parameter.
- **Trends for scores, feedback and everything else.**
  `POST /v1/api/analytics/query` reports counts, distinct counts, sums, means,
  percentiles and shares over a window of runs, steps, scores, feedback or
  metric points, split by up to four fields, as totals and as a series, and
  against the window before. Counting distinct users or threads is one measure.
  The Evaluations screen shows a chart for each scorer, what people gave as
  feedback and how that moved, and a feedback list. Wire-contract change: one
  endpoint, four types and the `AggregateFn` enum.
- **Filter runs and steps on what you recorded with them.**
  `GET /v1/api/traces` and `GET /v1/api/spans` take `metadata.<key>=<value>`,
  `resource_id`, `run_id`, `request_id`, `service_name`, `service_version`,
  `release`, `outcome` and `finish_reason`. Spans also take `tool_version`,
  `mcp_server`, `entity_name`, `provider`, `tags`, `max_duration_ms` and the
  rest of the correlation. Cost and analytics break down by tag, tool version,
  MCP server, finish reason, outcome, release, resource and any metadata key.
  The run list and the Cost screen offer all of them. Wire-contract change:
  query parameters, and the `QuerySource` and `FilterOp` enums.
- **Time to first token.** The daemon reads how long a streamed model call took
  to answer from the SDKs' `mcpd.time_to_first_token_ms` or OpenTelemetry's
  `gen_ai.response.time_to_first_chunk`. Spans filter on
  `min_time_to_first_token_ms` and `max_time_to_first_token_ms` and sort by
  `time_to_first_token`, and each call writes one
  `mcpd.model.time_to_first_token` metric point, labelled by model and
  provider. Spans also carry their finish reason, tool version, MCP server and
  outcome as fields, and runs carry an outcome and a count of tripped
  guardrails. Spans already stored are read again on the first start.
  Wire-contract change: the `SpanOutcome` enum, five `Span` fields, two `Trace`
  fields and two query parameters.
- **Start and answer runs from the interface.** The Workflows screen starts a
  run with a form made from the definition's `input_schema`, and answers an
  open wait with Approve and Reject buttons or a form. A new Waiting view lists
  every open wait of the project. A `wait_event` takes a `message`, which says
  what is asked, and a `payload_schema`: an answer that does not satisfy it is
  refused with a 400 and the wait stays open. A signal can name the
  `step_key` it answers, and signals are now recorded in the audit log.
  Wire contract: `GET /v1/api/waits`, four `RunWait` fields and
  `SignalRequest.step_key` added. In Go and Rust, `SignalRun` and `signal_run`
  now take a `Signal`.
- **Saved secrets are encrypted, with `--secret-key`.** The key encrypts what a
  project saves in the daemon, such as a Slack webhook URL, a webhook's signing
  secret or a model API key. Without it the daemon runs as before and refuses
  to save one. The chart takes it as `keys.secret`.
- **Annotation fields.** A project sets the questions its reviewers answer:
  text, a number, yes or no, or a choice (`/v1/api/annotation-fields`). The
  Review screen asks them, and the answers of a finished review are stored on
  the run as feedback of the new kind `annotation`, which the feedback route and
  ingest check against the fields. Wire contract: two endpoints, `annotations`
  on `ReviewItem`, and a value of `FeedbackKind`.
- **Delete one score or one piece of feedback.** `DELETE /v1/api/scores/{id}`
  and `DELETE /v1/api/feedback/{id}` leave the run and are audited. The run
  panel has a delete link beside each.
- **Judge rubrics for steps, tools and conversations.** Eight more judged
  scorers: `summarization`, `prompt_alignment`, `noise_sensitivity`,
  `tool_choice`, `trajectory_quality`, `conversation_completeness`,
  `knowledge_retention`, and `rubric`, which holds an answer to weighted
  criteria of your own and scores 0 when a required one is not met. Store a
  rubric as a scorer definition, or give a judge prompt `"scope": "thread"`.
  `span` on a scoring pass or a live rule scores the steps of a kind and name.
  `POST /v1/api/threads/{id}/score` scores a conversation as one, and an
  experiment does so for a case with `turns`. Wire contract: one endpoint, and
  fields on `ScorerConfig`, `ScorerInfo`, `ScorerDefinition`, `EvaluationRule`,
  `ScoreRunRequest` and `ExperimentItemResult`.
  In the Kotlin SDK every list field now defaults to an empty list, and the
  TypeScript SDK takes a partial `ScorerConfig`.
- **Dataset editing, import and history.** Create, edit and delete datasets
  and cases on the Datasets screen or over the API. Import a CSV or JSONL file
  with a column mapping and a dry run that shows every row it cannot store.
  Give a dataset JSON Schemas for its inputs and expected answers, checked
  when a case is written. Each change to a case is kept with who made it, and
  two versions can be compared. Deletions and history reads are in the audit
  log. Wire-contract change: seven endpoints, and fields on `Dataset`,
  `DatasetItem` and `Experiment`.
- **Pass marks and verdicts.** Hold an experiment to its own scores with no
  baseline: gates that must be perfect, and thresholds on a mean. The verdict
  is stored with a reason per mark. `mcpd eval --experiment X --gate no_errors
  --min faithfulness=0.7` exits 0, 1 or 2 on it, and each SDK has
  `assert_passed` for a test. Wire-contract change: one endpoint, and fields on
  `Experiment` and `ExperimentResults`.
- **Experiments through a workflow.** Run a dataset through a workflow
  definition from the Datasets screen or with `POST /v1/api/experiments/run`.
  The daemon starts one durable run per case, your workers serve them, and the
  answers are scored when the last one ends. It survives a restart.
- **Experiment results in the app.** Each experiment opens on its scorers and
  every case with its answer, scores and run. Experiments can be renamed,
  cancelled and deleted. A case can name scorers of its own.
- **Conversations and tool mocks in the SDK runners.** A case with `turns` is
  sent turn by turn on one thread id. A case with `tool_mocks` answers the
  tools called through `call_tool`, and refuses any other.
- **Experiments pin their dataset version.** An experiment records the frozen
  version it ran against, in `dataset_version`. Name one to run it, or the
  daemon freezes the cases when the experiment is created. Results are read
  from that version, so a later edit to a case does not change them.
- **Metric charts work on ClickHouse.** Every `GET /v1/api/metrics` request
  there failed with a 500.
- **Metadata with an escaped NUL no longer breaks filters on Postgres.** One
  such document made every prompt or label filter on the project fail.
- **Metric labels with a dot in the name, such as `gen_ai.model`, can be
  grouped and filtered on SQLite.** They matched nothing.
- **Run and span lists page on ClickHouse.** They returned the first page, of
  at most 500 rows, and no cursor for the next.
- **Scores show on runs stored in ClickHouse.** The run list carried no score
  summary there, and every run sorted as if it had scored zero.
- **The journal of a running run updates as it happens.** The Workflows screen
  listened for unnamed stream events and the daemon names each one, so the
  journal stood still until the run was opened again. It also sends the key or
  session now, so it works on a daemon with keys.
- **A link with `?run=` opens the project that owns the run.** The list beside
  it showed another project's runs when the link named none, and the open run
  was not in the address.

- Adding a dataset case with the id of a stored one now replaces it on every
  backend. Postgres kept the old case and reported nothing added.
- Erasing a person also empties the cases captured from their runs in frozen
  dataset versions. Only the live case was emptied before.
- Deleting a project also deletes its datasets, experiments, prompts, scorer
  definitions, rules and review items. They were left behind before.
- Scoring an experiment with a judge no longer times out on a large dataset. A
  request scores what fits and returns a cursor, and the SDKs follow it.
- A `judge` block with no `criteria` no longer stops the daemon from starting.
  The shipped rubrics need none.
- A judge's own calls are no longer scored. A live rule for every run, or a
  pass over the newest runs, picked them up like any other run.
- A judge's own calls are no longer counted as runs of the experiment they
  marked.
- An experiment's results show the start of each input and answer. Both were
  always empty.
- ClickHouse reports how many cases a dataset holds. It reported 0.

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
