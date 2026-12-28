# Maintainers

mcpd is maintained by **Internet Technology Services LLC**, which holds the
copyright in the project. The code is licensed under [Apache-2.0](LICENSE), and
it stays that way.

Reach the maintainers at **hi@mcpd.sh** for anything: a licensing question, a
conduct report, a security issue, or a change too large to open cold as a pull
request. Security reports follow [`SECURITY.md`](SECURITY.md).

[`.github/CODEOWNERS`](.github/CODEOWNERS) names the individual maintainers.

## Who reviews what

Every area below has the same owners today.

| Area | Paths | What a review is checking |
| --- | --- | --- |
| The specification | `spec/`, `tools/codegen/` | A change here is reproduced into every language and every generated document at once. Field names and defaults are close to permanent. |
| The daemon | `crates/` | Correctness, and that no request from the network can panic the process or grow it without bound. |
| Storage | `crates/mcpd-store/`, the schema files | Every backend, including the ones the author did not test. A migration, never an edit to a released schema. |
| The SDK contract | `sdks/SDK-CONTRACT.md` | Behaviours B1 to B10 hold in every language, or none. |
| The SDKs | `sdks/`, `crates/mcpd-sdk/` | Conformance with the contract, and that instrumentation cannot break the agent it observes. |
| The web surfaces | `web/` | `DESIGN.md`, the design tokens, and that content is visible without an animation running. |
| Deployment | `deploy/`, `Dockerfile` | That the manifests match the flags the binary actually has. |
| Governance and CI | `.github/`, this file and the other governance documents | Anything that changes who can merge, or what CI proves. |

## What a maintainer does

- Reviews pull requests, and says what would be accepted when rejecting one.
- Keeps `spec/mcpd.spec.json` and `sdks/SDK-CONTRACT.md` coherent. A mistake in
  either reaches six languages.
- Triages issues, and closes the ones that are answered.
- Cuts releases and writes what changed, under the deprecation policy and
  support window in [`SUPPORT.md`](SUPPORT.md).
- Handles security reports on the timeline in [`SECURITY.md`](SECURITY.md).
- Handles conduct reports under [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md). A
  maintainer takes no part in handling a report about themselves.

## How decisions are made

Technical decisions are made in the issue or the pull request, with the reasoning
written down there. When maintainers disagree, the one who owns the area decides,
and records why.

Three rules constrain every decision, including a maintainer's own:

1. A change to the data model or the HTTP API starts
   in `spec/mcpd.spec.json`, never in a generated file.
2. A change to how an SDK behaves starts
   in `sdks/SDK-CONTRACT.md`, and then lands in every language.
3. `make check` is not weakened to land a change. If a check is wrong, it is
   fixed in its own commit.

Anything that changes the licence, the outbound licensing of contributions, or
the terms of the contributor agreement is decided by Internet Technology Services
LLC, the copyright holder.

## Response times

These are what we aim for. A paid plan at mcpd.sh states its own times.

| Kind | Aim |
| --- | --- |
| Security report | Acknowledged within 3 working days |
| Conduct report | Acknowledged within 3 working days |
| Pull request | A first response within 5 working days |
| Issue | Triaged within 10 working days |

If something has gone past these and you have heard nothing, say so on the
thread, or email hi@mcpd.sh, which is also the escalation contact.

## Cutting a release

1. Set `version` under `[workspace.package]` in `Cargo.toml`, and the same
   version everywhere `make check` names: the chart, the manifests, the
   compose file, every SDK manifest and user agent. `make check` fails until
   they all agree.
2. Move `Unreleased` in `CHANGELOG.md` under the new version, merge, and wait
   for `ci.yml` to pass on `main`.
3. Tag that commit `vX.Y.Z` and push the tag. `release.yml` does the rest: the
   archives and `SHA256SUMS`, the image for `linux/amd64` and `linux/arm64`
   with an SBOM, the Helm chart at `oci://ghcr.io/loruorg/charts/mcpd`, the SDK
   packages on npm, PyPI, crates.io, Hex and Maven Central, the Go module tag
   `sdks/go/vX.Y.Z`, provenance, and the GitHub release.

npm, PyPI, crates.io and Hex trust the workflow by its OIDC identity. Maven
Central uses secrets of the `release` environment, which only a `v*` tag can
reach. A job skips a version that its registry already has, so re-running failed
jobs is safe. GitHub cancels a macOS build when it has no machine free for 15
minutes: re-run it the same way.

## Becoming a maintainer

Maintainers are invited; there is no application. Land good changes, review other
people's, and answer issues you know the answer to. Judgement counts more than
volume.

An invitation names the area you will own, from the table above. It can be as
narrow as the Kotlin SDK.

## Standing down

Tell the other maintainers, in the open where you can. You keep the credit for
what you contributed. Access is removed the same week, as a security practice.

A maintainer who has been unreachable for six months may be moved out of the
team by the remaining maintainers, and is welcome back on request.
