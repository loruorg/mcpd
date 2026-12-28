---
title: "Monitors"
description: "The monitors endpoints of the mcpd HTTP API."
order: 18
generated: true
---

<!-- GENERATED FILE. DO NOT EDIT.  Produced from spec/mcpd.spec.json by tools/codegen. Edit the spec and run `make gen`. `make check` fails if this file drifts. -->


## List monitors

<div class="endpoint"><span class="method method--get">GET</span><code>/v1/api/monitors</code></div>

Every monitor the key reaches, from the product and from the daemon's configuration file, with the condition it is latched in and its most recent reading. The list is filtered by the key's project grant.

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Only the monitors of this project. |

**Response:** `MonitorState`

**Authentication:** an API key with `read` scope.

---

## Acknowledge a monitor

<div class="endpoint"><span class="method method--post">POST</span><code>/v1/api/monitors/{id}/ack</code></div>

Acknowledges a tripped monitor. Acknowledging silences the transition without pretending the condition cleared: the monitor stays `acknowledged` while it still breaches, and returns to `nominal` on its own when the number recovers. Acknowledging a monitor that is not tripped changes nothing. The body is empty. A key that does not reach the project the monitor watches is refused with `403`, naming the monitor rather than the project that owns it.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `id` | `string` | The monitor's identifier. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `group` | `string` | · | For a grouped monitor, the value to acknowledge. Every tripped value when left out. |
| `project` | `string` | · | The project the monitor watches. Needed only when the key reaches two projects that both have a monitor with this id. |

**Response:** `MonitorState`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No monitor with that id. |

**Authentication:** an API key with `write` scope.

---

## Create a monitor

<div class="endpoint"><span class="method method--post">POST</span><code>/v1/api/monitors</code></div>

Stores a monitor. The daemon evaluates it from its next pass, within a minute by default. A project may have 100.

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |

**Request body:** `PutMonitorRequest`

**Response:** `MonitorState`

**Authentication:** an API key with `write` scope.

---

## Change a monitor

<div class="endpoint"><span class="method method--put">PUT</span><code>/v1/api/monitors/{id}</code></div>

Replaces a stored monitor. A change to what it measures starts it again from no reading, so an alert latched under the old condition is dropped. Refused for one defined in the configuration file.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `id` | `string` | The monitor's identifier. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |

**Request body:** `PutMonitorRequest`

**Response:** `MonitorState`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No monitor with that id in the project. |
| `409` | · | The monitor was changed since the version in the request, or is defined in the configuration file. |

**Authentication:** an API key with `write` scope.

---

## Delete a monitor

<div class="endpoint"><span class="method method--delete">DELETE</span><code>/v1/api/monitors/{id}</code></div>

Deletes a stored monitor and the condition it was latched in. Refused for one defined in the configuration file.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `id` | `string` | The monitor's identifier. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |

**Response:** `DeleteResult`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No monitor with that id in the project. |
| `409` | · | The monitor was changed since the version in the request, or is defined in the configuration file. |

**Authentication:** an API key with `write` scope.

---

## Try a monitor on stored data

<div class="endpoint"><span class="method method--post">POST</span><code>/v1/api/monitors/backtest</code></div>

Evaluates a monitor at up to 288 moments of the range, with the same code the daemon runs, and says when it would have alerted. Nothing is saved and nothing is sent.

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |

**Request body:** `BacktestRequest`

**Response:** `Backtest`

**Authentication:** an API key with `read` scope.

---

## List objectives

<div class="endpoint"><span class="method method--get">GET</span><code>/v1/api/slos</code></div>

Every configured service level objective the key reaches, filtered by the key's project grant the way the monitor list is. Objectives are configured in the daemon's configuration file, so there is nothing to create here.

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Only the objectives of this project. |

**Response:** `SloState`

**Authentication:** an API key with `read` scope.

---

## Acknowledge an objective

<div class="endpoint"><span class="method method--post">POST</span><code>/v1/api/slos/{id}/ack</code></div>

Acknowledges a tripped objective, under the same latching rule as a monitor: it stays `acknowledged` while the burn rate still breaches, and returns to `nominal` when it recovers. The body is empty. The project grant is checked the way it is on a monitor acknowledgement.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `id` | `string` | The objective's identifier. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | The project the objective covers. Needed only when the key reaches two projects that both have an objective with this id. |

**Response:** `SloState`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No objective with that id. |

**Authentication:** an API key with `write` scope.

---

## Create an objective

<div class="endpoint"><span class="method method--post">POST</span><code>/v1/api/slos</code></div>

Stores an objective. The daemon evaluates it from its next pass. A project may have 50.

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |

**Request body:** `PutSloRequest`

**Response:** `SloState`

**Authentication:** an API key with `write` scope.

---

## Change an objective

<div class="endpoint"><span class="method method--put">PUT</span><code>/v1/api/slos/{id}</code></div>

Replaces a stored objective. Refused for one defined in the configuration file.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `id` | `string` | The objective's identifier. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |

**Request body:** `PutSloRequest`

**Response:** `SloState`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No objective with that id in the project. |
| `409` | · | The objective was changed since the version in the request, or is defined in the configuration file. |

**Authentication:** an API key with `write` scope.

---

## Delete an objective

<div class="endpoint"><span class="method method--delete">DELETE</span><code>/v1/api/slos/{id}</code></div>

Deletes a stored objective and the condition it was latched in. Refused for one defined in the configuration file.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `id` | `string` | The objective's identifier. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |

**Response:** `DeleteResult`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No objective with that id in the project. |
| `409` | · | The objective was changed since the version in the request, or is defined in the configuration file. |

**Authentication:** an API key with `write` scope.

---

## List destinations

<div class="endpoint"><span class="method method--get">GET</span><code>/v1/api/destinations</code></div>

Where the project sends alerts. No secret is returned: a webhook shows its host, and whether it is signed.

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |

**Response:** `Destination`

**Authentication:** an API key with `read` scope.

---

## Create a destination

<div class="endpoint"><span class="method method--post">POST</span><code>/v1/api/destinations</code></div>

Stores a destination. Its secrets are encrypted with the daemon's `--secret-key`, and a daemon without one refuses them. Takes an admin key, because alerts leave the daemon for it. A project may have 50.

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |

**Request body:** `PutDestinationRequest`

**Response:** `Destination`

**Authentication:** an API key with `admin` scope.

---

## Change a destination

<div class="endpoint"><span class="method method--put">PUT</span><code>/v1/api/destinations/{id}</code></div>

Changes a destination. A secret left out keeps the stored one.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `id` | `string` | The destination's identifier. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |

**Request body:** `PutDestinationRequest`

**Response:** `Destination`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No destination with that id in the project. |
| `409` | · | The destination was changed since the version in the request, or is defined in the configuration file. |

**Authentication:** an API key with `admin` scope.

---

## Delete a destination

<div class="endpoint"><span class="method method--delete">DELETE</span><code>/v1/api/destinations/{id}</code></div>

Deletes a destination. What is still waiting to be sent to it is given up. Refused with 409 while a monitor or an objective names it.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `id` | `string` | The destination's identifier. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |

**Response:** `DeleteResult`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No destination with that id in the project. |
| `409` | · | A monitor or an objective still names it. |

**Authentication:** an API key with `admin` scope.

---

## Send a test

<div class="endpoint"><span class="method method--post">POST</span><code>/v1/api/destinations/{id}/test</code></div>

Sends a test notification now and returns what the receiver answered. An email destination has one delivery for each recipient. The body is empty.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `id` | `string` | The destination's identifier. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |

**Response:** `Delivery`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No destination with that id in the project. |

**Authentication:** an API key with `admin` scope.

---

## List notifications

<div class="endpoint"><span class="method method--get">GET</span><code>/v1/api/deliveries</code></div>

What the project sent, newest first: alerts, tests and run events, with the state of each and the reason the last attempt failed. A failed attempt is made again over about 21 hours before the notification is given up.

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `state` | `DeliveryState` | · | Only the ones in this state. |
| `destination_id` | `string` | · | Only the ones to this destination. |
| `limit` | `u32` | `100` | How many, 1 to 500. |
| `project` | `string` | · | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |

**Response:** `Delivery`

**Authentication:** an API key with `read` scope.

---

## Send a notification again

<div class="endpoint"><span class="method method--post">POST</span><code>/v1/api/deliveries/{id}/retry</code></div>

Puts a notification that was given up back in the queue, with all its attempts. The body is empty.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `id` | `string` | The notification's id. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |

**Response:** `Delivery`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No notification with that id in the project. |
| `409` | · | It is not dead: it was delivered, or it is still pending. |

**Authentication:** an API key with `write` scope.

---
