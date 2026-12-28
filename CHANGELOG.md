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
- **Live step output.** A body says something while it runs with `emit`, and
  whoever watches the run reads it as it is written: over the API, on the run's
  event stream with `deltas_after`, in all six SDKs with `watch_output`, and on
  the open run in the interface. A reader that drops goes on from the last piece
  it saw. The daemon keeps live output for one hour and 4 MB an attempt. Wire
  contract: `POST /v1/api/steps/{lease_id}/deltas` and
  `GET /v1/api/runs/{run_id}/deltas` added.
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
- **Ask from inside a step.** A step body can suspend itself with a question, a
  form for the answer and a deadline. No worker is held while it waits, the
  question is in the Waiting view, and the answer runs the body again with
  `resume` set. A body can also end the whole run with its own output. In all six
  SDKs. Wire contract: `StepResult.wait`, `StepResult.end_run`,
  `StepLease.resume`, `StepAttempt.resume` and the attempt status `suspended`
  added.
- **Child runs and waits inside a fan-out.** A branch, an item of a `foreach` and
  an iteration of a `loop` can be a `subworkflow`, and a branch can be a
  `wait_event`. A `foreach` keeps to its `concurrency` over child runs too.
- **Be told when a run ends.** A start can name a saved destination, or a URL and
  a secret that signs what is posted to it. The notice says which run ended and
  how, holds no payload, and goes through the notification outbox, so it is
  retried. A schedule can name a destination. Wire contract:
  `StartRunRequest.on_end`, `ScheduleDocument.on_end`, `Run.on_end` and
  `Schedule.on_end` added.
- **Limits by key, and priority.** A definition can say how many of its runs, or
  how many of their steps, are under way at once, for each value of a key such
  as the customer. The claim enforces it, so it holds across replicas. A
  `priority` on the definition or on one start says which runs workers get
  first. Wire contract: `StartRunRequest.priority`, `Run.priority`,
  `Run.concurrency_key` and `Run.slot_at` added; `concurrency` and `priority` in
  the definition schema.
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
- **The embedded store stays fast as it fills.** Each write of a step or a log
  line read the whole search index, and each write to a scored run read every
  score of the project. 125,000 steps now take about 9 seconds to store, where
  they took minutes, and the first start of an older file links its rows once.
  Deleting a run also takes its log text out of the search index.
- **Keep each signal for its own time.** A `retention` block in the config file,
  for the daemon and for each project, sets days for `traces`, `logs`, `metrics`,
  `scores` and `feedback`: logs for a week and scores for a year. The window
  counts from when a thing happened, so imported history is as old as it is. On
  ClickHouse, `--retention-days` was also an expiry on the span table that all
  projects share, and a project with a longer window lost its steps early. That
  expiry is removed at the first start.
- **Dashboards.** The Dashboards screen holds pages of numbers, lines over time,
  ranked groups and tables over a project's runs, steps, scores, feedback and
  metrics. Whoever may read the project may open one, a link opens on the same
  window, and any widget can become a monitor. Wire contract: five
  `/v1/api/dashboards` endpoints, three types and the `WidgetKind` enum.
- **Read several projects at once.** `project` takes a list with commas, or `*`
  for every project the key reaches, on the run, step, thread, log, score and
  feedback lists, the searches and the analytics. A key is checked against each
  project, and each project's audit log records the read. The Runs, Threads,
  Logs and Spend screens have an "all projects" choice, and spend breaks down by
  project.
- **More on the run screen.** Failed tries of a model call sit under the try
  that settled it, with the model that was called before a fallback. A retrieval
  or memory step shows its passages with their scores. Images in a prompt or an
  answer are drawn, from the payload at once and from another host when you ask.
  A run stopped by a guardrail says `blocked` in every list, and a step shows
  its first-token time, tool version, MCP server and model settings.
- **Model settings are stored.** The temperature, token limit, seed and stop
  sequences the SDKs send with a model call were dropped at ingest. All three
  storage backends now keep them.
- **Search runs and steps with and, or and not.** `POST /v1/api/traces/query`
  and `POST /v1/api/spans/query` take one filter over every field, any metadata
  or attribute key, and, with `some_span` and `in_trace`, the steps of a run or
  the run of a step. The run, step and thread lists take the same filter in
  their `filter` parameter, and the run list has an advanced filter that builds
  it. Each SDK has functions that build one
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
- **An admin MCP server for the operator, with `--operator-account` and
  `--operator-token-sha256`.** One bearer token acts as one account at
  `POST /mcp/admin`: an agent can create a project for a new product, rename
  or delete it, and mint or rotate its keys. A key's secret never appears in a
  tool answer; `GET /v1/admin/keys/{key_id}/secret` hands it to a shell
  pipeline once. Every call is audited as `operator_*`. Wire contract: two
  endpoints and the `operator` auth kind added.

- **Mail over HTTPS, with `--mail-http-url` and `--mail-http-token`.** The
  daemon posts each mail as JSON to an endpoint, such as a Cloudflare Email
  Worker, for hosts where SMTP ports are closed.
- **One replica per background job.** Replicas that share a store take turns
  through a lease in it, on SQLite, Postgres and ClickHouse alike. Live
  scoring and tail sampling run on one replica at a time, so each judged call
  is made and paid for once, and only one replica posts a monitor or
  objective webhook. The holder renews the lease on every pass and gives it up
  on shutdown; if it stops, another replica takes over within three passes and
  continues live scoring from where the last holder stopped.
- **`--skip-email-verification`.** Sign-up opens the account at once, with no
  confirmation mail, for a daemon without a mail server.
- **Prompt management.** Store prompts as numbered versions, text or chat
  messages with `{{variable}}` placeholders and model settings, and point
  labels such as `production` and `staging` at a version. Releasing or rolling
  back a prompt is moving a label; no deploy is needed. An identical body is
  not stored twice. The span list filters on the prompt a step used
  (`prompt`, `prompt_version`), and the new Prompts screen shows each
  version, what changed from the one before, its labels, and the steps that
  ran it. Prompts are stored on SQLite, Postgres and ClickHouse. Wire-contract
  change: the `Prompt` entity and six `/v1/api/prompts` endpoints.
- **More trace filters and list previews.** `GET /v1/api/traces` also filters
  on `max_duration_ms`, `max_cost`, `min_tokens`, `score_above` (with
  `has_score`, and between two bounds with `score_below`) and `has_feedback`.
  With `preview=true` each listed trace carries `input_preview` and
  `output_preview`, the start of the root step's input and output as plain
  text, and the run list shows them as Input and Output columns. A list read
  with previews is recorded in the audit log as `list_traces`. Wire-contract
  change: two `Trace` fields and six query parameters.
- **Live scoring, scorer definitions and judge runs.** Evaluation rules
  (`/v1/api/evaluation-rules`) score runs as they finish, in the background,
  with the scorers they name, on a sampled share of the runs they match, with
  a cap on model calls a minute; their scores have source `live`. Projects
  store their own scorers (`/v1/api/scorer-definitions`): judge prompts and
  code scorers with fixed settings, versioned, named as `id` or `id@3`,
  with the version on every score. Every judged score now names the run of
  its own model call in `score_trace_id`, a `scorer_run` span with the
  prompt, the reply, the tokens and the cost. The Evaluations screen manages
  rules and definitions. Wire-contract change: two entities, six endpoints,
  the `custom` scorer kind and a `project` parameter on
  `GET /v1/api/scorers`.
- **Trajectories and experiments case by case.** `GET /v1/api/traces/{id}/trajectory`
  reads a run as the tool calls, model generations and handoffs its agent
  took, and the `trajectory` scorer marks that path against
  `expected_tools` (`strict`, `ordered` or `unordered`) and
  `max_steps`. `POST /v1/api/experiments/{id}/score` scores every run of an
  experiment against the expected answer of the dataset case it names in
  `mcpd.dataset_item_id`, and `GET /v1/api/experiments/{id}/results` reads
  it back case by case with a summary per scorer. The trace list filters on
  `experiment_id`. Wire-contract change: four types, three endpoints, two
  `ScorerConfig` fields.
- **A review queue, frozen dataset versions and tail sampling.** Queue a run
  for a person with `POST /v1/api/review-queue`, assign it and mark it
  reviewed or dismissed; every change is kept. The Review screen works
  through the queue, and the run panel queues a run. `POST
  /v1/api/datasets/{id}/versions` freezes a dataset's cases into a numbered
  version that `GET /v1/api/datasets/{id}/items?version=` reads back. A
  project's `tail_sampling` block in the config file keeps finished runs
  that failed, were slow, cost too much, scored low or got feedback, keeps
  the rest at a rate, and deletes what it drops. Wire-contract change: two
  entities, four types and five endpoints.
- **Experiments from code in every SDK.** `run_experiment` runs your own
  function over every case of a dataset, a few at a time, each case in a run
  that names the experiment and the case; a case that raises is recorded as a
  failed run and the rest carry on. It then scores the answers against each
  case's expected answer, marks the experiment `succeeded` with a mean per
  scorer, and returns the results case by case. The SDKs also read
  trajectories, dataset cases and experiment results, write experiments, and
  filter the trace list on `experiment_id` with optional previews.
- **Streamed model calls and a test client in every SDK.** Wrap a provider's
  OpenAI- or Anthropic-shaped stream with `record_stream` and read the
  wrapper: every chunk passes through unchanged, and the span gets the time to
  first token, the text, tool calls, usage, response id and finish reason when
  the stream ends, fails or is left early. A test client (`TestClient`,
  `mcpdtest`, `Mcpd.Testing`) records into memory through the same pipeline as
  a real client, so your unit tests read back spans, trees, logs, scores and
  feedback with no daemon.
- **Durable runs in Postgres.** `--runs-data postgres://...` keeps the
  definitions, the step journal, deadlines and waits in Postgres instead of an
  embedded file, so several replicas serve runs from one store. It can be the
  same database as `--postgres-url`, and reads TLS settings the same way. Every
  run store transaction is serializable, so replicas claiming steps or firing
  deadlines at once behave as one daemon would. The schema is created on start.
  `mcpd config` prints the line as `postgres at` the server, without the
  password. In the Helm chart, set `runs.store=postgres` and
  `runs.postgresUrl`, and `replicaCount` above 1 is accepted with runs on.

- **Organisations, roles, single sign-on and SCIM.** An account can create
  organisations, which own projects, invite members by email and give each a
  role (owner, admin, member or viewer, optionally replaced on one project)
  that maps onto the six key scopes. API keys can belong to any project of an
  organisation, and stop working when their maker's role stops allowing them.
  Organisations log in with any OpenID Connect provider or GitHub, can claim
  email domains and enforce single sign-on for them, and can provision users
  and groups over SCIM 2.0, with groups mapped onto roles. Membership, role,
  project, single sign-on and SCIM changes are written to the audit log. See
  the new accounts page.
- **`--accounts`** turns all of that on without public sign-up, so a
  self-hosted deployment gets single sign-on and roles on its own cluster.
  Organisations, their owners, projects, single sign-on and SCIM token can be
  declared in the `accounts` block of the config file. Configured keys keep
  working.
- **The account lifecycle.** Address confirmation, password reset, password and
  address changes, session list and revoke, two-step log-in with recovery
  codes, and account deletion, which erases the projects of organisations the
  account was the only member of. Mail goes through `--smtp-host`,
  `--smtp-port`, `--smtp-user`, `--smtp-password`, `--smtp-from` and
  `--smtp-tls`; links start at `--public-url`.
- **Per-organisation quotas.** An organisation's projects share one ceiling on
  signals per minute, `--org-quota-per-minute` (60000 with `--signup`), and a
  retention default, `--org-retention-days`. Usage is shown in the interface.
- **A themes screen in the interface.** Pick an agent, workflow or tool and
  read how far each aspect has got towards a snapshot, the themes the latest
  pass found with their share and how each moved over recent snapshots, and the
  flow of runs across two to four aspects. A theme opens its history and the
  notes behind it, each linked to its run, and the run panel lists the aspect
  notes written about that run. `mcpd demo` now seeds notes and four snapshots
  so the screen has something to show.

### Changed

- **The container image has no operating system in it.** It is the binary and a
  certificate bundle, so there is no shell for `docker exec`. To use your own
  certificate authority, mount a bundle over
  `/etc/ssl/certs/ca-certificates.crt`.
- **Package names and links.** The TypeScript SDK is `mcpd-sdk` on npm, the
  Python SDK is `mcpd-sdk` on PyPI and still imports as `mcpd`, and the Kotlin
  SDK is `sh.mcpd:mcpd-kotlin`, package `sh.mcpd`. The Go module, the image and
  the chart live under `loruorg`.
- **Go enum lists have correct plurals**, such as `AllSpanStatuses`.
- **Wire contract: sign-up answers the same way whether or not the address is
  in use.** `POST /v1/api/account/signup` returns `AccountNotice` and mails a
  link; `POST /v1/api/account/verify` confirms the address and returns the
  session. It no longer answers 409. `Account.project` and
  `AccountSession.project` are optional, `AccountKey` carries `project`, and
  `HealthStatus` carries `accounts` and `sso`. The new endpoints are tagged
  Accounts, Organisations, SSO and SCIM.

### Security

- **A trace id two projects share is a run in each.** A trace id crosses
  service boundaries by design, so a service in one project that calls a
  service in another exports spans under the caller's id. Every backend folded
  those spans into one run, owned by whichever project wrote the earliest span.
  That project's key could then read the other project's logs, scores and
  feedback through the run, on Postgres its span inputs and outputs as well,
  and delete them. A key that learned another project's trace id could cause
  the same thing with one span. Each project now holds its own run under the
  id, built from its own spans, and every read and delete of a run names the
  project.

  SQLite and Postgres databases are rebuilt on the first start of this version
  (schema version 5). Only the run list is rebuilt, from the spans, which are
  not touched, and it is one statement, so a large store does not hold the start
  past its probe. On ClickHouse a run that two projects share is corrected when
  it next receives a span.

  **Upgrading Postgres:** stop every replica of the previous build before the
  first replica of this one starts. A replica of the previous build cannot
  write runs once the new key is in place, and going back to it needs the
  database restored from before the upgrade.

- **An id another project holds is refused.** A sender chooses the id of every
  span, log line, metric point, score, piece of feedback and aspect note, and a
  span id travels to every downstream service in `traceparent`. On SQLite a
  record that reused another project's id replaced that project's row, and on
  Postgres it changed it. Both now refuse the record, count it as rejected and
  name the id in the response. On ClickHouse the record is stored apart in the
  sender's project, and the other project's row is not touched. An experiment
  id or a dataset item id that another project or dataset holds is refused with
  409 `id_taken`.

- **A note took its agent from another project's run on ClickHouse**, when the
  two projects shared a trace id, which put one project's agent name on the
  other's entity list.

- **An empty key no longer opens a scope.** An empty environment variable,
  such as `MCPD_EXECUTE_KEYS=` in a compose file, made a key list hold one
  blank entry, and a request with an empty `x-mcpd-key` header then matched it.
  A key list that is set but holds no key, in a flag, a variable or a project,
  now stops the daemon at start and names the flag and variable; a blank entry
  beside a real key, such as a trailing comma, is dropped; and an empty header
  counts as no key.
- **mcpd refuses to start with a placeholder key** from the example files, in
  any scope, in any project, or as `--redact-key`. The raw Kubernetes Secret
  is now `deploy/k8s/secret.yaml.example`; create the Secret with generated
  keys, as the deploy page shows.
- **mcpd warns when the ingest keys also start runs and claim steps**, which
  they do when no write, execute or worker key is set. `mcpd doctor` reports it
  too. Set `--execute-key` and `--worker-key` to separate them.
- **The audit log records every read of a stored payload, and only reads that
  were served.** A request answered with 400 no longer leaves a row saying it
  was allowed. Reading, listing, following, explaining or cancelling a durable
  run is recorded under the run's project, and so are the aspect notes of a
  trace (every answer, refusals included), a theme, the theme flow and a
  theme's history, because a theme's label is the text of a note. Eighteen
  actions are recorded. A refused key on a run id that does not exist is
  recorded too, and on the embedded store the row is written even when ingest
  has filled the write queue.
- **A monitor or objective returns only the host of its webhook**, because a
  webhook URL is often its own credential. `mcpd config`, the start-up log,
  `mcpd doctor` and the forwarding log lines no longer print a password, a
  token in a query, or a Postgres `key=value` password, including a password
  that holds `/`, `?`, `#` or `@`. A failed outbound request, to a webhook, a
  judge or a forwarding destination, is logged without its URL.
- **The OTLP doors check the ingest key before they read the request body**, so
  a client with no key can no longer make the daemon buffer a full body.
- **The durable run store is now inside erasure, retention and the audit
  log.** `DELETE /v1/api/subjects/{user_id}` erases ended runs started for that
  `user_id`, with everything stored for them, and reports `runs_erased` and
  `runs_in_flight`; a run still going is counted and named, never cut short, so
  you can cancel it and send the request again. Retention deletes run trees
  that ended before each project's cutoff. The run store keeps run input,
  output and state as the workers sent them, without redaction, because a later
  step may need a value; the copy of each run in the trace store is redacted.
  The documentation now says so. Erasing a person waits for a span drain in
  progress, so a span queued before the erasure cannot land after it, and it
  works through run trees a batch at a time, so leases and readiness do not
  stall behind a large one.

### Fixed

- A claim read only as many waiting steps as it asked for, so a `foreach` at its
  own concurrency could keep a worker from every other run in the project. A
  claim now looks past the steps it cannot offer.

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
