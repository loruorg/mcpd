How to record, read and check the runs of an AI agent from a shell. No command here asks a question.

## Key facts

- What it is: An open-source daemon for AI agents. It records every model call, tool call and retrieval, scores the runs, and runs durable workflows.
- Price: Free to host yourself, with every feature. Hosted at mcpd.sh: free up to 100,000 events a month, with no card, then Pro at $49 a month.
- Start: Sign up at https://mcpd.sh/app, or run `docker run --rm -p 4317:4317 ghcr.io/loruorg/mcpd demo` and open http://localhost:4317.
- Main difference: One Rust binary with its storage built in. It receives OpenTelemetry from any framework and language, and no model call passes through it.

## Choose a daemon

| Task | Daemon | Address | Keys |
| --- | --- | --- | --- |
| Try mcpd, develop, test | Your own, on this machine | `http://localhost:4317` | None |
| Record an app that runs somewhere else | The hosted one | `https://api.mcpd.sh` | `mcpd signup` makes them |
| Host it for a team | Your own, on a server | [Docker and Kubernetes](https://mcpd.sh/deploy) | You make them |

Two things need a person: to take over a hosted account with its claim link, and to pay for a plan.

## Install

```sh
curl -fsSL https://mcpd.sh/install.sh | sh
```

The script installs the `mcpd` binary on Linux and macOS. It goes to `/usr/local/bin`, or to `~/.local/bin` when that needs root: add that folder to `PATH` if the script says so. `MCPD_INSTALL_DIR` picks another one. Homebrew has it too: `brew tap loruorg/tap && brew trust loruorg/tap && brew install loruorg/tap/mcpd`. With Docker and no binary, define the command and use it in the same way:

```sh
mcpd() {
  docker run --rm -i --network host --user "$(id -u):$(id -g)" -v "$PWD:/here" -w /here \
    -e MCPD_ENDPOINT -e MCPD_PROJECT -e MCPD_API_KEY -e MCPD_READ_KEY ghcr.io/loruorg/mcpd "$@"
}
```

## Start your own daemon

`mcpd demo` starts with sample runs in it, and `mcpd` starts empty. With `--data :memory:` nothing stays on the disk. A daemon with no keys answers everybody who can reach it, so `--listen` keeps this one on the machine. It also changes the port.

```sh
mcpd --listen 127.0.0.1:4317 --data :memory: > mcpd.log 2>&1 &
curl -sf --retry 40 --retry-delay 1 --retry-all-errors \
  http://localhost:4317/readyz
```

The SDKs and every client command read these variables:

```sh
export MCPD_ENDPOINT=http://localhost:4317
export MCPD_PROJECT=default
```

## Or make a hosted account

```sh
mcpd signup --env-file mcpd.env
set -a; . ./mcpd.env; set +a
```

`signup` needs no email address and no card. It writes the address, the project and the keys to `mcpd.env`, and prints no key. Keep that file out of git. The app that sends runs needs `MCPD_ENDPOINT`, `MCPD_PROJECT` and `MCPD_API_KEY`, which is the ingest key. The commands below read with `MCPD_READ_KEY` by themselves. For workflows, add `--scope execute --scope worker`.

It also prints a claim link. Give it to the person you work for: with it they set their address and password, and the account is theirs, with its data and its keys. The account has the limits of the Free plan. One that nobody claims is deleted with its data after 30 days. An address can make 5 accounts an hour.

A person who has an account makes keys on its account screen at https://mcpd.sh/app. Each key has one scope and one project.

## Check the setup

```sh
mcpd check
```

```text
ok    daemon 0.4.0 answers at http://localhost:4317
ok    runs can be sent
ok    the runs of project default can be read
todo  no run has arrived yet
      Start your app with these settings, then run `mcpd check` again.
```

It exits 1 while a line says `todo`, and the line below names the next step.

## Send a run

An app that already emits OpenTelemetry needs no code, only its exporter's address:

```sh
export OTEL_EXPORTER_OTLP_ENDPOINT="$MCPD_ENDPOINT"
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

With an ingest key, add `OTEL_EXPORTER_OTLP_HEADERS="Authorization=Bearer <key>"`.

Without OpenTelemetry, add an SDK: `npm install mcpd-sdk`, `pip install mcpd-sdk`, `cargo add mcpd-sdk` or `go get github.com/loruorg/mcpd/sdks/go`. The samples name the project `support` in code, and that wins over `MCPD_PROJECT`: leave it out to use yours. There are SDKs for [TypeScript](https://mcpd.sh/docs/sdks/typescript), [Python](https://mcpd.sh/docs/sdks/python), [Rust](https://mcpd.sh/docs/sdks/rust), [Go](https://mcpd.sh/docs/sdks/go), [Kotlin](https://mcpd.sh/docs/sdks/kotlin) and [Elixir](https://mcpd.sh/docs/sdks/elixir).

To send a run by hand, post its steps. This one has a model call and a tool call that failed:

```sh
TRACE=$(openssl rand -hex 16)
ROOT=$(openssl rand -hex 8)
NOW=$(date -u +%Y-%m-%dT%H:%M:%SZ)
SAME='"start_time": "'$NOW'", "end_time": "'$NOW'", "received_at": "'$NOW'", "is_event": false,
  "trace_id": "'$TRACE'", "correlation": {"project": "'$MCPD_PROJECT'"}'
curl -s "$MCPD_ENDPOINT/v1/ingest" \
  -H "authorization: Bearer ${MCPD_API_KEY:-}" \
  -H 'content-type: application/json' -d @- <<JSON
{"spans": [
  {$SAME, "span_id": "$ROOT", "is_root": true,
   "name": "support_agent", "kind": "agent_run", "status": "error",
   "input": "Where is order 4417?", "output": "I could not look it up."},
  {$SAME, "span_id": "$(openssl rand -hex 8)", "parent_span_id": "$ROOT", "is_root": false,
   "name": "plan", "kind": "model_generation", "status": "ok",
   "model": "claude-sonnet-4", "provider": "anthropic",
   "usage": {"input_tokens": 812, "output_tokens": 37},
   "input": "Where is order 4417?", "output": "Look the order up."},
  {$SAME, "span_id": "$(openssl rand -hex 8)", "parent_span_id": "$ROOT", "is_root": false,
   "name": "lookup_order", "kind": "tool_call", "status": "error",
   "input": {"order": 4417}, "error": {"message": "the orders API did not answer"}}
]}
JSON
```

```json
{"accepted":3,"rejected":0,"duplicate":0}
```

## Read runs

`mcpd api` calls any endpoint by its id, with the arguments as one JSON object. The answer is JSON on standard output. A refusal is on standard error, and the command exits 1.

```sh
mcpd api list_traces '{"name": "support_agent", "limit": 1}'
mcpd api get_trace "{\"trace_id\": \"$TRACE\"}"
mcpd api list_traces '{"status": "error", "from": "-1h"}'
```

`mcpd api --list` names every endpoint, and `mcpd api --list list_traces` gives the arguments of one.

To tell the next agent in this project about mcpd, `mcpd init` adds a short skill to `.claude/skills` and `.agents/skills`.

## Connect the MCP server

Its tools find a run, read its steps and prompts, and search the docs. They only read. On this machine the client starts the binary:

```sh
claude mcp add mcpd -e MCPD_ENDPOINT="$MCPD_ENDPOINT" -- mcpd mcp
codex mcp add mcpd --env MCPD_ENDPOINT="$MCPD_ENDPOINT" -- mcpd mcp
```

Each daemon also serves the tools at `/mcp`, so nothing has to be installed. The tools are listed in [Integrating](https://mcpd.sh/docs/integrating).

```sh
claude mcp add --transport http mcpd https://api.mcpd.sh/mcp \
  --header "Authorization: Bearer $MCPD_READ_KEY"
```

The servers speak the protocol of 2026-07-28, which has no handshake, and the versions from 2025-11-25 back to 2024-11-05, which open with `initialize`. To ask by hand:

```sh
curl -s "$MCPD_ENDPOINT/mcp" -H "authorization: Bearer ${MCPD_READ_KEY:-}" \
  -H 'content-type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"find_runs","arguments":{"status":"error"}}}'
```

## Check a daemon you host

`mcpd doctor` lists what is wrong with its configuration, and names the flag that fixes each fault. It exits 2 when there is one. Give it the same flags as the daemon. It opens the store itself, so it cannot look into a daemon that runs with `--data :memory:`. `mcpd config` prints what the flags mean.

## Other commands

| Command | What it does |
| --- | --- |
| `mcpd eval` | Compares two experiments and exits 1 on a regression, for a CI job |
| `mcpd import` | Copies the history from Langfuse or LangSmith |
| `mcpd prices` | Shows what a model is priced at |
| `mcpd relay` | Collects runs at the edge, spools them, and sends them on |

Each has `--help`.

## What goes wrong

- `401`: the daemon has keys and the request has none, or the key was revoked.
- `403`: the key has another scope or another project. An ingest key cannot read.
- `429`: too many sign-ups or requests. `Retry-After` gives the seconds to wait.
- `402`: the hosted plan has no events left in this month.
- A run is stored and not in the list: the list shows one project. Compare `MCPD_PROJECT` with the project of the run.
- An HTTP exporter sends to port 4318 when its address names no port. mcpd takes HTTP and gRPC on 4317.
- Nothing arrives from a short script: call the SDK's shutdown or flush before the process ends.

Each error is JSON with a stable `error` code and a `message` that says what to change.

## More

- Durable workflows: https://mcpd.sh/docs/workflows
- Scores, judges and CI gates: https://mcpd.sh/docs/testing
- Prices and limits: https://mcpd.sh/pricing
- Every page as Markdown: https://mcpd.sh/llms.txt
