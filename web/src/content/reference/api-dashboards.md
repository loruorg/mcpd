---
title: "Dashboards"
description: "The dashboards endpoints of the mcpd HTTP API."
order: 10
generated: true
---

<!-- GENERATED FILE. DO NOT EDIT.  Produced from spec/mcpd.spec.json by tools/codegen. Edit the spec and run `make gen`. `make check` fails if this file drifts. -->


## List dashboards

<div class="endpoint"><span class="method method--get">GET</span><code>/v1/api/dashboards</code></div>

The project's dashboards with their widgets, sorted by name.

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |

**Response:** `Dashboard`

**Authentication:** an API key with `read` scope.

---

## Read a dashboard

<div class="endpoint"><span class="method method--get">GET</span><code>/v1/api/dashboards/{id}</code></div>

One dashboard. It holds the questions; ask them with `POST /v1/api/analytics/query`.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `id` | `string` | The dashboard's identifier. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |

**Response:** `Dashboard`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No dashboard with that id in the project. |

**Authentication:** an API key with `read` scope.

---

## Create a dashboard

<div class="endpoint"><span class="method method--post">POST</span><code>/v1/api/dashboards</code></div>

Stores a dashboard. Every widget is checked as the query it will run, so one that can never answer is refused with its place in the request. A project may have 100.

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |

**Request body:** `PutDashboardRequest`

**Response:** `Dashboard`

**Authentication:** an API key with `write` scope.

---

## Change a dashboard

<div class="endpoint"><span class="method method--put">PUT</span><code>/v1/api/dashboards/{id}</code></div>

Replaces a dashboard, if it is still at the version the request names.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `id` | `string` | The dashboard's identifier. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |

**Request body:** `PutDashboardRequest`

**Response:** `Dashboard`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No dashboard with that id in the project. |
| `409` | · | The dashboard was changed since the version in the request. |

**Authentication:** an API key with `write` scope.

---

## Delete a dashboard

<div class="endpoint"><span class="method method--delete">DELETE</span><code>/v1/api/dashboards/{id}</code></div>

Deletes a dashboard. Nothing it showed is touched.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `id` | `string` | The dashboard's identifier. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |

**Response:** `DeleteResult`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No dashboard with that id in the project. |

**Authentication:** an API key with `write` scope.

---
