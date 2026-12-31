---
title: "Data model"
description: "Every entity, field and enumerated value mcpd stores, generated directly from the specification, so it can never drift from the running server."
order: 1
generated: true
---

<!-- GENERATED FILE. DO NOT EDIT.  Produced from spec/mcpd.spec.json by tools/codegen. Edit the spec and run `make gen`. `make check` fails if this file drifts. -->


mcpd stores six signals: spans, logs, metrics, scores, feedback and aspect notes. Every one of them is correlated by trace and span id. This page is generated from `spec/mcpd.spec.json`, the same file the server and all six SDKs are built from. If it says a field exists, it exists.

## Enumerations

### SpanKind

What an operation *is*. The kind drives how a span is rendered in the waterfall, which attributes are meaningful, and which metrics are auto-extracted from it.

| Value | Meaning |
| --- | --- |
| `agent_run` | One agent invocation. Usually the root of a trace. |
| `model_generation` | One logical generation: everything from the first request to the final answer, including every intermediate step. |
| `model_step` | One step inside a generation. A generation that calls tools twice has three steps. |
| `model_inference` | The provider round-trip alone, excluding processors and tool execution. Measure pure model latency here. |
| `model_chunk` | A single streamed chunk. Recorded as an event, not a duration. |
| `tool_call` | A tool your code executes. |
| `client_tool_call` | A tool the calling client executes. The server records the marker; the client returns the detail. |
| `provider_tool_call` | A tool the model provider executes server-side, such as hosted web search or code execution. |
| `mcp_tool_call` | A tool reached over the Model Context Protocol. |
| `handoff` | Control passing from one agent to another. The span's name is the agent handed to; its parent is the agent handing off. |
| `workflow_run` | One workflow execution. Usually the root of a trace. |
| `workflow_step` | One step within a workflow. |
| `workflow_conditional` | A branch point, with the conditions it evaluated. |
| `workflow_conditional_eval` | One condition evaluated inside a branch point. |
| `workflow_parallel` | A fan-out of concurrent branches. |
| `workflow_loop` | A loop construct: foreach, do-while or do-until. |
| `workflow_sleep` | A deliberate pause. |
| `workflow_wait_event` | A wait for an external event, with its timeout. |
| `memory_operation` | A read from or write to agent memory. |
| `rag_ingestion` | One ingestion pipeline run: load, chunk, extract, embed, upsert. |
| `rag_embedding` | One embedding call, possibly batched. |
| `rag_vector_operation` | Vector store I/O: query, upsert, delete or fetch. |
| `rag_action` | A RAG-specific transform: chunk, extract metadata or rerank. |
| `graph_action` | A graph build, traverse, update or prune. |
| `processor_run` | An input or output processor. |
| `scorer_run` | One scorer evaluating a target. |
| `scorer_step` | One stage of a scorer's pipeline. |
| `guardrail` | A safety or policy check, and whether it tripped. |
| `retrieval` | A generic retrieval that is not vector-store specific. |
| `mapping` | An inline data transform between pipeline stages. |
| `skill_resolution` | A dynamic resolver deciding which skills an agent may use. |
| `workspace_action` | A filesystem, sandbox, search or computer-use action. |
| `http_request` | An outbound HTTP call made on the agent's behalf. |
| `generic` | Anything else. Always valid; never inferred. |

### SpanStatus

The outcome of an operation.

| Value | Meaning |
| --- | --- |
| `unset` | Still running, or the producer never said. |
| `ok` | Completed successfully. |
| `error` | Failed. `error` carries the detail. |
| `cancelled` | Abandoned deliberately, by a caller or a timeout. |

### SpanOutcome

How a step or a run ended, as one word to filter and count by. mcpd derives it from the status, the error, the end time and a guardrail's verdict, so a producer never sends it.

| Value | Meaning |
| --- | --- |
| `running` | Not finished yet. |
| `succeeded` | Finished, and nothing said it failed. |
| `failed` | The status is `error`, or the step carries an `error`. For a run, at least one step failed. |
| `cancelled` | Abandoned deliberately, by a caller or a timeout. |
| `blocked` | A guardrail tripped: the step is a `guardrail` whose `mcpd.guardrail.tripped` attribute is true. For a run, a guardrail in it tripped and no step failed. |

### QuerySource

Which stored signal a query reads.

| Value | Meaning |
| --- | --- |
| `traces` | Whole runs, one row each. |
| `spans` | Steps. |
| `scores` | Machine evaluations. |
| `feedback` | Human judgements. |
| `metrics` | Metric points, as they were recorded. |

### FilterOp

What a filter condition asks of its field. A condition on a field with no value is false, so `ne` and `not_in`, which are its opposites, match a row that has none.

| Value | Meaning |
| --- | --- |
| `eq` | Equal. On a tag, the run carries it. On `text`, every word is found. |
| `ne` | Not equal, or no value. |
| `in` | One of a list, up to 100 values. |
| `not_in` | None of a list, or no value. |
| `gt` | Greater than, on a number or later on a time. |
| `gte` | At least. |
| `lt` | Less than, or earlier on a time. |
| `lte` | At most. |
| `contains` | The text holds the value anywhere, case included. |
| `starts_with` | The text starts with the value, case included. |
| `exists` | There is a value. With `false`, there is none. |

### AggregateFn

How a measure turns the rows of a group into one number.

| Value | Meaning |
| --- | --- |
| `count` | How many rows. Takes no field. |
| `count_distinct` | How many different values the field takes, such as `user_id` for how many users. |
| `sum` | The field added up. Nothing adds up to zero. |
| `mean` | Arithmetic mean. |
| `min` | Smallest. |
| `max` | Largest. |
| `p50` | Median, interpolated between the two values either side. |
| `p90` | Ninetieth percentile. |
| `p95` | Ninety-fifth percentile. |
| `p99` | Ninety-ninth percentile. |
| `share` | What fraction of the rows match the measure's `filter`, 0 to 1. Takes no field. |

### WidgetKind

How a widget of a dashboard draws its answer.

| Value | Meaning |
| --- | --- |
| `number` | One figure, with the change from the window before when it is asked for. |
| `series` | A line over time, or one line for each of the first groups. |
| `breakdown` | The groups ranked by one number, each with a bar. |
| `table` | The groups as rows, with a column for each measure. |

### SignalType

The six signals mcpd stores. Every one of them is correlated by trace id, most of them by span id as well, and every one of them passes through the same redaction pipeline.

| Value | Meaning |
| --- | --- |
| `span` | A unit of work with a start and, usually, an end. |
| `log` | A structured log record. |
| `metric` | A numeric observation. |
| `score` | A machine evaluation of a span or trace. |
| `feedback` | A human evaluation of a span or trace. |
| `aspect_note` | One sentence recorded against a trace along one aspect. Stored, redacted and retained like the other five, and erased with the subject it belongs to. |

### LogLevel

Severity, ordered. Filtering is always `>=`.

| Value | Meaning |
| --- | --- |
| `trace` | Finer than debug. Off by default. |
| `debug` | Detail useful while diagnosing. |
| `info` | Normal operation. |
| `warn` | Recoverable, but worth reading. |
| `error` | The operation failed. |
| `fatal` | The process cannot continue. |

### MetricKind

How a numeric observation aggregates.

| Value | Meaning |
| --- | --- |
| `counter` | Monotonically increasing. Aggregates by sum. |
| `gauge` | A point-in-time value. Aggregates by last, min, max or mean. |
| `histogram` | A distribution. Aggregates by bucket, and answers quantiles. |

### SamplingKind

How mcpd decides which traces to keep.

| Value | Meaning |
| --- | --- |
| `always` | Keep everything. The default, and correct until volume says otherwise. |
| `never` | Keep nothing. Useful to disable a single project without redeploying. |
| `ratio` | Keep a fixed fraction, decided once at the root so a trace is never half-recorded. |
| `deterministic` | Keep a fixed fraction, decided by hashing the trace id. Every collector in a fleet makes the same decision without coordinating. |
| `tail` | Buffer the trace, then decide once it finishes. Keeps every error and every slow trace regardless of rate. |

### RedactionMode

What happens to a value a redaction rule matched.

| Value | Meaning |
| --- | --- |
| `drop` | Remove the key entirely, as if it was never sent. |
| `mask` | Replace the whole value with a fixed token. |
| `partial` | Keep a documented prefix and suffix, mask the middle. Enough to recognise a value without disclosing it. |
| `hash` | Replace with a keyed SHA-256 digest. Equal inputs stay equal, so you can still group and join, but the original cannot be recovered. |

### ScoreSource

Where a score came from. Kept separate from the scorer's identity so the same scorer can run in more than one context.

| Value | Meaning |
| --- | --- |
| `live` | Produced online, as the traced run happened. |
| `offline` | Produced later, by scoring stored traces. |
| `experiment` | Produced by an experiment run against a dataset. |
| `manual` | Entered by a person, through the API or the UI. |

### ScorerKind

How a scorer reaches its answer.

| Value | Meaning |
| --- | --- |
| `code` | Deterministic code in the daemon. Free, and gives the same answer twice. |
| `judge` | A built-in rubric graded by the configured judge model, in steps: preprocess, analyze, score, reason. |
| `criterion` | A criterion the operator wrote under `judge.criteria`, graded by the judge model in one call. |
| `custom` | A scorer definition stored in the project through the API: a judge prompt, or a code scorer with its settings. Versioned, and the version is on every score it produces. |

### ScoreDirection

Which way a scorer's value is better. A comparison reads a fall in `toxicity` as an improvement and a fall in `faithfulness` as a regression.

| Value | Meaning |
| --- | --- |
| `higher_is_better` | A larger value is a better run. |
| `lower_is_better` | A smaller value is a better run, as for `toxicity`, `bias` and `hallucination`. |

### FeedbackKind

The shape of a human judgement.

| Value | Meaning |
| --- | --- |
| `thumbs` | Binary. `value` is `up` or `down`. |
| `rating` | Ordinal. `value` is a number inside the scale the producer declares. |
| `correction` | The right answer. `value` is text. |
| `tag` | A label chosen from a set. `value` is the label. |
| `comment` | Free prose, with no score attached. |
| `annotation` | One of the project's own annotation fields. `value` is `{"field": name, "value": answer}`, checked against the field. |

### EntityKind

The named thing a span belongs to. Bounded and low-cardinality, so it is safe as a metric label.

| Value | Meaning |
| --- | --- |
| `agent` | An agent. |
| `workflow` | A workflow. |
| `tool` | A tool. |
| `model` | A model. |
| `scorer` | A scorer. |
| `processor` | A processor. |
| `pipeline` | A RAG or data pipeline. |
| `service` | A plain service with no richer identity. |

### ExperimentStatus

Where an experiment run has got to.

| Value | Meaning |
| --- | --- |
| `pending` | Created, not started. |
| `running` | In progress. |
| `succeeded` | Every item completed. |
| `failed` | Aborted. `error` says why. |
| `cancelled` | Stopped by a person. |

### AuditResult

Whether authorisation let the request through.

| Value | Meaning |
| --- | --- |
| `allowed` | The key carried the scope the endpoint needs, so mcpd went on to handle the request. |
| `refused` | Authorisation refused the request before it reached storage. Recording the attempt is the point of the row. |

### RunStatus

Where a run is. Only `running` can move; the other four are terminal, and a terminal run holds no deadline, no wait and no live attempt.

| Value | Meaning |
| --- | --- |
| `running` | Making progress, or waiting for something that will move it: a lease, a timer or an event. |
| `succeeded` | Reached the end of the graph. `output` holds what the definition's `output` template rendered, when it declares one. |
| `failed` | Ended on an error nothing handled: a step that failed under `on_error: fail_run`, a spent ceiling, or a cancelled child. `error` says which. |
| `timed_out` | Ended because the run's own deadline passed. |
| `cancelled` | Ended because a caller asked, through the cancel endpoint or by cancelling an ancestor run. |

### AttemptStatus

Where one attempt at one step is. Four states are live, four say how the step ended, and `suspended` is between the two. The daemon never shows a live attempt on an ended run.

| Value | Meaning |
| --- | --- |
| `pending` | On disk and offerable to a worker, once its retry timer, if any, has fired. |
| `leased` | Held by a worker that has not yet posted `started`. |
| `started` | Held by a worker that has posted `started`, so a body is running. |
| `orphaned` | The lease expired with no heartbeat. Not offerable while the reclaim window is open: a heartbeat inside the window restores the attempt, and a window that closes with no contact requeues it or fails the run, depending on `effect` and on whether the body had started. |
| `succeeded` | Finished with an output. |
| `failed` | Finished with an error, or marked failed because the run ended while the attempt was live. |
| `timed_out` | The step's own deadline passed before the attempt ended. |
| `skipped` | Never ran, because the step's `when` guard was false. |
| `suspended` | Its body asked to wait. The attempt is over, holds no worker, and an answer writes the next one. |

### StepKind

What a step attempt is an attempt at. `task` and `agent` are claimable. A `wait` row is written by the event that resumes it or the deadline that ends it, so a wait's output and status read like any other step's.

| Value | Meaning |
| --- | --- |
| `task` | Claimable work. The worker runs whatever code it registered under this step id. |
| `agent` | Claimable work whose body is the worker's own agent loop. Identical on the wire to `task`; the kind is recorded so the trace and the interface can tell an agent turn from a plain step. |
| `wait` | A suspension the daemon resumes on an event or ends on a deadline. Never offered to a worker. |
| `subworkflow` | What a child run returned, kept as one row in a run that was started again from a later step. Never offered to a worker. A run that starts its own child has the child run in place of a row. |

### ConstructKind

What a run's cursor names: the construct at its current position in the definition's `steps`. Every kind except `end` is a node kind a definition can declare.

| Value | Meaning |
| --- | --- |
| `task` | Claimable work. |
| `agent` | Claimable work whose body is the worker's agent loop. |
| `sleep` | A relative delay, in milliseconds. No process is alive during it. |
| `sleep_until` | An absolute delay, to an RFC 3339 instant rendered from a template. |
| `wait_event` | A suspension addressed by an event name and a key rendered per run. |
| `parallel` | A fixed fan-out over named branches, each branch one step, a child run or a wait. Done when every branch has ended. |
| `foreach` | A fan-out over the items of an array, each item one step or one child run, with at most `concurrency` of them offerable or going at once. |
| `loop` | A bounded loop whose body is one step or one child run per iteration, ended by `until` or by `max_iterations`. |
| `subworkflow` | A child run of another definition. Its output becomes this step's output, and a cancel walks down into it. |
| `end` | The end of the graph. Never declared in a definition: the cursor reaches it when the last step has ended. |

### Effect

What running a step body twice would cost, which is what the daemon branches on when a lease is lost. Default `at_least_once`.

| Value | Meaning |
| --- | --- |
| `at_least_once` | Running the body twice is acceptable. A lost lease requeues the attempt. The default. |
| `at_most_once` | Running the body twice is not acceptable. `started` must be posted before the body runs, and a started attempt whose lease is lost fails the run rather than running again. |

### TimerKind

Every deadline the daemon keeps. Each one is a row the tick fires, and each firing is a transaction that moves the run.

| Value | Meaning |
| --- | --- |
| `sleep` | A `sleep` or `sleep_until` coming due. |
| `lease_expiry` | A lease that has not been heartbeated. Firing moves the attempt to `orphaned` and opens a reclaim window one lease length long. |
| `reclaim` | The close of the reclaim window an expired lease opened. Firing requeues the attempt or fails the run, depending on `effect` and on whether the body had started. |
| `run_timeout` | The whole run's ceiling, from `limits.run_timeout_ms`. |
| `step_timeout` | One attempt's ceiling, from the node's `step_timeout_ms`. It bounds a worker that heartbeats for ever. |
| `wait_timeout` | A `wait_event` whose event has not arrived by `timeout_ms`. |
| `retry` | The backoff before a requeued attempt becomes claimable. Firing writes the next attempt as `pending`. |

### RunEventKind

What a row in a run's event log records. Every row is written in the transaction that made the change it describes, so a reader that has seen sequence number n has seen every change below it.

| Value | Meaning |
| --- | --- |
| `run_started` | The run was created. Payload: `definition_id`, `definition_version`, and `rerun_of` and `from_step` when it was started again from another run. |
| `run_cursor` | The cursor moved. Payload: `index`, `construct`, and `step_key` when the construct has one. |
| `step_leased` | A worker claimed an attempt. Payload: `step_key`, `attempt`, `worker_id`. |
| `step_started` | A worker posted `started`. Payload: `step_key`, `attempt`. |
| `step_finished` | An attempt succeeded. Payload: `step_key`, `attempt`. |
| `step_failed` | An attempt failed. Payload: `step_key`, `attempt`, `class`, `message`, `attempts_left`. |
| `step_skipped` | A `when` guard was false. Payload: `step_key`. |
| `run_waiting` | The run reached a wait, or a body asked for one. Payload: `step_key`, `event`, `key`, `expires_at`, and `message` when there is one. |
| `run_resumed` | An event resumed a waiting run. Payload: `step_key`, `event_id`. |
| `run_ended` | The run reached a terminal status. Payload: `status`, `error` when there is one, and `ended_by`, the step key, when a body ended the run. |

### DefinitionKind

What kind of thing a definition describes.

| Value | Meaning |
| --- | --- |
| `workflow` | A graph of steps the daemon walks. The only kind in version 1: `agent` definitions arrive with the in-process agent loop, which is not served yet. |

### EventOutcome

What the daemon did with a published event.

| Value | Meaning |
| --- | --- |
| `delivered` | A waiting run took it and moved, in the same transaction. |
| `parked` | No run was waiting. The event is held for 24 hours for the next run that reaches a matching wait with `accept_parked`. |
| `duplicate` | This event id has been seen before, so nothing was written. The publish endpoint says when a derived id is treated this way. |

### ConflictReason

Why a worker call about a lease answered 409. Each reason tells the worker something different to do next.

| Value | Meaning |
| --- | --- |
| `fenced` | A later attempt exists, or another lease terminated this attempt. Abandon the work and post nothing more for this lease. |
| `already_applied` | This lease's own earlier `complete` or `fail` landed and its reply was lost. The step is done; `attempt_status` says how. Post nothing more. |
| `not_started` | `complete` or `fail` arrived for a `leased` attempt under `at_most_once`. A bug in the worker: post `started` first, and log it loudly. |
| `run_terminal` | The run has ended. Stop, and stop claiming for this run. |

### StepErrorClass

How a step failed, which decides whether the daemon retries it.

| Value | Meaning |
| --- | --- |
| `retryable` | Worth another attempt. The daemon retries while attempts remain, at the node's backoff, and honours `retry_after_ms` when it is larger. |
| `fatal` | Another attempt would fail the same way. No retry; the node's `on_error` applies. |
| `invalid_input` | The step's input cannot be acted on. No retry; the node's `on_error` applies. |
| `unservable` | This worker does not serve the definition version, or does not recognise the step key. The attempt returns to `pending` after one lease length without spending the retry budget, so another worker can take it. |
| `cancelled` | The worker gave the attempt up on request. No retry; the node's `on_error` applies. |

### OnError

What happens to a run when a node fails after its retries. Default `fail_run`.

| Value | Meaning |
| --- | --- |
| `fail_run` | End the run `failed`, with the step's error message as the run's error. |
| `continue` | Mark the step `failed` and move on, so a later `when` guard can read `steps.<id>.status` and `steps.<id>.error`. |

### Backoff

How the delay between retries grows.

| Value | Meaning |
| --- | --- |
| `fixed` | Every retry waits `initial_ms`. |
| `exponential` | Each retry waits twice as long as the last, starting at `initial_ms` and capped at `max_ms`. |

### WaitTimeout

What a wait does when its deadline passes with no event. Default `fail`.

| Value | Meaning |
| --- | --- |
| `fail` | The node fails. Its `on_error` decides what the run does next. |
| `continue` | The wait ends and the run moves on to the next node. A step that suspended runs again, with `timed_out` set. |

### ScheduleOverlap

What a schedule does when a fire comes due while a run it started is still running. Default `skip`.

| Value | Meaning |
| --- | --- |
| `skip` | Start nothing, and record the fire as `skipped`. |
| `cancel_previous` | Cancel the running runs, then start. |
| `allow` | Start beside them. |

### ScheduleMissed

What the fires that passed while no daemon was running come to. A fire handled more than 60 seconds after its time was missed. Default `run_once`.

| Value | Meaning |
| --- | --- |
| `run_once` | One catch-up run, for the latest of them. |
| `skip` | Nothing is started. |

### ScheduleState

Where a schedule is.

| Value | Meaning |
| --- | --- |
| `active` | It will fire again, at `next_fire_at`. |
| `paused` | It fires nothing until it is resumed. |
| `finished` | It has nothing left to fire: its `run_at` or its `end_at` passed. |

### FireTrigger

What asked for a fire.

| Value | Meaning |
| --- | --- |
| `schedule` | Its time came. |
| `manual` | Somebody asked for a run now. |

### FireOutcome

What became of a fire.

| Value | Meaning |
| --- | --- |
| `started` | It started the run in `run_id`. |
| `skipped` | A run of the schedule was still running and `overlap` is `skip`. |
| `missed` | No daemon was running at its time. The row stands for every fire from `fire_time` to `until` that started no run of its own. |
| `failed` | The run could not be started. `message` says why. |

### ValueKind

The JSON type of a value. Used where mcpd reports the shape of something it holds without returning the thing itself.

| Value | Meaning |
| --- | --- |
| `null` | The value was JSON null. |
| `boolean` | The value was `true` or `false`. |
| `number` | The value was a JSON number. |
| `string` | The value was a JSON string. |
| `array` | The value was a JSON array. |
| `object` | The value was a JSON object. |

### MonitorWatch

What a monitor measures over its window.

| Value | Meaning |
| --- | --- |
| `error_rate` | The fraction of runs that failed, 0 to 1. |
| `latency_p95` | Run duration at the ninety-fifth percentile, in milliseconds. |
| `cost` | Total spend across the window. |
| `trace_count` | How many runs happened. Catches a pipeline that has gone silent. |
| `score_mean` | The mean of the scorer named by `scorer_id`. |
| `step_count_divergence` | How far a run strays from the usual shape of its own definition. This watch sets no threshold in steps, because a step count is never high in absolute terms, only high for that definition. It reads the recent completed runs of one definition version, takes the median step count as the usual shape, and reports a run whose modified z-score against the median absolute deviation exceeds the monitor's bound, 3.5 by default. The median absolute deviation is used rather than a mean and a standard deviation because it tolerates up to half its sample being outliers, which is the case here: a runaway cohort must not be allowed to redefine normal. Fewer than twelve completed runs and the watch says nothing rather than guessing. A run that takes several times its usual number of steps trips this long before it reaches `max_steps`, and while its error rate is still zero. |
| `run_repetition` | How much a run repeats itself. For each run in the window, the highest number of attempts it made at any one node of its definition, counting a retry and a loop iteration of that node alike; the watch reads the mean of that number. One means no node ran twice. A loop that re-enters the same node, and a retry storm, both raise this before either reaches `error_rate`. |
| `metric` | One stored metric, named by `metric` and reduced over the window by `aggregation`. This is how a monitor watches anything the others do not, such as `mcpd.model.time_to_first_token` at its 95th percentile. |
| `measure` | Any number a query can answer, given by `query_source` and `measure`, such as the 90th percentile of `total_tokens` or the share of feedback that is negative. |

### MonitorCompare

Which way a monitor's threshold is breached.

| Value | Meaning |
| --- | --- |
| `above` | Trip when the value rises above the threshold. |
| `below` | Trip when the value falls below it. This is the direction that catches a quality regression, and a silent pipeline. |

### MonitorCondition

Where a monitor or an objective stands. A tripped condition latches: it stays tripped until the number recovers, and too little data never clears it, because silence is not recovery.

| Value | Meaning |
| --- | --- |
| `nominal` | Evaluated, and within its threshold. |
| `tripped` | Tripped, and not yet acknowledged. |
| `acknowledged` | Tripped, acknowledged, and still breaching. Returns to `nominal` on its own when the number recovers. |
| `insufficient` | Not enough data in the window to judge. Also the state before the first evaluation. |

### MonitorGroupBy

What a grouped monitor splits on. Each value is judged by itself and has its own alert.

| Value | Meaning |
| --- | --- |
| `agent` | The agent a step belongs to. |
| `tool` | The tool a step called. |
| `model` | The model a step called. |

### AlertSource

Where a monitor or an objective is defined.

| Value | Meaning |
| --- | --- |
| `config` | The daemon's configuration file. Read only here. |
| `stored` | The product: created, changed and deleted through the API or the interface. |

### DestinationChannel

How a destination is reached.

| Value | Meaning |
| --- | --- |
| `webhook` | A JSON POST to a URL, signed when a secret is set. |
| `slack` | A Slack incoming webhook. |
| `pagerduty` | PagerDuty, through the Events API v2. A recovery resolves the incident the alert opened. |
| `email` | Mail, through the daemon's own mail server. |

### DeliveryState

Where a notification stands.

| Value | Meaning |
| --- | --- |
| `pending` | Waiting for its next attempt. |
| `delivered` | The receiver took it. |
| `dead` | Every attempt failed, or the receiver refused it for good. It can be sent again by hand. |

### TextSearch

What the `q` parameter matches on this deployment's storage backend. Reported by `GET /v1/api/capabilities` so a search box can say what it searches instead of leaving a reader to infer it from a result set.

| Value | Meaning |
| --- | --- |
| `none` | `q` is not applied at all. No backend that ships declares this; a backend that did would be telling an interface to hide its search box rather than let somebody type into one that returns everything. |
| `substring` | `q` matches anywhere inside a word, so `heck` finds `checkout`. |
| `words` | `q` matches whole words only, which is what a person typing two words into a search box expects. There is no stemming: `refund` does not find `refunds`. |

### Partitioning

How the storage backend cuts each signal table on its anchor time. It decides whether expiring a day of data is a metadata operation on one part or a row-by-row delete.

| Value | Meaning |
| --- | --- |
| `none` | One table, no partitions. Retention removes rows. |
| `day` | One partition per day. |
| `month` | One partition per month. |

### Facet

A dimension a filter box can offer values for. The set is closed on purpose: each one is a column or a parsed field the daemon keeps a distinct-value list for as signals arrive, so answering is a read of a small table rather than a scan of every span in the retention window.

| Value | Meaning |
| --- | --- |
| `entity_kind` | The kind of thing a step was: an agent run, a tool call, a retrieval, and so on. |
| `entity_name` | The name of that thing, such as the tool that was called. |
| `service_name` | The service that reported the signal. |
| `environment` | The environment it came from, such as `production`. |
| `tag` | A tag carried on a run. |
| `metric_name` | A metric name, for the name box of a chart. |
| `metric_label_key` | A label key a metric point carries. Project-wide: these are every key seen in the project, not the keys of one named metric. |
| `metric_label_value` | A value one label key takes. Needs `key`, because the answer would otherwise be every value of every label mixed together. |

### DeltaSignal

A signal that can be polled for what has arrived. Only the three that carry a server-set arrival time: a score and a piece of feedback are stamped with the caller's own timestamp, so a watermark over them would either skip a late row or repeat every row for ever.

| Value | Meaning |
| --- | --- |
| `traces` | The run projection, which is what a run list refreshes from. |
| `spans` | Steps, for a waterfall that is still filling in. |
| `logs` | Log lines. |

### AspectReadiness

How far the daemon has got with one aspect for one entity. It is computed from the rows that are stored and never recorded, so it cannot go stale, and it is per entity and per aspect rather than global: one agent can have goal themes to read while its behaviour notes are still collecting.

| Value | Meaning |
| --- | --- |
| `collecting` | Fewer notes than a clustering pass needs. The floor is 50 notes for one aspect on one entity, and below it the daemon writes no snapshot at all rather than sorting a handful of sentences into themes nobody should draw a conclusion from. |
| `processing` | Enough notes to cluster, and no snapshot covers this aspect yet. The next pass will write one. Nothing is wrong and nothing needs doing. |
| `ready` | A snapshot covers this aspect, so themes exist and every theme route answers. |

### ThemeState

What happened to a theme between the previous snapshot and this one. The daemon matches themes across consecutive snapshots by their wording, so a theme keeps its id while its wording holds, and this records what that match found. It is computed from the two clusterings alone and never from a trace attribute.

| Value | Meaning |
| --- | --- |
| `birth` | The first snapshot this theme appears in. |
| `continue` | Present in the previous snapshot and in this one, matched to the same id. The ordinary state of a theme that is holding together. |
| `split` | The previous snapshot held one theme where this one holds several. The history point's `split_from` names the theme it came out of. |
| `merge` | Several themes in the previous snapshot are one theme here. The history point's `merged_from` names them. |
| `resurrection` | Present in an earlier snapshot, absent from the one immediately before this, and back now under its original id. A theme that comes and goes reads as one theme with gaps rather than as several short-lived ones. |
| `death` | The theme was in the previous snapshot and is in none of this one's clusters. Reachable only through a theme's history: a dead theme has no row in the snapshot it died in, so it is never a node in a flow. |

### ThemeNodeKind

What one node of a theme flow stands for. A stage holds its themes, at most one noise node and at most one overflow node, and the three together account for every trace in the stage, which is what lets the shares add up to one.

| Value | Meaning |
| --- | --- |
| `theme` | One theme. It carries a `theme_id`, so it can be filtered on, opened and followed through its history. |
| `noise` | The notes in this stage that joined no theme. Noise is not a failure bucket: it holds rare requests, wording nothing else matched and patterns that have not recurred yet, and a large noise share means varied traffic or too few notes rather than something going wrong. Its notes are read from the examples route with `noise` as the theme id. |
| `other` | The themes past `theme_limit_per_stage`, folded into one node so the stage totals still add up. It carries no `theme_id` and cannot be selected, filtered on or opened, because it is a presentation fold and not a group of anything. |

### SnapshotLandmarkReason

Why one snapshot is in a landmark selection. A timeline draws a couple of dozen points over a range that may hold thousands of passes, so the daemon chooses them and says why, rather than handing back the newest few and leaving the reader to assume that is the whole story.

| Value | Meaning |
| --- | --- |
| `range_start` | The oldest snapshot in the requested range. Always included, so a timeline starts where the range does. |
| `range_end` | The newest snapshot in the requested range. Always included, so a timeline ends at the current state. |
| `time_sample` | Chosen to spread the remaining points evenly over the range. Sampling is by time and not by ordinal, so an hour of frequent passes does not crowd out a quiet week. |

### KeyScope

What an account API key may do. The same six scopes the daemon's configured keys carry, under the same names as the `auth` value of each endpoint.

| Value | Meaning |
| --- | --- |
| `ingest` | Write signals, and read nothing. The key that lives in every process that emits a span. |
| `read` | Read stored signals: runs, spans, logs, metrics, scores, analytics and datasets. |
| `write` | Change stored data: scores, feedback, datasets, experiments and acknowledgements. |
| `admin` | Delete data and read the audit log. Also accepted where `execute` or `worker` is needed. |
| `execute` | Start, cancel and signal runs, and publish events to them. |
| `worker` | Claim steps and report their outcome. The key that lives in the process running step bodies. |

### OrgRole

What a member may do in an organisation. Each role maps onto the six key scopes on every project the organisation owns, unless a project role says otherwise.

| Value | Meaning |
| --- | --- |
| `owner` | Every scope on every project, and everything an admin may do. Only an owner may add or remove an owner, change quotas or delete the organisation. |
| `admin` | Every scope on every project. Invites and removes members below owner, sets roles, creates and deletes projects, and manages SSO, SCIM and every key in the organisation. |
| `member` | The `ingest`, `read`, `write`, `execute` and `worker` scopes. Everything but `admin`: a member cannot delete data or read the audit log. |
| `viewer` | The `read` scope only. |

### ProjectRole

A role on one project that replaces a member's organisation role there. Owners and admins keep their reach on every project whatever a project role says.

| Value | Meaning |
| --- | --- |
| `none` | No access to this project. |
| `viewer` | The `read` scope on this project. |
| `member` | Every scope but `admin` on this project. |
| `admin` | Every scope on this project. It does not let the member manage the organisation. |

### SsoProvider

How an organisation's members log in with single sign-on.

| Value | Meaning |
| --- | --- |
| `oidc` | Any OpenID Connect provider, such as Google, Microsoft Entra ID, Okta or Auth0, found through its issuer's discovery document. Authorization code flow with PKCE, state and nonce. |
| `github` | GitHub, through an OAuth app. GitHub issues no ID token, so the member is the GitHub user id and the email is the primary verified address GitHub reports. |

### PromptKind

The shape of a prompt's body.

| Value | Meaning |
| --- | --- |
| `text` | One template string, for a completion-style call. |
| `chat` | An ordered list of messages, each with a `role` and a `content` template, for a chat-style call. |

### ScorerDefinitionKind

How a stored scorer definition reaches its answer.

| Value | Meaning |
| --- | --- |
| `judge` | The configured judge model grades the run against the definition's `prompt`, in one call. |
| `code` | One of the daemon's code scorers, named in `builtin`, with the settings in `config` fixed. Free, and gives the same answer twice. |
| `rubric` | The configured judge model marks the answer against each criterion in `rubric`. The score is the weighted share that is met, and 0 when a required one is not. |

### ReviewStatus

Where an item in the review queue has got to.

| Value | Meaning |
| --- | --- |
| `pending` | Waiting for a person. |
| `reviewed` | A person looked at it and recorded what they found. |
| `dismissed` | A person looked at it and it needed nothing. |

### PlanId

A plan of hosted mcpd. A daemon you run yourself has no plans and no limits from one.

| Value | Meaning |
| --- | --- |
| `free` | No price. Ingest stops at the included events until the next month. |
| `pro` | A monthly price and a price for each event past the included ones. |
| `scale` | More events, a year of data, single sign-on, SCIM and the audit log. |
| `enterprise` | Agreed by contract and set by the operator. |

### DatasetItemChangeKind

What happened to a dataset case.

| Value | Meaning |
| --- | --- |
| `created` | The case was added. |
| `updated` | The case was replaced or edited. |
| `deleted` | The case was deleted from the dataset. Its history stays. |

### ImportFormat

How an imported file is written.

| Value | Meaning |
| --- | --- |
| `csv` | Comma-separated values with a header row. A quoted value may hold commas, quotes and line breaks. |
| `jsonl` | One JSON object per line. |

### VerdictStatus

What an experiment's pass marks say.

| Value | Meaning |
| --- | --- |
| `passed` | Every gate and every threshold holds. |
| `failed` | At least one gate or threshold does not hold. |
| `scored` | The experiment has scores and no pass marks, so nothing decides whether it is good enough. |

### PassMarkKind

Which kind of pass mark a result is for.

| Value | Meaning |
| --- | --- |
| `gate` | Every score must be perfect. |
| `threshold` | The mean must be inside the limits. |

### ScorerScope

What a scorer reads.

| Value | Meaning |
| --- | --- |
| `run` | One run. |
| `thread` | A whole conversation: the runs of one thread, oldest first. A run scored alone is read as a conversation of one turn. |

### ModelSettingsSource

Where the model a project uses comes from.

| Value | Meaning |
| --- | --- |
| `project` | The project's own settings. |
| `daemon` | The `judge` block of the daemon's configuration. |
| `none` | Nowhere: judged scorers and the playground cannot run. |

### AnnotationFieldKind

What a reviewer fills an annotation field with.

| Value | Meaning |
| --- | --- |
| `text` | Free text. |
| `number` | A number, between `min` and `max` when they are set. |
| `boolean` | Yes or no. |
| `choice` | One of the `options`. |

## Entities

### InputTokenDetails

Input tokens broken down by how the provider billed them. Every field is optional; absent means the provider did not report it, which is different from zero.

| Field | Type | Description |
| --- | --- | --- |
| `text` | `u64` | Ordinary text tokens: not cached, not audio, not image. |
| `cache_read` | `u64` | Tokens served from a prompt cache. Usually billed at a large discount. |
| `cache_write` | `u64` | Tokens written into a prompt cache, with those of the two counts by lifetime included. Usually billed at a premium. |
| `cache_write_5m` | `u64` | Tokens written to a five-minute ephemeral cache, where the provider prices TTLs separately. |
| `cache_write_1h` | `u64` | Tokens written to a one-hour ephemeral cache. |
| `audio` | `u64` | Audio input tokens. |
| `image` | `u64` | Image input tokens, including rendered PDF pages. |

### OutputTokenDetails

Output tokens broken down by kind.

| Field | Type | Description |
| --- | --- | --- |
| `text` | `u64` | Ordinary completion tokens. |
| `reasoning` | `u64` | Hidden reasoning tokens. Billed, and usually invisible in the response. |
| `audio` | `u64` | Audio output tokens. |
| `image` | `u64` | Image output tokens. |

### TokenUsage

Token counts for one model call. Totals are authoritative; the detail breakdowns explain them and are what cost is actually computed from.

| Field | Type | Description |
| --- | --- | --- |
| `input_tokens` | `u64` | Total input tokens. |
| `output_tokens` | `u64` | Total output tokens. |
| `total_tokens` | `u64` | Input plus output, when the provider reports a total that differs from the sum. |
| `input_details` | [`InputTokenDetails`](#inputtokendetails) | How the input tokens were billed. |
| `output_details` | [`OutputTokenDetails`](#outputtokendetails) | How the output tokens were billed. |

### Cost

What a span cost, in a single currency. mcpd computes this from a price book at ingest and stores the result, so a later price change never silently rewrites history.

| Field | Type | Description |
| --- | --- | --- |
| `currency` | `string` <span class="req">required</span> | ISO 4217 code. `USD` unless the price book says otherwise. |
| `input_cost` | `f64` | Cost attributable to input tokens. |
| `output_cost` | `f64` | Cost attributable to output tokens. |
| `total_cost` | `f64` | The sum, including any meter that is neither input nor output. |
| `price_book` | `string` | Identifier of the price book used, so a figure can be traced back to the rates that produced it. |
| `is_estimated` | `bool` <span class="req">required</span> | True when mcpd derived the cost from a price book, false when the producer reported it directly. |

### ModelParameters

The sampling settings a caller chose for one model call. Recorded because a run nobody can reproduce is a run nobody can debug, and the seed and the sampling settings are what a replay has to match. Every field is what the caller asked for, never what the provider did with it. None of them carries prompt or completion text, so a producer running with payload capture off still records all of them.

| Field | Type | Description |
| --- | --- | --- |
| `temperature` | `f64` | The sampling temperature the caller asked for. Absent when the caller left the provider's default in place, which is not the same as sending zero. |
| `top_p` | `f64` | Nucleus sampling: the caller asked the sampler to consider the smallest set of tokens whose probabilities reach this fraction. Absent when the caller set none. |
| `top_k` | `u32` | The caller asked the sampler to consider only this many of the most likely tokens. Not every provider offers it. |
| `max_tokens` | `u64` | The ceiling the caller put on output length. An answer that stops in the middle of a sentence usually stopped here, and this is the first field to read when one does. |
| `seed` | `i64` | The sampling seed the caller passed. Nothing in mcpd reads it. It is recorded because without it a run cannot be reproduced at all, and a comparison between two runs that differ only in their seed is worth nothing. |
| `stop_sequences` | `string`[] | The stop sequences the caller supplied. They are short strings the caller wrote, so they are settings rather than payload, and an answer that ends early often ends on one of them. Do not put prompt text here. |
| `has_response_format` | `bool` <span class="req">required</span> | True when the caller constrained the output to a fixed shape, such as a JSON schema or a grammar. The shape itself is not recorded: it can be large and it is caller-owned content, and what a reader needs is whether the constraint was on. |

### SpanError

Why a span failed.

| Field | Type | Description |
| --- | --- | --- |
| `message` | `string` <span class="req">required</span> | A human-readable message. Required: an error with no message is not actionable. |
| `kind` | `string` | The error class or code, such as `RateLimitError` or `ECONNRESET`. |
| `stack` | `string` | A stack trace, when the producer captured one. |
| `domain` | `string` | Which subsystem raised it. |
| `retryable` | `bool` | Whether the producer considered the failure worth retrying. |
| `details` | `json` | Structured detail. Passes through redaction like any other payload. |

### Correlation

The descriptive context a signal belongs to. Every field here is queryable and most are safe as metric labels; the high-cardinality ones (`user_id`, `session_id`, `request_id`) are queryable but blocked from metric labels by the cardinality filter.

| Field | Type | Description |
| --- | --- | --- |
| `project` | `string` <span class="req">required</span> | Which project this belongs to. The primary tenancy key. |
| `environment` | `string` | Deployment environment, such as `production` or `staging`. |
| `service_name` | `string` | The emitting service. |
| `service_version` | `string` | The emitting service's version, so a regression can be pinned to a release. |
| `session_id` | `string` | A user-facing session. Groups many traces into one conversation. |
| `thread_id` | `string` | A conversation thread within a session. |
| `user_id` | `string` | The end user. Hashed with a keyed digest at ingest, so runs can still be grouped by customer without storing who the customer is. Filtering on it hashes your query value the same way, so lookup keeps working. Rotating the key deliberately breaks the link. |
| `resource_id` | `string` | A tenant or workspace inside the calling application. |
| `run_id` | `string` | The producer's own identifier for this run. |
| `request_id` | `string` | The inbound request that caused this work. |
| `experiment_id` | `string` | Set when the run was produced by an experiment. |
| `release` | `string` | A release or git sha, for regression attribution. |

### SpanLink

A reference from this span to another, in this trace or a different one. Links express causality that parentage cannot: a batch job caused by twenty requests has twenty links and one parent.

| Field | Type | Description |
| --- | --- | --- |
| `trace_id` | `string` <span class="req">required</span> | The linked trace. |
| `span_id` | `string` | The linked span, when the link points at one rather than a whole trace. |
| `kind` | `string` | Why the link exists, such as `follows_from`, `retry_of` or `replay_of`. |
| `attributes` | `json` | Anything else about the relationship. |

### Page

Cursor pagination. Cursors are opaque and stable; never construct one by hand.

| Field | Type | Description |
| --- | --- | --- |
| `next_cursor` | `string` | Pass as `cursor` to fetch the next page. Absent on the last page. |
| `has_more` | `bool` <span class="req">required</span> | Whether another page exists. |
| `total` | `u64` | Total matching rows, when the backend could count them cheaply. |

### IngestBatch

One batch of signals sent to the native ingest endpoint. Any combination of the six signals may appear in a single batch; mcpd sorts them out. Supplying `ingest_key` makes the whole batch idempotent, so a client that retries after a timeout never double-counts.

| Field | Type | Description |
| --- | --- | --- |
| `spans` | [`Span`](#span)[] | Spans to record. |
| `logs` | [`LogRecord`](#logrecord)[] | Log records to record. |
| `metrics` | [`MetricPoint`](#metricpoint)[] | Metric observations to record. |
| `scores` | [`Score`](#score)[] | Machine evaluations to attach. |
| `feedback` | [`Feedback`](#feedback)[] | Human evaluations to attach. |
| `aspect_notes` | [`AspectNote`](#aspectnote)[] | Aspect notes to record. A note is a sentence about a trace, so it arrives with that trace's other signals, under the same idempotency key and through the same redactor. |
| `ingest_key` | `string` | Idempotency key for this batch. Replaying a batch with a key mcpd has already accepted is a no-op that still returns 200. |

### IngestError

Why one signal in a batch was refused.

| Field | Type | Description |
| --- | --- | --- |
| `signal` | [`SignalType`](#signaltype) <span class="req">required</span> | Which signal kind the failure was in. |
| `index` | `u32` <span class="req">required</span> | Position within that signal's array, so a client can find the offending record. |
| `message` | `string` <span class="req">required</span> | What was wrong, in terms the sender can act on. |

### IngestResult

What mcpd did with a batch. Counts are per signal, and `rejected` is never silently zero: a signal mcpd could not store is always reported with a reason.

| Field | Type | Description |
| --- | --- | --- |
| `accepted` | `u32` <span class="req">required</span> | How many signals were stored. |
| `rejected` | `u32` <span class="req">required</span> | How many were refused. |
| `duplicate` | `u32` <span class="req">required</span> | How many were recognised as a replay of an already-accepted batch and skipped. |
| `errors` | [`IngestError`](#ingesterror)[] | One entry per rejected signal, naming what was wrong and where. |

### TraceListResponse

A page of traces.

| Field | Type | Description |
| --- | --- | --- |
| `traces` | [`Trace`](#trace)[] <span class="req">required</span> | The matching traces, in the requested order. |
| `page` | [`Page`](#page) <span class="req">required</span> | Cursor and totals. |

### TraceSearch

A list of runs, by a filter that combines conditions freely.

| Field | Type | Description |
| --- | --- | --- |
| `project` | `string` | Which project to read. Several with commas between them, or `*` for every project the key reaches, up to 100. The key's own project, or the daemon's default, when left out. |
| `filter` | `json` | Only the runs this matches. A condition is `{"field": "outcome", "op": "eq", "value": "failed"}`, where `op` is a `FilterOp` and is `eq` when left out. Conditions combine as `{"and": [...]}`, `{"or": [...]}` and `{"not": {...}}`. `{"some_span": {...}}` asks that one step of the run matches the filter in it, which is over the fields of a span. |
| `from` | `string` | Only what started at or after this: an RFC 3339 timestamp, or relative to now, such as `-7d`. |
| `to` | `string` | Only what started before this, in the same forms. |
| `preview` | `bool` | Fill each run's input and output previews. Recorded in the audit log. |
| `sort` | `string` | `start_time`, which is the default, `duration`, `cost`, `span_count`, `tokens` or `score`. |
| `order` | `string` | `desc`, which is the default, or `asc`. |
| `limit` | `u32` | Page size, 1 to 500. 50 when left out. |
| `cursor` | `string` | The `next_cursor` of the page before. Send the same filter and sort with it. |

### SpanSearch

A list of steps, by a filter that combines conditions freely.

| Field | Type | Description |
| --- | --- | --- |
| `project` | `string` | Which project to read. Several with commas between them, or `*` for every project the key reaches, up to 100. The key's own project, or the daemon's default, when left out. |
| `filter` | `json` | Only the steps this matches. A condition is `{"field": "outcome", "op": "eq", "value": "failed"}`, where `op` is a `FilterOp` and is `eq` when left out. Conditions combine as `{"and": [...]}`, `{"or": [...]}` and `{"not": {...}}`. `{"in_trace": {...}}` asks that the run the step belongs to matches the filter in it, which is over the fields of a trace. |
| `from` | `string` | Only what started at or after this: an RFC 3339 timestamp, or relative to now, such as `-7d`. |
| `to` | `string` | Only what started before this, in the same forms. |
| `sort` | `string` | `start_time`, which is the default, `duration`, `cost` or `time_to_first_token`. |
| `order` | `string` | `desc`, which is the default, or `asc`. |
| `limit` | `u32` | Page size, 1 to 500. 50 when left out. |
| `cursor` | `string` | The `next_cursor` of the page before. Send the same filter and sort with it. |

### ThreadSummary

One conversation thread: the runs that carry its `thread_id`, added up. Totals are of the runs the request asked about.

| Field | Type | Description |
| --- | --- | --- |
| `project` | `string` <span class="req">required</span> | The project the runs are in. |
| `thread_id` | `string` <span class="req">required</span> | The thread. |
| `run_count` | `u32` <span class="req">required</span> | How many runs. |
| `error_count` | `u32` <span class="req">required</span> | How many of them failed. |
| `blocked_count` | `u32` <span class="req">required</span> | How many guardrails tripped in them. |
| `started_at` | `timestamp` <span class="req">required</span> | When the first run started. |
| `last_active_at` | `timestamp` <span class="req">required</span> | When the last one ended, or started if it is still going. |
| `input_tokens` | `u64` <span class="req">required</span> | Input tokens across the runs. |
| `output_tokens` | `u64` <span class="req">required</span> | Output tokens across them. |
| `total_cost` | `f64` | What they cost together, when any was priced. |
| `user_count` | `u32` <span class="req">required</span> | How many different users. |
| `user_id` | `string` | The user of the newest run, hashed as it is stored. |
| `resource_id` | `string` | The resource of the newest run. |
| `last_trace_id` | `string` | The newest run. |
| `last_name` | `string` | Its name. |
| `last_outcome` | [`SpanOutcome`](#spanoutcome) | How it ended. |
| `last_input_preview` | `string` | The start of its input as plain text. Filled when `preview` is asked for. |

### ThreadListResponse

A page of threads.

| Field | Type | Description |
| --- | --- | --- |
| `threads` | [`ThreadSummary`](#threadsummary)[] <span class="req">required</span> | The threads on this page. |
| `page` | [`Page`](#page) <span class="req">required</span> | Where the next page is. |

### TraceDetail

One trace and everything attached to it.

| Field | Type | Description |
| --- | --- | --- |
| `trace` | [`Trace`](#trace) <span class="req">required</span> | The trace projection. |
| `spans` | [`Span`](#span)[] <span class="req">required</span> | Every span, ordered by start time then by depth, so a waterfall renders without sorting. |
| `logs` | [`LogRecord`](#logrecord)[] | Logs, when `include` asked for them. |
| `scores` | [`Score`](#score)[] | Scores, when `include` asked for them. |
| `feedback` | [`Feedback`](#feedback)[] | Feedback, when `include` asked for them. |

### SpanListResponse

A page of spans.

| Field | Type | Description |
| --- | --- | --- |
| `spans` | [`Span`](#span)[] <span class="req">required</span> | The matching spans. |
| `page` | [`Page`](#page) <span class="req">required</span> | Cursor and totals. |

### LogListResponse

A page of log records.

| Field | Type | Description |
| --- | --- | --- |
| `logs` | [`LogRecord`](#logrecord)[] <span class="req">required</span> | The matching records. |
| `page` | [`Page`](#page) <span class="req">required</span> | Cursor and totals. |

### MetricSeriesPoint

One bucket of an aggregated series.

| Field | Type | Description |
| --- | --- | --- |
| `timestamp` | `timestamp` <span class="req">required</span> | Start of the bucket. |
| `value` | `f64` <span class="req">required</span> | The aggregated value. |
| `count` | `u64` | How many raw observations fell in this bucket. Distinguishes a genuine zero from no data. |
| `exemplar_trace_id` | `string` | A trace that contributed to this bucket, so a spike on the chart opens the run that caused it. |

### MetricHistogram

A histogram metric read back as distributions: the buckets of every point in the window added up, one distribution per label combination, with quantiles read from the merged counts.

Bucketed points from OpenTelemetry are added bucket by bucket; for a cumulative stream only the growth across the window counts. Points with one value each, such as mcpd's own derived durations, give exact quantiles and are placed into OpenTelemetry's default boundaries.

| Field | Type | Description |
| --- | --- | --- |
| `name` | `string` <span class="req">required</span> | The metric read. |
| `unit` | `string` | UCUM unit of the observations, for axis labelling. |
| `points_read` | `u64` <span class="req">required</span> | How many stored points were merged. |
| `truncated` | `bool` <span class="req">required</span> | Whether the window held more points than one read merges, so the newest ones were used and the rest left out. Narrow the window or add a filter. |
| `series` | [`HistogramSeries`](#histogramseries)[] <span class="req">required</span> | One distribution per label combination. |

### HistogramSeries

One merged distribution.

| Field | Type | Description |
| --- | --- | --- |
| `labels` | `json` | The `group_by` label values that identify this series. Absent when nothing was grouped. |
| `bounds` | `f64`[] <span class="req">required</span> | Upper bound of each bucket but the last, which is unbounded above. |
| `counts` | `u64`[] <span class="req">required</span> | Observations per bucket: one more entry than `bounds`. |
| `count` | `u64` <span class="req">required</span> | Every observation counted. |
| `sum` | `f64` | Their sum. |
| `min` | `f64` | The smallest observation, when the points recorded single values. |
| `max` | `f64` | The largest observation, when the points recorded single values. |
| `p50` | `f64` | Median. |
| `p90` | `f64` | 90th percentile. |
| `p95` | `f64` | 95th percentile. |
| `p99` | `f64` | 99th percentile. |
| `exact` | `bool` <span class="req">required</span> | Whether the quantiles are exact, read from single observations, or interpolated linearly inside the bucket the rank falls in. |
| `points_skipped` | `u64` <span class="req">required</span> | Points left out because their bucket boundaries differ from the ones most of this series uses. |

### MetricPointListResponse

A page of stored metric points, as they were recorded.

| Field | Type | Description |
| --- | --- | --- |
| `points` | [`MetricPoint`](#metricpoint)[] <span class="req">required</span> | The matching points. |
| `page` | [`Page`](#page) <span class="req">required</span> | Cursor and totals. |

### MetricSeries

One line on a chart: a single label combination over time.

| Field | Type | Description |
| --- | --- | --- |
| `labels` | `json` | The label values that identify this series. |
| `points` | [`MetricSeriesPoint`](#metricseriespoint)[] <span class="req">required</span> | Bucketed values, oldest first. |

### MetricSeriesResponse

An aggregated metric query result.

| Field | Type | Description |
| --- | --- | --- |
| `name` | `string` <span class="req">required</span> | The metric queried. |
| `unit` | `string` | UCUM unit, for axis labelling. |
| `bucket` | `string` <span class="req">required</span> | The bucket width actually used, which may differ from the request when mcpd chose it. |
| `series` | [`MetricSeries`](#metricseries)[] <span class="req">required</span> | One entry per label combination. |

### ScoreListResponse

A page of scores.

| Field | Type | Description |
| --- | --- | --- |
| `scores` | [`Score`](#score)[] <span class="req">required</span> | The matching scores. |
| `page` | [`Page`](#page) <span class="req">required</span> | Cursor and totals. |

### FeedbackListResponse

A page of feedback.

| Field | Type | Description |
| --- | --- | --- |
| `feedback` | [`Feedback`](#feedback)[] <span class="req">required</span> | The matching feedback. |
| `page` | [`Page`](#page) <span class="req">required</span> | Cursor and totals. |

### LatencyStats

Latency distribution over a window, in milliseconds.

| Field | Type | Description |
| --- | --- | --- |
| `p50` | `f64` | Median. |
| `p90` | `f64` | Ninetieth percentile. |
| `p95` | `f64` | Ninety-fifth percentile. |
| `p99` | `f64` | Ninety-ninth percentile. |
| `mean` | `f64` | Arithmetic mean. Reported alongside quantiles, never instead of them. |
| `max` | `f64` | Slowest observation in the window. |

### GroupedStat

One row of a grouped breakdown.

| Field | Type | Description |
| --- | --- | --- |
| `key` | `string` <span class="req">required</span> | The group's value, such as a model id. |
| `count` | `u64` <span class="req">required</span> | How many runs fell in this group. |
| `error_count` | `u64` <span class="req">required</span> | How many of them failed. |
| `total_cost` | `f64` | Spend attributable to this group. |
| `input_tokens` | `u64` | Input tokens for this group. |
| `output_tokens` | `u64` | Output tokens for this group. |
| `latency` | [`LatencyStats`](#latencystats) | Latency distribution within this group. |

### AnalyticsSummary

Headline numbers for a window. One request backs the overview screen.

| Field | Type | Description |
| --- | --- | --- |
| `from` | `timestamp` <span class="req">required</span> | Start of the window. |
| `to` | `timestamp` <span class="req">required</span> | End of the window. |
| `trace_count` | `u64` <span class="req">required</span> | Runs started in the window. |
| `span_count` | `u64` <span class="req">required</span> | Steps recorded in the window. |
| `error_count` | `u64` <span class="req">required</span> | Runs that failed. |
| `error_rate` | `f64` <span class="req">required</span> | Failures as a fraction of runs, between 0 and 1. |
| `latency` | [`LatencyStats`](#latencystats) <span class="req">required</span> | Run duration distribution. |
| `input_tokens` | `u64` <span class="req">required</span> | Input tokens consumed. |
| `output_tokens` | `u64` <span class="req">required</span> | Output tokens produced. |
| `total_cost` | `f64` <span class="req">required</span> | Total spend in the window. |
| `currency` | `string` <span class="req">required</span> | Currency of `total_cost`. |
| `groups` | [`GroupedStat`](#groupedstat)[] | Per-group rows, when `group_by` was supplied. |

### CostBucket

Spend in one time bucket for one group.

| Field | Type | Description |
| --- | --- | --- |
| `timestamp` | `timestamp` <span class="req">required</span> | Start of the bucket. |
| `key` | `string` <span class="req">required</span> | The group this row belongs to. |
| `total_cost` | `f64` <span class="req">required</span> | Spend in this bucket. |
| `input_tokens` | `u64` | Input tokens in this bucket. |
| `output_tokens` | `u64` | Output tokens in this bucket. |

### CostBreakdown

Where the money went.

| Field | Type | Description |
| --- | --- | --- |
| `from` | `timestamp` <span class="req">required</span> | Start of the window. |
| `to` | `timestamp` <span class="req">required</span> | End of the window. |
| `currency` | `string` <span class="req">required</span> | Currency of every figure in this response. |
| `total_cost` | `f64` <span class="req">required</span> | Total spend across the window. |
| `groups` | [`GroupedStat`](#groupedstat)[] <span class="req">required</span> | Totals per group, largest first. |
| `series` | [`CostBucket`](#costbucket)[] | A time series, when `bucket` was supplied. |

### Measure

One number to report for each group and each bucket.

| Field | Type | Description |
| --- | --- | --- |
| `agg` | [`AggregateFn`](#aggregatefn) <span class="req">required</span> | How the rows become a number. |
| `field` | `string` | The field to read, such as `duration_ms`, `value` or `user_id`. A number, except for `count_distinct`. |
| `label` | `string` | What the answer calls this number. Left out, it is the function and the field: `p95_duration_ms`, `count`. |
| `filter` | `json` | Count only the rows this matches, leaving the group and the window as they are. A condition is `{"field": "outcome", "op": "eq", "value": "failed"}`, where `op` is a `FilterOp` and is `eq` when left out. Conditions combine as `{"and": [...]}`, `{"or": [...]}` and `{"not": {...}}`. On runs, `{"some_span": {...}}` asks that one step matches. |

### AnalyticsQuery

A question about a window of one signal.

| Field | Type | Description |
| --- | --- | --- |
| `project` | `string` | Which project to read. Several with commas between them, or `*` for every project the key reaches, up to 100. The key's own project, or the daemon's default, when left out. |
| `source` | [`QuerySource`](#querysource) <span class="req">required</span> | Which signal to read. |
| `filter` | `json` | Only the rows this matches. A condition is `{"field": "outcome", "op": "eq", "value": "failed"}`, where `op` is a `FilterOp` and is `eq` when left out. Conditions combine as `{"and": [...]}`, `{"or": [...]}` and `{"not": {...}}`. On runs, `{"some_span": {...}}` asks that one step matches. |
| `from` | `string` | Start of the window, as an RFC 3339 timestamp or relative to now, such as `-7d`. A day before `to` when left out. |
| `to` | `string` | End of the window, in the same forms. Now when left out. |
| `measures` | [`Measure`](#measure)[] <span class="req">required</span> | What to report, 1 to 10 of them. The first one ranks the groups. |
| `group_by` | `string`[] | Split the numbers by up to 4 fields, such as `model`, `tag` or `metadata.tier`. A run with two tags counts in both groups. |
| `bucket` | `string` | Also report a series, one point per this much time: `5m`, `1h`, `1d`, or `auto` for about sixty points. |
| `compare_previous` | `bool` | Also report the same numbers for the window of the same length just before this one. |
| `order` | `string` | `desc` for the largest groups first, which is the default, or `asc`. |
| `limit` | `u32` | How many groups to return, 1 to 200. 20 when left out. |

### AnalyticsRow

The numbers of one group, or of one group in one bucket.

| Field | Type | Description |
| --- | --- | --- |
| `timestamp` | `timestamp` | When the bucket starts. On a point of a series only. |
| `group` | `json` | The group, as an object from each `group_by` field to its value as text, or to null for the rows that have none. Absent when nothing is grouped. |
| `values` | `json` <span class="req">required</span> | An object from each measure's label to its number, or to null when there was nothing to measure. |
| `previous` | `json` | The same object for the window before, when it was asked for. |

### AnalyticsResult

The answer to an `AnalyticsQuery`.

| Field | Type | Description |
| --- | --- | --- |
| `from` | `timestamp` <span class="req">required</span> | Start of the window that was read. |
| `to` | `timestamp` <span class="req">required</span> | End of it. |
| `bucket_seconds` | `u32` | How wide each bucket of the series is. |
| `groups` | [`AnalyticsRow`](#analyticsrow)[] <span class="req">required</span> | One row per group, ranked by the first measure. One row in all when nothing is grouped. |
| `series` | [`AnalyticsRow`](#analyticsrow)[] | Those groups over time, oldest first, when a bucket was asked for. A bucket that holds nothing is left out. |
| `truncated` | `bool` <span class="req">required</span> | Whether there were more groups than `limit`. |

### Widget

One question on a dashboard and how its answer is drawn. The dashboard gives it the project and the window.

| Field | Type | Description |
| --- | --- | --- |
| `title` | `string` <span class="req">required</span> | What it shows, for a reader. 1 to 200 characters. |
| `kind` | [`WidgetKind`](#widgetkind) <span class="req">required</span> | How the answer is drawn. A `number` takes one measure and no group, a `series` one measure, a `breakdown` one measure and at least one group, and a `table` at least one group. |
| `source` | [`QuerySource`](#querysource) <span class="req">required</span> | Which signal to read. |
| `measures` | [`Measure`](#measure)[] <span class="req">required</span> | What to report, 1 to 10 of them. The first one ranks the groups. |
| `filter` | `json` | Only the rows this matches. A condition is `{"field": "outcome", "op": "eq", "value": "failed"}`, where `op` is a `FilterOp` and is `eq` when left out. Conditions combine as `{"and": [...]}`, `{"or": [...]}` and `{"not": {...}}`. On runs, `{"some_span": {...}}` asks that one step matches. |
| `group_by` | `string`[] | Split the numbers by up to 4 fields, such as `model`, `tag` or `metadata.tier`. A run with two tags counts in both groups. |
| `bucket` | `string` | How much time one point of a `series` covers: `5m`, `1h`, `1d`, or `auto` for about sixty points, which is the default. |
| `compare_previous` | `bool` | On a `number` or a `series`, also show the window of the same length just before. |
| `order` | `string` | `desc` for the largest groups first, which is the default, or `asc`. |
| `limit` | `u32` | How many groups to show, 1 to 50. 10 when left out. |
| `wide` | `bool` | Give it the whole width of the dashboard rather than half. |

### Dashboard

A saved set of widgets that a project's readers share. Whoever may read the project may open it, so a link to one works for the whole team.

| Field | Type | Description |
| --- | --- | --- |
| `id` | `string` <span class="req">required</span> | Its identifier. |
| `project` | `string` <span class="req">required</span> | The project it belongs to, which is the one its widgets read. |
| `name` | `string` <span class="req">required</span> | What it is called. |
| `window` | `string` <span class="req">required</span> | How far back it looks when it is opened, such as `-24h` or `-7d`. |
| `widgets` | [`Widget`](#widget)[] <span class="req">required</span> | What is on it, in order. |
| `version` | `u32` <span class="req">required</span> | How many times it has been written, from 1. A change names the version it replaces. |
| `created_at` | `timestamp` <span class="req">required</span> | When it was made. |
| `updated_at` | `timestamp` <span class="req">required</span> | When it was last changed. |

### PutDashboardRequest

A dashboard to create, or to replace a stored one with.

| Field | Type | Description |
| --- | --- | --- |
| `name` | `string` <span class="req">required</span> | What it is called. 1 to 200 characters. |
| `window` | `string` | How far back it looks when it is opened, such as `-24h`. `-7d` when left out. |
| `widgets` | [`Widget`](#widget)[] <span class="req">required</span> | What is on it, in order. At most 24. |
| `version` | `u32` | The version this replaces. Required to change a dashboard, and not read when one is created. |

### DeleteResult

What a deletion removed.

| Field | Type | Description |
| --- | --- | --- |
| `deleted` | `u32` <span class="req">required</span> | How many records were removed, across every signal. |

### HealthStatus

Whether the server is alive and able to serve.

| Field | Type | Description |
| --- | --- | --- |
| `status` | `string` <span class="req">required</span> | `ok` or `degraded`. |
| `version` | `string` <span class="req">required</span> | The mcpd version serving this request. |
| `spec_version` | `string` <span class="req">required</span> | The data-model spec version this build implements. A client can refuse to talk to an incompatible server. |
| `uptime_seconds` | `u64` <span class="req">required</span> | How long this process has been running. |
| `storage` | `string` | Which storage backend is configured. |
| `detail` | `string` | What is degraded, when something is. |
| `signup` | `bool` | True when this daemon offers open sign-up: anyone may create an account at `POST /v1/api/account/signup` and log in at `POST /v1/api/account/login`. Absent when it does not, which is the default. The interface reads this to decide whether to show its sign-up and log-in screens. |
| `accounts` | `bool` | True when this daemon has accounts, with or without open sign-up. Absent when it does not. The interface reads this to show its log-in screen. |
| `sso` | `bool` | True when at least one organisation on this daemon logs in with single sign-on, so the log-in screen offers it. Absent otherwise. |

### ScorerInfo

One scorer mcpd can run, as described to a caller.

| Field | Type | Description |
| --- | --- | --- |
| `id` | `string` <span class="req">required</span> | Stable identifier, recorded on every score it produces. |
| `description` | `string` <span class="req">required</span> | What it measures, in one line. |
| `needs_config` | `bool` <span class="req">required</span> | Whether it needs settings to mean anything. A scorer that needs an expected answer cannot run without one. |
| `kind` | [`ScorerKind`](#scorerkind) <span class="req">required</span> | How the scorer reaches its answer. |
| `direction` | [`ScoreDirection`](#scoredirection) <span class="req">required</span> | Which way its value is better. |
| `scope` | [`ScorerScope`](#scorerscope) <span class="req">required</span> | Whether it reads one run or a whole conversation. |
| `config_keys` | `string`[] <span class="req">required</span> | The `ScorerConfig` settings it reads. Empty when it needs none. |
| `available` | `bool` <span class="req">required</span> | Whether this daemon can run it now. A judged scorer is unavailable until a `judge` block names an endpoint and a model. |

### ScorerConfig

Settings shared by the scorers that need them. Every field is optional; a scorer that needs one and does not get it declines instead of guessing.

| Field | Type | Description |
| --- | --- | --- |
| `needle` | `string` | Text the answer must contain, for `contains`. |
| `expected` | `string` | The expected answer, for `exact_match`. |
| `max_ms` | `f64` | A budget in milliseconds, for `latency_budget`. |
| `max_cost` | `f64` | A budget in currency units, for `cost_budget`. |
| `max_tool_calls` | `u32` | The most tool calls a healthy run should make, for `tool_efficiency`. |
| `span_kind` | [`SpanKind`](#spankind) | The kind of span that must be present in the run, for `span_present`. |
| `span_name` | `string` | The span name that must be present in the run, for `span_present`. Matched exactly against `Span.name`. |
| `tool_name` | `string` | The tool that must have run and ended `ok`, for `tool_succeeded`. Matched exactly against the `name` of a span whose kind is `tool_call`, `client_tool_call`, `provider_tool_call` or `mcp_tool_call`. |
| `forbidden` | `string`[] <span class="req">required</span> | Text the answer must not contain, for `excludes`. Any one of them fails the run. |
| `keywords` | `string`[] <span class="req">required</span> | Words or phrases the answer should mention, for `keyword_coverage`. The score is the share that appear. |
| `pattern` | `string` | A regular expression the answer must match somewhere, for `matches_pattern`. |
| `expected_tools` | `string`[] <span class="req">required</span> | The tools the run should call, for `tool_call_accuracy`, and the order it should call them in, for `tool_order`. Matched exactly against tool-call span names. |
| `forbidden_tools` | `string`[] <span class="req">required</span> | Tools the run must not call, for `tool_not_called`. |
| `trajectory_match` | `string` | How `trajectory` compares the tools the run called with `expected_tools`: `strict` for the same calls in the same order and nothing else, `ordered` for the expected calls in order with others allowed between them, `unordered` for every expected call in any order. Defaults to `ordered`. |
| `max_steps` | `u32` | The most steps a healthy run takes, for `trajectory`. A step is a tool call, a model generation or a handoff. |
| `min_chars` | `u32` | The shortest acceptable answer in characters, for `answer_length`. |
| `max_chars` | `u32` | The longest acceptable answer in characters, for `answer_length`. |
| `json_schema` | `json` | A JSON Schema the answer must satisfy, for `json_schema`. `type`, `properties`, `required`, `items`, `enum`, `minimum`, `maximum`, `minLength`, `maxLength` and `additionalProperties: false` are checked. |
| `context` | `string`[] <span class="req">required</span> | The passages the answer should rest on, for the judged scorers that read context. When empty, the outputs of the run's `retrieval` and `rag_vector_operation` spans are used. |
| `rubric` | [`RubricCriterion`](#rubriccriterion)[] <span class="req">required</span> | What the answer is held to, for `rubric`. |
| `available_tools` | `string`[] <span class="req">required</span> | The tools the agent could have called, for `tool_choice`. When empty, the judge sees only the tools the run called. |
| `case_sensitive` | `bool` <span class="req">required</span> | Case sensitivity for text comparisons. |

### ScoreRunRequest

A request to run scorers over runs that are already stored.

Scoring reads stored runs rather than running inline, so an evaluation can never add latency to the request it is judging, and a scorer that fails can never fail a user's request.

| Field | Type | Description |
| --- | --- | --- |
| `project` | `string` | Which project's runs to score. Defaults to the server's default project. |
| `trace_ids` | `string`[] <span class="req">required</span> | Score exactly these runs. Takes precedence over the window. |
| `from` | `timestamp` | Otherwise, score runs started after this time. |
| `limit` | `u32` | Most runs to score in one request, newest first, when `trace_ids` is empty. Unset, it is 100 for deterministic scorers, and for a pass with a judged scorer it is as many runs as fit in the request deadline. A judged pass that names more runs than fit, through `limit` or `trace_ids`, is refused with the cap. |
| `scorers` | `string`[] <span class="req">required</span> | Which scorers to run, by id. Empty means every scorer that needs no configuration. |
| `config` | [`ScorerConfig`](#scorerconfig) | Settings for the scorers that need them. |
| `span` | [`StepFilter`](#stepfilter) | Score each step this matches, up to 20 a run, instead of the run. A step is read as a run of its own: its input is the question, its output the answer, and the steps under it are its steps. |
| `source` | [`ScoreSource`](#scoresource) | What to record as the origin of these scores. |
| `dry_run` | `bool` <span class="req">required</span> | Report what would happen and store nothing. |

### SkippedScorer

A scorer that declined to answer on one run.

| Field | Type | Description |
| --- | --- | --- |
| `scorer_id` | `string` <span class="req">required</span> | Which scorer declined. |
| `trace_id` | `string` <span class="req">required</span> | Which run it declined on. |
| `reason` | `string` <span class="req">required</span> | Why. Never silent: a scorer that cannot answer is more interesting than one that returned a number. |

### ScoreRunResult

What one scoring pass did.

| Field | Type | Description |
| --- | --- | --- |
| `traces_scored` | `u32` <span class="req">required</span> | Runs looked at. |
| `scores_written` | `u32` <span class="req">required</span> | Scores produced and stored. |
| `next_cursor` | `string` | More runs are left than fit in one request. Send this as `cursor` to score the next ones. Only `score_experiment` returns it. |
| `skipped` | [`SkippedScorer`](#skippedscorer)[] <span class="req">required</span> | Every scorer that declined, with its reason. |
| `scores` | [`Score`](#score)[] <span class="req">required</span> | The scores themselves, so the caller sees them without a second read. |

### ScorerDelta

How one scorer moved between two experiments.

| Field | Type | Description |
| --- | --- | --- |
| `scorer_id` | `string` <span class="req">required</span> | Which scorer. |
| `baseline_mean` | `f64` | Mean on the baseline, when it ran there. |
| `baseline_n` | `u64` <span class="req">required</span> | Number of baseline observations. |
| `candidate_mean` | `f64` | Mean on the candidate. |
| `candidate_n` | `u64` <span class="req">required</span> | Number of candidate observations. |
| `delta` | `f64` | Candidate minus baseline. |
| `decidable` | `bool` <span class="req">required</span> | Whether the sample is large enough for the delta to mean anything. A deliberately blunt rule rather than a significance test: below twenty observations on either side, mcpd says the comparison is not decidable rather than dressing noise up as a finding. |
| `direction` | [`ScoreDirection`](#scoredirection) <span class="req">required</span> | Which way this scorer's value is better, from the catalogue. Scorers the daemon does not know read as higher is better. |
| `ci_low` | `f64` | Lower end of the 95% confidence interval on `delta`, from Welch's t-test. Absent when either side has fewer than two observations. |
| `ci_high` | `f64` | Upper end of that interval. |
| `p_value` | `f64` | Two-sided p-value for the difference in means. |
| `regressed` | `bool` <span class="req">required</span> | Whether this scorer moved the wrong way: decidable, and the whole interval on the worse side of zero. |

### ExperimentComparison

Two experiments, compared.

The point of an experiment is the comparison, so this reports the delta per scorer beside the sample sizes. A mean that moved on four runs is noise, and printing the counts next to it is what stops it being read as a result.

| Field | Type | Description |
| --- | --- | --- |
| `baseline` | `string` <span class="req">required</span> | The baseline's identifier. |
| `candidate` | `string` <span class="req">required</span> | The candidate's identifier. |
| `scorers` | [`ScorerDelta`](#scorerdelta)[] <span class="req">required</span> | One row per scorer present on either side. |
| `regressed` | `bool` <span class="req">required</span> | Whether any decidable scorer moved down. |

### CaptureRequest

A request to turn stored runs into dataset cases.

| Field | Type | Description |
| --- | --- | --- |
| `trace_ids` | `string`[] <span class="req">required</span> | The runs to capture. Each becomes one item, keeping its trace id so anyone can go back and read what actually happened. |
| `use_output_as_expected` | `bool` <span class="req">required</span> | Record each run's own output as the expected answer. Leave this off for a run that went wrong: capturing a bad answer as the reference would enshrine the bug. |

### CaptureResult

What a capture added to a dataset.

| Field | Type | Description |
| --- | --- | --- |
| `captured` | `u32` <span class="req">required</span> | Items added. |
| `requested` | `u32` <span class="req">required</span> | Runs asked for. A gap means a run was not found. |

### ItemsAdded

How many cases a dataset gained.

| Field | Type | Description |
| --- | --- | --- |
| `added` | `u32` <span class="req">required</span> | Items added. |

### ErasureResult

What an erasure request removed, counted per signal. The subject is not echoed back: it has been erased, and repeating it in a response that may be logged on the way out would write it down again.

| Field | Type | Description |
| --- | --- | --- |
| `project` | `string` <span class="req">required</span> | The project the erasure ran in. No other project was read or touched. |
| `traces` | `u32` <span class="req">required</span> | How many runs were removed. |
| `spans` | `u32` <span class="req">required</span> | How many spans were removed, with the prompts and completions they carried. |
| `logs` | `u32` <span class="req">required</span> | How many log lines were removed. |
| `metrics` | `u32` <span class="req">required</span> | How many metric points were removed. |
| `scores` | `u32` <span class="req">required</span> | How many scores were removed. |
| `feedback` | `u32` <span class="req">required</span> | How many pieces of feedback were removed. |
| `deleted` | `u32` <span class="req">required</span> | The total across every signal, so a caller that wants one number does not add them up. |
| `runs_erased` | `u32` | How many durable runs were removed from the run store, each with its step attempts, event log, deadlines, waits, the events it consumed and any span still queued for the trace store. A run is matched on the `user_id` in its correlation, as it was started with it, and removed with the whole tree of subworkflow runs it belongs to. Not part of `deleted`, which counts the trace store. Absent when this daemon does not serve runs. |
| `runs_in_flight` | `u32` | How many runs attributed to this person were left untouched because a run in their tree has not ended. Removing a live run would corrupt the workflow it is part of, so these are counted rather than skipped in silence, and `note` names the root runs. Cancel them, or let them end, then send the erasure again. Absent when this daemon does not serve runs. |
| `schedules_erased` | `u32` | How many schedules were deleted because the `user_id` in their correlation is this person. Their input is data about the person. Not part of `deleted`. Absent when this daemon does not serve runs. |
| `aspect_notes_erased` | `u32` | How many aspect notes were removed, matched by the run they describe and by the person stamped on them. Not part of `deleted`. Absent only from a store that holds no notes. |
| `dataset_items_erased` | `u32` | How many dataset cases captured from an erased run were emptied in place. They are not deleted, because a case was kept on purpose, so they are not part of `deleted`. |
| `datasets` | `string`[] <span class="req">required</span> | The datasets those emptied cases sit in, so the reply can say where they are. |
| `deletes_pending` | `bool` | True when the storage backend applies the deletes after this reply is sent, as ClickHouse does, so the counts say what matched rather than what has already left the disk. |
| `unmatchable_identifiers` | `u32` | How many stored identifiers this request could not have matched, because they were written in the other form, hashed or plain, from the one given. A number above zero means the counts may not be the whole answer. |
| `note` | `string` | Why the numbers above may not be the whole answer, in sentences an operator can repeat. Absent when they are the whole answer. |

### DefinitionDocument

A definition as you post it: the graph, and the id and version to store it under. The body is validated at write time against `spec/definition.schema.json`; a body the walker cannot run is refused with a 400 naming the field, and unknown fields are refused, so a guard that is spelled wrong is an error and not a run that skips its guard.

| Field | Type | Description |
| --- | --- | --- |
| `id` | `string` <span class="req">required</span> | The definition's identifier within its project. Matches `^[a-z][a-z0-9_]*$`. |
| `kind` | [`DefinitionKind`](#definitionkind) | What kind of definition. Absent means `workflow`, the only kind version 1 serves. |
| `version` | `u32` | The version to store the body under. Absent asks the daemon to choose: the version whose stored body is identical, or one past the highest stored. A named version that is free is taken; one held by an identical body is confirmed; one held by a different body is a 409, because a stored version never changes. |
| `body` | `json` <span class="req">required</span> | The document itself: `input_schema`, `limits`, `concurrency`, `priority`, `steps` and `output`. The definition schema names every field. |

### DefinitionVersion

Where a posted definition landed.

| Field | Type | Description |
| --- | --- | --- |
| `id` | `string` <span class="req">required</span> | The definition's identifier. |
| `version` | `u32` <span class="req">required</span> | The version the body is stored under. |
| `assigned` | `bool` <span class="req">required</span> | True when the daemon chose the number because the body was new. False when the body already existed at this version, or you named the version yourself. |

### RunCursor

The frontier of a run: which position in the definition's `steps` it has reached, and what sits there.

| Field | Type | Description |
| --- | --- | --- |
| `index` | `u32` <span class="req">required</span> | The index into `steps`, or their count at the end of the graph. |
| `construct` | [`ConstructKind`](#constructkind) <span class="req">required</span> | What is at that position. |
| `step_key` | `string` | The step this position belongs to, when the construct has one. A fan-out names its parent step; the branch and item keys are on the attempts. At `end` it is the step whose body ended the run, when one did. |

### RunTimer

A deadline the daemon holds for a run.

| Field | Type | Description |
| --- | --- | --- |
| `run_id` | `string` <span class="req">required</span> | Which run. |
| `step_key` | `string` | The step the deadline belongs to. Absent for a run-level deadline. |
| `kind` | [`TimerKind`](#timerkind) <span class="req">required</span> | Which deadline. |
| `due_at` | `timestamp` <span class="req">required</span> | When it fires. |

### RunWait

A suspension waiting for an event.

| Field | Type | Description |
| --- | --- | --- |
| `run_id` | `string` <span class="req">required</span> | Which run. |
| `definition_id` | `string` <span class="req">required</span> | Which definition the run is of. |
| `step_key` | `string` <span class="req">required</span> | The step that is waiting. |
| `event` | `string` <span class="req">required</span> | The event name an inbound event must match. |
| `key` | `string` <span class="req">required</span> | The rendered key that picks this run out of every run waiting on that event. |
| `message` | `string` | What is being asked, when the definition says: its `message` template, rendered when the run reached the wait. |
| `payload_schema` | `json` | The JSON Schema an answer has to satisfy, when the definition declares one. A payload that does not is a 400 and the wait stays open. |
| `created_at` | `timestamp` <span class="req">required</span> | When the run reached the wait. |
| `expires_at` | `timestamp` <span class="req">required</span> | When waiting stops and the node's `on_timeout` applies. |

### RunDetail

One run and everything the daemon holds for it.

| Field | Type | Description |
| --- | --- | --- |
| `run` | [`Run`](#run) <span class="req">required</span> | The run. |
| `attempts` | [`StepAttempt`](#stepattempt)[] <span class="req">required</span> | Every attempt, in the order they were written. |
| `timers` | [`RunTimer`](#runtimer)[] <span class="req">required</span> | The deadlines currently held. Empty once the run has ended. |
| `waits` | [`RunWait`](#runwait)[] <span class="req">required</span> | The suspensions currently open. Empty once the run has ended. |

### RunListResponse

A page of runs.

| Field | Type | Description |
| --- | --- | --- |
| `runs` | [`Run`](#run)[] <span class="req">required</span> | The matching runs, newest first. |
| `page` | [`Page`](#page) <span class="req">required</span> | Cursor and totals. |

### WaitListResponse

A page of open waits.

| Field | Type | Description |
| --- | --- | --- |
| `waits` | [`RunWait`](#runwait)[] <span class="req">required</span> | The waits that can still be answered, the one expiring soonest first. |
| `page` | [`Page`](#page) <span class="req">required</span> | The cursor for the next page. |

### ScheduleDocument

A schedule as you store it: which definition to run, and when. Exactly one of `cron` and `run_at` is given.

| Field | Type | Description |
| --- | --- | --- |
| `definition_id` | `string` <span class="req">required</span> | Which definition each fire runs. |
| `version` | `u32` | Which version. Absent runs the highest stored version at each fire. |
| `input` | `json` | The input of each run. A template that can read `${fire_time}`, the time the fire was for, and `${schedule_id}`. Checked against the definition's `input_schema` when it is stored and again at each fire. |
| `correlation` | [`Correlation`](#correlation) | Context for each run, as on a started one. `project` and `run_id` inside it are ignored. |
| `cron` | `string` | Five fields: minute, hour, day of month, month and day of week, with lists, ranges, steps and month and day names. Or one of `@hourly`, `@daily`, `@weekly`, `@monthly` and `@yearly`. When both day fields are restricted, a day that matches either one matches. |
| `timezone` | `string` | The IANA name of the timezone `cron` is read in, such as `Europe/Rome`. Default `UTC`. A local time the clock skips fires when the clock lands, and one it repeats fires once, unless the hour field is `*`. |
| `run_at` | `timestamp` | Fire once, at this instant. It has to be in the future when the schedule is new. |
| `end_at` | `timestamp` | No fire is later than this. |
| `overlap` | [`ScheduleOverlap`](#scheduleoverlap) | What a fire does while a run of this schedule is still running. Default `skip`. |
| `missed` | [`ScheduleMissed`](#schedulemissed) | What the fires that passed while no daemon was running come to. Default `run_once`. |
| `on_end` | [`OnEnd`](#onend) | Whom to tell when a run it started ends: a saved destination. |

### ScheduleFire

One row of a schedule's history. Kept for 90 days, or for the project's retention window when that is shorter.

| Field | Type | Description |
| --- | --- | --- |
| `fire_id` | `string` <span class="req">required</span> | Its identifier. |
| `schedule_id` | `string` <span class="req">required</span> | Which schedule. |
| `fire_time` | `timestamp` <span class="req">required</span> | The time it was for. |
| `until` | `timestamp` | On a `missed` row, the last of the fire times it stands for. |
| `trigger` | [`FireTrigger`](#firetrigger) <span class="req">required</span> | What asked for it. |
| `outcome` | [`FireOutcome`](#fireoutcome) <span class="req">required</span> | What became of it. |
| `run_id` | `string` | The run it started. |
| `message` | `string` | Why it started none. |
| `at` | `timestamp` <span class="req">required</span> | When the daemon handled it. |

### Schedule

A stored schedule and where it is. Each fire is claimed in the transaction that starts its run, so one fire is one run however many daemons share the store.

| Field | Type | Description |
| --- | --- | --- |
| `project` | `string` <span class="req">required</span> | Which project owns it. |
| `schedule_id` | `string` <span class="req">required</span> | Its name, unique within the project. |
| `definition_id` | `string` <span class="req">required</span> | Which definition each fire runs. |
| `version` | `u32` | Which version, when it is pinned. |
| `input` | `json` | The input of each run, as stored. |
| `correlation` | [`Correlation`](#correlation) | Context for each run. |
| `cron` | `string` | The cron expression, on a schedule that repeats. |
| `timezone` | `string` | The timezone `cron` is read in. |
| `run_at` | `timestamp` | The one instant, on a schedule that fires once. |
| `end_at` | `timestamp` | The last instant it may fire at. |
| `overlap` | [`ScheduleOverlap`](#scheduleoverlap) <span class="req">required</span> | What a fire does while a run of this schedule is still running. |
| `missed` | [`ScheduleMissed`](#schedulemissed) <span class="req">required</span> | What an outage comes to. |
| `on_end` | [`OnEndTarget`](#onendtarget) | Whom each run it starts tells when it ends. |
| `state` | [`ScheduleState`](#schedulestate) <span class="req">required</span> | Where it is. |
| `next_fire_at` | `timestamp` | When it fires next. Absent when it is paused or finished. |
| `upcoming` | `timestamp`[] <span class="req">required</span> | The next five fire times, the first of them `next_fire_at`. |
| `last_fire` | [`ScheduleFire`](#schedulefire) | The latest row of its history. |
| `created_at` | `timestamp` <span class="req">required</span> | When it was first stored. |
| `updated_at` | `timestamp` <span class="req">required</span> | When it was last changed. |

### ScheduleListResponse

A page of schedules.

| Field | Type | Description |
| --- | --- | --- |
| `schedules` | [`Schedule`](#schedule)[] <span class="req">required</span> | The schedules, by id. |
| `page` | [`Page`](#page) <span class="req">required</span> | The cursor for the next page. |

### ScheduleFireListResponse

A page of a schedule's history.

| Field | Type | Description |
| --- | --- | --- |
| `fires` | [`ScheduleFire`](#schedulefire)[] <span class="req">required</span> | The rows, newest first. |
| `page` | [`Page`](#page) <span class="req">required</span> | The cursor for the next page. |

### RunScheduleRequest

A request to run a schedule now.

| Field | Type | Description |
| --- | --- | --- |
| `idempotency_key` | `string` | Makes the call idempotent per project for 24 hours, as on a started run. |

### RunEventPage

A page of a run's event log.

| Field | Type | Description |
| --- | --- | --- |
| `events` | [`RunEvent`](#runevent)[] <span class="req">required</span> | The rows after the requested sequence number, in order. |
| `has_more` | `bool` <span class="req">required</span> | Whether rows beyond the last one here existed when the page was read. A run that is still moving will write more. |

### CauseLink

One edge of a cause chain: an ancestor step, and the template path through which the step below it read that ancestor's output. An ancestor read through two paths appears twice, once per path.

| Field | Type | Description |
| --- | --- | --- |
| `step_key` | `string` <span class="req">required</span> | The ancestor step, keyed the way the journal keys it: `refund/issue`, `classify[3]`, `poll[7]/classify`. |
| `status` | [`AttemptStatus`](#attemptstatus) <span class="req">required</span> | Where the ancestor's latest attempt ended. |
| `attempts` | `u32` <span class="req">required</span> | How many attempts were made at the ancestor. More than one on a step that ended `succeeded` is worth reading: it got there, but not the first time. |
| `template_path` | `string` <span class="req">required</span> | The path as the definition writes it inside `${...}`, such as `steps.classify.output.kind`. The definition declares this edge, so the chain is read rather than inferred from timing. |
| `consumed_by` | `string` <span class="req">required</span> | The step key that read this ancestor through `template_path`. On a direct edge it is the step the answer is about; deeper in the chain it is another ancestor. |
| `depth` | `u32` <span class="req">required</span> | How far this ancestor sits from the step the answer is about. `1` is read directly, `2` is read by something the step read directly, and so on. |
| `silent_producer` | `bool` <span class="req">required</span> | True when this ancestor ended `succeeded` and every step between it and the failed step ended `succeeded` too. Nothing on that path is marked failed, so no status code points at it and the value it produced is the suspect. It is not the same as `status` being `succeeded`: an ancestor sitting behind a step that did fail is not a silent producer, because that failure already explains the run. |
| `value_kind` | [`ValueKind`](#valuekind) | The JSON type `template_path` resolved to on the ancestor's stored output. The value itself is never returned, only its shape. Absent when there is no output to read, which is the case for a step that never ran and for one that failed. |
| `value_empty` | `bool` | True when that value was null, an empty string, an empty array or an empty object. A step that ended `succeeded` and handed the step below it nothing is the failure a status code cannot catch, and this is the field that shows it. Absent for the same reason `value_kind` is. |

### StepCause

Why one step of a run failed, answered by walking backwards along the data dependencies its definition declares. The daemon reads the run journal and the pinned definition version, both of which it has to hold to render `${...}` templates at all, so this answer is available with span payload capture off and with no model, prompt or completion involved.

| Field | Type | Description |
| --- | --- | --- |
| `run_id` | `string` <span class="req">required</span> | The run this answer is about. |
| `step_key` | `string` <span class="req">required</span> | The step this answer is about, as it was asked for. |
| `status` | [`AttemptStatus`](#attemptstatus) <span class="req">required</span> | Where that step's latest attempt ended. |
| `attempts` | `u32` <span class="req">required</span> | How many attempts were made at it. |
| `error` | [`StepError`](#steperror) | Why the latest attempt failed, when it did. Absent on a step that did not fail, because the endpoint answers for any step, not only a failed one. |
| `chain` | [`CauseLink`](#causelink)[] <span class="req">required</span> | The ancestors whose output this step consumed, directly or transitively. Ordered by `depth` ascending, then by the order the paths appear in the definition, so two calls against one run return the same list in the same order. Empty when the step reads nothing but the run input. |
| `truncated` | `bool` <span class="req">required</span> | True when the walk stopped at `max_depth` with ancestors left unvisited, so `chain` is a prefix of the answer rather than the whole of it. |

### StartRunRequest

A request to start a run.

| Field | Type | Description |
| --- | --- | --- |
| `project` | `string` | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |
| `definition_id` | `string` <span class="req">required</span> | Which definition to run. |
| `version` | `u32` | Which version. Absent pins the highest stored version at this moment, and the run records it. |
| `input` | `json` | The run's input. Validated against the definition's `input_schema` when it declares one; a failure is a 400. |
| `correlation` | [`Correlation`](#correlation) | Context to store on the run and copy onto every span the daemon writes for it. `project` and `run_id` inside it are ignored: the run's own values win. |
| `priority` | `i64` | From -100 to 100. Steps of the higher priority are offered to workers first. Absent takes the definition's `priority`, which is 0 unless it says otherwise. |
| `idempotency_key` | `string` | Makes the start idempotent per project for 24 hours: a repost returns the same run and starts nothing, and two simultaneous posts of one key produce one run. |
| `on_end` | [`OnEnd`](#onend) | Whom to tell when the run ends. Sent from an outbox, so a daemon that restarts or a receiver that is down delays it and does not lose it. |

### OnEnd

Whom to tell when a run ends. Exactly one of `destination_id` and `url` is given. What is sent says which run ended and how, and carries no input, output or state.

| Field | Type | Description |
| --- | --- | --- |
| `destination_id` | `string` | A saved destination of the project: a webhook, Slack, PagerDuty or email. |
| `url` | `string` | A URL to POST JSON to. On a daemon with accounts it has to be https and public. A schedule cannot carry one: save a destination for it. |
| `secret` | `string` | Signs what is posted to `url`, 16 characters or more. The header is `mcpd-signature: t=<unix seconds>,v1=<hex>`, where the hex is the HMAC-SHA256 of `<unix seconds>.<body>`. Stored encrypted and never returned. |
| `statuses` | [`RunStatus`](#runstatus)[] | Only when the run ends as one of these. Absent means every ending. |

### OnEndTarget

Whom a run tells when it ends, as it is shown. The parts that let their holder post are never returned.

| Field | Type | Description |
| --- | --- | --- |
| `destination_id` | `string` | The saved destination, when it names one. |
| `host` | `string` | The host of the URL, when it has one. The rest of the URL is not returned, because it is often a credential. |
| `signed` | `bool` <span class="req">required</span> | Whether what is posted to the URL is signed. |
| `statuses` | [`RunStatus`](#runstatus)[] <span class="req">required</span> | The endings it is told about. Empty means every one. |

### RerunRequest

A request to start a new run from one that has ended. An empty body starts the same run again.

| Field | Type | Description |
| --- | --- | --- |
| `from_step` | `string` | The id of a top-level step to start at. Everything before it is copied from the ended run and does not run again. Absent starts at the first step and copies nothing. |
| `input` | `json` | The new run's input, checked against the `input_schema`. Absent keeps the ended run's. |
| `version` | `u32` | Which version of the definition. Absent keeps the ended run's. With `from_step`, every step before it must be the same in both versions. |
| `repeat_at_most_once` | `bool` | Say `true` to run again an `at_most_once` step that already started. Absent refuses with a 409 that lists the steps. |
| `idempotency_key` | `string` | As on a start: a repost within 24 hours returns the same run and starts nothing. |

### WouldRepeat

The body of a 409 from a rerun. An `at_most_once` step that already started would run again.

| Field | Type | Description |
| --- | --- | --- |
| `error` | `string` <span class="req">required</span> | Always `would_repeat`. |
| `message` | `string` <span class="req">required</span> | The reason, in words. |
| `steps` | `string`[] <span class="req">required</span> | The steps that would run again. A step of a child run is written after the step that started the child: `billing > charge`. |

### ClaimRequest

A worker asking for work.

| Field | Type | Description |
| --- | --- | --- |
| `project` | `string` | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |
| `worker_id` | `string` <span class="req">required</span> | Who is asking. Recorded on the attempt as `lease_owner` and in the run's event log. Nothing else about the worker is stored. |
| `max` | `u32` <span class="req">required</span> | The most leases to hand back, 1 to 100. |
| `wait_ms` | `u32` <span class="req">required</span> | How long to hold the request open waiting for work, 0 to 60000 milliseconds. The daemon holds a claim for at most four fifths of its request timeout, 24000 at the default 30 seconds, so a longer wait is answered early rather than cut off with a 503. An empty answer means nothing became runnable in time: reissue the claim. |
| `run_id` | `string` | Restrict the claim to one run, which is how a script drives its own run inline. |

### StepLease

A step handed to a worker. Every later call about the attempt is addressed by `lease_id`.

| Field | Type | Description |
| --- | --- | --- |
| `lease_id` | `string` <span class="req">required</span> | The address of every later call about this attempt. |
| `run_id` | `string` <span class="req">required</span> | Which run. |
| `project` | `string` <span class="req">required</span> | Which project the run belongs to. |
| `definition_id` | `string` <span class="req">required</span> | Which definition the run is executing. |
| `definition_version` | `u32` <span class="req">required</span> | Which version. Fail the lease with class `unservable` if you do not serve it. |
| `step_key` | `string` <span class="req">required</span> | The step to run. A worker that does not recognise it fails the lease with class `unservable` rather than guessing. |
| `kind` | [`StepKind`](#stepkind) <span class="req">required</span> | Whether this is a plain task or an agent turn. |
| `attempt` | `u32` <span class="req">required</span> | Which attempt this is. The fence: a call about this lease is refused once a later attempt exists. |
| `effect` | [`Effect`](#effect) <span class="req">required</span> | Under `at_most_once`, post `started` and wait for its 200 before running the body. |
| `expires_at` | `timestamp` <span class="req">required</span> | When the lease lapses. Heartbeat every `heartbeat_ms` to keep it. |
| `deadline_ms` | `u64` | The step's own timeout, when the node declares one. It bounds the attempt whatever the heartbeats say. |
| `idempotency_key` | `string` <span class="req">required</span> | A key stable across every attempt of this step: the SHA-256 of `run_id:step_key`. Pass it to any downstream call that can deduplicate. |
| `input` | `json` | The node's `input` template rendered for this attempt, or the run's input when the node declares none. |
| `prior` | `json` <span class="req">required</span> | The ended attempts of earlier steps, keyed by step id: `{ status, output?, error? }` for the latest attempt of each, or `{ status: skipped }`. Only ended attempts appear. |
| `state` | `json` | The run's state object as it stands. |
| `correlation` | [`Correlation`](#correlation) <span class="req">required</span> | The run's correlation, with `run_id` set. Put it on every span you record inside this step. |
| `trace_id` | `string` <span class="req">required</span> | The run's trace. Set it on every span you record inside this step. |
| `span_id` | `string` <span class="req">required</span> | The span the daemon has already opened for this attempt. Set it as `parent_span_id` on your own spans, so a model call or a tool call nests under the step. |
| `parent_span_id` | `string` <span class="req">required</span> | The run's root span, which this attempt's span hangs off. |
| `resume` | [`StepResume`](#stepresume) | The answer, when an earlier attempt of this step suspended. The body runs from its first line again and reads it. |

### ClaimResponse

What a claim answered.

| Field | Type | Description |
| --- | --- | --- |
| `leases` | [`StepLease`](#steplease)[] <span class="req">required</span> | Zero to `max` leases. Empty when nothing became runnable within `wait_ms`. |

### LeaseState

What `started` and `heartbeat` answer.

| Field | Type | Description |
| --- | --- | --- |
| `expires_at` | `timestamp` <span class="req">required</span> | The lease's new expiry. |
| `reclaimed` | `bool` <span class="req">required</span> | True when this call found the attempt `orphaned` and restored it to the state it came from. |

### StepUsage

Token usage a worker reports on `complete`. The daemon prices it from its price book and charges the attempt, the run and the root of the run tree.

| Field | Type | Description |
| --- | --- | --- |
| `input_tokens` | `u64` | Total input tokens. |
| `output_tokens` | `u64` | Total output tokens. |
| `total_tokens` | `u64` | Input plus output, when the provider reports a total that differs from the sum. |
| `input_details` | [`InputTokenDetails`](#inputtokendetails) | How the input tokens were billed. |
| `output_details` | [`OutputTokenDetails`](#outputtokendetails) | How the output tokens were billed. |
| `model` | `string` | The model that produced the usage, which the price book needs to price it. |
| `provider` | `string` | The provider that served the model. |

### StepResult

What a worker posts to complete a step.

| Field | Type | Description |
| --- | --- | --- |
| `output` | `json` | The step's output. Later steps read it as `steps.<id>.output`. |
| `state` | `json` | An object to merge shallowly into the run's state. |
| `usage` | [`StepUsage`](#stepusage) | Token usage to price and charge. |
| `end_run` | `bool` | End the run here, succeeded, with this `output` as the run's. Whatever is still going is ended. In a child run it ends the child and the parent goes on. Not together with `wait`. |
| `wait` | [`StepWait`](#stepwait) | Suspend the step until somebody answers. The attempt ends as `suspended`, `output` is what it keeps, and the answer offers the step again with `resume` on the lease. Not together with `end_run`. |

### StepWait

What a suspended step waits for. It is an open wait like that of a `wait_event`: listed, answered, checked and expired in the same way.

| Field | Type | Description |
| --- | --- | --- |
| `timeout_ms` | `u64` <span class="req">required</span> | How long to wait, in milliseconds. |
| `message` | `string` | What is being asked, for whoever answers. |
| `payload_schema` | `json` | The JSON Schema an answer has to satisfy. |
| `event` | `string` | The event name. Absent means `resume`. |
| `key` | `string` | The key an event is routed by. Absent means `<run_id>:<step_key>`, which an answer addressed to the run does not need to know. |
| `accept_parked` | `bool` | Whether an event that arrived before counts. Absent means true. |
| `on_timeout` | [`WaitTimeout`](#waittimeout) | What the deadline does. `fail`, the default, fails the step. `continue` runs it again with `timed_out` set. |

### StepResume

The answer to what an earlier attempt of the step asked.

| Field | Type | Description |
| --- | --- | --- |
| `payload` | `json` | What the event carried. |
| `event_id` | `string` | The event. Absent when the deadline passed. |
| `timed_out` | `bool` <span class="req">required</span> | Whether the deadline passed with no answer. |
| `output` | `json` | What the suspended attempt kept. |

### AppendDeltas

Some of what a body says while it runs.

| Field | Type | Description |
| --- | --- | --- |
| `index` | `u64` <span class="req">required</span> | The number of the first item within the attempt, from zero. A call that is sent again names the same one, and nothing is kept twice. |
| `items` | `json`[] <span class="req">required</span> | What it said, in order, 1000 at most. A string is text to be joined to the text before it. Anything else is yours to read. |

### DeltaAck

What became of the output that was sent.

| Field | Type | Description |
| --- | --- | --- |
| `next` | `u64` <span class="req">required</span> | The index the next item has. |
| `full` | `bool` <span class="req">required</span> | Whether the attempt has kept the 4 MiB it may. Nothing sent after is kept, so stop sending. |

### StepDelta

Live output of one attempt, as one call sent it.

| Field | Type | Description |
| --- | --- | --- |
| `n` | `u64` <span class="req">required</span> | Its number in the run, from one, increasing across every step. Read on after it to reattach. |
| `step_key` | `string` <span class="req">required</span> | Which step. |
| `attempt` | `u32` <span class="req">required</span> | Which attempt. A later attempt starts its output over. |
| `index` | `u64` <span class="req">required</span> | How many items the attempt had sent before these. |
| `items` | `json`[] <span class="req">required</span> | What it said, in order. |
| `at` | `timestamp` <span class="req">required</span> | When it was written. |

### RunDeltaPage

The live output of a run after a number.

| Field | Type | Description |
| --- | --- | --- |
| `deltas` | [`StepDelta`](#stepdelta)[] <span class="req">required</span> | The output, in order. |
| `next` | `u64` <span class="req">required</span> | The `after` of the next call. |
| `ended` | `bool` <span class="req">required</span> | Whether the run has ended and nothing will follow. |

### StepError

Why a step failed, as the worker reports it.

| Field | Type | Description |
| --- | --- | --- |
| `class` | [`StepErrorClass`](#steperrorclass) <span class="req">required</span> | What kind of failure. Decides whether the daemon retries. |
| `message` | `string` <span class="req">required</span> | What went wrong, for the person reading the run. |
| `details` | `json` | Structured detail. Stored on the attempt. |
| `retry_after_ms` | `u64` | The least the daemon should wait before the next attempt, when the worker knows: a rate limit's reset, say. Honoured when it is larger than the backoff. At most 315360000000 (3650 days), the bound on every duration in a definition; a larger value is a 400 naming this field. |

### StepFailure

What a worker posts to fail a step.

| Field | Type | Description |
| --- | --- | --- |
| `error` | [`StepError`](#steperror) <span class="req">required</span> | Why it failed. |

### StepAck

What `complete` and `fail` answer.

| Field | Type | Description |
| --- | --- | --- |
| `run_status` | [`RunStatus`](#runstatus) <span class="req">required</span> | Where the run is after this call. |
| `next` | `string` <span class="req">required</span> | `claim` when more work is runnable now, `idle` otherwise. |
| `attempts_left` | `u32` | After a `fail`: how many attempts the node's retry budget still allows. |

### StepConflict

The body of a 409 from a worker call. `reason` says what is true and what the worker should do next.

| Field | Type | Description |
| --- | --- | --- |
| `error` | `string` <span class="req">required</span> | Always `conflict`. |
| `reason` | [`ConflictReason`](#conflictreason) <span class="req">required</span> | Which conflict. |
| `message` | `string` <span class="req">required</span> | The reason, in words. |
| `attempt` | `u32` <span class="req">required</span> | The attempt the lease addressed. |
| `attempt_status` | [`AttemptStatus`](#attemptstatus) | Where that attempt is, when it still exists. Under `already_applied` this says how the step ended. |
| `run_status` | [`RunStatus`](#runstatus) <span class="req">required</span> | Where the run is. |

### PublishEventRequest

An event for whichever run is waiting for it.

| Field | Type | Description |
| --- | --- | --- |
| `project` | `string` | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |
| `event` | `string` <span class="req">required</span> | The event name, matched against open waits. |
| `key` | `string` <span class="req">required</span> | Matched against the rendered `key` of each waiting run. Delivered to the matching run whose wait expires soonest. |
| `payload` | `json` | Becomes the waiting step's output. |
| `event_id` | `string` | Your own id for this event. A supplied id seen before answers `duplicate` and writes nothing, whether or not a run is waiting. Absent, the daemon derives one from `project`, `event`, `key` and `payload`, and a derived id counts as a duplicate only when no run is waiting, because two identical approvals for two runs on one key are two events. Send your own id from any handler that can be retried. |

### EventReceipt

What publishing an event did.

| Field | Type | Description |
| --- | --- | --- |
| `outcome` | [`EventOutcome`](#eventoutcome) <span class="req">required</span> | Delivered, parked or duplicate. |
| `event_id` | `string` <span class="req">required</span> | The id used, supplied or derived. |

### SignalRequest

An event for one run, addressed by run id rather than by key. The daemon reads the run's open wait on `event`, takes its key, and routes the event as a published one.

| Field | Type | Description |
| --- | --- | --- |
| `event` | `string` <span class="req">required</span> | The event name. The run must hold an open wait on it. |
| `step_key` | `string` | Which wait, when the run holds several on the event. Absent takes the one that expires soonest. |
| `payload` | `json` | Becomes the waiting step's output. Checked against the wait's `payload_schema` when it has one. |
| `event_id` | `string` | Your own id for this event, deduplicated as on a published event. |

### WorkerRegistration

A worker announcing the definitions it serves.

| Field | Type | Description |
| --- | --- | --- |
| `project` | `string` | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |
| `worker_id` | `string` <span class="req">required</span> | Who is registering. Not stored: dispatch reads the runnable set, never a worker table. |
| `definitions` | [`DefinitionDocument`](#definitiondocument)[] <span class="req">required</span> | Each is stored under the versioning rule, exactly as if posted to the definitions endpoint. |

### WorkerRegistered

What registering answered.

| Field | Type | Description |
| --- | --- | --- |
| `worker_id` | `string` <span class="req">required</span> | The id you registered with. |
| `registered` | [`DefinitionVersion`](#definitionversion)[] <span class="req">required</span> | Where each definition landed, in the order posted. |
| `lease_ttl_ms` | `u64` <span class="req">required</span> | How long a lease lasts without a heartbeat. |
| `heartbeat_ms` | `u64` <span class="req">required</span> | How often to heartbeat a held lease: a third of `lease_ttl_ms`. |

### Monitor

A saved condition the daemon evaluates on a schedule, and tells its destinations about when it trips and when it recovers. Create one through the API or the interface, or define it in the daemon's configuration file, where it is read only.

| Field | Type | Description |
| --- | --- | --- |
| `source` | [`AlertSource`](#alertsource) <span class="req">required</span> | Where it is defined. |
| `version` | `u32` | Its version, which a change names. Absent for one in the configuration file. |
| `id` | `string` <span class="req">required</span> | Stable identifier. |
| `name` | `string` <span class="req">required</span> | What a person should read when it trips. |
| `project` | `string` <span class="req">required</span> | Which project it watches. |
| `watch` | [`MonitorWatch`](#monitorwatch) <span class="req">required</span> | What it measures. |
| `scorer_id` | `string` | Which scorer, when `watch` is `score_mean`. |
| `metric` | `string` | Which metric, when `watch` is `metric`. |
| `aggregation` | `string` | How the metric is reduced over the window, when `watch` is `metric`: `sum`, `count`, `mean`, `min`, `max`, `p50`, `p90`, `p95` or `p99`. Defaults to `mean`. |
| `query_source` | [`QuerySource`](#querysource) | Which signal is read, when `watch` is `measure`. |
| `measure` | [`Measure`](#measure) | The number, when `watch` is `measure`: the same shape a query takes, so any number a query can answer can be watched. Its `filter` limits what this number counts, and what `min_samples` counts with it. For `share`, `min_samples` counts all the rows the share is of. |
| `compare` | [`MonitorCompare`](#monitorcompare) <span class="req">required</span> | Which direction trips it. |
| `threshold` | `f64` <span class="req">required</span> | The threshold. |
| `recovery_threshold` | `f64` | Where a tripped monitor recovers. Set it on the safe side of `threshold`, so a value that hovers around the threshold does not trip and recover again and again. Defaults to `threshold`. |
| `window_seconds` | `u32` <span class="req">required</span> | How far back each evaluation looks. |
| `min_samples` | `u64` <span class="req">required</span> | The fewest runs the window must contain before the monitor will trip. Without it a single failed run in a quiet hour is a 100% error rate, and the first thing anyone does with an alert that cries wolf is mute it. |
| `z_bound` | `f64` <span class="req">required</span> | How far one run may stray from the usual step count of its definition before it counts as divergent, as a modified z-score. Read only by `step_count_divergence`. The threshold then says how many such runs a window may hold. |
| `filter` | `json` | Only what matches this filter, in the shape `POST /v1/api/spans/query` takes: `{"field": "environment", "value": "production"}`, joined with `and`, `or` and `not`. |
| `group_by` | [`MonitorGroupBy`](#monitorgroupby) | Judge each value by itself, with an alert for each. The 50 values with the most data in the window are judged. |
| `destinations` | `string`[] <span class="req">required</span> | The ids of the destinations it notifies. |
| `webhook` | `string` | The host of the webhook set in the configuration file, never the whole URL, because a webhook URL is often its own credential. A monitor made in the product uses `destinations` instead. |
| `enabled` | `bool` <span class="req">required</span> | Whether it is evaluated at all. |

### MonitorReading

One evaluation of a monitor.

| Field | Type | Description |
| --- | --- | --- |
| `monitor_id` | `string` <span class="req">required</span> | Which monitor. |
| `at` | `timestamp` <span class="req">required</span> | When it was evaluated. |
| `value` | `f64` | The measured value, when there was enough data to measure one. |
| `samples` | `u64` <span class="req">required</span> | How many runs the window held. |
| `condition` | [`MonitorCondition`](#monitorcondition) <span class="req">required</span> | The resulting condition. |
| `detail` | `string` <span class="req">required</span> | What a person should read. |

### MonitorState

A monitor and the condition it is latched in.

| Field | Type | Description |
| --- | --- | --- |
| `monitor` | [`Monitor`](#monitor) <span class="req">required</span> | The monitor. |
| `condition` | [`MonitorCondition`](#monitorcondition) <span class="req">required</span> | Its current condition. For a grouped monitor, the worst among its groups. |
| `last` | [`MonitorReading`](#monitorreading) | The most recent reading. Absent before the first evaluation. For a grouped monitor, the reading of its worst group. |
| `tripped_at` | `timestamp` | When it first tripped, while it stays tripped. |
| `groups` | [`MonitorGroup`](#monitorgroup)[] <span class="req">required</span> | Each value of `group_by` and the condition it is latched in, the worst first. Empty when the monitor is not grouped. |

### MonitorGroup

One value of a grouped monitor, judged by itself.

| Field | Type | Description |
| --- | --- | --- |
| `key` | `string` <span class="req">required</span> | The value, such as a model id. |
| `condition` | [`MonitorCondition`](#monitorcondition) <span class="req">required</span> | Its current condition. |
| `last` | [`MonitorReading`](#monitorreading) | The most recent reading. |
| `tripped_at` | `timestamp` | When it first tripped, while it stays tripped. |

### PutMonitorRequest

A monitor to create, or the whole of one that replaces what is stored.

| Field | Type | Description |
| --- | --- | --- |
| `name` | `string` <span class="req">required</span> | What a person should read when it trips. |
| `watch` | [`MonitorWatch`](#monitorwatch) <span class="req">required</span> | What it measures. |
| `scorer_id` | `string` | Which scorer, when `watch` is `score_mean`. |
| `metric` | `string` | Which metric, when `watch` is `metric`. |
| `aggregation` | `string` | How the metric is reduced over the window, when `watch` is `metric`: `sum`, `count`, `mean`, `min`, `max`, `p50`, `p90`, `p95` or `p99`. Defaults to `mean`. |
| `query_source` | [`QuerySource`](#querysource) | Which signal is read, when `watch` is `measure`. |
| `measure` | [`Measure`](#measure) | The number, when `watch` is `measure`: the same shape a query takes, so any number a query can answer can be watched. Its `filter` limits what this number counts, and what `min_samples` counts with it. For `share`, `min_samples` counts all the rows the share is of. |
| `compare` | [`MonitorCompare`](#monitorcompare) <span class="req">required</span> | Which direction trips it. |
| `threshold` | `f64` <span class="req">required</span> | The threshold. |
| `recovery_threshold` | `f64` | Where a tripped monitor recovers. Set it on the safe side of `threshold`, so a value that hovers around the threshold does not trip and recover again and again. Defaults to `threshold`. |
| `window_seconds` | `u32` | How far back each evaluation looks, from 60 seconds to 30 days. Defaults to 300. |
| `min_samples` | `u64` | The fewest runs, or points for a metric, the window must contain before it will trip. Defaults to 20. |
| `z_bound` | `f64` | The modified z-score past which a run is divergent. Defaults to 3.5. |
| `filter` | `json` | Only what matches this filter, in the shape `POST /v1/api/spans/query` takes: `{"field": "environment", "value": "production"}`, joined with `and`, `or` and `not`. Not taken by `score_mean` or by the two watches that read durable runs. |
| `group_by` | [`MonitorGroupBy`](#monitorgroupby) | Judge each value by itself, with an alert for each. Taken by `error_rate`, `latency_p95`, `cost`, `trace_count` and `metric`, and by `measure` over spans or metrics. |
| `destinations` | `string`[] | The ids of the destinations to notify. None means the alert is only shown and logged. |
| `enabled` | `bool` | Whether it is evaluated. Defaults to `true`. |
| `version` | `u32` | When changing one, the version it replaces. Refused with 409 when somebody changed it since. Leave it out to create. |

### BacktestRequest

A monitor to try on stored data. Nothing is saved and nothing is sent.

| Field | Type | Description |
| --- | --- | --- |
| `monitor` | [`PutMonitorRequest`](#putmonitorrequest) <span class="req">required</span> | The monitor. |
| `from` | `timestamp` | Where to start. Defaults to 24 hours before `to`. |
| `to` | `timestamp` | Where to stop. Defaults to now. |

### BacktestSeries

What one value of a backtested monitor would have done.

| Field | Type | Description |
| --- | --- | --- |
| `key` | `string` | The value of `group_by`. Absent when the monitor is not grouped. |
| `alerts` | `u32` <span class="req">required</span> | How many times it would have tripped. |
| `readings` | [`MonitorReading`](#monitorreading)[] <span class="req">required</span> | Each evaluation, oldest first, with the condition it would have been latched in. |

### Backtest

What a monitor would have done over stored data.

| Field | Type | Description |
| --- | --- | --- |
| `from` | `timestamp` <span class="req">required</span> | The first evaluation. |
| `to` | `timestamp` <span class="req">required</span> | The last one. |
| `step_seconds` | `u32` <span class="req">required</span> | The time between two evaluations. Wider than the daemon's own interval on a long range, so a breach shorter than this and than the monitor's window can be missed. |
| `alerts` | `u32` <span class="req">required</span> | How many alerts it would have sent, recoveries not counted. |
| `series` | [`BacktestSeries`](#backtestseries)[] <span class="req">required</span> | One for each value of `group_by`, the one with the most alerts first, or one for a monitor that is not grouped. |

### Slo

A service level objective: the fraction of runs that must succeed over a window. A monitor asks whether a number is over a line right now. An objective asks whether the promise is going to be missed and how fast the error budget is burning, over two windows at once, so a two minute blip and a slow leak get the different answers they need. Create one through the API or the interface, or define it in the daemon's configuration file, where it is read only.

| Field | Type | Description |
| --- | --- | --- |
| `source` | [`AlertSource`](#alertsource) <span class="req">required</span> | Where it is defined. |
| `version` | `u32` | Its version, which a change names. Absent for one in the configuration file. |
| `id` | `string` <span class="req">required</span> | Stable identifier. |
| `name` | `string` <span class="req">required</span> | What a person should read. |
| `project` | `string` <span class="req">required</span> | Which project it covers. |
| `objective` | `f64` <span class="req">required</span> | The fraction of runs that must succeed, between 0 and 1. `0.995` is ninety-nine and a half percent of runs. |
| `window_days` | `u32` <span class="req">required</span> | How long the promise is measured over. |
| `min_samples` | `u64` <span class="req">required</span> | The fewest runs a burn window must hold before it may trip. |
| `destinations` | `string`[] <span class="req">required</span> | The ids of the destinations it notifies. |
| `webhook` | `string` | The host of the webhook set in the configuration file, never the whole URL, because a webhook URL is often its own credential. An objective made in the product uses `destinations` instead. |
| `enabled` | `bool` <span class="req">required</span> | Whether it is evaluated at all. |

### SloReading

One evaluation of an objective.

| Field | Type | Description |
| --- | --- | --- |
| `slo_id` | `string` <span class="req">required</span> | Which objective. |
| `at` | `timestamp` <span class="req">required</span> | When it was evaluated. |
| `success_rate` | `f64` | The observed success rate over the whole window. |
| `budget_remaining` | `f64` | The fraction of the error budget still unspent. Negative once it is overspent, which says by how much the promise was missed. |
| `burn_fast` | `f64` | The burn rate over the one hour window. A rate of 1 spends the whole budget exactly over the whole window. |
| `burn_slow` | `f64` | The burn rate over the six hour window. Both windows must exceed their trip rate together before the objective trips, which is what stops a brief spike paging anyone. |
| `samples` | `u64` <span class="req">required</span> | Runs in the whole window. |
| `condition` | [`MonitorCondition`](#monitorcondition) <span class="req">required</span> | The resulting condition. |
| `detail` | `string` <span class="req">required</span> | What a person should read. |

### SloState

An objective and the condition it is latched in.

| Field | Type | Description |
| --- | --- | --- |
| `slo` | [`Slo`](#slo) <span class="req">required</span> | The objective. |
| `condition` | [`MonitorCondition`](#monitorcondition) <span class="req">required</span> | Its current condition. |
| `last` | [`SloReading`](#sloreading) | The most recent reading. Absent before the first evaluation. |
| `tripped_at` | `timestamp` | When it first tripped, while it stays tripped. |

### PutSloRequest

An objective to create, or the whole of one that replaces what is stored.

| Field | Type | Description |
| --- | --- | --- |
| `name` | `string` <span class="req">required</span> | What a person should read. |
| `objective` | `f64` <span class="req">required</span> | The fraction of runs that must succeed, from 0 up to 1. Write 99.5% as 0.995. |
| `window_days` | `u32` | How long the promise is measured over, from 1 to 365. Defaults to 30. |
| `min_samples` | `u64` | The fewest runs a burn window must hold before it may trip. Defaults to 20. |
| `destinations` | `string`[] | The ids of the destinations to notify. |
| `enabled` | `bool` | Whether it is evaluated. Defaults to `true`. |
| `version` | `u32` | When changing one, the version it replaces. Refused with 409 when somebody changed it since. Leave it out to create. |

### Destination

Somewhere a project sends alerts. The parts that let their holder post are written and never returned.

| Field | Type | Description |
| --- | --- | --- |
| `id` | `string` <span class="req">required</span> | Its id. |
| `project` | `string` <span class="req">required</span> | Which project it belongs to. |
| `name` | `string` <span class="req">required</span> | What a person calls it. |
| `channel` | [`DestinationChannel`](#destinationchannel) <span class="req">required</span> | How it is reached. |
| `host` | `string` | The host a webhook posts to. The rest of the URL is not returned, because it is often a credential. |
| `signed` | `bool` <span class="req">required</span> | Whether a webhook is signed. |
| `to` | `string`[] <span class="req">required</span> | The recipients of an email destination. |
| `version` | `u32` <span class="req">required</span> | Its version, which a change names. |
| `created_at` | `timestamp` <span class="req">required</span> | When it was created. |
| `updated_at` | `timestamp` <span class="req">required</span> | When it was last changed. |

### PutDestinationRequest

A destination to create, or a change to one. A secret left out of a change keeps the stored one.

| Field | Type | Description |
| --- | --- | --- |
| `name` | `string` <span class="req">required</span> | What a person calls it. |
| `channel` | [`DestinationChannel`](#destinationchannel) <span class="req">required</span> | How it is reached. A change cannot alter it. |
| `url` | `string` | The URL of a `webhook` or `slack` destination. On a daemon with accounts it must be https and on the public internet. |
| `secret` | `string` | What signs a `webhook`, 16 characters or more. The receiver computes HMAC-SHA256 of `<t>.<body>` with it and compares the result with `v1` in the header `mcpd-signature: t=<unix seconds>,v1=<hex>`. An empty string removes it. |
| `routing_key` | `string` | The routing key of a `pagerduty` integration. |
| `to` | `string`[] | The recipients of an `email` destination, up to 20. On a daemon with accounts each must be a member who can read the project. |
| `version` | `u32` | When changing one, the version it replaces. Refused with 409 when somebody changed it since. Leave it out to create. |

### Delivery

One notification to one receiver, and what became of it. Kept for 14 days after it ended.

| Field | Type | Description |
| --- | --- | --- |
| `id` | `string` <span class="req">required</span> | Its id. |
| `project` | `string` <span class="req">required</span> | Which project it belongs to. |
| `destination_id` | `string` | The destination it goes to. Absent for a webhook from the configuration file or a run. |
| `event` | `string` <span class="req">required</span> | What happened, such as `monitor.tripped`. |
| `summary` | `string` <span class="req">required</span> | The line a person reads. |
| `state` | [`DeliveryState`](#deliverystate) <span class="req">required</span> | Where it stands. |
| `attempts` | `u32` <span class="req">required</span> | How many attempts have been made. |
| `next_attempt_at` | `timestamp` | When the next attempt is due, while it is pending. |
| `last_error` | `string` | Why the last attempt failed. |
| `created_at` | `timestamp` <span class="req">required</span> | When it was written. |
| `updated_at` | `timestamp` <span class="req">required</span> | When it last changed. |

### StoreCapabilities

What the storage backend behind this daemon can and cannot do. Three backends implement one storage trait and they are not equal: a reader on ClickHouse who searches for `CAFE` with an acute and finds nothing has no way to learn that this backend folds ASCII case and no more. Read this once at connect time and offer only what the deployment answers. Every field is named after the capability an endpoint names when it refuses with 501, so the two can be compared without translation.

| Field | Type | Description |
| --- | --- | --- |
| `backend` | `string` <span class="req">required</span> | Which backend this describes: `sqlite`, `postgres` or `clickhouse`. The same string `/healthz` reports as `storage`. |
| `text_search` | [`TextSearch`](#textsearch) <span class="req">required</span> | What the `q` parameter matches. |
| `unicode_case_folding` | `bool` <span class="req">required</span> | Whether `q` folds case for letters outside ASCII. False means a search for `CAFE` with an acute does not find the lowercase form, which a reader otherwise meets as an empty result they cannot explain. |
| `immediate_deletes` | `bool` <span class="req">required</span> | Whether a delete is on disk when the call returns. False means the backend accepted the delete and applies it afterwards, so a count says what matched rather than what has already gone. |
| `discovery` | `bool` <span class="req">required</span> | Whether `GET /v1/api/discovery` answers. False means a filter box has to be filled from what is already on screen. |
| `discovery_label_values` | `bool` <span class="req">required</span> | Whether the `metric_label_value` facet is answerable, not only the keys. Separate because the values are the expensive half: a key set is small and bounded, and a value set is not. |
| `delta_polling` | `bool` <span class="req">required</span> | Whether `GET /v1/api/deltas` answers, so a list refreshes from a cursor rather than by running the whole query again. |
| `per_signal_retention` | `bool` <span class="req">required</span> | Whether retention can carry a different window per signal. False means one window covers all five. |
| `declarative_retention` | `bool` <span class="req">required</span> | Whether the window can be handed to the database engine, so nothing has to run a delete on a timer. |
| `partitioning` | [`Partitioning`](#partitioning) <span class="req">required</span> | How the signal tables are cut on their anchor time. |
| `partition_drop_retention` | `bool` <span class="req">required</span> | Whether a retention pass can drop a whole partition instead of deleting rows one at a time. |
| `idempotent_schema_init` | `bool` <span class="req">required</span> | Whether a start with nothing to apply issues no schema statement at all. False means every process replays the schema on every boot, which is harmless on one node and is metadata churn across a replicated deployment. |
| `theme_analysis` | `bool` <span class="req">required</span> | Whether this deployment answers the Intelligence endpoints. False means the store holds no note or theme tables and every one of those routes refuses with 501 naming this capability, so a client decides once whether to offer the feature rather than showing a reader an empty page they cannot account for. Every backend that answers gives the same themes: the clustering runs in the daemon over stored notes and not in SQL, so there is nothing here for a backend to do differently. |

### DiscoveredValue

One value a filter dimension takes in a project.

| Field | Type | Description |
| --- | --- | --- |
| `value` | `string` <span class="req">required</span> | The value, exactly as it is stored, so it can be sent straight back as a filter with no further mapping. |
| `last_seen` | `timestamp` <span class="req">required</span> | When mcpd last received a signal carrying it. This is arrival time and not the signal's own timestamp, so a backfill of last year's data does not make a value look current. Carried so a caller can rank down or grey out a value nothing has reported for a month. Values are ordered by `value` and not by this: a list somebody reads alphabetically is stable between polls, and one ordered by recency reshuffles under them as data arrives. |

### DiscoveryResponse

The values one filter dimension takes, for a filter box. Answered from a distinct-value list the daemon maintains as signals arrive, not by scanning the signal tables, because the question is asked on every keystroke and the tables it would otherwise scan are the largest thing the deployment holds.

| Field | Type | Description |
| --- | --- | --- |
| `facet` | [`Facet`](#facet) <span class="req">required</span> | Which dimension was asked for. |
| `key` | `string` | The label key the values belong to, echoed back for `metric_label_value`. Absent for every other facet. |
| `values` | [`DiscoveredValue`](#discoveredvalue)[] <span class="req">required</span> | The values, ordered by value, ascending. |

### DeltaResponse

What has arrived since a cursor. A poll is not a page: paging walks a fixed result set backwards in the sort you chose, and polling walks forwards in arrival order and never ends, so the two cursors are different things and are deliberately not interchangeable. Rows come back oldest arrival first, so applying them in order to a list you already hold gives the same result as having listed afresh.

| Field | Type | Description |
| --- | --- | --- |
| `signal` | [`DeltaSignal`](#deltasignal) <span class="req">required</span> | Which signal these rows are. Exactly one of the three arrays below is present, and it is this one. |
| `cursor` | `string` <span class="req">required</span> | Where the next poll resumes. Always present, and unchanged from the request when nothing came back: moving it forward on an empty poll is what would drop a row that lands a moment later with an earlier arrival time. Treat it as meaningless, and send back the one you were given. |
| `has_more` | `bool` <span class="req">required</span> | True when the page filled and more is waiting, so a caller draining a backlog polls again at once rather than waiting for its next tick. |
| `traces` | [`Trace`](#trace)[] | The runs that arrived, when `signal` is `traces`. |
| `spans` | [`Span`](#span)[] | The steps that arrived, when `signal` is `spans`. |
| `logs` | [`LogRecord`](#logrecord)[] | The log lines that arrived, when `signal` is `logs`. |

### AspectLimits

The bounds a clustering pass runs under. They are published because each one changes what a reader is looking at: a floor that has not been reached means no themes at all rather than an empty result, and a ceiling that has been reached means every share is a share of what was read. They are copied from the divergence watch, which is the one windowed statistic mcpd already ships. `pass_armed` is the first of them to read: the other three describe what a pass would do, and it says whether one runs.

| Field | Type | Description |
| --- | --- | --- |
| `min_notes_to_cluster` | `u64` <span class="req">required</span> | How many notes one aspect on one entity needs before a pass runs at all, 50 by default. Below it the aspect reads `collecting` and no snapshot is written. |
| `max_notes_per_pass` | `u64` <span class="req">required</span> | The most notes one pass reads, 20,000 by default, taken newest first. A window holding more is clustered from the newest of them and its snapshot is marked `capped`. |
| `page_size` | `u32` <span class="req">required</span> | How many notes the pass reads at a time while it fills a window, 500 by default. It bounds what the pass holds, not what it covers. |
| `max_aspects` | `u32` <span class="req">required</span> | How many aspects one project may define, the four built-ins included. It is configuration and is published here so a client that lets an operator add an aspect knows when to stop instead of finding out from a refusal. |
| `pass_armed` | `bool` <span class="req">required</span> | Whether this deployment runs the clustering pass at all. False means no snapshot will ever be written however many notes arrive, so every aspect stays `collecting` or `processing` for ever and no theme route will have anything to answer with. It is configuration and not a fault, and it is not the same thing as the 501 the theme routes give: that says the storage backend cannot hold the tables, which nobody can switch on, while this says nobody has switched the pass on yet. It is published here rather than on every progress row because it is one fact about the deployment, and a client reads this route once to learn what the aspects are called. |

### AspectCatalogue

Every aspect a project describes traces along, with the bounds the clustering pass runs under. The four built-ins are rows in the same table as anything you define, so there is no fallback list inside a client that can quietly disagree with this one.

| Field | Type | Description |
| --- | --- | --- |
| `aspects` | [`Aspect`](#aspect)[] <span class="req">required</span> | The aspects, in `sort_order`. Disabled aspects are included, because notes already recorded under one stay readable and a name that vanished from this list would make them look like a mistake. |
| `limits` | [`AspectLimits`](#aspectlimits) <span class="req">required</span> | The bounds a pass runs under in this deployment. |

### EntityIndexRow

One entity that has aspect notes, with the roll-up a list needs to be worth reading. A row appears as soon as the first note is recorded, before any theme exists, because an empty screen with a count moving on it is a different thing from an empty screen and a reader has to be able to tell them apart.

| Field | Type | Description |
| --- | --- | --- |
| `entity_kind` | [`EntityKind`](#entitykind) <span class="req">required</span> | The kind of thing this row is about. |
| `entity_name` | `string` <span class="req">required</span> | Its name. |
| `trace_count` | `u64` <span class="req">required</span> | How many of its traces carry at least one note. This is not the entity's trace count: writing a note lags ingestion, so a busy agent can show far fewer here. |
| `note_count` | `u64` <span class="req">required</span> | How many notes are recorded about it. |
| `enabled_aspects` | `u32` <span class="req">required</span> | How many aspects are switched on for this entity's project. |
| `ready_aspects` | `u32` <span class="req">required</span> | How many of those have themes to read. The two numbers read as `2 of 4` and are the honest answer to whether this row is worth opening yet. |
| `readiness` | [`AspectReadiness`](#aspectreadiness) <span class="req">required</span> | The row's overall state, which is the least advanced of its enabled aspects, so a row says `processing` while any one of them is still short of a snapshot. It never reports the best case. |
| `last_note_at` | `timestamp` <span class="req">required</span> | When the newest note about this entity was recorded, so a reader can tell a list that is filling from one that stopped. |
| `latest_snapshot_at` | `timestamp` | The cutoff of this entity's newest snapshot. Absent until a pass has written one, which is the ordinary state of a row that is still collecting. |

### EntityIndexResponse

A page of the entities that have aspect notes.

| Field | Type | Description |
| --- | --- | --- |
| `entities` | [`EntityIndexRow`](#entityindexrow)[] <span class="req">required</span> | The matching entities, most recently written to first. |
| `page` | [`Page`](#page) <span class="req">required</span> | Cursor and totals. |

### AspectProgressRow

How far one aspect has got for one entity. Counted from stored notes, so it is what has happened and not a projection of what will.

| Field | Type | Description |
| --- | --- | --- |
| `aspect` | `string` <span class="req">required</span> | Which aspect this row is about. |
| `readiness` | [`AspectReadiness`](#aspectreadiness) <span class="req">required</span> | The state this aspect is in for this entity. |
| `note_count` | `u64` <span class="req">required</span> | How many notes are recorded along it. |
| `trace_count` | `u64` <span class="req">required</span> | How many distinct traces those notes were written about. |
| `notes_needed` | `u64` <span class="req">required</span> | How many more notes this aspect needs before a pass will run. Zero once the floor is reached, which is what turns a wait into a number a reader can watch. |
| `last_note_at` | `timestamp` | When the newest note along this aspect was recorded. Absent when there are none. |

### AspectProgress

What the daemon has recorded for one entity, aspect by aspect. This is the answer to why a themes screen is empty, and it separates the three cases that look identical on screen: nothing has been recorded, enough has been recorded and no pass has run yet, or there are themes to read and the reader is looking at the wrong aspect.

| Field | Type | Description |
| --- | --- | --- |
| `entity_kind` | [`EntityKind`](#entitykind) <span class="req">required</span> | The kind of entity this describes. |
| `entity_name` | `string` <span class="req">required</span> | Its name. |
| `readiness` | [`AspectReadiness`](#aspectreadiness) <span class="req">required</span> | The entity's overall state, which is the least advanced of its enabled aspects. |
| `trace_count` | `u64` <span class="req">required</span> | How many of this entity's traces carry at least one note. |
| `aspects` | [`AspectProgressRow`](#aspectprogressrow)[] <span class="req">required</span> | One row per enabled aspect, in catalogue order. |
| `latest_snapshot` | [`ThemeSnapshot`](#themesnapshot) | The newest snapshot for this entity, when a pass has written one. Absent while every aspect is still collecting. |

### SnapshotLandmark

One snapshot in a timeline, with the reason it was chosen.

| Field | Type | Description |
| --- | --- | --- |
| `snapshot` | [`ThemeSnapshot`](#themesnapshot) <span class="req">required</span> | The snapshot. |
| `reason` | [`SnapshotLandmarkReason`](#snapshotlandmarkreason) | Why this snapshot is in the selection. Present for `presentation=landmarks` only; an inventory returns consecutive snapshots and chooses nothing, so there is nothing to report. |

### SnapshotListResponse

A selection of one entity's snapshots, oldest first, so a timeline can be drawn without reordering anything.

| Field | Type | Description |
| --- | --- | --- |
| `snapshots` | [`SnapshotLandmark`](#snapshotlandmark)[] <span class="req">required</span> | The selected snapshots, oldest first. |
| `total` | `u64` <span class="req">required</span> | How many snapshots the entity has in the requested range. This is the number the selection was drawn from and not the number returned, so a timeline can say what it is standing in for. |
| `page` | [`Page`](#page) <span class="req">required</span> | Cursor and totals. |

### ThemeNode

One node of one stage of a flow: a theme, the stage's noise, or the overflow the stage folded away.

| Field | Type | Description |
| --- | --- | --- |
| `node_id` | `string` <span class="req">required</span> | Identifies this node inside this flow, and is what a link names at either end. It is not a theme id: the noise and overflow nodes have one of these and no theme id. |
| `kind` | [`ThemeNodeKind`](#themenodekind) <span class="req">required</span> | Whether this node is a theme, the noise or the overflow. |
| `theme_id` | `string` | The theme this node stands for. Present only when `kind` is `theme`, which is what makes the other two impossible to drill into by accident. |
| `label` | `string` <span class="req">required</span> | What to show for this node: a theme's own label, or the words for noise or overflow. |
| `trace_count` | `u64` <span class="req">required</span> | How many traces this node accounts for. |
| `coverage` | `f64` <span class="req">required</span> | This node's share of the stage's traces, between 0 and 1. A stage's nodes cover all of it, so its shares add to 1. |

### ThemeStage

One aspect's column in a flow. Stages come back in the order the aspects were asked for, and links only ever join neighbouring stages, so the order decides which co-occurrences are visible and is not a display preference.

| Field | Type | Description |
| --- | --- | --- |
| `aspect` | `string` <span class="req">required</span> | Which aspect this stage is. |
| `trace_count` | `u64` <span class="req">required</span> | How many traces this stage accounts for. |
| `nodes` | [`ThemeNode`](#themenode)[] <span class="req">required</span> | The stage's nodes, largest first, with the noise and overflow nodes last. |

### ThemeLink

A ribbon between one node of a stage and one node of the next. It says the two describe the same traces and nothing more: a link between a goal theme and an outcome theme means they were written about the same runs, not that one caused the other.

| Field | Type | Description |
| --- | --- | --- |
| `source_node_id` | `string` <span class="req">required</span> | The node this link leaves, in the earlier stage. |
| `target_node_id` | `string` <span class="req">required</span> | The node it reaches, in the next stage. |
| `trace_count` | `u64` <span class="req">required</span> | How many traces are assigned to both ends. |
| `source_share` | `f64` <span class="req">required</span> | That count as a fraction of the source node's traces, between 0 and 1. |
| `target_share` | `f64` <span class="req">required</span> | That count as a fraction of the target node's traces, between 0 and 1. The two shares differ whenever the nodes are different sizes, and reading only one of them is how a thin ribbon gets mistaken for a weak relationship. |

### ThemeFlow

One snapshot read across two to four aspects at once: a stage per aspect, and the links between neighbouring stages. Association, never causation.

| Field | Type | Description |
| --- | --- | --- |
| `snapshot` | [`ThemeSnapshot`](#themesnapshot) <span class="req">required</span> | The snapshot this flow was computed from, so every count on the page can be read against the window it came from. |
| `stages` | [`ThemeStage`](#themestage)[] <span class="req">required</span> | One stage per aspect, in the order they were asked for. |
| `links` | [`ThemeLink`](#themelink)[] <span class="req">required</span> | The links between neighbouring stages. There are none between stages that are not neighbours, which is why the order of the aspects matters. |

### ThemeDetail

One theme in one snapshot, or the answer that this snapshot did not hold it.

| Field | Type | Description |
| --- | --- | --- |
| `snapshot` | [`ThemeSnapshot`](#themesnapshot) <span class="req">required</span> | The snapshot that was read, with its own counts, so a caller can write `28 of 70 traces in this window` without a second request. |
| `theme` | [`Theme`](#theme) | The theme, when this snapshot holds it. Absent is an answer and not an error: the theme did not exist in that window, which is what scrubbing a timeline back past a theme's birth looks like. A theme id this entity has never had is a 404 instead. |

### ThemeExample

One note from a theme, with the run it was written about. The two ids are different things: `note_id` identifies the sentence and `trace_id` identifies the run it describes.

| Field | Type | Description |
| --- | --- | --- |
| `note_id` | `string` <span class="req">required</span> | The note this example is. |
| `trace_id` | `string` <span class="req">required</span> | The trace the note was written about. |
| `text` | `string` <span class="req">required</span> | The sentence, after redaction. This is the wording that put the trace in this theme, so a reader can see why it landed here rather than take it on trust. |
| `similarity` | `u32` <span class="req">required</span> | How much this note's wording overlaps the theme's label, counted out of 64. It is a count of shared sketch positions and not a percentage, and it is an integer on purpose: no part of the clustering uses floating-point arithmetic, so two replicas cannot order the same notes differently. |
| `trace_started_at` | `timestamp` <span class="req">required</span> | When the run began, so examples can be read against the period they came from rather than against when the note was written. |

### ThemeExampleListResponse

A page of the notes behind one theme.

| Field | Type | Description |
| --- | --- | --- |
| `examples` | [`ThemeExample`](#themeexample)[] <span class="req">required</span> | The notes, most like the theme's label first. |
| `page` | [`Page`](#page) <span class="req">required</span> | Cursor and totals. |

### ThemeHistoryPoint

One theme in one snapshot of its life. Every count belongs to that snapshot alone, and windows overlap, so a run of these is read as a series and never added up.

| Field | Type | Description |
| --- | --- | --- |
| `snapshot_id` | `string` <span class="req">required</span> | The snapshot this point comes from. |
| `cutoff_at` | `timestamp` <span class="req">required</span> | When that snapshot became the current state. |
| `window_from` | `timestamp` <span class="req">required</span> | Start of that snapshot's window, inclusive. |
| `window_to` | `timestamp` <span class="req">required</span> | End of that snapshot's window, exclusive. |
| `state` | [`ThemeState`](#themestate) <span class="req">required</span> | What had happened to the theme by this point. |
| `note_count` | `u64` <span class="req">required</span> | How many notes were in the theme here. |
| `trace_count` | `u64` <span class="req">required</span> | How many distinct traces those notes were written about. |
| `coverage` | `f64` <span class="req">required</span> | The theme's share of the notes that snapshot read for this aspect, between 0 and 1. Coverage and raw count can move in opposite directions, and coverage is the one that says whether a theme is gaining ground. |
| `split_from` | `string`[] <span class="req">required</span> | The themes this one came out of at this point. Empty unless `state` is `split`. |
| `split_into` | `string`[] <span class="req">required</span> | The themes that came out of this one at this point. Both directions are stored, so a caller never has to read a second theme's history to learn what happened to this one. |
| `merged_from` | `string`[] <span class="req">required</span> | The themes that became this one at this point. Empty unless `state` is `merge`. |
| `merged_into` | `string`[] <span class="req">required</span> | The theme this one became at this point, when it stopped being its own theme. |

### ThemeHistory

One theme across every stored snapshot that holds it, oldest first. This is the only theme response that names no single snapshot, because the series is the answer.

| Field | Type | Description |
| --- | --- | --- |
| `theme_id` | `string` <span class="req">required</span> | The theme this history is of. |
| `aspect` | `string` <span class="req">required</span> | The aspect it was clustered along. |
| `label` | `string` <span class="req">required</span> | The theme's label at its newest point. A label can change between snapshots, because the note most like the others can change while the theme holds together. |
| `points` | [`ThemeHistoryPoint`](#themehistorypoint)[] <span class="req">required</span> | The series, oldest first, so nothing has to be reordered before it is drawn or differenced. |
| `page` | [`Page`](#page) <span class="req">required</span> | Cursor and totals. |

### TraceAspectNotes

Every aspect note recorded about one trace, which is at most one per aspect. Read it beside the trace itself: a note is the sentence that put this run in each of its themes, so it is the shortest route from a theme back to what actually happened.

| Field | Type | Description |
| --- | --- | --- |
| `trace_id` | `string` <span class="req">required</span> | The trace these notes are about. |
| `notes` | [`AspectNote`](#aspectnote)[] <span class="req">required</span> | The notes, in catalogue order. Empty when nothing has written one yet, which is ordinary for a recent trace. |

### AccountCredentials

An email address and a password, for sign-up and for log-in.

| Field | Type | Description |
| --- | --- | --- |
| `email` | `string` <span class="req">required</span> | The account's email address. Compared without regard to case, and with surrounding spaces removed. |
| `password` | `string` <span class="req">required</span> | At least 10 characters and at most 1024 bytes. Stored only as an argon2id hash. |
| `totp_code` | `string` | The six-digit code from an authenticator app, or one of the recovery codes, when the account has two-step log-in on. Ignored by sign-up. |

### AccountSession

A logged-in session. Send `token` as `Authorization: Bearer <token>`.

| Field | Type | Description |
| --- | --- | --- |
| `token` | `string` <span class="req">required</span> | The session token. It is shown once: the daemon keeps only its SHA-256 digest. |
| `expires_at` | `timestamp` <span class="req">required</span> | When the session stops working. Log in again after this. |
| `email` | `string` <span class="req">required</span> | The account's email address, as stored. |
| `project` | `string` | The project reads go to when they name none. The account's own project, or the first project of the organisation a single sign-on session is limited to. Absent when the session reaches no project yet. |
| `org_id` | `string` | Set when the session came from an organisation's single sign-on. The session then reaches that organisation's projects only. |

### Account

The account a session belongs to.

| Field | Type | Description |
| --- | --- | --- |
| `email` | `string` <span class="req">required</span> | The account's email address, as stored. |
| `project` | `string` | The project created with the account at sign-up. Absent for an account that was invited, or created by single sign-on or SCIM. |
| `created_at` | `timestamp` <span class="req">required</span> | When the account was created. |
| `email_verified` | `bool` <span class="req">required</span> | Whether the address has been confirmed by a link sent to it. |
| `totp_enabled` | `bool` <span class="req">required</span> | Whether two-step log-in is on. |
| `has_password` | `bool` <span class="req">required</span> | Whether the account can log in with a password. False for an account created by single sign-on or SCIM that has never set one. |
| `managed_by` | `string` | The organisation that created this account through single sign-on or SCIM. That organisation can deactivate it. |

### AccountKey

One API key an account holds. The secret is not part of it: the daemon keeps only a digest.

| Field | Type | Description |
| --- | --- | --- |
| `id` | `string` <span class="req">required</span> | The key's identifier, for revoking it. Not a secret. |
| `scope` | [`KeyScope`](#keyscope) <span class="req">required</span> | What the key may do. |
| `project` | `string` <span class="req">required</span> | The one project the key reaches. |
| `name` | `string` | The label given when the key was created. |
| `prefix` | `string` <span class="req">required</span> | The first characters of the secret, so you can tell which key a process holds without the daemon storing the secret. |
| `created_at` | `timestamp` <span class="req">required</span> | When the key was created. |
| `created_by` | `string` | The email of the account that created the key. Set in an organisation's key list, so an admin can see whose key it is. |
| `expires_at` | `timestamp` | When the key stops working. Absent for a key that does not expire. |
| `last_used_at` | `timestamp` | When the key last authorised a request, to within a minute. Absent when it never has. |

### CreateAccountKeyRequest

A request for a new API key.

| Field | Type | Description |
| --- | --- | --- |
| `scope` | [`KeyScope`](#keyscope) <span class="req">required</span> | What the key may do. One scope per key. |
| `name` | `string` | A label for the key, such as the service that will hold it. At most 100 characters. |
| `project` | `string` | The project the key reaches. Defaults to the account's own project. Your role on the project must allow the scope. |
| `expires_in_days` | `u32` | Days until the key stops working, 1 to 3650. Absent for a key that does not expire. |

### CreatedAccountKey

A new API key, with its secret. This is the only time the secret is shown.

| Field | Type | Description |
| --- | --- | --- |
| `key` | [`AccountKey`](#accountkey) <span class="req">required</span> | The key as it is listed from now on. |
| `secret` | `string` <span class="req">required</span> | The key itself. Send it as `Authorization: Bearer <secret>`. Copy it now: the daemon keeps only its SHA-256 digest and cannot show it again. |

### AccountNotice

A plain answer that changes nothing you can read back, such as "check your email".

| Field | Type | Description |
| --- | --- | --- |
| `message` | `string` <span class="req">required</span> | What happened, and what to do next. |

### AgentSignup

What a program asks for when it makes an account. An empty object is enough.

| Field | Type | Description |
| --- | --- | --- |
| `scopes` | [`KeyScope`](#keyscope)[] | One key is made for each of these scopes. Without it, `ingest` and `read`. |

### AgentAccount

An account that a program made, ready to use.

| Field | Type | Description |
| --- | --- | --- |
| `project` | `string` <span class="req">required</span> | The account's project. Every key here reaches it and nothing else. |
| `keys` | [`CreatedAccountKey`](#createdaccountkey)[] <span class="req">required</span> | The keys, one for each scope. The secrets are shown once. |
| `claim_url` | `string` <span class="req">required</span> | The link with which a person takes the account over. Give it to the person you work for. It is a credential: whoever opens it first owns the account. |
| `expires_at` | `timestamp` <span class="req">required</span> | When the account and its data are deleted, unless a person has claimed it. |

### AccountClaim

The address and the password of the person who takes over an account that a program made.

| Field | Type | Description |
| --- | --- | --- |
| `token` | `string` <span class="req">required</span> | The token from the claim link, after `#claim=`. |
| `email` | `string` <span class="req">required</span> | The person's email address. A link is sent to it, and opening that link completes the claim. |
| `password` | `string` <span class="req">required</span> | At least 10 characters and at most 1024 bytes. Stored only as an argon2id hash. |

### TokenRequest

A one-time token from a link the daemon sent by email.

| Field | Type | Description |
| --- | --- | --- |
| `token` | `string` <span class="req">required</span> | The token, as it appears in the link. |

### PasswordForgotRequest

A request for a password reset link.

| Field | Type | Description |
| --- | --- | --- |
| `email` | `string` <span class="req">required</span> | The address to send the link to. The answer is the same whether or not an account uses it. |

### PasswordResetRequest

A new password, with the token from a reset link.

| Field | Type | Description |
| --- | --- | --- |
| `token` | `string` <span class="req">required</span> | The token from the reset link. It works once, for one hour. |
| `password` | `string` <span class="req">required</span> | The new password. At least 10 characters and at most 1024 bytes. |
| `totp_code` | `string` | A code from the authenticator app, or a recovery code, when the account has two-step log-in on. A reset proves the address, not the second factor. |

### PasswordChangeRequest

A new password for the logged-in account.

| Field | Type | Description |
| --- | --- | --- |
| `current_password` | `string` | The password in use now. Required when the account has one. |
| `new_password` | `string` <span class="req">required</span> | The new password. At least 10 characters and at most 1024 bytes. |

### EmailChangeRequest

A new email address for the logged-in account.

| Field | Type | Description |
| --- | --- | --- |
| `email` | `string` <span class="req">required</span> | The new address. A link is sent to it, and the change happens when the link is opened. |
| `password` | `string` | The account's password. Required when the account has one. |

### AccountDeleteRequest

Confirmation for deleting the logged-in account.

| Field | Type | Description |
| --- | --- | --- |
| `password` | `string` | The account's password. Required when the account has one. |
| `totp_code` | `string` | A code from the authenticator app. Required when two-step log-in is on. |

### AccountDeletion

What deleting an account removed.

| Field | Type | Description |
| --- | --- | --- |
| `orgs_deleted` | `u32` <span class="req">required</span> | Organisations that had this account as their only member, deleted with it. |
| `projects_erased` | `string`[] <span class="req">required</span> | Projects whose stored signals and runs were erased, because their organisation was deleted. |

### SessionInfo

One live session of the logged-in account. The token is not part of it.

| Field | Type | Description |
| --- | --- | --- |
| `id` | `string` <span class="req">required</span> | The session's identifier, for ending it. Not a secret. |
| `created_at` | `timestamp` <span class="req">required</span> | When the session started. |
| `expires_at` | `timestamp` <span class="req">required</span> | When it stops working. |
| `current` | `bool` <span class="req">required</span> | True for the session this request carries. |
| `via` | `string` <span class="req">required</span> | How it started: `password`, `sso`, `invite`, `verify` or `reset`. |
| `org_id` | `string` | The organisation a single sign-on session is limited to. |
| `user_agent` | `string` | The browser or client that started it, as it described itself. |
| `address` | `string` | The client address that started it. |

### TotpSetup

A new authenticator secret, not yet in use. Confirm it with a code to turn two-step log-in on.

| Field | Type | Description |
| --- | --- | --- |
| `secret` | `string` <span class="req">required</span> | The secret in base32, for typing into an authenticator app. |
| `otpauth_uri` | `string` <span class="req">required</span> | The same secret as an `otpauth://` URI. |
| `qr_svg` | `string` <span class="req">required</span> | The URI as a QR code, an SVG document. |

### TotpCodeRequest

A code from an authenticator app.

| Field | Type | Description |
| --- | --- | --- |
| `code` | `string` <span class="req">required</span> | The six-digit code. |

### TotpEnabled

Two-step log-in is on.

| Field | Type | Description |
| --- | --- | --- |
| `recovery_codes` | `string`[] <span class="req">required</span> | Ten single-use codes that stand in for the authenticator app. They are shown once: the daemon keeps only their digests. |

### TotpDisableRequest

Confirmation for turning two-step log-in off.

| Field | Type | Description |
| --- | --- | --- |
| `password` | `string` | The account's password. Required when the account has one. |
| `code` | `string` <span class="req">required</span> | A code from the authenticator app, or a recovery code. |

### Org

An organisation: the owner of projects, members and single sign-on settings.

| Field | Type | Description |
| --- | --- | --- |
| `id` | `string` <span class="req">required</span> | The organisation's identifier. |
| `name` | `string` <span class="req">required</span> | Its display name. |
| `role` | [`OrgRole`](#orgrole) <span class="req">required</span> | Your role in it. |
| `created_at` | `timestamp` <span class="req">required</span> | When it was created. |
| `quota_per_minute` | `u32` | The most signals all its projects together may store per minute. Absent means no ceiling. |
| `retention_days` | `u32` | How long its projects keep data, in days. Absent means forever. |
| `members` | `u32` <span class="req">required</span> | How many members it has. |
| `projects` | `u32` <span class="req">required</span> | How many projects it owns. |
| `managed_by_config` | `bool` <span class="req">required</span> | True when the daemon's configuration file declares this organisation. Its single sign-on settings are then read from that file and cannot be changed here. |

### CreateOrgRequest

A new organisation.

| Field | Type | Description |
| --- | --- | --- |
| `name` | `string` <span class="req">required</span> | Its display name, at most 100 characters. |

### UpdateOrgRequest

Changes to an organisation. A field left out keeps its value.

| Field | Type | Description |
| --- | --- | --- |
| `name` | `string` | A new display name, at most 100 characters. |
| `quota_per_minute` | `u32` | A ceiling on signals per minute across all the organisation's projects, at most the daemon's own ceiling. 0 restores the daemon's default. Owner only. |
| `retention_days` | `u32` | How long to keep data, in days, at most the daemon's own window. 0 restores the daemon's default. Owner only. |

### OrgDeletion

What deleting an organisation removed.

| Field | Type | Description |
| --- | --- | --- |
| `projects_erased` | `string`[] <span class="req">required</span> | Projects whose stored signals and runs were erased. |

### ProjectRoleGrant

A role on one project.

| Field | Type | Description |
| --- | --- | --- |
| `project` | `string` <span class="req">required</span> | The project. |
| `role` | [`ProjectRole`](#projectrole) <span class="req">required</span> | The role there. |

### OrgMember

One member of an organisation.

| Field | Type | Description |
| --- | --- | --- |
| `account_id` | `string` <span class="req">required</span> | The member's account. |
| `email` | `string` <span class="req">required</span> | The member's email address. |
| `role` | [`OrgRole`](#orgrole) <span class="req">required</span> | The member's role. |
| `via` | `string` <span class="req">required</span> | How they joined: `created`, `invite`, `sso`, `scim` or `config`. |
| `joined_at` | `timestamp` <span class="req">required</span> | When they joined. |
| `project_roles` | [`ProjectRoleGrant`](#projectrolegrant)[] <span class="req">required</span> | Roles on single projects that replace the organisation role there. |
| `managed` | `bool` <span class="req">required</span> | True when this organisation created the account through single sign-on or SCIM. |
| `totp_enabled` | `bool` <span class="req">required</span> | Whether the member has two-step log-in on. |

### UpdateMemberRequest

A new role for a member.

| Field | Type | Description |
| --- | --- | --- |
| `role` | [`OrgRole`](#orgrole) <span class="req">required</span> | The role. Only an owner may grant or remove `owner`, and the last owner cannot be demoted. |

### SetProjectRoleRequest

A role for a member on one project.

| Field | Type | Description |
| --- | --- | --- |
| `project` | `string` <span class="req">required</span> | A project the organisation owns. |
| `role` | [`ProjectRole`](#projectrole) | The role there. Absent removes the project role, so the organisation role applies again. |

### OrgInvite

An invitation not yet accepted. The token is not part of it.

| Field | Type | Description |
| --- | --- | --- |
| `id` | `string` <span class="req">required</span> | The invitation's identifier, for revoking it. |
| `email` | `string` <span class="req">required</span> | The address it was sent to. |
| `role` | [`OrgRole`](#orgrole) <span class="req">required</span> | The role it grants. |
| `project_roles` | [`ProjectRoleGrant`](#projectrolegrant)[] <span class="req">required</span> | Project roles it grants as well. |
| `invited_by` | `string` | The email of the member who sent it. Absent when the configuration file or SCIM sent it. |
| `created_at` | `timestamp` <span class="req">required</span> | When it was sent. |
| `expires_at` | `timestamp` <span class="req">required</span> | When it stops working. |

### CreateInviteRequest

An invitation to an organisation.

| Field | Type | Description |
| --- | --- | --- |
| `email` | `string` <span class="req">required</span> | Who to invite. The link is sent to this address. |
| `role` | [`OrgRole`](#orgrole) <span class="req">required</span> | The role to grant. Only an owner may invite an owner. |
| `project_roles` | [`ProjectRoleGrant`](#projectrolegrant)[] | Project roles to grant as well. |

### InviteLookup

What an invitation offers, read with its token before accepting it.

| Field | Type | Description |
| --- | --- | --- |
| `org_name` | `string` <span class="req">required</span> | The organisation. |
| `email` | `string` <span class="req">required</span> | The address it was sent to. Accepting it joins the account with this address. |
| `role` | [`OrgRole`](#orgrole) <span class="req">required</span> | The role it grants. |
| `account_exists` | `bool` <span class="req">required</span> | Whether an account with this address exists. If it does, log in as it to accept; if not, accepting creates it. |
| `expires_at` | `timestamp` <span class="req">required</span> | When it stops working. |

### InviteAcceptRequest

Acceptance of an invitation.

| Field | Type | Description |
| --- | --- | --- |
| `token` | `string` <span class="req">required</span> | The token from the invitation link. |
| `password` | `string` | A password for the new account, when no account uses the invited address. Ignored otherwise. |

### InviteAccepted

An accepted invitation.

| Field | Type | Description |
| --- | --- | --- |
| `org` | [`Org`](#org) <span class="req">required</span> | The organisation joined. |
| `session` | [`AccountSession`](#accountsession) | A session for the account accepting created. Absent when an existing account accepted with its own session. |

### OrgProject

A project an organisation owns.

| Field | Type | Description |
| --- | --- | --- |
| `project` | `string` <span class="req">required</span> | The project name. Random, so nobody can choose one that already holds somebody else's data. |
| `label` | `string` | A display label. |
| `created_at` | `timestamp` <span class="req">required</span> | When it was created or attached. |

### CreateProjectRequest

A new project in an organisation.

| Field | Type | Description |
| --- | --- | --- |
| `label` | `string` | A display label, at most 100 characters. |

### OrgUsage

How much an organisation is using, against its ceilings. Counted since the daemon started.

| Field | Type | Description |
| --- | --- | --- |
| `org_id` | `string` <span class="req">required</span> | The organisation. |
| `quota_per_minute` | `u32` | Its ceiling on signals per minute, when it has one. |
| `admitted_this_minute` | `u64` <span class="req">required</span> | Signals stored in the current one-minute window. |
| `admitted_total` | `u64` <span class="req">required</span> | Signals stored since the daemon started. |
| `refused_total` | `u64` <span class="req">required</span> | Signals refused for the ceiling since the daemon started. |
| `retention_days` | `u32` | How long its projects keep data, in days. |
| `members` | `u32` <span class="req">required</span> | Members. |
| `projects` | `u32` <span class="req">required</span> | Projects. |
| `keys` | `u32` <span class="req">required</span> | API keys on its projects. |
| `since` | `timestamp` <span class="req">required</span> | When counting started. |

### SsoConfig

An organisation's single sign-on settings. The client secret is not part of it.

| Field | Type | Description |
| --- | --- | --- |
| `provider` | [`SsoProvider`](#ssoprovider) <span class="req">required</span> | The kind of provider. |
| `issuer` | `string` | The OpenID Connect issuer URL. Absent for GitHub. |
| `client_id` | `string` <span class="req">required</span> | The client id registered with the provider. |
| `has_client_secret` | `bool` <span class="req">required</span> | Whether a client secret is stored. |
| `domains` | `string`[] <span class="req">required</span> | Email domains this organisation claims. Single sign-on creates accounts only for these domains, and "Log in with SSO" finds the organisation by them. |
| `enforced` | `bool` <span class="req">required</span> | When true, members whose email is in a claimed domain cannot log in with a password. |
| `default_role` | [`OrgRole`](#orgrole) <span class="req">required</span> | The role given to a member single sign-on creates, when no group maps to a role. Never `owner`. |
| `groups_claim` | `string` | The ID token claim that lists the member's groups, mapped to roles by the group roles. |
| `redirect_url` | `string` <span class="req">required</span> | The redirect URL to register with the provider. |
| `managed_by_config` | `bool` <span class="req">required</span> | True when these settings come from the configuration file. |
| `updated_at` | `timestamp` <span class="req">required</span> | When they were last changed. |

### PutSsoConfigRequest

New single sign-on settings for an organisation.

| Field | Type | Description |
| --- | --- | --- |
| `provider` | [`SsoProvider`](#ssoprovider) <span class="req">required</span> | The kind of provider. |
| `issuer` | `string` | The OpenID Connect issuer URL, such as `https://accounts.google.com`. Required for `oidc`. Must be `https`. |
| `client_id` | `string` <span class="req">required</span> | The client id registered with the provider. |
| `client_secret` | `string` | The client secret. Left out, the stored one is kept. |
| `domains` | `string`[] <span class="req">required</span> | Email domains to claim. You can claim the domain of your own verified address. A domain belongs to one organisation. |
| `enforced` | `bool` <span class="req">required</span> | Refuse password log-in for members in the claimed domains. Turning it on ends their password sessions. |
| `default_role` | [`OrgRole`](#orgrole) <span class="req">required</span> | The role for a member single sign-on creates. `admin`, `member` or `viewer`. |
| `groups_claim` | `string` | The ID token claim that lists groups, such as `groups`. |

### GroupRole

A group from the identity provider, and the role its members get.

| Field | Type | Description |
| --- | --- | --- |
| `group` | `string` <span class="req">required</span> | The group name, as single sign-on or SCIM sends it. Compared without regard to case. |
| `role` | [`OrgRole`](#orgrole) <span class="req">required</span> | The role. Never `owner`. |

### ScimTokenInfo

Whether an organisation has a SCIM token. The token is not part of it.

| Field | Type | Description |
| --- | --- | --- |
| `configured` | `bool` <span class="req">required</span> | Whether a token exists. |
| `prefix` | `string` | The first characters of the token. |
| `created_at` | `timestamp` | When it was created. |
| `base_url` | `string` <span class="req">required</span> | The SCIM base URL to give your identity provider. |

### CreatedScimToken

A new SCIM token. This is the only time it is shown, and it replaces any earlier token.

| Field | Type | Description |
| --- | --- | --- |
| `token` | `string` <span class="req">required</span> | The bearer token for your identity provider. The daemon keeps only its SHA-256 digest. |
| `prefix` | `string` <span class="req">required</span> | Its first characters. |
| `created_at` | `timestamp` <span class="req">required</span> | When it was created. |
| `base_url` | `string` <span class="req">required</span> | The SCIM base URL to give your identity provider. |

### SsoStartRequest

Where to start single sign-on. Give one of the two.

| Field | Type | Description |
| --- | --- | --- |
| `email` | `string` | Your email address. Its domain finds the organisation. |
| `org_id` | `string` | The organisation, when you know it. |

### SsoStart

Where to send the browser for single sign-on.

| Field | Type | Description |
| --- | --- | --- |
| `authorize_url` | `string` <span class="req">required</span> | The provider's authorization URL, with state, nonce and the PKCE challenge in it. |
| `binding` | `string` <span class="req">required</span> | A secret to keep in this browser and send back with the callback. It ties the callback to the browser that started it, so a link from somebody else cannot log you in as them. |
| `org_name` | `string` <span class="req">required</span> | The organisation. |

### SsoCallbackRequest

What the provider sent back to the redirect URL.

| Field | Type | Description |
| --- | --- | --- |
| `state` | `string` <span class="req">required</span> | The `state` parameter. |
| `code` | `string` <span class="req">required</span> | The `code` parameter. |
| `binding` | `string` <span class="req">required</span> | The binding from the start of the flow. |

### PromptPart

A prompt whose text is part of another one, and the version that was used.

| Field | Type | Description |
| --- | --- | --- |
| `name` | `string` <span class="req">required</span> | The part's name. |
| `label` | `string` <span class="req">required</span> | The label it was named by. `latest` when the prompt names none. |
| `version` | `u32` <span class="req">required</span> | The version that label pointed at. |

### CreatePromptRequest

A new version of a prompt. Posting a body identical to the latest version stores nothing new and returns that version, so a deploy that posts its prompts on every start is a no-op when nothing changed.

| Field | Type | Description |
| --- | --- | --- |
| `name` | `string` <span class="req">required</span> | The prompt's name. A new name creates the prompt at version 1. |
| `kind` | [`PromptKind`](#promptkind) | `text` or `chat`. Defaults to `chat` when `messages` is set, otherwise `text`. |
| `template` | `string` | The template, for a `text` prompt. |
| `messages` | `json` | The messages, for a `chat` prompt. |
| `config` | `json` | Model settings to store with it. |
| `note` | `string` | What changed. |
| `labels` | `string`[] | Labels to point at the stored version once it is stored, such as `staging`. |

### PromptLabelRequest

Which version a label should point at.

| Field | Type | Description |
| --- | --- | --- |
| `version` | `u32` <span class="req">required</span> | The version. It must exist. |

### PromptVersionsResponse

Every version of one prompt, newest first.

| Field | Type | Description |
| --- | --- | --- |
| `name` | `string` <span class="req">required</span> | The prompt's name. |
| `versions` | [`Prompt`](#prompt)[] <span class="req">required</span> | Its versions, newest first, each with the labels that point at it. |

### RunPromptRequest

Which version of a prompt to try, and on what.

| Field | Type | Description |
| --- | --- | --- |
| `label` | `string` | Try the version this label points at. |
| `version` | `u32` | Try this version. Not with `label`. The newest when neither is given. |
| `variables` | `json` | An object with a value for each variable the prompt names. A value that is not text is written as JSON. |
| `dataset_id` | `string` | Take the variables from a case of this dataset: each field of its input, or the whole input as `input` when it is not an object. A value in `variables` replaces the case's. |
| `item_id` | `string` | Which case. Given with `dataset_id`. |
| `config` | `json` | Model settings for this call, over the ones stored with the prompt: an object such as `{"temperature": 0.2}`. `model` here or in the prompt replaces the project's model at the same endpoint. |

### PromptRun

One call of the playground: what was sent, what came back and what it cost.

| Field | Type | Description |
| --- | --- | --- |
| `name` | `string` <span class="req">required</span> | The prompt. |
| `version` | `u32` <span class="req">required</span> | The version that ran. |
| `model` | `string` <span class="req">required</span> | The model that was asked. |
| `messages` | `json` <span class="req">required</span> | What was sent, with every variable and part in place. |
| `output` | `string` | The text of the answer. Absent when the call failed or the model answered with tool calls only. |
| `message` | `json` | The whole answer, tool calls included. |
| `finish_reason` | `string` | Why the model stopped. |
| `usage` | [`TokenUsage`](#tokenusage) | The tokens it used, when the endpoint said. |
| `cost` | [`Cost`](#cost) | What it cost, when the price book knows the model. |
| `latency_ms` | `u64` <span class="req">required</span> | How long the answer took. |
| `error` | `string` | Why there was no answer. |
| `trace_id` | `string` | The run it was recorded as. Absent when the project's sampling or its limit kept it from being stored. |

### CreateScorerDefinitionRequest

A new version of a scorer definition. A body identical to the latest version is not stored again.

| Field | Type | Description |
| --- | --- | --- |
| `id` | `string` <span class="req">required</span> | The definition's id. A new id creates it at version 1. |
| `kind` | [`ScorerDefinitionKind`](#scorerdefinitionkind) <span class="req">required</span> | `judge` or `code`. |
| `description` | `string` <span class="req">required</span> | What it measures, in a sentence. |
| `direction` | [`ScoreDirection`](#scoredirection) | Which way is better. Defaults to `higher_is_better`. |
| `prompt` | `string` | For `judge`: the criterion. |
| `rubric` | [`RubricCriterion`](#rubriccriterion)[] | For `rubric`: what the answer is held to. |
| `scope` | [`ScorerScope`](#scorerscope) | For `judge`: whether the prompt is about one run or a whole conversation. Defaults to `run`. |
| `builtin` | `string` | For `code`: the code scorer to run. |
| `config` | [`ScorerConfig`](#scorerconfig) | For `code`: its settings. |
| `note` | `string` | What changed. |

### ScorerDefinitionVersions

Every version of one scorer definition, newest first.

| Field | Type | Description |
| --- | --- | --- |
| `id` | `string` <span class="req">required</span> | The definition's id. |
| `versions` | [`ScorerDefinition`](#scorerdefinition)[] <span class="req">required</span> | Its versions, newest first. |

### CreateEvaluationRuleRequest

A new version of a live scoring rule. Posting the same body as the latest version stores nothing new.

| Field | Type | Description |
| --- | --- | --- |
| `id` | `string` <span class="req">required</span> | The rule's id: lower-case letters, digits, `-` and `_`, up to 64. |
| `enabled` | `bool` | Whether it runs. Defaults to `false`, so a rule is read back and checked before it spends anything. |
| `scorers` | `string`[] <span class="req">required</span> | The scorers to run. At least one. |
| `sample_rate` | `f64` | The share of matching runs to score, from 0 to 1. Defaults to 1. |
| `name` | `string` | Only runs whose root step has this name. |
| `kind` | [`SpanKind`](#spankind) | Only runs whose root step is this kind. |
| `environment` | `string` | Only runs from this environment. |
| `tags` | `string`[] | Only runs carrying all of these tags. |
| `status` | [`SpanStatus`](#spanstatus) | Only runs with this outcome. |
| `config` | [`ScorerConfig`](#scorerconfig) | Settings for the code scorers that need them. |
| `span` | [`StepFilter`](#stepfilter) | Score each step this matches instead of the run. |
| `max_judged_per_minute` | `u32` | The most judged scores per minute. Defaults to 30. |
| `note` | `string` | What changed. |

### TrajectoryStep

One action an agent took: a tool call, a model generation or a handoff, in the order they started.

| Field | Type | Description |
| --- | --- | --- |
| `index` | `u32` <span class="req">required</span> | Its position in the trajectory, from 0. |
| `span_id` | `string` <span class="req">required</span> | The span it was read from. |
| `kind` | [`SpanKind`](#spankind) <span class="req">required</span> | What kind of action. |
| `name` | `string` <span class="req">required</span> | The tool, model step or agent it names. |
| `status` | [`SpanStatus`](#spanstatus) <span class="req">required</span> | How it ended. |
| `start_offset_ms` | `f64` <span class="req">required</span> | When it started, in milliseconds after the run started. |
| `duration_ms` | `f64` | How long it took. Absent while it is still running. |
| `model` | `string` | The model, for a model generation. |
| `input_preview` | `string` | The start of its input as plain text, up to 240 characters. |
| `output_preview` | `string` | The start of its output as plain text, up to 240 characters. |
| `tokens` | `u64` | Input and output tokens together, for a model generation. |

### Trajectory

A run read as the sequence of actions its agent took. This is what a trajectory is scored on: which tools were called, in what order, how many steps it took, and whether it ended with an answer.

| Field | Type | Description |
| --- | --- | --- |
| `trace_id` | `string` <span class="req">required</span> | The run. |
| `steps` | [`TrajectoryStep`](#trajectorystep)[] <span class="req">required</span> | Every action, in start order. |
| `tool_sequence` | `string`[] <span class="req">required</span> | The names of the tool calls, in order. What `expected_tools` is compared with. |
| `step_count` | `u32` <span class="req">required</span> | How many steps. |
| `tool_count` | `u32` <span class="req">required</span> | How many of them were tool calls. |
| `error_count` | `u32` <span class="req">required</span> | How many of them failed. |
| `final_output_preview` | `string` | The start of the run's answer, from the root step's output. |
| `goal_reached` | `bool` <span class="req">required</span> | True when the run ended `ok` with a non-empty answer. |

### ExperimentScoreRequest

Which scorers to run over every run recorded under an experiment.

| Field | Type | Description |
| --- | --- | --- |
| `scorers` | `string`[] <span class="req">required</span> | The scorers, as `POST /v1/api/score` takes them. Empty runs the code scorers that need no settings. |
| `config` | [`ScorerConfig`](#scorerconfig) | Settings for the code scorers. `expected` is filled per run from the dataset case the run answered, when the run names one. |
| `cursor` | `string` | Continue after this run: the `next_cursor` of the answer before. |
| `dry_run` | `bool` <span class="req">required</span> | Store nothing; report what would be stored. |

### ExperimentItemResult

One case of an experiment: the run that answered it and how each scorer marked it.

| Field | Type | Description |
| --- | --- | --- |
| `trace_id` | `string` <span class="req">required</span> | The run that answered the case. |
| `item_id` | `string` | The dataset case, when the run named one in its `mcpd.dataset_item_id` attribute. |
| `turn` | `u32` | Which turn of the case the run answered, from 1, for a case with turns. |
| `thread_id` | `string` | The conversation the run is part of. |
| `status` | [`SpanStatus`](#spanstatus) <span class="req">required</span> | How the run ended. |
| `duration_ns` | `u64` | How long the run took. |
| `cost` | `f64` | What the run cost. |
| `input_preview` | `string` | The start of the run's input. |
| `output_preview` | `string` | The start of the run's answer. |
| `expected` | `json` | The case's expected answer, when it has one. |
| `scores` | `json` <span class="req">required</span> | The mean value per scorer for this run, keyed by scorer id. |

### ScorerSummary

One scorer's marks across an experiment.

| Field | Type | Description |
| --- | --- | --- |
| `scorer_id` | `string` <span class="req">required</span> | The scorer. |
| `n` | `u64` <span class="req">required</span> | How many scores. |
| `missing` | `u32` <span class="req">required</span> | How many runs it should have marked and did not, because it declined. A scorer only some cases name is expected on those cases only. |
| `mean` | `f64` <span class="req">required</span> | Their mean. |
| `min` | `f64` <span class="req">required</span> | The lowest. |
| `max` | `f64` <span class="req">required</span> | The highest. |
| `direction` | [`ScoreDirection`](#scoredirection) <span class="req">required</span> | Which way is better. |

### ExperimentResults

An experiment case by case, with a summary per scorer. Two of these joined on `item_id` are the per-case comparison of two versions.

| Field | Type | Description |
| --- | --- | --- |
| `experiment_id` | `string` <span class="req">required</span> | The experiment. |
| `dataset_version` | `u32` | The dataset version the runs answered. |
| `pass_marks` | [`PassMarks`](#passmarks) | What the experiment has to reach. |
| `verdict` | [`ExperimentVerdict`](#experimentverdict) | Whether it did, as last decided. |
| `items` | [`ExperimentItemResult`](#experimentitemresult)[] <span class="req">required</span> | One row per run recorded under the experiment, oldest first. |
| `scorers` | [`ScorerSummary`](#scorersummary)[] <span class="req">required</span> | Per scorer, across every run. |
| `runs` | `u32` <span class="req">required</span> | How many runs are recorded under it. |
| `failed` | `u32` <span class="req">required</span> | How many of them ended in an error. |

### CreateReviewItemRequest

A run to queue for review.

| Field | Type | Description |
| --- | --- | --- |
| `trace_id` | `string` <span class="req">required</span> | The run. |
| `span_id` | `string` | The step, when it is one step. |
| `feedback_id` | `string` | The feedback that prompted it. |
| `assignee` | `string` | Who should review it. |
| `note` | `string` | Why it is queued. |

### UpdateReviewItemRequest

A change to a review item. Absent fields keep their value.

| Field | Type | Description |
| --- | --- | --- |
| `status` | [`ReviewStatus`](#reviewstatus) | The new status. |
| `assignee` | `string` | The new assignee. An empty string unassigns it. |
| `note` | `string` | What the reviewer found. |
| `annotations` | `json` | Answers to the project's annotation fields, by field name. A field left out keeps its answer, and `null` clears one. |

### ReviewQueueResponse

The review queue, newest first.

| Field | Type | Description |
| --- | --- | --- |
| `items` | [`ReviewItem`](#reviewitem)[] <span class="req">required</span> | The items that matched, newest change first. |
| `pending` | `u32` <span class="req">required</span> | How many items in the project are still pending, whatever the filter. |

### DatasetVersion

A frozen copy of a dataset's cases. An experiment that names a version runs against exactly those cases, whatever has been added to the dataset since.

| Field | Type | Description |
| --- | --- | --- |
| `dataset_id` | `string` <span class="req">required</span> | The dataset. |
| `version` | `u32` <span class="req">required</span> | Its number, from 1. |
| `item_count` | `u32` <span class="req">required</span> | How many cases it froze. |
| `note` | `string` | What changed since the version before. |
| `created_by` | `string` | Which key or account froze it. |
| `created_at` | `timestamp` <span class="req">required</span> | When it was frozen. |

### CreateDatasetVersionRequest

Freeze the dataset's current cases as a new version.

| Field | Type | Description |
| --- | --- | --- |
| `note` | `string` | What changed since the version before. |

### BillingPlan

What a plan costs and allows. A limit that is absent is no limit.

| Field | Type | Description |
| --- | --- | --- |
| `id` | [`PlanId`](#planid) <span class="req">required</span> | Which plan. |
| `name` | `string` <span class="req">required</span> | Its name. |
| `monthly_cents` | `u32` | The price of a month in US cents. Absent when the price is agreed by contract. |
| `events_included` | `u64` | Events a period includes. |
| `overage_cents_per_million` | `u32` | The price in US cents of a million events past the included ones. Absent when ingest stops there instead. |
| `retention_days` | `u32` | How long data is kept, in days. |
| `seats` | `u32` | Members the organisation may have, waiting invitations included. |
| `projects` | `u32` | Projects the organisation may own. |
| `project_roles` | `bool` <span class="req">required</span> | Whether a member may have a role on one project. |
| `sso` | `bool` <span class="req">required</span> | Whether single sign-on can be set up. |
| `scim` | `bool` <span class="req">required</span> | Whether SCIM provisioning can be set up. |
| `audit_log` | `bool` <span class="req">required</span> | Whether admins can read the organisation's audit log. |
| `support` | `string` <span class="req">required</span> | Who answers, and how fast. |

### OrgBilling

An organisation's plan and what it has used in the current period.

| Field | Type | Description |
| --- | --- | --- |
| `org_id` | `string` <span class="req">required</span> | The organisation. |
| `plan` | [`BillingPlan`](#billingplan) <span class="req">required</span> | The plan in force. |
| `plans` | [`BillingPlan`](#billingplan)[] <span class="req">required</span> | Every plan, cheapest first. |
| `granted` | `bool` <span class="req">required</span> | The operator set the plan, so there is no subscription behind it. |
| `status` | `string` | The subscription's status in Stripe, such as `active` or `past_due`. Absent without a subscription. |
| `cancel_at_period_end` | `bool` <span class="req">required</span> | The subscription ends with the current period. |
| `period_start` | `timestamp` <span class="req">required</span> | When the current period began. A calendar month in UTC on the free plan. |
| `period_end` | `timestamp` <span class="req">required</span> | When it ends and the count starts again. |
| `events_used` | `u64` <span class="req">required</span> | Events stored in the current period. One event is one span, log line, metric point, score, feedback record or aspect note. A durable run and each attempt of a step write one span each. Metrics mcpd derives are not counted. |
| `event_limit` | `u64` | Where ingest stops in the current period: the plan's included events on the free plan and on a plan paid for in crypto, or the limit an owner set. Absent when ingest never stops. |
| `overage_cents` | `u64` <span class="req">required</span> | What the events past the included ones cost so far, in US cents. |
| `members` | `u32` <span class="req">required</span> | Members and waiting invitations. |
| `projects` | `u32` <span class="req">required</span> | Projects. |
| `usage_mail` | `bool` <span class="req">required</span> | Whether owners get mail about usage: when it reaches 80% and 100%, and once when nothing has arrived three days after sign-up. |
| `crypto` | `bool` <span class="req">required</span> | Whether a plan can also be paid for in crypto, with one payment. |
| `paid_until` | `timestamp` | When a plan paid for in crypto ends. Nothing renews it, and ingest stops at its included events. Absent for any other plan. |

### CheckoutRequest

Which plan to buy.

| Field | Type | Description |
| --- | --- | --- |
| `plan` | [`PlanId`](#planid) <span class="req">required</span> | `pro` or `scale`. |

### CryptoCheckoutRequest

Which plan to buy with one crypto payment, and for how long.

| Field | Type | Description |
| --- | --- | --- |
| `plan` | [`PlanId`](#planid) <span class="req">required</span> | `pro` or `scale`. |
| `months` | `u32` <span class="req">required</span> | How many months of 30 days to pay for, from 1 to 12. |

### BillingLink

A payment page to open.

| Field | Type | Description |
| --- | --- | --- |
| `url` | `string` <span class="req">required</span> | Where to send the browser. It works once and expires. |

### UpdateBillingRequest

Billing settings an owner can change. An absent field is left as it is.

| Field | Type | Description |
| --- | --- | --- |
| `event_limit` | `u64` | Stop ingest after this many events in a period, so a bill cannot pass a number you chose. `0` removes the limit. Only on a paid plan. |
| `usage_mail` | `bool` | Whether owners get mail about usage: when it reaches 80% and 100%, and once when nothing has arrived three days after sign-up. |

### DatasetTurn

One turn of a multi-turn case: what the user says, and what the answer to it should be.

| Field | Type | Description |
| --- | --- | --- |
| `input` | `json` <span class="req">required</span> | What to send on this turn. |
| `expected` | `json` | The reference answer to this turn, when there is one. |
| `scorers` | `string`[] | Scorers to run on this turn's answer, as well as the experiment's and the case's own. |

### ToolMock

A recorded answer for one tool, so a case runs with no real side effect. An SDK's experiment runner answers from these and refuses a tool the case does not declare.

| Field | Type | Description |
| --- | --- | --- |
| `tool` | `string` <span class="req">required</span> | The tool's name. |
| `input` | `json` | Answer only a call with exactly these arguments. Absent answers any call to the tool. A mock with arguments that match is chosen before one without. |
| `output` | `json` | What the tool returns. |
| `error` | `string` | Fail the call with this message instead of returning `output`. |

### ScoreThreshold

The limits a scorer's mean has to stay inside. Name at least one of them.

| Field | Type | Description |
| --- | --- | --- |
| `scorer_id` | `string` <span class="req">required</span> | The scorer. |
| `min` | `f64` | The lowest mean that passes. |
| `max` | `f64` | The highest mean that passes. Use it for a scorer where lower is better, such as `toxicity`. |

### PassMarks

What an experiment has to reach to be good enough, decided from its own scores with no baseline.

| Field | Type | Description |
| --- | --- | --- |
| `gates` | `string`[] <span class="req">required</span> | Scorers whose every score must be perfect: 1.0, or 0.0 for a scorer where lower is better. A run the scorer should have marked and did not also fails the gate. |
| `thresholds` | [`ScoreThreshold`](#scorethreshold)[] <span class="req">required</span> | Scorers whose mean must stay inside limits. |

### PassMarkResult

How one pass mark came out.

| Field | Type | Description |
| --- | --- | --- |
| `scorer_id` | `string` <span class="req">required</span> | The scorer. |
| `kind` | [`PassMarkKind`](#passmarkkind) <span class="req">required</span> | A gate or a threshold. |
| `passed` | `bool` <span class="req">required</span> | Whether it holds. |
| `min` | `f64` | The lowest mean that passes, for a threshold that has one. |
| `max` | `f64` | The highest mean that passes, for a threshold that has one. |
| `mean` | `f64` | The scorer's mean over the experiment. Absent when it produced no score. |
| `n` | `u64` <span class="req">required</span> | How many scores it produced. |
| `missing` | `u32` <span class="req">required</span> | How many runs it should have marked and did not. |
| `reason` | `string` <span class="req">required</span> | What decided it, in a sentence. |

### ExperimentVerdict

Whether an experiment reached its pass marks.

| Field | Type | Description |
| --- | --- | --- |
| `status` | [`VerdictStatus`](#verdictstatus) <span class="req">required</span> | `passed`, `failed` or `scored`. |
| `marks` | [`PassMarkResult`](#passmarkresult)[] <span class="req">required</span> | One row per pass mark, gates first. |
| `decided_at` | `timestamp` <span class="req">required</span> | When it was decided. |

### ExperimentWorkflow

The workflow definition an experiment runs its cases through.

| Field | Type | Description |
| --- | --- | --- |
| `definition_id` | `string` <span class="req">required</span> | Which definition. |
| `version` | `u32` <span class="req">required</span> | Which version of it. Every case runs on this one. |
| `concurrency` | `u32` <span class="req">required</span> | How many cases run at once. |

### UpdateDatasetRequest

A change to a dataset. Absent fields keep their value.

| Field | Type | Description |
| --- | --- | --- |
| `name` | `string` | The new name. |
| `description` | `string` | The new description. An empty string removes it. |
| `input_schema` | `json` | A JSON Schema every case's input must satisfy. An empty object removes it. Cases already stored are checked, and the change is refused when one does not satisfy it. |
| `expected_schema` | `json` | The same for the expected answer. A case with no expected answer is not checked. |

### UpdateDatasetItemRequest

A change to one case. Absent fields keep their value, and `null` removes one.

| Field | Type | Description |
| --- | --- | --- |
| `input` | `json` | The new input. |
| `expected` | `json` | The new expected answer. |
| `metadata` | `json` | The new metadata, replacing all of the old. |
| `turns` | [`DatasetTurn`](#datasetturn)[] | The new turns. |
| `tool_mocks` | [`ToolMock`](#toolmock)[] | The new tool mocks. |
| `scorers` | `string`[] | The new scorers for this case. |

### DatasetItemChange

One change to a dataset case, with the case as it stood after it.

| Field | Type | Description |
| --- | --- | --- |
| `change_id` | `string` <span class="req">required</span> | Unique id. |
| `dataset_id` | `string` <span class="req">required</span> | Which dataset. |
| `item_id` | `string` <span class="req">required</span> | Which case. |
| `change` | [`DatasetItemChangeKind`](#datasetitemchangekind) <span class="req">required</span> | What happened. |
| `item` | [`DatasetItem`](#datasetitem) <span class="req">required</span> | The case after the change. For a deletion, the case as it was. |
| `changed_by` | `string` | Which key or account made it. |
| `changed_at` | `timestamp` <span class="req">required</span> | When. |

### ImportMapping

Which columns of an imported file fill which part of a case. A name is a CSV column, or a top-level key of a JSON line.

| Field | Type | Description |
| --- | --- | --- |
| `input` | `string`[] <span class="req">required</span> | The columns that make the input. One column is the input itself. Several become an object keyed by column. Empty means the column called `input`. |
| `expected` | `string`[] <span class="req">required</span> | The same for the expected answer. Empty means the column called `expected`, when there is one. |
| `metadata` | `string`[] <span class="req">required</span> | Columns to keep as metadata, keyed by column. Empty keeps every column nothing else uses. |
| `item_id` | `string` | The column that holds each case's id. A row with the id of a stored case replaces it. Absent means the column called `item_id`, when there is one. |

### ImportDatasetRequest

A file to import into a dataset.

| Field | Type | Description |
| --- | --- | --- |
| `format` | [`ImportFormat`](#importformat) <span class="req">required</span> | How the file is written. |
| `content` | `string` <span class="req">required</span> | The file's text. |
| `mapping` | [`ImportMapping`](#importmapping) | Which columns fill which part of a case. |
| `dry_run` | `bool` <span class="req">required</span> | Store nothing. The answer shows the cases the file would add and every row that cannot be imported. |

### ImportError

One row of an imported file that cannot be stored.

| Field | Type | Description |
| --- | --- | --- |
| `line` | `u32` <span class="req">required</span> | The line the row starts on, from 1. |
| `message` | `string` <span class="req">required</span> | What is wrong with it. |

### ImportDatasetResult

What an import did, or would do for a dry run.

| Field | Type | Description |
| --- | --- | --- |
| `rows` | `u32` <span class="req">required</span> | How many rows the file holds. |
| `imported` | `u32` <span class="req">required</span> | How many cases were stored. Zero for a dry run. |
| `columns` | `string`[] <span class="req">required</span> | The file's columns, in the order they first appear. |
| `sample` | [`DatasetItem`](#datasetitem)[] <span class="req">required</span> | The first five cases the file makes. |
| `errors` | [`ImportError`](#importerror)[] <span class="req">required</span> | Rows that cannot be stored, up to 100. A file with one stores nothing. |

### DatasetItemDiff

One case that differs between two versions of a dataset.

| Field | Type | Description |
| --- | --- | --- |
| `item_id` | `string` <span class="req">required</span> | Which case. |
| `before` | [`DatasetItem`](#datasetitem) <span class="req">required</span> | The case in the older version. |
| `after` | [`DatasetItem`](#datasetitem) <span class="req">required</span> | The case in the newer one. |

### DatasetDiff

What changed between two versions of a dataset.

| Field | Type | Description |
| --- | --- | --- |
| `dataset_id` | `string` <span class="req">required</span> | The dataset. |
| `from` | `u32` <span class="req">required</span> | The version compared from. |
| `to` | `u32` | The version compared to. Absent means the cases as they are now. |
| `added` | [`DatasetItem`](#datasetitem)[] <span class="req">required</span> | Cases only the newer side has. |
| `removed` | [`DatasetItem`](#datasetitem)[] <span class="req">required</span> | Cases only the older side has. |
| `changed` | [`DatasetItemDiff`](#datasetitemdiff)[] <span class="req">required</span> | Cases both sides have, with different content. |
| `unchanged` | `u32` <span class="req">required</span> | How many cases are the same on both sides. |

### ExperimentVerdictRequest

What to hold an experiment to.

| Field | Type | Description |
| --- | --- | --- |
| `pass_marks` | [`PassMarks`](#passmarks) | The pass marks. Absent uses the ones the experiment has. Given, they are stored on it. |

### UpdateExperimentRequest

A change to an experiment. Absent fields keep their value.

| Field | Type | Description |
| --- | --- | --- |
| `name` | `string` | The new name. |
| `baseline_id` | `string` | The experiment to compare it against. An empty string removes it. |
| `metadata` | `json` | The new metadata, replacing all of the old. |
| `pass_marks` | [`PassMarks`](#passmarks) | What it has to reach. The verdict is decided again from the scores it has. |
| `status` | [`ExperimentStatus`](#experimentstatus) | The new status. `cancelled` also cancels the runs of an experiment the daemon is running. |

### RunExperimentRequest

Run every case of a dataset through a workflow definition.

| Field | Type | Description |
| --- | --- | --- |
| `project` | `string` | Which project. Required only when the key reaches several. |
| `name` | `string` | The experiment's name. Defaults to the definition and the dataset. |
| `dataset_id` | `string` <span class="req">required</span> | The cases to run. |
| `dataset_version` | `u32` | A frozen version of them. Absent freezes the cases as they are. |
| `definition_id` | `string` <span class="req">required</span> | The workflow definition that answers them. Each case's input is a run's input, and the run's output is the answer. |
| `definition_version` | `u32` | Which version of it. Absent takes the highest stored one. |
| `scorers` | `string`[] <span class="req">required</span> | Scorers to run on every case. Empty runs the code scorers that need no settings. |
| `config` | [`ScorerConfig`](#scorerconfig) | Settings for them. Each case's expected answer is filled in. |
| `pass_marks` | [`PassMarks`](#passmarks) | What the experiment has to reach. |
| `baseline_id` | `string` | The experiment to compare it against. |
| `concurrency` | `u32` | How many cases run at once, 1 to 100. Default 4. |
| `metadata` | `json` | Anything to keep with it, such as a git revision. |

### RubricCriterion

One thing a rubric asks of an answer.

| Field | Type | Description |
| --- | --- | --- |
| `text` | `string` <span class="req">required</span> | What has to be true, such as `The answer names the refund policy it relies on.` |
| `required` | `bool` <span class="req">required</span> | Whether the whole rubric scores 0 when this one is not met. |
| `weight` | `f64` <span class="req">required</span> | How much it counts next to the others. |

### StepFilter

Which steps of a run to score, instead of the run as a whole. Name a kind, a name or both.

| Field | Type | Description |
| --- | --- | --- |
| `kind` | [`SpanKind`](#spankind) | Only steps of this kind. |
| `name` | `string` | Only steps with exactly this name. |

### ThreadScoreRequest

Which scorers to run over a conversation.

| Field | Type | Description |
| --- | --- | --- |
| `scorers` | `string`[] <span class="req">required</span> | The scorers. Those that read a conversation get every run of the thread. Any other reads the last run. |
| `config` | [`ScorerConfig`](#scorerconfig) | Settings for them. `expected` is what the conversation should have ended with. |
| `dry_run` | `bool` <span class="req">required</span> | Store nothing; report what would be stored. |

### ModelSettings

The model a project's judged scorers and playground call. The API key is written and never returned.

| Field | Type | Description |
| --- | --- | --- |
| `source` | [`ModelSettingsSource`](#modelsettingssource) <span class="req">required</span> | Whose settings these are. |
| `base_url` | `string` | The base URL of an OpenAI-shaped API. For the daemon's own model, its host only. |
| `model` | `string` | The model's name. |
| `has_api_key` | `bool` <span class="req">required</span> | Whether a key is stored. |
| `timeout_seconds` | `u32` | The longest one call may take. |
| `version` | `u32` | The version of the project's settings, which a change names. Absent when the project has none. |
| `updated_at` | `timestamp` | When the project's settings were last changed. |

### PutModelSettingsRequest

The project's model settings, whole. They replace the daemon's for this project.

| Field | Type | Description |
| --- | --- | --- |
| `base_url` | `string` <span class="req">required</span> | The base URL of an OpenAI-shaped API, such as `https://api.openai.com/v1`. `/chat/completions` is added to it. On a daemon with accounts it must be https and on the public internet. |
| `model` | `string` <span class="req">required</span> | The model to call. Scores name it, because scores from two models do not compare. |
| `api_key` | `string` | Sent as a bearer token, and encrypted with the daemon's `--secret-key` when it is stored. Leave it out to keep the stored one, which is refused when `base_url` names another host. An empty string removes it. |
| `timeout_seconds` | `u32` | The longest one call may take, from 1 to 300. Defaults to 30. |
| `version` | `u32` | When changing the settings, the version they replace. Refused with 409 when somebody changed them since. |

### ModelTest

What one short call to the model answered.

| Field | Type | Description |
| --- | --- | --- |
| `ok` | `bool` <span class="req">required</span> | Whether the model answered. |
| `detail` | `string` <span class="req">required</span> | The start of its answer, or why there was none. |
| `latency_ms` | `u64` <span class="req">required</span> | How long it took. |

### AnnotationField

One question a project asks its reviewers.

| Field | Type | Description |
| --- | --- | --- |
| `name` | `string` <span class="req">required</span> | Its name: lower-case letters, digits, `-` and `_`, up to 64. |
| `kind` | [`AnnotationFieldKind`](#annotationfieldkind) <span class="req">required</span> | What it is filled with. |
| `description` | `string` | What to look at when filling it in. |
| `options` | `string`[] <span class="req">required</span> | For `choice`: the answers to choose from, up to 100. |
| `min` | `f64` | For `number`: the lowest answer. |
| `max` | `f64` | For `number`: the highest answer. |
| `required` | `bool` <span class="req">required</span> | Whether a review cannot be finished without it. |

### AnnotationFields

A project's annotation fields, in the order a reviewer sees them.

| Field | Type | Description |
| --- | --- | --- |
| `project` | `string` <span class="req">required</span> | Which project. |
| `version` | `u32` <span class="req">required</span> | How many times they have been changed. 0 before the first change. |
| `fields` | [`AnnotationField`](#annotationfield)[] <span class="req">required</span> | The fields. |
| `updated_by` | `string` | Which key or account changed them last. |
| `updated_at` | `timestamp` | When they were last changed. |

### UpdateAnnotationFieldsRequest

A project's annotation fields, whole. A field left out is removed, and the answers already given to it stay.

| Field | Type | Description |
| --- | --- | --- |
| `fields` | [`AnnotationField`](#annotationfield)[] <span class="req">required</span> | The fields, up to 50. |
| `version` | `u32` | The version you read. The change is refused with 409 when somebody has changed them since. Absent, it replaces whatever is there. |

### Span

One unit of work. Spans are the backbone of mcpd: logs, metrics, scores and feedback all hang off a span or a trace.

Stored in the `spans` table.

| Field | Type | Description |
| --- | --- | --- |
| `trace_id` | `string` <span class="req">required</span> | 128-bit trace id, 32 lowercase hex characters. OpenTelemetry-compatible. |
| `span_id` | `string` <span class="req">required</span> | 64-bit span id, 16 lowercase hex characters. Unique within the trace. |
| `parent_span_id` | `string` | The parent span within this trace. Absent on the root. |
| `external_parent_span_id` | `string` | A parent from a foreign tracing system that mcpd did not create. Carried for correlation, never used for mcpd's own tree. |
| `name` | `string` <span class="req">required</span> | What this operation is called. Keep it low-cardinality: `search_docs`, not `search_docs(query=hello)`. |
| `kind` | [`SpanKind`](#spankind) <span class="req">required</span> | What kind of operation this is. |
| `status` | [`SpanStatus`](#spanstatus) <span class="req">required</span> | The outcome. |
| `start_time` | `timestamp` <span class="req">required</span> | When the operation began, in UTC with nanosecond precision. |
| `end_time` | `timestamp` | When it finished. Absent while the span is still running. |
| `duration_ns` | `u64` | Derived from the timestamps at ingest, stored so the database never has to compute it to sort. |
| `is_root` | `bool` <span class="req">required</span> | True when this span has no parent inside the trace. Materialised so the trace list never scans children. |
| `is_event` | `bool` <span class="req">required</span> | True for a point in time rather than a duration. Event spans have no end. |
| `entity_kind` | [`EntityKind`](#entitykind) | The kind of thing that produced this span. |
| `entity_id` | `string` | Stable identifier of the producing entity. |
| `entity_name` | `string` | Display name of the producing entity. |
| `input` | `json` | What went in. For a model call this is the full prompt, and it is the single most valuable field mcpd stores. |
| `output` | `json` | What came out. For a model call this is the completion. |
| `attributes` | `json` | Kind-specific structured detail. See the attribute reference for what each kind carries. |
| `metadata` | `json` | Anything you want to attach. mcpd never interprets this. |
| `usage` | [`TokenUsage`](#tokenusage) | Token counts, on model and embedding spans. |
| `cost` | [`Cost`](#cost) | Computed cost, on spans that consumed tokens. |
| `model_parameters` | [`ModelParameters`](#modelparameters) | How the model was called: the sampling settings the caller chose. Absent on a span that made no model call, and on one whose producer did not record them. |
| `time_to_first_token_ms` | `f64` | Milliseconds from the start of a streamed model call to its first token. Read at ingest from `mcpd.time_to_first_token_ms`, which the SDKs write, or from OpenTelemetry's `gen_ai.response.time_to_first_chunk`, which is in seconds. |
| `finish_reason` | `string` | Why the model stopped, such as `stop`, `length` or `tool_calls`. Read at ingest from `gen_ai.response.finish_reasons`; with several choices, the first one. |
| `outcome` | [`SpanOutcome`](#spanoutcome) | How the step ended. Derived by the daemon at ingest, and overwritten if a producer sends it. |
| `tool_version` | `string` | The version of the tool a tool call ran. Read at ingest from `mcpd.tool.version` or `gen_ai.tool.version`. |
| `mcp_server` | `string` | The MCP server a call went to. Read at ingest from `mcpd.mcp.server` or `mcp.server.name`, and on an `mcp_tool_call` from `server.address`. |
| `error` | [`SpanError`](#spanerror) | What went wrong. With the status `error` the step fails its run. With `ok` the step failed and its caller handled it, as a coding agent does with a command that exits with 1: its `outcome` is `failed`, and the run goes on. |
| `links` | [`SpanLink`](#spanlink)[] | Causal references to other spans or traces. |
| `tags` | `string`[] | Free labels for filtering. Only meaningful on a root span, where they label the whole trace. |
| `correlation` | [`Correlation`](#correlation) <span class="req">required</span> | Which project, environment, session, thread and user this belongs to. |
| `model` | `string` | Model identifier, denormalised out of `attributes` so it can be indexed and grouped. |
| `provider` | `string` | Model provider, denormalised for the same reason. |
| `received_at` | `timestamp` <span class="req">required</span> | When mcpd accepted this span. Differs from `start_time` for buffered or replayed data, and is what retention is measured against. |
| `ingest_key` | `string` | Producer-supplied idempotency key. A retried batch with the same key is accepted once. |

**Primary key:** `trace_id`, `span_id`

**Indexes**

- `correlation.project, start_time`: The trace list, newest first, scoped to a project.
- `correlation.project, is_root, start_time`: Root-only projection for the trace list.
- `correlation.session_id`: Every trace in a conversation.
- `model, start_time`: Cost and latency grouped by model.
- `status, start_time`: Failures, newest first.

### Trace

A whole run, projected from its spans. mcpd materialises this at ingest so the list view is one indexed read rather than an aggregation over every span. One per project and trace id: a trace id crosses service boundaries, so two projects that call each other each hold their own run under it, built from their own spans.

Stored in the `traces` table.

| Field | Type | Description |
| --- | --- | --- |
| `trace_id` | `string` <span class="req">required</span> | The trace this summarises. |
| `root_span_id` | `string` | The root span, when one has arrived. |
| `name` | `string` <span class="req">required</span> | The root span's name. |
| `kind` | [`SpanKind`](#spankind) <span class="req">required</span> | The root span's kind. |
| `status` | [`SpanStatus`](#spanstatus) <span class="req">required</span> | `error` when any span in the trace failed, otherwise the root's status. |
| `start_time` | `timestamp` <span class="req">required</span> | Earliest start across the trace. |
| `end_time` | `timestamp` | Latest end across the trace. Absent while anything is still running. |
| `duration_ns` | `u64` | Wall-clock span of the whole trace. |
| `span_count` | `u32` <span class="req">required</span> | How many spans have arrived. |
| `error_count` | `u32` <span class="req">required</span> | How many of them failed. |
| `blocked_count` | `u32` <span class="req">required</span> | How many guardrails tripped in the run. |
| `outcome` | [`SpanOutcome`](#spanoutcome) | How the run ended: `failed` when any step failed, else `cancelled` when the root was, else `blocked` when a guardrail tripped, else `running` until the run is complete. |
| `usage` | [`TokenUsage`](#tokenusage) | Token usage summed across every model span in the trace. |
| `cost` | [`Cost`](#cost) | Cost summed across the trace. This is the number a bill is reconciled against. |
| `model_count` | `u32` <span class="req">required</span> | How many model calls the run made. |
| `tool_count` | `u32` <span class="req">required</span> | How many tool calls the run made. |
| `input_preview` | `string` | The start of the root step's input as plain text, up to 240 characters, for a list column. For a chat input it is the last user message. Filled by the trace list when it is asked with `preview=true`; the full input is on the span. |
| `output_preview` | `string` | The start of the root step's output as plain text, up to 240 characters. Filled by the trace list when it is asked with `preview=true`; the full output is on the span. |
| `tags` | `string`[] | Tags from the root span. |
| `correlation` | [`Correlation`](#correlation) <span class="req">required</span> | Context inherited from the root span. When the root names no session, thread or user, the run takes the one that every step naming one agrees on. |
| `score_summary` | `json` | Mean score per scorer id, maintained as scores arrive, so the list can sort by quality without a join. |
| `feedback_summary` | `json` | Counts per feedback kind and value. |
| `is_complete` | `bool` <span class="req">required</span> | True once the root span has ended and no span is still open. |
| `received_at` | `timestamp` <span class="req">required</span> | When the first span of this trace arrived. |

**Primary key:** `project`, `trace_id`

**Indexes**

- `correlation.project, start_time`: The default list ordering.
- `correlation.project, status, start_time`: Failed runs.
- `correlation.project, cost.total_cost`: Most expensive runs.
- `correlation.project, duration_ns`: Slowest runs.

### LogRecord

A structured log line, correlated to the span that produced it. Logs are stored beside traces so 'show me the logs for this run' is one query, not a context switch to another tool.

Stored in the `logs` table.

| Field | Type | Description |
| --- | --- | --- |
| `log_id` | `string` <span class="req">required</span> | Unique id for this record. |
| `trace_id` | `string` | The trace this line belongs to, when it was emitted inside one. |
| `span_id` | `string` | The span this line belongs to. |
| `timestamp` | `timestamp` <span class="req">required</span> | When the line was emitted. |
| `level` | [`LogLevel`](#loglevel) <span class="req">required</span> | Severity. |
| `message` | `string` <span class="req">required</span> | The rendered message. |
| `fields` | `json` | Structured key/value context. Redacted like any payload. |
| `logger` | `string` | Which logger emitted it. |
| `correlation` | [`Correlation`](#correlation) <span class="req">required</span> | Project, environment, session and user. |
| `received_at` | `timestamp` <span class="req">required</span> | When mcpd accepted it. |

**Primary key:** `log_id`

**Indexes**

- `trace_id, timestamp`: All logs for a run, in order.
- `correlation.project, level, timestamp`: Severity-filtered log search.

### MetricPoint

One numeric observation. mcpd aggregates these into time buckets on read, and keeps raw points only as long as the raw retention class allows.

Stored in the `metrics` table.

| Field | Type | Description |
| --- | --- | --- |
| `metric_id` | `string` <span class="req">required</span> | Unique id for this observation. |
| `name` | `string` <span class="req">required</span> | Metric name, such as `mcpd.model.duration`. |
| `kind` | [`MetricKind`](#metrickind) <span class="req">required</span> | How it aggregates. |
| `value` | `f64` <span class="req">required</span> | The observed value. |
| `unit` | `string` | UCUM unit, such as `ms`, `By` or `{token}`. |
| `timestamp` | `timestamp` <span class="req">required</span> | When it was observed. |
| `labels` | `json` | Dimensions. Passed through the cardinality filter, which rejects unbounded keys. |
| `buckets` | `json` | Histogram bucket boundaries and counts, on histogram points. |
| `trace_id` | `string` | Exemplar link: the trace that produced this observation. |
| `span_id` | `string` | Exemplar link: the span that produced it. This is what turns a spike on a chart into a specific run you can open. |
| `correlation` | [`Correlation`](#correlation) <span class="req">required</span> | Project and environment. |
| `received_at` | `timestamp` <span class="req">required</span> | When mcpd accepted it. |

**Primary key:** `metric_id`

**Indexes**

- `correlation.project, name, timestamp`: Time series read path.

### Score

A machine evaluation of a span or a trace.

Stored in the `scores` table.

| Field | Type | Description |
| --- | --- | --- |
| `score_id` | `string` <span class="req">required</span> | Unique id. |
| `trace_id` | `string` | The scored trace. |
| `span_id` | `string` | The scored span, when the score is about one step rather than the whole run. |
| `scorer_id` | `string` <span class="req">required</span> | Which scorer produced this, such as `answer_relevance`. |
| `scorer_version` | `string` | The scorer's version. A score is only comparable to another score from the same version. |
| `source` | [`ScoreSource`](#scoresource) <span class="req">required</span> | Live, offline, experiment or manual. |
| `value` | `f64` <span class="req">required</span> | The numeric result. |
| `min` | `f64` | Lower bound of the scale. Without it, a bare number is not interpretable. |
| `max` | `f64` | Upper bound of the scale. |
| `label` | `string` | A categorical result, when the scorer produces one alongside the number. |
| `reason` | `string` | Why. For an LLM judge this is the judge's explanation, and it is what makes a score arguable rather than magic. |
| `score_trace_id` | `string` | The trace of the scoring run itself, so a suspicious score can be debugged like any other run. |
| `cost` | [`Cost`](#cost) | What producing this score cost. Judged evaluation is not free and mcpd refuses to hide that. |
| `metadata` | `json` | Anything else. |
| `timestamp` | `timestamp` <span class="req">required</span> | When the score was produced. |
| `correlation` | [`Correlation`](#correlation) <span class="req">required</span> | Inherited from the target. |

**Primary key:** `score_id`

**Indexes**

- `trace_id`: Every score for a run.
- `correlation.project, scorer_id, timestamp`: A scorer's values over time.

### Feedback

A human evaluation. Kept distinct from `Score` because the two answer different questions and must never be averaged together.

Stored in the `feedback` table.

| Field | Type | Description |
| --- | --- | --- |
| `feedback_id` | `string` <span class="req">required</span> | Unique id. |
| `trace_id` | `string` | The trace being judged. |
| `span_id` | `string` | The span being judged. |
| `kind` | [`FeedbackKind`](#feedbackkind) <span class="req">required</span> | Thumbs, rating, correction, tag, comment or annotation. |
| `value` | `json` <span class="req">required</span> | The judgement. Its shape follows `kind`. |
| `comment` | `string` | Free prose the person added. |
| `author_id` | `string` | Who gave it. Hashed by default. |
| `author_kind` | `string` | Whether the author was an end user, a reviewer or an operator. |
| `timestamp` | `timestamp` <span class="req">required</span> | When it was given. |
| `metadata` | `json` | Anything else. |
| `correlation` | [`Correlation`](#correlation) <span class="req">required</span> | Inherited from the target. |

**Primary key:** `feedback_id`

**Indexes**

- `trace_id`: Every judgement on a run.

### Project

The tenancy boundary. Every signal belongs to exactly one project; retention, redaction, sampling, budgets and access are all configured per project.

Stored in the `projects` table.

| Field | Type | Description |
| --- | --- | --- |
| `project_id` | `string` <span class="req">required</span> | Stable identifier, used in API paths and ingest keys. |
| `name` | `string` <span class="req">required</span> | Display name. |
| `created_at` | `timestamp` <span class="req">required</span> | When it was created. |
| `retention_days` | `u32` | How long to keep signals. Absent means the server default. |
| `sampling` | `json` | The sampling policy for this project. |
| `redaction` | `json` | Extra redaction rules, applied on top of the server defaults. |
| `budget` | `json` | Cost budget and what happens when it is exceeded. |
| `metadata` | `json` | Anything else. |

**Primary key:** `project_id`

### Dataset

A fixed collection of inputs, with optional expected outputs, that an experiment runs against. Datasets are how a change is proved not to regress.

Stored in the `datasets` table.

| Field | Type | Description |
| --- | --- | --- |
| `dataset_id` | `string` <span class="req">required</span> | Stable identifier. |
| `name` | `string` <span class="req">required</span> | Display name. |
| `description` | `string` | What this dataset is for. |
| `item_count` | `u32` <span class="req">required</span> | How many items it holds. |
| `input_schema` | `json` | A JSON Schema every case's input must satisfy. A case that does not is refused when it is written. |
| `expected_schema` | `json` | A JSON Schema every expected answer must satisfy. A case with no expected answer is not checked. |
| `created_at` | `timestamp` <span class="req">required</span> | When it was created. |
| `correlation` | [`Correlation`](#correlation) <span class="req">required</span> | Which project owns it. |

**Primary key:** `dataset_id`

### DatasetItem

One case in a dataset.

Stored in the `dataset_items` table.

| Field | Type | Description |
| --- | --- | --- |
| `item_id` | `string` <span class="req">required</span> | Stable identifier. |
| `dataset_id` | `string` <span class="req">required</span> | Which dataset this belongs to. |
| `input` | `json` <span class="req">required</span> | What to feed the system under test. |
| `expected` | `json` | The reference answer, when there is one. Absent for open-ended cases judged by a scorer. |
| `turns` | [`DatasetTurn`](#datasetturn)[] | For a multi-turn case, what the user says on each turn, in order. An experiment runner sends the turns one after another on one thread id. `input` is then not sent. |
| `tool_mocks` | [`ToolMock`](#toolmock)[] | Recorded tool answers for this case. When present, even empty, a runner answers tools from them and refuses any other tool. |
| `scorers` | `string`[] | Scorers to run on this case as well as the experiment's. |
| `metadata` | `json` | Anything else, such as a difficulty label or a source citation. |
| `source_trace_id` | `string` | The production trace this case was captured from, when it was. This is how a bug report becomes a permanent regression test. |

**Primary key:** `item_id`

### Experiment

One evaluation run of a system against a dataset. Comparing two experiments is how a change is accepted or rejected.

Stored in the `experiments` table.

| Field | Type | Description |
| --- | --- | --- |
| `experiment_id` | `string` <span class="req">required</span> | Stable identifier. |
| `name` | `string` <span class="req">required</span> | Display name. |
| `dataset_id` | `string` <span class="req">required</span> | What it ran against. |
| `dataset_version` | `u32` | The frozen dataset version it ran against. Name one to run it. When a dataset is named with no version, the daemon freezes the cases as they are and records that version. Absent when the dataset had no case, or more cases than one version holds. |
| `status` | [`ExperimentStatus`](#experimentstatus) <span class="req">required</span> | Where it got to. |
| `started_at` | `timestamp` | When it began. |
| `finished_at` | `timestamp` | When it ended. |
| `item_count` | `u32` <span class="req">required</span> | Cases attempted. |
| `scorers` | `string`[] | The scorers it runs on every case. |
| `config` | [`ScorerConfig`](#scorerconfig) | The settings those scorers run with. |
| `pass_marks` | [`PassMarks`](#passmarks) | What it has to reach. When present, scoring the experiment also decides its verdict. |
| `verdict` | [`ExperimentVerdict`](#experimentverdict) | Whether it reached its pass marks. Written by the daemon, and ignored in a request. |
| `workflow` | [`ExperimentWorkflow`](#experimentworkflow) | The workflow definition that answered the cases, for an experiment the daemon ran. Written by the daemon. |
| `summary` | `json` | The mean of each scorer, keyed by scorer id. |
| `baseline_id` | `string` | The experiment this one is compared against. |
| `cost` | [`Cost`](#cost) | What the whole run cost. |
| `error` | `string` | Why it failed, when it did. |
| `metadata` | `json` | The configuration under test: model, prompt version, git sha. |
| `correlation` | [`Correlation`](#correlation) <span class="req">required</span> | Which project owns it. |

**Primary key:** `experiment_id`

### AuditEvent

One recorded attempt to read stored payloads, or to delete them. Written by the handlers that hand prompts and completions back out of mcpd, so the question "who read this run" has an answer. The audit log is not trimmed by the retention pass: a log that deleted itself on the same schedule as the data it describes could not say who read the data that has since gone.

Stored in the `audit_log` table.

| Field | Type | Description |
| --- | --- | --- |
| `audit_id` | `string` <span class="req">required</span> | Unique id. |
| `timestamp` | `timestamp` <span class="req">required</span> | When the request was handled. |
| `principal` | `string` <span class="req">required</span> | Which key acted, as a short hex digest of it. The key itself is never written here. `anonymous` when the request carried no key, which is what an unprotected daemon looks like. |
| `subject` | `string` <span class="req">required</span> | The end identity a proxy asserted for this request. Always empty in this build. The field exists from the first release so that proxy identity can be added later without a migration. |
| `action` | `string` <span class="req">required</span> | What was done, named as the endpoint id: `get_trace`, `list_spans`, `delete_trace`. |
| `project` | `string` <span class="req">required</span> | The project the request was made against. |
| `resource` | `string` | The trace or dataset the request named, when it named one. |
| `result` | [`AuditResult`](#auditresult) <span class="req">required</span> | Whether authorisation allowed the request or refused it. |

**Primary key:** `audit_id`

**Indexes**

- `project, timestamp`: One project's audit log, newest first.

### Definition

A stored definition. Immutable per version: a run pins the version it started against, and that version never changes underneath it.

Stored in the `definitions` table.

| Field | Type | Description |
| --- | --- | --- |
| `project` | `string` <span class="req">required</span> | Which project owns it. |
| `id` | `string` <span class="req">required</span> | Its identifier within the project. |
| `version` | `u32` <span class="req">required</span> | Its version. A run started without one pins the highest stored version at that moment. |
| `kind` | [`DefinitionKind`](#definitionkind) <span class="req">required</span> | What kind of definition it is. |
| `body` | `json` <span class="req">required</span> | The document as stored, minus `version`. |
| `created_at` | `timestamp` <span class="req">required</span> | When this version was stored. |

**Primary key:** `project`, `id`, `version`

### Run

One execution of one definition version. The daemon owns the run between steps: its journal, its deadlines, its waits, its cancel and its trace. Your own process owns everything inside a step.

Stored in the `runs` table.

| Field | Type | Description |
| --- | --- | --- |
| `run_id` | `string` <span class="req">required</span> | Its identifier, minted at start. |
| `project` | `string` <span class="req">required</span> | Which project owns it. |
| `definition_id` | `string` <span class="req">required</span> | Which definition it runs. |
| `definition_version` | `u32` <span class="req">required</span> | Which version. Pinned at start and never re-resolved. |
| `status` | [`RunStatus`](#runstatus) <span class="req">required</span> | Where it is. |
| `cursor` | [`RunCursor`](#runcursor) <span class="req">required</span> | The frontier: where in the graph the run has reached. |
| `input` | `json` | What it was started with, after validation against the definition's `input_schema`. |
| `output` | `json` | What the definition's `output` template rendered when the run reached the end of the graph. |
| `state` | `json` | A JSON object merged shallowly on every `complete` that sends one. Later steps read it through the lease. |
| `error` | `string` | Why it failed, when it did: the failing step's message, or the ceiling it spent. |
| `correlation` | [`Correlation`](#correlation) <span class="req">required</span> | The context stored at start and copied onto every span the daemon writes for the run, with `run_id` set to this run's id. |
| `trace_id` | `string` <span class="req">required</span> | The trace every span of this run belongs to. 32 lowercase hex characters, minted at start. |
| `steps_used` | `u32` <span class="req">required</span> | How many steps this run has completed. Counted against `max_steps` on the root of the run tree. |
| `max_steps` | `u32` | The step ceiling from the definition's `limits`, when it declares one. On a root it bounds the whole tree. |
| `cost_usd` | `f64` <span class="req">required</span> | What the run's steps have cost so far, priced from the usage workers reported. |
| `max_cost_usd` | `f64` | The spend ceiling from `limits`, when declared. A claim refused for a spent ceiling ends the run `failed`. |
| `deadline_at` | `timestamp` | When `limits.run_timeout_ms` passes. Absent when the definition declares no timeout, and once the run has ended. |
| `idempotency_key` | `string` | The key the start request carried, when it carried one. A repost of it within 24 hours returns this run. |
| `schedule_id` | `string` | The schedule that started it, when one did. |
| `rerun_of` | `string` | The ended run this one was started again from, when it was. |
| `rerun_from` | `string` | The top-level step it started at, when it was started again from one. What came before that step was copied from `rerun_of`. |
| `priority` | `i64` | Which runs are offered to workers first: the higher. From the start request, or the definition. |
| `concurrency_key` | `string` | What the definition's `concurrency.key` rendered to, when it declares `concurrency`. Runs of the definition with the same key share the limit. Empty when the rule has no key. |
| `slot_at` | `timestamp` | When it took its slot, under a `concurrency` rule that counts runs. A running run with a `concurrency_key` and no `slot_at` is waiting for one, unless the rule counts steps. |
| `on_end` | [`OnEndTarget`](#onendtarget) | Whom it tells when it ends, when a start named somebody. |
| `root_run_id` | `string` <span class="req">required</span> | The root of the run tree, which ceilings are enforced against. Equal to `run_id` on a root. |
| `parent_run_id` | `string` | The run whose `subworkflow` step started this one. |
| `parent_step_key` | `string` | The step in the parent that this run is the body of. |
| `depth` | `u32` <span class="req">required</span> | How many parents lie between this run and the root. Zero on a root. |
| `created_at` | `timestamp` <span class="req">required</span> | When it started. |
| `updated_at` | `timestamp` <span class="req">required</span> | When it last moved. |
| `ended_at` | `timestamp` | When it reached a terminal status. |

**Primary key:** `run_id`

### StepAttempt

One attempt at one step of a run. A run's journal is these rows, append only: a retry is a new row, never a rewrite of the old one.

Stored in the `step_attempts` table.

| Field | Type | Description |
| --- | --- | --- |
| `run_id` | `string` <span class="req">required</span> | Which run. |
| `step_key` | `string` <span class="req">required</span> | Which step, with any enclosing branch, item or iteration folded into the key: `refund/issue`, `classify[3]`, `poll[7]/classify`. |
| `attempt` | `u32` <span class="req">required</span> | Which attempt this is. The fence: a lease for an earlier attempt is refused once a later one exists. |
| `kind` | [`StepKind`](#stepkind) <span class="req">required</span> | What kind of step. |
| `effect` | [`Effect`](#effect) <span class="req">required</span> | What a duplicated body would cost. |
| `status` | [`AttemptStatus`](#attemptstatus) <span class="req">required</span> | Where the attempt is. |
| `input` | `json` | The rendered input handed to the worker, on a claimable step. |
| `output` | `json` | What the worker returned on `complete`, or the event payload on a resumed wait. |
| `state` | `json` | The object the worker sent as `state` on `complete`, merged into the run's own. |
| `error` | [`StepError`](#steperror) | Why it failed, when it did. |
| `usage` | [`StepUsage`](#stepusage) | The token usage the worker reported on `complete`. |
| `cost_usd` | `f64` | What the daemon priced that usage at. |
| `span_id` | `string` <span class="req">required</span> | The span the daemon opened for this attempt. 16 lowercase hex characters, minted when the row was written. A worker's own spans nest under it. |
| `lease_owner` | `string` | The `worker_id` holding the lease, while one does. |
| `lease_until` | `timestamp` | When the lease lapses without a heartbeat. |
| `started_at` | `timestamp` | When the worker posted `started`. Absent when it never did, which is what the reclaim rule reads. |
| `orphaned_at` | `timestamp` | When the lease lapsed. |
| `reclaim_until` | `timestamp` | When the reclaim window closes. |
| `attempts_left` | `u32` | How many attempts the node's retry budget still allows after this one. |
| `ended_at` | `timestamp` | When it reached a terminal status. |
| `created_at` | `timestamp` <span class="req">required</span> | When the row was written. |
| `copied_from` | `string` | The run this row was copied from, when its run was started again from a later step. The body did not run here. |
| `resume` | [`StepResume`](#stepresume) | The answer it went on with, when the attempt before it suspended. |

**Primary key:** `run_id`, `step_key`, `attempt`

### RunEvent

One row of a run's event log. Written in the transaction that made the change it describes, with `seq` allocated from the run header, so a reader that has seen a row has seen every row below it.

Stored in the `run_events` table.

| Field | Type | Description |
| --- | --- | --- |
| `run_id` | `string` <span class="req">required</span> | Which run. |
| `seq` | `u64` <span class="req">required</span> | Its position in this run's stream, from zero and without gaps. Pass it as `after` to reattach. |
| `kind` | [`RunEventKind`](#runeventkind) <span class="req">required</span> | What happened. |
| `payload` | `json` | The detail, shaped by `kind`. |
| `at` | `timestamp` <span class="req">required</span> | When it was written. |

**Primary key:** `run_id`, `seq`

### Aspect

An axis that traces are described along. An aspect is a definition and not a measurement: it carries the name a note is filed under, the words an operator reads on screen and, where a model writes the sentence, the instruction handed to whatever produces it. Four ship with the daemon as ordinary rows rather than as a list compiled into a client, so there is one source of truth for what exists: goal, what the user wanted; sentiment, the tone they expressed; behaviour, what the agent did about it; and outcome, how the interaction ended. A stored version never changes, so a note recorded a month ago still names the definition it was written against.

Stored in the `aspects` table.

| Field | Type | Description |
| --- | --- | --- |
| `project` | `string` <span class="req">required</span> | Which project owns it. Aspects are project-scoped, like every other tenancy boundary here. |
| `name` | `string` <span class="req">required</span> | The aspect's name, lowercase with underscores, such as `goal` or `refund_reason`. This is what a note is filed under and what every query parameter names. |
| `label` | `string` <span class="req">required</span> | The display name, such as `Goal`. Stored rather than derived from the name, so an aspect reads the same in every screen and every language of SDK. |
| `description` | `string` <span class="req">required</span> | One line saying what this axis is about, shown beside the label so a reader does not have to infer the axis from its name. |
| `instruction` | `string` | The text handed to whatever writes a note along this aspect, at most 2000 bytes. The daemon stores it and hands it out; what reads it and writes the sentence sits outside the daemon. Absent when `derived` is true, because a derived aspect needs no instruction. |
| `derived` | `bool` <span class="req">required</span> | Whether the daemon writes this aspect's notes itself, with no model anywhere. `outcome` ships derived, written from the run's status, the step error class, the silent producer flag on the cause report and the divergence watch, so a deployment with nothing configured still fills one aspect and can see the whole pipeline work before a model is wired to anything. |
| `built_in` | `bool` <span class="req">required</span> | Whether the daemon seeded this aspect. A built-in is a row like any other and can be switched off, but it cannot be deleted, because notes already name it. |
| `enabled` | `bool` <span class="req">required</span> | Whether notes are written along this aspect in this project. It is configuration and read-only here. Switching an aspect on affects notes recorded afterwards and never rewrites what is stored. |
| `sort_order` | `u32` <span class="req">required</span> | Where this aspect sits in every list and in the default column order, ascending. Stored, so the order an operator learns is the order they keep. |
| `version` | `u32` <span class="req">required</span> | This definition's version. Editing an aspect stores a new version rather than changing this one, so analysis already recorded is never rewritten under a reader. |
| `created_at` | `timestamp` <span class="req">required</span> | When this version was stored. |

**Primary key:** `project`, `name`, `version`

**Indexes**

- `project, sort_order`: The catalogue, in the order it is shown.

### AspectNote

One sentence recorded against one trace along one aspect. A note proves one thing: that this sentence was recorded against that trace by the definition named in `aspect`, at the version in `definition_version`. It does not prove the sentence is true. Nothing here is checked against the trace it describes, so a note is evidence of what a definition said and not evidence of what happened, and the trace is what settles the difference. The daemon also keeps a small sketch of the wording, which is what clustering compares, and that sketch is deliberately not a field on this entity: it is a detail of how the pass is stored, a caller can do nothing with it, and publishing it would fix the hashing where it stands today. The text is payload. It passes through the same redactor as every other signal on the way in, retention sweeps it, and erasing a subject erases it.

Stored in the `aspect_notes` table.

| Field | Type | Description |
| --- | --- | --- |
| `note_id` | `string` <span class="req">required</span> | Unique id of the note. This identifies the sentence and never the run: a note id and a trace id are different things and conflating them is the mistake this separate name exists to prevent. |
| `trace_id` | `string` <span class="req">required</span> | The trace this sentence is about. |
| `aspect` | `string` <span class="req">required</span> | Which aspect this note is filed under, matching `Aspect.name`. |
| `text` | `string` <span class="req">required</span> | The sentence, after redaction. It is the only text the read API returns for a note, and it is what the clustering pass reads. |
| `definition_version` | `u32` <span class="req">required</span> | The version of the aspect definition this note was written against. Editing a definition mints a new version, so an older note keeps naming what was actually asked for at the time. |
| `model` | `string` | Which model wrote the sentence, when one did. Absent for a derived aspect, where the daemon wrote the note itself. |
| `created_at` | `timestamp` <span class="req">required</span> | When the note was recorded. Writing a note lags the trace it describes, sometimes by a long way, so a trace can be visible for hours before it carries one. |
| `correlation` | [`Correlation`](#correlation) <span class="req">required</span> | Inherited from the trace, so a note is scoped, filtered, retained and erased exactly as its trace is. |

**Primary key:** `note_id`

**Indexes**

- `trace_id`: Every note about one run.
- `correlation.project, aspect, created_at`: One aspect's notes newest first, which is the order a clustering pass reads them in.

### ThemeSnapshot

One clustering pass over one entity, covering a moving window of notes. A snapshot is what turns a clustering into a series: every theme belongs to exactly one, and every theme query names one. Windows overlap, so counts from two snapshots must never be added together. A trace whose note falls inside three windows is counted once in each of them, and summing the three counts it three times. Compare snapshots or read one; do not sum them. Reads never recompute either: a pass writes a snapshot on its own timer and every read is a lookup of what it wrote, so refreshing a screen shows the same numbers rather than a fresh clustering.

Stored in the `theme_snapshots` table.

| Field | Type | Description |
| --- | --- | --- |
| `snapshot_id` | `string` <span class="req">required</span> | Opaque id, echoed back unchanged. Never build one by hand and never read meaning into its shape. |
| `project` | `string` <span class="req">required</span> | Which project this pass covered. |
| `entity_kind` | [`EntityKind`](#entitykind) <span class="req">required</span> | The kind of thing this pass covered. |
| `entity_name` | `string` <span class="req">required</span> | The name of that thing. An entity is the pair of a kind and a name, which spans already carry, so nothing new is assigned to identify one. |
| `aspects` | `string`[] <span class="req">required</span> | The aspects this pass covered, in catalogue order. An aspect with too few notes when the pass ran is absent, so a missing name means it is still collecting and not that anything failed. |
| `ordinal` | `u64` <span class="req">required</span> | Where this snapshot falls in the entity's series, counting from one at the oldest snapshot still stored. |
| `cutoff_at` | `timestamp` <span class="req">required</span> | When this snapshot became the current state. A timeline is ordered by this and not by the window bounds, because two passes can cover overlapping windows. |
| `window_from` | `timestamp` <span class="req">required</span> | Start of the window of notes read, inclusive. |
| `window_to` | `timestamp` <span class="req">required</span> | End of the window of notes read, exclusive. |
| `trace_count` | `u64` <span class="req">required</span> | How many distinct traces the notes read belong to. |
| `note_count` | `u64` <span class="req">required</span> | How many notes the pass actually read. Every coverage figure in this snapshot is a share of this number and never of the number of notes in the window, which is what makes `capped` worth reading. |
| `capped` | `bool` <span class="req">required</span> | Whether the pass reached its ceiling of 20,000 notes and clustered the newest of them rather than all of them. True means the window holds more notes than were read, so the denominator of every share here is `note_count` and not the window. |

**Primary key:** `snapshot_id`

**Indexes**

- `project, entity_kind, entity_name, cutoff_at`: One entity's series of passes, newest first.

### Theme

A cluster of aspect notes that share their wording, in one snapshot along one aspect. A theme groups aspect notes that share their wording, which is why mcpd needs no model and no embedding to build one. It does not read the sentences, so two notes that mean the same thing in different words land in separate themes, and a theme's label is the note most like the others rather than a summary written for it. The clustering is a pure function of the notes it reads, with no floating-point arithmetic in the comparison, so two replicas of one deployment reading the same notes write the same themes and cannot disagree about where a boundary falls.

Stored in the `themes` table.

| Field | Type | Description |
| --- | --- | --- |
| `theme_id` | `string` <span class="req">required</span> | Opaque id, stable across snapshots, which is what makes a history possible. A theme keeps its id while its wording holds, so the same id in two snapshots is the same theme. Nothing is encoded in the shape of it. |
| `snapshot_id` | `string` <span class="req">required</span> | The snapshot this theme belongs to. |
| `aspect` | `string` <span class="req">required</span> | Which aspect it was clustered along. Clustering runs once per aspect, so one trace can sit in a different theme in each of them. |
| `entity_kind` | [`EntityKind`](#entitykind) <span class="req">required</span> | The kind of entity this theme was built for. |
| `entity_name` | `string` <span class="req">required</span> | The name of that entity. |
| `label` | `string` <span class="req">required</span> | The theme's label, which is the text of one of its own notes: the note most like the rest of them. Nothing wrote it for the screen, so it reads as one real sentence about one real trace rather than as a description of the group, and it can change between snapshots as the group does. |
| `label_note_id` | `string` <span class="req">required</span> | The note the label is taken from. |
| `label_trace_id` | `string` <span class="req">required</span> | The trace that note was written about, so a reader can open the run behind the label instead of taking the label's word for it. |
| `state` | [`ThemeState`](#themestate) <span class="req">required</span> | What happened to this theme between the previous snapshot and this one. |
| `note_count` | `u64` <span class="req">required</span> | How many notes are in this theme. |
| `trace_count` | `u64` <span class="req">required</span> | How many distinct traces those notes were written about. |
| `coverage` | `f64` <span class="req">required</span> | This theme's share of the notes the snapshot read for this aspect, between 0 and 1. The denominator is the snapshot's `note_count`, so in a capped snapshot it is a share of what was read. |

**Primary key:** `snapshot_id`, `aspect`, `theme_id`

**Indexes**

- `theme_id, aspect`: One theme across every snapshot that holds it, which is what a history reads.

### Prompt

One version of a named prompt. A version never changes once stored: a new body is a new version, and labels such as `production` and `staging` point at the version a caller should use. SDKs fetch a prompt by name and label, render it with variables, and link the spans that used it, so a trace shows which version produced an answer.

Stored in the `documents` table.

| Field | Type | Description |
| --- | --- | --- |
| `project` | `string` <span class="req">required</span> | Which project owns it. |
| `name` | `string` <span class="req">required</span> | The prompt's name, unique within the project. Letters, digits, `-`, `_`, `.` and `/`, up to 128 characters. |
| `version` | `u32` <span class="req">required</span> | Its version, from 1, assigned by the daemon in the order versions arrive. |
| `kind` | [`PromptKind`](#promptkind) <span class="req">required</span> | Whether the body is one template or a list of messages. |
| `template` | `string` | The template, for a `text` prompt. Variables are written `{{name}}`, and `{{> other@label}}` is the text of another prompt. |
| `messages` | `json` | The messages, for a `chat` prompt: an array of objects with `role` and `content`, where `content` is a template. |
| `config` | `json` | Model settings stored with the prompt, such as `model` and `temperature`. The daemon stores them and does not read them. |
| `variables` | `string`[] <span class="req">required</span> | Every variable the body names, in order of first use, without duplicates. |
| `labels` | `string`[] <span class="req">required</span> | The labels that point at this version now. |
| `parts` | [`PromptPart`](#promptpart)[] | The other prompts whose text was put into this one, on an answer where they were. Absent when it has none, and on a list, which gives the body as it was stored. |
| `note` | `string` | What changed in this version, written by whoever stored it. |
| `created_by` | `string` | Which key or account stored it. |
| `created_at` | `timestamp` <span class="req">required</span> | When this version was stored. |

**Primary key:** `project`, `name`, `version`

### ScorerDefinition

A scorer the project defined: a judge prompt written for this agent, or a code scorer with its settings fixed. Stored as numbered versions; a version never changes. Name it in `scorers` wherever a scorer id is taken, as `id` for the latest version or `id@3` for version 3.

Stored in the `documents` table.

| Field | Type | Description |
| --- | --- | --- |
| `project` | `string` <span class="req">required</span> | Which project owns it. |
| `id` | `string` <span class="req">required</span> | Its id, unique in the project: lower-case letters, digits and `_`, up to 64. It cannot be the id of a scorer mcpd ships. |
| `version` | `u32` <span class="req">required</span> | Its version, from 1, assigned by the daemon. |
| `kind` | [`ScorerDefinitionKind`](#scorerdefinitionkind) <span class="req">required</span> | Judged by the model, or computed by code. |
| `description` | `string` <span class="req">required</span> | What it measures, in a sentence. Shown in the scorer catalogue. |
| `direction` | [`ScoreDirection`](#scoredirection) <span class="req">required</span> | Which way is better. Comparisons and live alerts read it. |
| `prompt` | `string` | For a `judge` definition: the criterion the model grades against, such as `The answer cites the refund policy by section number.` The daemon adds the run's input and output and asks for a value from 0 to 1 with a one-sentence reason. |
| `rubric` | [`RubricCriterion`](#rubriccriterion)[] | For a `rubric` definition: what the answer is held to. |
| `scope` | [`ScorerScope`](#scorerscope) <span class="req">required</span> | Whether it reads one run or a whole conversation. |
| `builtin` | `string` | For a `code` definition: the code scorer it runs, such as `keyword_coverage`. |
| `config` | [`ScorerConfig`](#scorerconfig) | For a `code` definition: the settings the code scorer runs with. |
| `note` | `string` | What changed in this version. |
| `created_by` | `string` | Which key or account stored it. |
| `created_at` | `timestamp` <span class="req">required</span> | When this version was stored. |

**Primary key:** `project`, `id`, `version`

### EvaluationRule

A rule for live scoring: which finished runs to score, with which scorers, and how many of them. The daemon reads finished runs as they arrive and scores the sampled ones in the background, so a quality drop shows up in minutes rather than at the next offline pass. Scores it writes have source `live`.

Stored in the `documents` table.

| Field | Type | Description |
| --- | --- | --- |
| `project` | `string` <span class="req">required</span> | Which project it scores. |
| `id` | `string` <span class="req">required</span> | Its id, unique in the project. |
| `version` | `u32` <span class="req">required</span> | Its version, from 1. Each change is a new version. |
| `enabled` | `bool` <span class="req">required</span> | Whether it runs. A rule is stored disabled unless the request says otherwise. |
| `scorers` | `string`[] <span class="req">required</span> | The scorers to run: shipped ids, criteria from the config file, or stored definitions as `id` or `id@version`. |
| `sample_rate` | `f64` <span class="req">required</span> | The share of matching runs to score, from 0 to 1. Chosen by a hash of the trace id, so the same run is in or out on every replica and every restart. |
| `name` | `string` | Only runs whose root step has this name. |
| `kind` | [`SpanKind`](#spankind) | Only runs whose root step is this kind. |
| `environment` | `string` | Only runs from this environment. |
| `tags` | `string`[] <span class="req">required</span> | Only runs carrying all of these tags. |
| `status` | [`SpanStatus`](#spanstatus) | Only runs with this outcome. |
| `config` | [`ScorerConfig`](#scorerconfig) | Settings for the code scorers that need them. |
| `span` | [`StepFilter`](#stepfilter) | Score each step this matches instead of the run. |
| `max_judged_per_minute` | `u32` <span class="req">required</span> | The most judged scores the rule may produce in one minute, across the daemon. Each one is a model call, so this caps what the rule can spend. Runs over it are skipped, not queued. |
| `note` | `string` | What changed in this version. |
| `created_by` | `string` | Which key or account stored it. |
| `created_at` | `timestamp` <span class="req">required</span> | When this version was stored. |

**Primary key:** `project`, `id`, `version`

### ReviewItem

A run, or one step of it, queued for a person to review. Queue the runs a low score or a thumbs-down flagged, assign them, and mark each reviewed or dismissed; every change is kept, so the item's history says who decided what and when. Corrections and labels go on the run as feedback.

Stored in the `documents` table.

| Field | Type | Description |
| --- | --- | --- |
| `project` | `string` <span class="req">required</span> | Which project. |
| `review_id` | `string` <span class="req">required</span> | Its id. |
| `version` | `u32` <span class="req">required</span> | How many times it has changed, from 1. |
| `trace_id` | `string` <span class="req">required</span> | The run to review. |
| `span_id` | `string` | The step to look at, when it is one step. |
| `feedback_id` | `string` | The feedback that put it in the queue, when it was feedback. |
| `status` | [`ReviewStatus`](#reviewstatus) <span class="req">required</span> | Where it has got to. |
| `assignee` | `string` | Who should review it. |
| `note` | `string` | Why it is queued, or what the reviewer found. |
| `annotations` | `json` | The answers to the project's annotation fields, by field name. |
| `updated_by` | `string` | Which key or account made the latest change. |
| `created_at` | `timestamp` <span class="req">required</span> | When it was queued. |
| `updated_at` | `timestamp` <span class="req">required</span> | When it last changed. |

**Primary key:** `project`, `review_id`, `version`
