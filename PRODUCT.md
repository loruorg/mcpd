# Product

<!-- impeccable:product-schema 1 -->

Facts marked **[brief]** come from the owner's brief and stand as written. Facts
marked **[inferred]** are open to correction.

## Platform

web

## Stack

**[brief]** Fixed by the user:

- Backend: **Rust**.
- Web surfaces (marketing site, documentation, and the product GUI): **Astro +
  shadcn + Tailwind CSS**.
- Client SDKs: **TypeScript/JavaScript, Python, Rust, Go, Kotlin**.
- Deployment targets: **Docker and Kubernetes**, both first-class.

**[inferred]** The rest of the stack: a single statically linked Rust binary as
the default distribution; embedded SQLite for the zero-dependency path and
ClickHouse or Postgres for scale; OTLP as the wire protocol, so any framework can
send to it. A sixth SDK, for Elixir, was added after the brief.

## Users

**[inferred, from the brief's "both solo operators and enterprise"]**

**Primary: the solo operator.** One engineer shipping an LLM agent, usually
alone or on a team of two or three, on a laptop or a single small VPS. The agent
works on their machine and misbehaves in production, and they cannot see why.
Their job is to find the one bad run out of thousands, read what the model
received and returned, and know what it cost. They will abandon any tool that
needs a database cluster, a signup, or an afternoon of YAML before it shows them
a trace.

**Secondary: the platform team at an enterprise.** They run agents for several
product teams inside the company, with data that cannot leave the network and an
auditor who asks who saw what. Their job is to give every team the solo
operator's experience while enforcing retention, redaction, access control and a
cost ceiling on their own Kubernetes cluster.

Both audiences use the same product. The enterprise features are additive
configuration, never a separate build.

## Product Purpose

**[brief]** A free and open-source tool for **agent observability** that can be
deployed quickly, integrated into an existing project easily, and used without
adopting a framework.

**[inferred]** It receives traces, metrics, logs, scores and human feedback from
AI agents, stores them, and presents them as runs you can read: a waterfall of
every agent step, model call, tool call and retrieval, with the exact prompt, the
exact completion, token usage, latency and cost attached to each. It also runs
durable workflows, holding each run between its steps while the user's own
process does the work.

Success means an engineer goes from `docker run` to a readable trace of their
own agent in under five minutes, and an enterprise runs the identical binary on
Kubernetes under their own auth and retention rules with no vendor account.

## Positioning

**The unopinionated agent observatory.**

Observability that arrives inside an agent framework can only see agents built
with that framework. `mcpd` is a daemon. It is one static Rust binary with no
runtime and no required database, and it watches any agent, built with any
framework, in any language, against any model provider, through OpenTelemetry or
six SDKs.

A solo operator can use the hosted version at mcpd.sh, which has a free plan, or
run the binary beside their app with no infrastructure. An enterprise can run the
same binary on Kubernetes. Neither has to rewrite their agent to be observed.

The public site never lists shortcomings, parity scores or "not yet" hedges.
It states what mcpd does, confidently and accurately.

## Operating Context

**[inferred]**

- Agents run in Node, Python, Rust, Go, and JVM processes, in serverless
  functions, in long-lived workers, and in CI.
- The observability signal is bursty and lopsided: long idle periods, then a
  storm of nested spans with very large text payloads (prompts and completions
  are kilobytes, not bytes).
- Investigation is almost always retrospective and starts from a complaint: a
  bad answer, a runaway bill, a timeout. The entry point is search.
- The comparison is done in a terminal and a browser side by side. Copying a
  working snippet into an existing codebase is the moment of adoption.
- Enterprise deployment happens through Helm, behind an existing identity
  provider, with data kept in the customer's own store.

## Capabilities and Constraints

**[brief] Required:**

- A complete observability surface for agents: traces, logs, metrics, scores,
  feedback, cost, evaluation and alerting.
- Value for solo operators *and* for enterprise.
- Runs well in Kubernetes and in Docker.
- Free and open source.
- SDKs for TypeScript/JavaScript, Python, Rust, Go, and Kotlin.
- Documentation showing code examples with correct syntax highlighting and an
  easy way to switch between languages.
- Site and docs SEO-optimised and shareable.
- Every page animated, each carrying at least one motion graphic.

**[inferred] Technical constraints that follow:**

- The wire protocol must be open (OTLP/HTTP + a native JSON ingest) so that
  being observed does not require our SDK.
- Prompt and completion payloads must be redactable before storage, since the
  enterprise audience cannot store raw PII.
- The zero-dependency path and the horizontally-scaled path must be the same
  binary with different configuration.
- The GUI is Astro-based, so trace exploration must work as islands over a real
  HTTP API rather than assuming a single-page React app.

**Terminology** (to be used consistently in product, SDKs, and docs):
*trace* (one end-to-end agent run), *span* (one step inside it), *run*,
*score* (machine evaluation), *feedback* (human evaluation), *session*,
*project*, *environment*.

**Licence.** Apache-2.0, held by Internet Technology Services LLC, over the whole
tree: the daemon, all six SDKs, the interface, the site and the specification.
There is no second licence, and `tools/check-consistency.mjs` refuses one.

**Pricing.** The hosted version at mcpd.sh has a free plan and paid plans, in
`crates/mcpd-server/src/billing/plans.json`. Hosted single sign-on, SCIM and the
audit log start with Scale. Hosting it yourself stays free, with every feature
and no limits.

## Brand Commitments

**[brief]**

- Name: `mcpd` (the repository directory the user created). **[inferred]** Read
  as a daemon name, lowercase, always set in the product's mono voice.
- Visual direction: "vercel-like styles (not exactly)" — precise, technical,
  high-contrast, generous space. Explicitly *not* a copy.
- Theme: **light and dark**, following the reader's system by default, with a
  persisted toggle. Both are first-class.
- Motion is a brand commitment, not decoration: every page animated, every page
  carrying at least one motion graphic.
- The brief bans slop explicitly, and the project's design law is binding.

## Evidence on Hand

- **No customers, no testimonials, no benchmarks, no press, no logos, and no
  adoption numbers exist.** Future work must not fabricate any of these. Social
  proof, if ever shown, must come from something real (e.g. the project's own
  GitHub activity) or be omitted entirely.
- The mark is the lowercase wordmark, plus `web/public/favicon.svg`. There is no
  photography.

## Product Principles

**[inferred]** Derived from the confirmed brief:

1. Anything that forces a user to restructure their agent to be observed is a
   design failure. Meet code where it already lives.
2. Five minutes to the first trace. The default path has zero required
   configuration and zero external services. Every feature must survive the
   question "does this add a step before the first trace?".
3. One binary for both audiences. Enterprise capability is configuration on the
   same artifact the solo operator runs, never a fork, a licence key or a
   feature gate.
4. Show the payload. Users come for the prompt and the completion, so nothing
   may summarise them away.
5. Open protocol in, open format out, open licence around it. The user must be
   able to leave.

## Accessibility & Inclusion

**[inferred]** WCAG 2.2 AA: real contrast in both themes, full keyboard operation
of the trace explorer, visible focus, and all motion off under
`prefers-reduced-motion`. A page that never animates must still be complete and
readable.
