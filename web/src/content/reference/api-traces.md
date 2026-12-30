---
title: "Traces"
description: "The traces endpoints of the mcpd HTTP API."
order: 3
generated: true
---

<!-- GENERATED FILE. DO NOT EDIT.  Produced from spec/mcpd.spec.json by tools/codegen. Edit the spec and run `make gen`. `make check` fails if this file drifts. -->


## List traces

<div class="endpoint"><span class="method method--get">GET</span><code>/v1/api/traces</code></div>

The trace list. Filter on status, kind, name, tags, session, thread, user, environment, model, time window, duration, cost, tokens, score and feedback, and sort by start time, duration, cost, span count, tokens or score. With `preview=true` each trace carries a short preview of its input and output. Unlike a plain span dump, this reads the materialised trace projection rather than aggregating spans on every request.

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | **required** | Which project to read. Several with commas between them, or `*` for every project the key reaches, up to 100. Without it, the key's own project or the daemon's default one. |
| `q` | `string` | · | Full-text search across span names, prompts and completions. This is the field that answers 'find the run where the model said that'. |
| `status` | `SpanStatus` | · | Only traces with this outcome. |
| `outcome` | `SpanOutcome` | · | Only runs that ended this way. `blocked` finds the runs a guardrail stopped. |
| `finish_reason` | `string` | · | Only runs in which a model call stopped for this reason, such as `length`. |
| `kind` | `SpanKind` | · | Only traces whose root is this kind. |
| `name` | `string` | · | Exact root span name. |
| `tags` | `string[]` | · | Traces carrying all of these tags. |
| `session_id` | `string` | · | Every trace in one conversation. |
| `thread_id` | `string` | · | Every trace in one thread. |
| `user_id` | `string` | · | Every trace for one end user. Stored ids are hashed, and this value is hashed the same way before matching, so pass the plain id you sent. |
| `resource_id` | `string` | · | Only runs for this resource, the owner a memory thread belongs to. |
| `run_id` | `string` | · | Only runs recorded under this workflow run. |
| `request_id` | `string` | · | Only runs for this request. |
| `service_name` | `string` | · | Only runs from this service. |
| `service_version` | `string` | · | Only runs from this version of a service. |
| `release` | `string` | · | Only runs from this release. |
| `metadata` | `string` | · | Written `metadata.<key>=<value>`, such as `metadata.tier=gold`, once for each key. Matches the value under that top-level key of the root step's metadata, as text, so `3` matches the number 3. |
| `filter` | `string` | · | Only the runs this matches as well: a filter as a JSON document, in the form `POST /v1/api/traces/query` takes, such as `{"some_span": {"field": "tool_version", "value": "2.1"}}`. |
| `environment` | `string` | · | Restrict to one environment. |
| `experiment_id` | `string` | · | Only runs recorded under this experiment. |
| `model` | `string` | · | Traces that used this model. |
| `from` | `timestamp` | · | Start of the time window, inclusive. |
| `to` | `timestamp` | · | End of the time window, exclusive. |
| `min_duration_ms` | `u64` | · | Only traces at least this slow. |
| `max_duration_ms` | `u64` | · | Only traces at most this slow. |
| `min_cost` | `f64` | · | Only traces at least this expensive. |
| `max_cost` | `f64` | · | Only traces at most this expensive. |
| `min_tokens` | `u64` | · | Only traces that used at least this many tokens, input and output together. |
| `has_score` | `string` | · | Only traces carrying a score from this scorer. |
| `score_below` | `f64` | · | Combined with `has_score`: only traces where that scorer came in under this value. This is the query that finds bad answers. |
| `score_above` | `f64` | · | Combined with `has_score`: only traces where that scorer came in over this value. |
| `has_feedback` | `bool` | · | `true` for only traces a person gave feedback on, `false` for only traces with none. |
| `preview` | `bool` | · | Fill `input_preview` and `output_preview` on each trace. A list read with previews carries the start of each run's input and output, so it is recorded in the audit log as `list_traces`; one without is not. |
| `sort` | `string` | `start_time` | One of `start_time`, `duration`, `cost`, `span_count`, `tokens`, `score`. Defaults to `start_time`. |
| `order` | `string` | `desc` | `asc` or `desc`. Defaults to `desc`. |
| `limit` | `u32` | `50` | Page size, 1 to 500. |
| `cursor` | `string` | · | Opaque cursor from a previous page. |

**Response:** `TraceListResponse`

**Authentication:** an API key with `read` scope.

---

## Search runs with a combined filter

<div class="endpoint"><span class="method method--post">POST</span><code>/v1/api/traces/query</code></div>

The run list, with and, or and not over every field of a run, over any metadata key, and over the steps in it. Sort and page it as the plain list. A filter has a cost limit, and one that is too much is refused with its cost.

**Request body:** `TraceSearch`

**Response:** `TraceListResponse`

**Authentication:** an API key with `read` scope.

---

## List conversation threads

<div class="endpoint"><span class="method method--get">GET</span><code>/v1/api/threads</code></div>

Every thread with its totals: runs, failures, tokens, cost, users and when it was last active. The filters choose which runs count, and a thread is listed when it has at least one.

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project to read. Several with commas between them, or `*` for every project the key reaches, up to 100. |
| `q` | `string` | · | Only runs whose names, inputs or outputs hold every one of these words. |
| `thread_id` | `string` | · | Only this thread. |
| `resource_id` | `string` | · | Only runs for this resource. |
| `user_id` | `string` | · | Only runs for this end user, by the id you sent. |
| `session_id` | `string` | · | Only runs in this session. |
| `name` | `string` | · | Only runs with this name. |
| `outcome` | `SpanOutcome` | · | Only runs that ended this way. |
| `tags` | `string` | · | Only runs carrying all of these tags, comma separated. |
| `environment` | `string` | · | Only runs in this environment. |
| `service_name` | `string` | · | Only runs from this service. |
| `release` | `string` | · | Only runs from this release. |
| `metadata` | `string` | · | Written `metadata.<key>=<value>`, such as `metadata.tier=gold`, once for each key. Matches the value under that top-level key of the run's metadata. |
| `filter` | `string` | · | Only the runs this matches as well: a filter as a JSON document, in the form `POST /v1/api/traces/query` takes, such as `{"field": "total_tokens", "op": "gt", "value": 10000}`. |
| `from` | `timestamp` | · | Only runs that started at or after this. |
| `to` | `timestamp` | · | Only runs that started before this. |
| `min_runs` | `u32` | · | Only threads with at least this many runs. |
| `preview` | `bool` | `false` | Fill the start of each thread's newest input. Recorded in the audit log. |
| `sort` | `string` | `last_active` | `last_active`, `started`, `runs`, `errors`, `cost` or `tokens`. |
| `order` | `string` | `desc` | `asc` or `desc`. |
| `limit` | `u32` | `50` | Page size, 1 to 200. |
| `cursor` | `string` | · | Opaque cursor. |

**Response:** `ThreadListResponse`

**Authentication:** an API key with `read` scope.

---

## Get one trace with every span

<div class="endpoint"><span class="method method--get">GET</span><code>/v1/api/traces/{trace_id}</code></div>

Returns the trace projection and the full span tree in one response, ordered so a client can render the waterfall without a second request or a client-side sort.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `trace_id` | `string` | The trace to fetch. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `include` | `string` | · | Comma-separated extras: `logs`, `scores`, `feedback`, `metrics`. Fetching a run and everything attached to it is one request. |

**Response:** `TraceDetail`

**Authentication:** an API key with `read` scope.

---

## Read a run as a trajectory

<div class="endpoint"><span class="method method--get">GET</span><code>/v1/api/traces/{trace_id}/trajectory</code></div>

The run as the ordered actions its agent took: tool calls, model generations and handoffs, with the tool sequence, the step count and whether it reached an answer. Score one with the `trajectory` scorer.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `trace_id` | `string` | The run. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | **required** | Which project to read. Without it, the key's own project or the daemon's default one. |

**Response:** `Trajectory`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No run with that id in the project. |

**Authentication:** an API key with `read` scope.

---

## Delete a trace and everything attached to it

<div class="endpoint"><span class="method method--delete">DELETE</span><code>/v1/api/traces/{trace_id}</code></div>

Removes the trace, its spans, logs, metrics, scores and feedback. Used to satisfy an erasure request. The deletion is recorded in the audit log.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `trace_id` | `string` | The trace to delete. |

**Response:** `DeleteResult`

**Authentication:** an API key with `admin` scope.

---

## List the projects that have data

<div class="endpoint"><span class="method method--get">GET</span><code>/v1/api/projects</code></div>

Every project mcpd has stored a signal for. Projects are not created up front: a project exists as soon as something arrives carrying its name, which is why this reads the data rather than a registry.

**Response:** `String`

**Authentication:** an API key with `read` scope.

---
