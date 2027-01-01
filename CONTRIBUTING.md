# Contributing to mcpd

Contributions are welcome under [Apache-2.0](LICENSE).

Read [`AGENTS.md`](AGENTS.md) first. It is the contract for this repository.
This file covers how to set the repository up, how to run the tests, and what a
reviewer will look for.

## Before you start

- Search the open issues and pull requests. Someone may be on it already.
- For anything larger than a fix, open an issue and say what you plan to do. A
  disagreement about design costs less before the code than after it.
- Keep a pull request to one subject.

## The one rule

> Nothing that describes the data model or the HTTP API is written by hand more
> than once.

`spec/mcpd.spec.json` is the single source of truth. The Rust model, every SDK's
model types, the OpenAPI document and the reference documentation are generated
from it by `tools/codegen/`.

Generated files carry a `GENERATED FILE` banner, and `make check` fails when one
differs from what the spec currently produces. Make the change in
`spec/mcpd.spec.json` or in the generator, then run `make gen`.

Every field you add to the spec needs a `doc` string written for a reader. The
validator rejects one without.

## What you need installed

`make check` needs only Rust and Node. `make test` and `make conformance` report
a toolchain you do not have as skipped.

| Toolchain | Version | Needed for |
| --- | --- | --- |
| Rust | 1.88 or newer, stable | The daemon, the store, the Rust SDK, `make check` |
| Node | 22.12 or newer | Code generation, the consistency checks, the site, the conformance harness |
| Python | 3.9 or newer | The Python SDK and its example |
| Go | 1.21 or newer | The Go SDK and its example |
| JDK | 17 | The Kotlin SDK |
| Elixir | 1.17 or newer, on OTP 27 or newer | The Elixir SDK, which calls OTP 27's `:json` module. CI runs Elixir 1.18 on OTP 27 |

## The loop

Run `make ui` once after you clone. The interface is compiled into the daemon
from `crates/mcpd-server/ui`, which is generated and not tracked, so the Rust
crates do not build until it exists, and `make check` does not build it for
you. Run it again when you change the interface.

```shell
make ui       # once after cloning: build the interface into the server crate
make gen      # regenerate everything derived from the spec
make check    # the gate, before you open a pull request
```

`make check` runs the drift check, the `THIRD_PARTY.md` check,
`cargo fmt --check`, Clippy with warnings denied, the Rust test suite, the
interface's tests, the cross-cutting consistency checks and the site build. The
consistency checks compare the documentation with the built daemon, and skip
that part when `cargo build -p mcpd` has not run. CI runs all of this, and also
the SDK, Postgres, ClickHouse, conformance and end-to-end suites, the container
image and the Helm chart.

Two more that help while you work:

```shell
make dev      # the daemon with demo data and the site, both watching
make fmt      # format the Rust code
```

Never weaken a check to make it pass. If a check is wrong, say so in the pull
request and fix the check on its own terms.

## Change, and what else must change

`AGENTS.md` has a list for each kind of change, with every file that has to move
with yours. This is where each one starts.

| You changed | Start at |
| --- | --- |
| The data model or the HTTP API | `spec/mcpd.spec.json`, then `make gen`, then every storage backend |
| How an SDK behaves | `sdks/SDK-CONTRACT.md` first, then all of the SDKs |
| A code sample in the documentation | `examples/<language>/` |
| The daemon's flags or configuration | `crates/mcpd/src/main.rs` and `web/src/pages/docs/configuration.astro` |
| A dependency, in `Cargo.toml` or `web/package.json` | `make third-party`, and commit the regenerated `THIRD_PARTY.md` |
| A storage backend | The `Store` trait, all three schema files, a CI job against a real server |
| A scorer, a watch or an SLO window | `crates/mcpd-core/src/scoring.rs` or `crates/mcpd-server/src/monitor.rs`, and the table on the matching documentation page |

Two steps get missed. A new field needs its storage columns and queries in every
backend, including the ones you did not test. A new handler needs its route in
`crates/mcpd-server/src/lib.rs`: tests still pass without it.

## The SDK contract

[`sdks/SDK-CONTRACT.md`](sdks/SDK-CONTRACT.md) is the surface every SDK
implements. The names follow each language's conventions. The behaviour does not
change between them, and behaviours **B1 to B10** are binding in all of them.

A pull request that breaks one of these three will not be merged:

- **B1, never throw from instrumentation.** A failed export, an unreachable
  server, a serialisation error: logged at most once per interval, then
  swallowed.
- **B2, non-blocking by default.** Recording a span appends to an in-memory
  queue and returns. The network happens on a background worker.
- **B3, bounded memory.** The queue has a maximum. When it is full the oldest
  spans are dropped and a counter increments.

Change the contract file first, then the code in all six SDKs: TypeScript,
Python, Rust, Go, Kotlin and Elixir.

## Running the tests

### The daemon and the SDKs

```shell
make check
make test     # Rust tests plus every SDK's tests, skipping absent toolchains
```

### Cross-language conformance

Each probe emits the same canonical run through its own SDK against one live
daemon, and the harness reads all of them back through the HTTP API and asserts
they are structurally identical. A seventh probe does the same over raw HTTP with
cURL.

```shell
make conformance
```

It builds the daemon, starts one on a port the operating system assigns, or on
`MCPD_E2E_PORT` when you set it, and runs whichever languages have a toolchain
present. It reports the ones it skipped. To make a skip a failure, which is
what CI does:

```shell
MCPD_REQUIRE_ALL_LANGUAGES=1 node tests/e2e/run.mjs
```

The same target runs `tests/e2e/runs.mjs` for durable runs: every SDK's worker
serves the canonical workflow in `tests/e2e/probes/runs/canonical.json` against
one daemon, and the definition, the run, its journal and its trace are compared
across the six languages and against what the canonical file pins.

CI installs every toolchain the probes need in one place,
`.github/actions/conformance-setup/action.yml`.
The Kotlin probe wants the compiler at `/tmp/kotlinc`, the compiled SDK at
`/tmp/ktbuild` and its jars at `/tmp/kdeps`, or the `MCPD_E2E_KOTLIN_*`
variables named in `tests/e2e/languages.mjs`; that action shows the exact
commands.

### The other end-to-end suites

```shell
make e2e
```

Three more suites, each against a daemon it starts itself: every SDK against a
daemon that is broken in eight ways, the MCP server over stdio, and a run that
corrupts batches on the wire to prove the conformance checks can go red. CI
runs them in the `e2e` job. `tests/e2e/README.md` describes each one.

### The judge, against a real model

The unit tests of `crates/mcpd-server/src/judge.rs` cover parsing and call no
model. `make judge-e2e` checks that a real model separates a run that answered
its question from one that did not. It is not part of `make check`, because every
run it grades is a paid request.

```shell
make judge-e2e
```

Credentials come from `LLM_API_ENDPOINT` and `LLM_API_TOKEN`, in the environment
or in `.env`, which is gitignored. With neither set the suite reports a skip and
exits zero. Set `MCPD_REQUIRE_LLM=1` in a pipeline to turn that skip into a failure.

Run it when you change the judge, the prompt it sends, or the criteria contract.

### One SDK at a time

The unit tests need nothing running. Set `MCPD_TEST_ENDPOINT` to a live daemon
and the same suites also run their integration tests against it. Without the
variable those are skipped. The Rust live tests are also marked `#[ignore]`: run
them with `cargo test -p mcpd-sdk --test live -- --include-ignored`.

```shell
cargo run -p mcpd -- demo --data /tmp/mcpd-test.db --listen 127.0.0.1:4317
export MCPD_TEST_ENDPOINT=http://127.0.0.1:4317
```

| SDK | Command |
| --- | --- |
| TypeScript | `cd sdks/typescript && npm install && npx tsrs --noEmit && npm test` |
| Python | `cd sdks/python && python3 -m unittest discover -q` |
| Rust | `cargo test -p mcpd-sdk` |
| Go | `cd sdks/go && go vet ./... && go test ./...` |
| Kotlin | `cd sdks/kotlin && gradle build` (no wrapper is tracked; CI installs Gradle 9.7.0) |
| Elixir | `cd sdks/elixir && mix test` |

### Postgres and ClickHouse

Both backends are tested against a real server, never a mock: the bugs so far
appeared only once the query reached the engine.

The suites are gated on an environment variable, so an ordinary `cargo test`
needs no services. Start a server, then point the suites at it.

```shell
docker run --rm -p 5432:5432 \
  -e POSTGRES_USER=mcpd -e POSTGRES_PASSWORD=mcpd -e POSTGRES_DB=mcpd \
  postgres:17-alpine

MCPD_TEST_POSTGRES_URL=postgres://mcpd:mcpd@localhost:5432/mcpd \
  cargo test -p mcpd-store --features postgres \
  --test postgres --test datasets --test conformance
```

```shell
docker run --rm -p 8123:8123 \
  -e CLICKHOUSE_SKIP_USER_SETUP=1 \
  clickhouse/clickhouse-server:24.8-alpine

MCPD_TEST_CLICKHOUSE_URL=http://localhost:8123 \
  cargo test -p mcpd-store --features clickhouse \
  --test clickhouse --test datasets --test conformance
```

The run store has its own suites, which read the same variable:
`cargo test -p mcpd-runs --features postgres`.

`datasets` and `conformance` always run against SQLite, and against each server
whose variable is set.

## Documentation and examples

The documentation contains no copies of code. A page names a file and a region,
and `web/src/lib/snippets.ts` reads the current contents at build time. To change
a code sample, change `examples/<language>/`.

- Regions use the language's own comment syntax: `#region init` to
  `#endregion init`.
- Every quickstart needs the regions `init`, `trace`, `score` and `query`.
  `AGENTS.md` lists the ones the other programs need.
- Keep a region between 8 and 46 lines, with lines under 100 characters.
  `make check` enforces the two upper limits.
- Deleting a region breaks the site build on purpose, so that no page renders
  an empty code block.

## The web surfaces

`web/` holds the site, the documentation and the operator interface. It follows
`DESIGN.md` and the direction contract in `web/src/layouts/Base.astro`. Use the
design tokens, never a raw hex value. Content is visible by default: nothing is
ever gated on an animation completing, because an animation that does not run
leaves an empty section.

A graphic must be computed from the thing it depicts. No test can catch a
hand-written timeline that has drifted from the behaviour it shows.

## House style

The voice rules apply to code comments, documentation and interface copy alike,
and `tools/check-consistency.mjs` enforces part of them:

- Plain and precise. Short sentences. Address the reader as "you".
- No em-dashes. Use a comma, a colon, or split the sentence.
- British spelling: behaviour, colour, recognise.
- Banned words, among others: simply, easily, powerful, seamless, blazing,
  effortless, leverage.
- Never invent a fact. No performance numbers, no customers, no benchmarks, no
  adoption figures. None exist. If something is not implemented, say so.

Comments explain why: what would go wrong otherwise, or why the obvious approach
was rejected.

Errors name the problem and the recovery. Write
`--sample must be between 0.0 and 1.0, got 4.2`, never `invalid input`.

## Branches

Pull requests target `main`, CI has to pass on it, and a release is a tag on it.
The workflows under `.github/workflows` also run on a branch called `master`, for
a clone or a mirror that still uses that name.

## Commits and pull requests

Commit messages follow `type: subject`, where the type is one of `feat`, `fix`,
`chore`, `docs`, `refactor`, `test`, `perf`, `build`, `ci`, `style` or `revert`.
The subject is lower case and says what changed. The body says why, for anything
that is not obvious from the diff. Pull requests are squash-merged, so the title
of the pull request follows the same form.

### Sign your commits off

Every commit needs a `Signed-off-by:` trailer with your name and email, which
`git commit -s` adds for you:

```
Signed-off-by: Your Name <you@example.com>
```

The trailer is your statement, per commit, that you wrote the change or have
the right to submit it under the project's licence: the
[Developer Certificate of Origin](https://developercertificate.org/). The `dco`
workflow checks it on every pull request, and a failure names the commit and the
two commands that fix it: `git commit --amend -s` for one commit,
`git rebase --signoff <base>` for a branch. The trailer has to name the commit's
author or committer; a sign-off copied from somebody else's commit does not
count.

You also need the contributor agreement below. The agreement is the licence
grant; the sign-off is the per-commit record.

The pull request template asks which section of `AGENTS.md` your change falls
under. If none fits, say so: it is a gap we want to know about.

A good pull request also:

- names the issue it closes, as `Fixes #123` or `Refs #123`,
- says what you ran, and pastes the tail of `make check`,
- includes a screenshot or a recording for a change to the web surfaces,
- leaves "Allow edits from maintainers" ticked.

### AI-assisted contributions

- Say in the pull request description whether AI was used and what it did.
  Disclosing it is never held against you.
- No AI co-authors. Strip any `Co-Authored-By:` trailer naming a tool, and any
  "Generated with" line, before you push. Most coding agents add them by default.
- Write your own words in the description and in review. Imperfect English is
  welcome.
- Read the whole change before you open it. You are its author.

## Licence and the contributor agreement

Contributions are licensed under [Apache-2.0](LICENSE), the same licence the
project ships under. Before your first pull request is merged, agree to the
[Contributor License Agreement](CONTRIBUTOR_LICENSE_AGREEMENT.md). It grants
copyright and patent licences to Internet Technology Services LLC and to
everyone who receives the software. You keep every right to your own work, and
there is no relicensing clause.
The `agreement` check looks for the signed line in that pull request.

## Getting help

- Questions about using mcpd: [`SUPPORT.md`](SUPPORT.md).
- A security issue: [`SECURITY.md`](SECURITY.md). Never a public issue.
- Behaviour in the community: [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md).
- Who reviews what: [`MAINTAINERS.md`](MAINTAINERS.md).
