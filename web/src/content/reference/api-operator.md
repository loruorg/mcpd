---
title: "Operator"
description: "The operator endpoints of the mcpd HTTP API."
order: 26
generated: true
---

<!-- GENERATED FILE. DO NOT EDIT.  Produced from spec/mcpd.spec.json by tools/codegen. Edit the spec and run `make gen`. `make check` fails if this file drifts. -->


## The admin MCP server

<div class="endpoint"><span class="method method--post">POST</span><code>/mcp/admin</code></div>

A Model Context Protocol server over streamable HTTP, for an agent that sets up products on this daemon. Each POST carries one JSON-RPC message or a batch, and the answer is JSON; a notification answers 202 with no body, and GET answers 405 because no event stream is offered. Its tools act as the account `--operator-account` names: overview, list_orgs, list_projects, get_project, create_project, update_project, delete_project, create_project_key, rotate_project_key, revoke_project_key, set_org_plan and list_audit. No tool returns a key's secret: a key tool answers with the key's id, its prefix and the pickup URL below. Every tool call is audited as `operator_<tool>` under the account's organisation. Answers 404 when the daemon has no operator token.

**Request body:** `Json`

**Response:** `Json`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `401` | · | No operator token, or the wrong one. |
| `404` | · | The daemon was started without `--operator-account` and `--operator-token-sha256`, or without accounts. |

**Authentication:** the operator token, whose SHA-256 is `--operator-token-sha256`. No other credential is accepted.

---

## Collect a minted key's secret

<div class="endpoint"><span class="method method--get">GET</span><code>/v1/admin/keys/{key_id}/secret</code></div>

The secret of a key the operator's MCP tools minted, as plain text with no newline, so a shell pipeline can move it to where it is used without it entering an agent's context. Each secret is held in memory only, answered once, and dropped after 30 minutes or a restart; after that, rotate the key. Audited as `operator_key_secret`.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `key_id` | `string` | The key's `id`, from the tool that minted it. |

**Response:** `String`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `401` | · | No operator token, or the wrong one. |
| `404` | · | No secret is waiting for that key: it was collected, it expired, the daemon restarted, or there is no operator token. |

**Authentication:** the operator token, whose SHA-256 is `--operator-token-sha256`. No other credential is accepted.

---
