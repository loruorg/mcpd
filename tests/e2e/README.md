# End-to-end suites

Six programs, each one against a daemon it starts itself, on a port the
operating system says is free.

| Suite | What it holds | What runs it |
| --- | --- | --- |
| `run.mjs` | Seven languages produce the same trace | `make conformance`, and the `conformance` job in CI |
| `runs.mjs` | Six SDK workers serve the same durable run | `make conformance`, and the `conformance` job in CI |
| `mutations.mjs` | Those checks fail when the thing they guard is broken | `make e2e`, and the `e2e` job in CI |
| `errors.mjs` | Every SDK survives a broken daemon, and the daemon survives a broken client | `make e2e`, and the `e2e` job in CI |
| `mcp.mjs` | `mcpd mcp` answers over stdio and obeys the key scopes | `make e2e`, and the `e2e` job in CI |
| `judge.mjs` | A real model separates a good run from a bad one | `make judge-e2e`, by hand, because it costs money |

None of them is in `make check`, because the cross-language ones need every SDK
toolchain.

`languages.mjs` holds the probe table the suites share: how to run each
language, and how to know whether it can run at all.

Every suite reports a language it could not run.
`MCPD_REQUIRE_ALL_LANGUAGES=1` turns a skip into a failure.
`MCPD_E2E_LANGUAGES=typescript,python` narrows a run while working on a suite;
the languages it leaves out are reported as skips.

The suites run the daemon `cargo build -p mcpd` wrote, under `CARGO_TARGET_DIR`
when it is set and `target/` when not. `MCPD_BIN` names another binary.

## Cross-language conformance

Every SDK is unit-tested on its own. `run.mjs` is the only test that all seven
languages produce the same trace for the same agent. Each probe emits one
canonical run through its own SDK (the seventh, `curl`, over raw HTTP) against
one live daemon, and the harness reads all seven back through the HTTP API and
asserts they are structurally identical:

- the span tree, the kinds and how status propagates,
- all five signals: spans, logs, metrics, scores and feedback,
- correlation: session, thread, user, request and release, on every step, plus
  the three fields that come from the environment variables the contract fixes,
- the error: the same status, the same message, in the same place,
- token counts, and the cost mcpd computed from them,
- score and feedback filtering, which is how either is found again,
- idempotency: the batch each SDK actually sent, replayed byte for byte.

A recording proxy sits between the probes and the daemon, so the harness can see
whether a batch carried an `ingest_key` and can replay that exact batch.

The run ends by erasing the one person every language said the run was for. One
`DELETE /v1/api/subjects/{user_id}` reaches all seven runs only if every SDK
produced the same digest from the same identifier.

    node tests/e2e/run.mjs

Set `MCPD_E2E_DEBUG=1` to see every request the probes made.

### When a language disagrees

A known difference goes in `KNOWN_GAPS` in `run.mjs`, naming the file and
function that causes it. The suite prints it on every run under "known
difference(s) between languages" and does not fail on it, so one open gap cannot
hide the next one. A difference that is not in that list fails the run. The list
is empty today.

`SHAPE_GAPS` is the same set of differences named by the field they show up in.
A language listed there is left out of the cross-language comparison for that
ONE field and compared on every other, and the field is still compared between
every language not listed. The reference a field is compared against is the
first language that ran which is not listed for it, so the order languages run
in decides nothing.

An entry in either list for a behaviour somebody has since fixed fails the run,
and the failure names the line to delete. Delete it: a stale entry would hide
the next regression. The audit says nothing about a language that did not run,
so narrowing a run with `MCPD_E2E_LANGUAGES` cannot turn a gap into a failure.

### The canonical run

`probes/canonical.json` is the run itself, written once and read by the harness.
Each probe writes the same run in its own language, and reads like the code a
user would write. A probe prints its trace id on its last line and nothing else.

## Runs conformance

`runs.mjs` checks that all six SDKs serve the same durable run the same way.
Their unit tests use a fake daemon.

Each probe under `probes/runs/` builds the canonical workflow through its own
builder, registers it, starts a run, publishes the approval event before the
wait exists, so the event is parked and taken when the wait opens, and serves
the run to its end with its own worker: `started`, a span nested under the
daemon's step span, usage the daemon prices, a retryable failure the daemon
retries, an `at_most_once` step, and the run's output template. The harness
reads the definition, the run, its journal and its trace back and asserts:

- the stored definition body is exactly `probes/runs/canonical.json`'s,
- the run succeeded with the pinned output and state, on version 1,
- every attempt has the pinned status, input, output, error class and usage,
  and names the probe as its lease owner,
- the journal starts with `run_started`, ends with `run_ended`, records the
  retryable failure, and has no gaps in its sequence numbers,
- the body's span sits under the draft step's span in the run's trace and
  carries the run's session and user,
- the first publish was `parked` and the second a `duplicate`,
- and every one of those shapes is identical across the languages that ran,
  down to the correlation each body's span carries.

    node tests/e2e/runs.mjs

There is no curl probe: the worker protocol is a loop with state, and a shell
that drove it would be a seventh SDK.

## The error paths

`errors.mjs` runs every SDK against a daemon that does not work. B1 says
instrumentation never throws, B2 that it never blocks the agent, and B5 that
`shutdown()` returns. The suite stands up eight ways a deployment breaks and runs
the same canonical probes against them: nothing listening, an endpoint that does
not resolve, a 500 on every batch, a connection dropped mid-response, a 200 whose
body is not JSON, a 413, a keyed daemon that refuses the batch, and a daemon that
accepts the batch and never answers.

The unresolvable endpoint is a different failure from a refused connection. It
happens inside the client's own name lookup, which in several HTTP libraries is
the one call that throws synchronously, straight into the agent's call stack.

The probe has to exit zero, print its trace id, and take no longer than it took
against a healthy daemon, which is measured in the same run on the same machine.

`curl` is the control. `probes/probe.sh` is raw HTTP with no SDK, so it must fail
every scenario an SDK is expected to survive; a scenario it passes was never
hostile. The one scenario it survives is named in the code, with the reason.

The second half sends the daemon an oversized body, malformed JSON, an
unstorable item, no key and the wrong key. Each time it checks the status, that
the daemon is still serving afterwards, and that it still accepts a good batch.

    node tests/e2e/errors.mjs

## The MCP server

`mcpd mcp` lets an agent read its own traces. The suite speaks JSON-RPC over
stdin and stdout to a real child process, which reads a real daemon.

    node tests/e2e/mcp.mjs

It holds three properties:

- stdout carries JSON-RPC and nothing else, since one stray log line drops the
  session in an MCP client,
- a run comes back as a readable waterfall with the prompts rendered as prose,
- it obeys the key scopes: the daemon is started with two projects and two keys,
  and the crossing is attempted.

## The judge

The unit tests in `judge.rs` cover parsing and call no model.

    node tests/e2e/judge.mjs

It grades a run that answers its question and a run that does not, and asserts
the **gap** between them, because the same model behind the same gateway returns
0.9 one week and 0.95 the next. It also counts the calls that reach the model,
because the response body does not show a decline that still spent money.

With no credentials it reports a skip and exits zero, unless
`MCPD_REQUIRE_LLM=1`, which turns the skip into a failure.

## Proving a check can fail

Break the thing a check guards, once, and watch it fail before you trust it.
`mutations.mjs` does this for the conformance checks:

    node tests/e2e/mutations.mjs

Each case names a fault and the checks it must break. `run.mjs` injects the
fault into every batch on its way to the daemon, through the proxy it already
runs, so one corruption reaches every language at once. A check that stays green
under its fault fails the suite. It takes about ten seconds and drives two
languages, because the fault is applied to the wire and one language proves the
check as well as seven do. `MCPD_E2E_MUTATIONS=flat-trace` runs the named faults
only.

    MCPD_E2E_FAULT=flat-trace node tests/e2e/run.mjs

runs a single fault by hand. `MCPD_E2E_FAULT_LANG=curl` corrupts one language
and leaves the rest alone, which is the only way to test the cross-language
comparison itself: six agree and the seventh does not. A run with a fault set can
never pass. If no check failed, the run fails for that reason.

The two timing bounds have no fault, because the environment is the input:

    MCPD_E2E_SLACK_MS=0 node tests/e2e/errors.mjs        # the B2 timing checks
    MCPD_E2E_BLACK_HOLE_MS=1 node tests/e2e/errors.mjs   # the B5 ceiling

For a check about what one SDK sent, edit its probe under `probes/` and run the
conformance suite: changing `gpt-4o` in `probe.py` fails that language's model
and cost checks and prints the disagreement with both values. For a check about
what the daemon did, change the daemon and rebuild with `cargo build -p mcpd`.

### Before you add a check

- Ask what state makes it fail while the one beside it passes. If there is none,
  the two are one check.
- An assertion over every item of a list passes when the list is empty. mcpd
  derives `is_root` from the absence of a parent, so a flattened trace has only
  roots; the span tree check counts the roots for this reason.
- Assert a field against the canonical run as well as between languages. Seven
  SDKs that all drop a field agree with each other.
- Take a port from the operating system, and refuse to run if something else is
  answering on it.
