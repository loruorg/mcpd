---
title: "Analytics"
description: "The analytics endpoints of the mcpd HTTP API."
order: 9
generated: true
---

<!-- GENERATED FILE. DO NOT EDIT.  Produced from spec/mcpd.spec.json by tools/codegen. Edit the spec and run `make gen`. `make check` fails if this file drifts. -->


## Headline numbers for a time window

<div class="endpoint"><span class="method method--get">GET</span><code>/v1/api/analytics/summary</code></div>

Run count, error rate, latency quantiles, token totals and cost for a window, optionally split by a dimension. One request backs the overview screen.

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | **required** | Which project to read. Several with commas between them, or `*` for every project the key reaches, up to 100. Without it, the key's own project or the daemon's default one. |
| `from` | `timestamp` | · | Start of the window. Defaults to 24 hours before `to`. |
| `to` | `timestamp` | · | End of the window. Defaults to now. |
| `group_by` | `string` | · | Split by `model`, `provider`, `entity_name`, `tool_version`, `mcp_server` or `finish_reason`, counted in steps, or `name`, `status`, `outcome`, `tag`, `environment`, `service_name`, `service_version`, `release`, `session_id`, `thread_id`, `user_id`, `resource_id`, `run_id`, `experiment_id` or `metadata.<key>`, counted in runs. A run with two tags is in both groups. |

**Response:** `AnalyticsSummary`

**Authentication:** an API key with `read` scope.

---

## Cost broken down

<div class="endpoint"><span class="method method--get">GET</span><code>/v1/api/analytics/cost</code></div>

Spend over a window, split by model, provider, entity, environment, status, session, user, service or run name, with token detail behind each figure. Answers 'where is the money going' without exporting to a spreadsheet.

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | **required** | Which project to read. Several with commas between them, or `*` for every project the key reaches, up to 100. Without it, the key's own project or the daemon's default one. |
| `from` | `timestamp` | · | Start of the window. Defaults to seven days before `to`. |
| `to` | `timestamp` | · | End of the window. Defaults to now. |
| `group_by` | `string` | `model` | Split the cost by `model`, `provider`, `entity_name`, `tool_version`, `mcp_server` or `finish_reason`, counted in steps, or `name`, `status`, `outcome`, `tag`, `environment`, `service_name`, `service_version`, `release`, `session_id`, `thread_id`, `user_id`, `resource_id`, `run_id`, `experiment_id` or `metadata.<key>`, counted in runs. A run with two tags is in both groups. |
| `bucket` | `string` | · | Time bucket for a series, such as `1h` or `1d`. Omit for totals only. |

**Response:** `CostBreakdown`

**Authentication:** an API key with `read` scope.

---

## Aggregate any signal

<div class="endpoint"><span class="method method--post">POST</span><code>/v1/api/analytics/query</code></div>

Totals, breakdowns and series over runs, steps, scores, feedback or metric points, from one query: how a scorer trends, how many users a release reached, which tool version fails most. Groups can be compared with the window before. A query that would run for more than 20 seconds is stopped and answered with a 400. A query that groups by metadata, attributes or what people wrote as feedback returns recorded content, so it is written to the audit log.

**Request body:** `AnalyticsQuery`

**Response:** `AnalyticsResult`

**Authentication:** an API key with `read` scope.

---
