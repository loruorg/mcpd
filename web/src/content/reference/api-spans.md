---
title: "Spans"
description: "The spans endpoints of the mcpd HTTP API."
order: 5
generated: true
---

<!-- GENERATED FILE. DO NOT EDIT.  Produced from spec/mcpd.spec.json by tools/codegen. Edit the spec and run `make gen`. `make check` fails if this file drifts. -->


## Search spans across traces

<div class="endpoint"><span class="method method--get">GET</span><code>/v1/api/spans</code></div>

Search individual steps rather than whole runs. This is how you answer 'which tool call is slow' or 'show me every call to this model that errored', across every trace at once.

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | **required** | Which project to read. Several with commas between them, or `*` for every project the key reaches, up to 100. Without it, the key's own project or the daemon's default one. |
| `q` | `string` | · | Full-text search across name, input and output. |
| `kind` | `SpanKind` | · | Only this kind of step. |
| `status` | `SpanStatus` | · | Only this outcome. |
| `outcome` | `SpanOutcome` | · | Only steps that ended this way. `blocked` finds the guardrails that tripped. |
| `finish_reason` | `string` | · | Only model calls that stopped for this reason, such as `length`. |
| `name` | `string` | · | Exact span name. |
| `model` | `string` | · | Only spans against this model. |
| `provider` | `string` | · | Only spans against this provider. |
| `entity_name` | `string` | · | Only steps of this agent, tool or workflow. |
| `tool_version` | `string` | · | Only calls to this version of a tool. |
| `mcp_server` | `string` | · | Only calls to this MCP server. |
| `tags` | `string` | · | Only spans carrying all of these tags, comma separated. Tags are usually set on the root. |
| `trace_id` | `string` | · | Restrict to one trace. |
| `environment` | `string` | · | Restrict to one environment. |
| `service_name` | `string` | · | Only spans from this service. |
| `service_version` | `string` | · | Only spans from this version of a service. |
| `session_id` | `string` | · | Restrict to one conversation. |
| `thread_id` | `string` | · | Restrict to one thread. |
| `user_id` | `string` | · | Restrict to one end user. |
| `resource_id` | `string` | · | Restrict to one resource. |
| `run_id` | `string` | · | Restrict to one workflow run. |
| `request_id` | `string` | · | Restrict to one request. |
| `experiment_id` | `string` | · | Restrict to one experiment. |
| `release` | `string` | · | Restrict to one release. |
| `metadata` | `string` | · | Written `metadata.<key>=<value>`, such as `metadata.tier=gold`, once for each key. Matches the value under that top-level key of the step's metadata, as text, so `3` matches the number 3. |
| `filter` | `string` | · | Only the steps this matches as well: a filter as a JSON document, in the form `POST /v1/api/spans/query` takes, such as `{"field": "duration_ms", "op": "gt", "value": 500}`. |
| `prompt` | `string` | · | Only spans that used this prompt, as linked by an SDK's prompt helper. |
| `prompt_version` | `u32` | · | With `prompt`: only spans that used this version of it. |
| `from` | `timestamp` | · | Start of the window. |
| `to` | `timestamp` | · | End of the window. |
| `min_duration_ms` | `u64` | · | Only spans at least this slow. |
| `max_duration_ms` | `u64` | · | Only spans at most this slow. |
| `min_time_to_first_token_ms` | `f64` | · | Only model calls whose first token took at least this long. A call that recorded no first token does not match. |
| `max_time_to_first_token_ms` | `f64` | · | Only model calls whose first token took at most this long. A call that recorded no first token does not match. |
| `sort` | `string` | `start_time` | `start_time`, `duration`, `cost` or `time_to_first_token`. |
| `order` | `string` | `desc` | `asc` or `desc`. |
| `limit` | `u32` | `50` | Page size, 1 to 500. |
| `cursor` | `string` | · | Opaque cursor. |

**Response:** `SpanListResponse`

**Authentication:** an API key with `read` scope.

---

## Search steps with a combined filter

<div class="endpoint"><span class="method method--post">POST</span><code>/v1/api/spans/query</code></div>

The step list, with and, or and not over every field of a step, over any metadata or attribute key, and over the run it belongs to. Recorded in the audit log as `list_spans`, because a step carries its input and output.

**Request body:** `SpanSearch`

**Response:** `SpanListResponse`

**Authentication:** an API key with `read` scope.

---
