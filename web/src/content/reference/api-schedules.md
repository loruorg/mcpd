---
title: "Schedules"
description: "The schedules endpoints of the mcpd HTTP API."
order: 17
generated: true
---

<!-- GENERATED FILE. DO NOT EDIT.  Produced from spec/mcpd.spec.json by tools/codegen. Edit the spec and run `make gen`. `make check` fails if this file drifts. -->


## Store a schedule

<div class="endpoint"><span class="method method--put">PUT</span><code>/v1/api/schedules/{schedule_id}</code></div>

Creates a schedule or replaces it whole, so a deploy can store the same document every time. Replacing keeps a paused schedule paused. Timing that did not change keeps the fire it was waiting for, so a deploy after an outage does not step over a missed fire and does not run a one-time schedule twice.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `schedule_id` | `string` | The schedule. 1 to 128 letters, digits, `_`, `-` and `.`, starting with a letter or a digit. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |

**Request body:** `ScheduleDocument`

**Response:** `Schedule`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `400` | · | The timing cannot be read or never fires, or the input does not satisfy the definition's `input_schema`. The message names the field. |
| `404` | · | No definition with that id, or none at the named version. |

**Authentication:** an API key with `execute` scope.

---

## List schedules

<div class="endpoint"><span class="method method--get">GET</span><code>/v1/api/schedules</code></div>

The schedules of the project, by id, each with its next five fire times and the latest row of its history.

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |
| `definition_id` | `string` | · | Only schedules of this definition. |
| `limit` | `u32` | `50` | Page size, 1 to 500. |
| `cursor` | `string` | · | Opaque cursor from a previous page. |

**Response:** `ScheduleListResponse`

**Authentication:** an API key with `read` scope.

---

## Get one schedule

<div class="endpoint"><span class="method method--get">GET</span><code>/v1/api/schedules/{schedule_id}</code></div>

One schedule and where it is.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `schedule_id` | `string` | The schedule. 1 to 128 letters, digits, `_`, `-` and `.`, starting with a letter or a digit. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |

**Response:** `Schedule`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No schedule with that id in the project. |

**Authentication:** an API key with `read` scope.

---

## Delete a schedule

<div class="endpoint"><span class="method method--delete">DELETE</span><code>/v1/api/schedules/{schedule_id}</code></div>

Deletes a schedule and its history. The runs it started stay.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `schedule_id` | `string` | The schedule. 1 to 128 letters, digits, `_`, `-` and `.`, starting with a letter or a digit. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |

**Response:** `DeleteResult`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No schedule with that id in the project. |

**Authentication:** an API key with `execute` scope.

---

## Pause a schedule

<div class="endpoint"><span class="method method--post">POST</span><code>/v1/api/schedules/{schedule_id}/pause</code></div>

Stops the fires until the schedule is resumed. Pausing a paused schedule changes nothing.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `schedule_id` | `string` | The schedule. 1 to 128 letters, digits, `_`, `-` and `.`, starting with a letter or a digit. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |

**Response:** `Schedule`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No schedule with that id in the project. |

**Authentication:** an API key with `execute` scope.

---

## Resume a schedule

<div class="endpoint"><span class="method method--post">POST</span><code>/v1/api/schedules/{schedule_id}/resume</code></div>

Starts the fires again, from the first one after this moment. Times that passed while the schedule was paused are not missed fires and start nothing.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `schedule_id` | `string` | The schedule. 1 to 128 letters, digits, `_`, `-` and `.`, starting with a letter or a digit. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |

**Response:** `Schedule`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `400` | · | Its `run_at` passed while it was paused. |
| `404` | · | No schedule with that id in the project. |

**Authentication:** an API key with `execute` scope.

---

## Run a schedule now

<div class="endpoint"><span class="method method--post">POST</span><code>/v1/api/schedules/{schedule_id}/run</code></div>

Starts one run at once with the schedule's definition, input and correlation, whatever `overlap` says and also while it is paused. Recorded in the history with the trigger `manual`. The next fire does not move.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `schedule_id` | `string` | The schedule. 1 to 128 letters, digits, `_`, `-` and `.`, starting with a letter or a digit. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |

**Request body:** `RunScheduleRequest`

**Response:** `Run`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No schedule with that id in the project. |

**Authentication:** an API key with `execute` scope.

---

## List a schedule's fires

<div class="endpoint"><span class="method method--get">GET</span><code>/v1/api/schedules/{schedule_id}/fires</code></div>

The history of a schedule, newest first: every fire that started a run, was skipped, was missed or failed.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `schedule_id` | `string` | The schedule. 1 to 128 letters, digits, `_`, `-` and `.`, starting with a letter or a digit. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |
| `limit` | `u32` | `50` | Page size, 1 to 500. |
| `cursor` | `string` | · | Opaque cursor from a previous page. |

**Response:** `ScheduleFireListResponse`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No schedule with that id in the project. |

**Authentication:** an API key with `read` scope.

---
