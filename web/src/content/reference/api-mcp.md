---
title: "MCP"
description: "The mcp endpoints of the mcpd HTTP API."
order: 24
generated: true
---

<!-- GENERATED FILE. DO NOT EDIT.  Produced from spec/mcpd.spec.json by tools/codegen. Edit the spec and run `make gen`. `make check` fails if this file drifts. -->


## The project MCP server

<div class="endpoint"><span class="method method--post">POST</span><code>/mcp</code></div>

A Model Context Protocol server over streamable HTTP, for an agent that reads what its project recorded. Connect to this URL with a read key as `Authorization: Bearer <key>`. Each POST carries one JSON-RPC message or a batch of up to 20, and the answer is JSON; a notification answers 202 with no body, and GET answers 405 because no event stream is offered. The tools are `find_runs`, `get_run`, `run_stats`, `find_spans`, `find_scores`, `experiments`, `workflow_runs`, `step_cause`, `prompts` and `search_docs`, the same ones `mcpd mcp` serves over stdio. Every tool only reads. A tool reads through this API with the caller's key, so the key's project and scope apply, and what it reads is audited like any other read.

**Request body:** `Json`

**Response:** `Json`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `401` | · | No key, or one that may not read. |
| `403` | · | The request comes from a web page on an origin that `--cors-origin` does not allow. |

**Authentication:** an API key with `read` scope.

---
