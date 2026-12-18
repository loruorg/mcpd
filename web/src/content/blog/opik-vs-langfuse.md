---
description: "Opik vs Langfuse: pick Langfuse to re-score stored traces, Opik for pre-release pass/fail tests. Compare ownership, self-hosting gates and pricing units."
faq:
  - answer: "An OpenTelemetry Collector can send traces to both Langfuse and Opik at the same time. Define two OTLP exporters, one per vendor endpoint with its own auth header, and list both in the traces pipeline. The docs say \"Exporters send data to one or more backends or destinations.\" Each span batch then reaches both tools unchanged."
    question: Can one exporter send traces to Langfuse and Opik at the same time?
  - answer: "Only the exporter's endpoint and headers change when you move from one tool to the other. Set them through OTEL_EXPORTER_OTLP_ENDPOINT and OTEL_EXPORTER_OTLP_HEADERS separately for each environment, and your application code and its gen_ai.* spans stay untouched. Switching backends becomes a deployment change."
    question: Which settings change when I move from one tool to the other?
  - answer: The ClickHouse acquisition does not change how you instrument, because standard OTLP spans carry no vendor-specific code. Langfuse was acquired by ClickHouse in January 2026. If terms change, you only change the destination your spans go to. A dual-export period lets you compare both tools before choosing.
    question: Does the ClickHouse acquisition change how I instrument?
image: /blog/opik-vs-langfuse/featured-071dc551053e.webp
image_alt: "Illustration for How to choose: Opik vs langfuse on one bad trace"
publishDate: "2026-12-02"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/opik-vs-langfuse#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1130645\",\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\",\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]}],\"dateModified\":\"2026-12-17\",\"datePublished\":\"2026-12-02\",\"description\":\"Opik vs Langfuse: pick Langfuse to re-score stored traces, Opik for pre-release pass/fail tests. Compare ownership, self-hosting gates and pricing units.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"An OpenTelemetry Collector can send traces to both Langfuse and Opik at the same time. Define two OTLP exporters, one per vendor endpoint with its own auth header, and list both in the traces pipeline. The docs say \\\"Exporters send data to one or more backends or destinations.\\\" Each span batch then reaches both tools unchanged.\"},\"name\":\"Can one exporter send traces to Langfuse and Opik at the same time?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Only the exporter's endpoint and headers change when you move from one tool to the other. Set them through OTEL_EXPORTER_OTLP_ENDPOINT and OTEL_EXPORTER_OTLP_HEADERS separately for each environment, and your application code and its gen_ai.* spans stay untouched. Switching backends becomes a deployment change.\"},\"name\":\"Which settings change when I move from one tool to the other?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The ClickHouse acquisition does not change how you instrument, because standard OTLP spans carry no vendor-specific code. Langfuse was acquired by ClickHouse in January 2026. If terms change, you only change the destination your spans go to. A dual-export period lets you compare both tools before choosing.\"},\"name\":\"Does the ClickHouse acquisition change how I instrument?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q334661\",\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q568494\",\"@type\":\"Thing\",\"description\":\"property of access control whereby a single login is used to gain access to any of several related systems\",\"name\":\"Single sign-on\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Single_sign-on\",\"https://www.wikidata.org/wiki/Q568494\",\"https://www.google.com/search?kgmid=/m/03qqn0\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q22661306\",\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2136322\",\"@type\":\"Thing\",\"description\":\"NoSQL database management software\",\"name\":\"Redis\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Redis\",\"https://www.wikidata.org/wiki/Q2136322\",\"https://www.google.com/search?kgmid=/m/09gnj_f\"]}],\"name\":\"How to choose: Opik vs langfuse on one bad trace\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/d8LoFM9QdvZVNXc4y3tkJa_tH7RLN1L_.webp\"},\"url\":\"https://mcpd.sh/blog/opik-vs-langfuse\"},{\"@id\":\"https://mcpd.sh/blog/opik-vs-langfuse#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1130645\"},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Langfuse vs Opik: Open-Source LLM Platforms Compared (2026)\",\"url\":\"https://prefactor.tech/compare/langfuse-vs-opik\"},{\"@type\":\"CreativeWork\",\"name\":\"Opik vs. Langfuse: Side-by-Side Comparison - comet.com\",\"url\":\"https://www.comet.com/site/products/opik/compare/langfuse-vs-opik/\"},{\"@type\":\"CreativeWork\",\"name\":\"Langfuse vs Opik - aichitect.dev\",\"url\":\"https://www.aichitect.dev/compare/langfuse/opik\"},{\"@type\":\"CreativeWork\",\"name\":\"Opik SDK configuration\",\"url\":\"https://www.comet.com/docs/opik/tracing/sdk_configuration\"},{\"@type\":\"CreativeWork\",\"name\":\"Self-hosting Langfuse\",\"url\":\"https://langfuse.com/self-hosting\"},{\"@type\":\"CreativeWork\",\"name\":\"Langfuse licence key\",\"url\":\"https://langfuse.com/self-hosting/license-key\"},{\"@type\":\"CreativeWork\",\"name\":\"Security · mcpd\",\"url\":\"https://mcpd.sh/docs/security\"},{\"@type\":\"CreativeWork\",\"name\":\"Self-hosting Opik overview\",\"url\":\"https://www.comet.com/docs/opik/self-host/overview\"},{\"@type\":\"CreativeWork\",\"name\":\"Searching · mcpd\",\"url\":\"https://mcpd.sh/docs/searching\"},{\"@type\":\"CreativeWork\",\"name\":\"Opik OpenTelemetry integration\",\"url\":\"https://www.comet.com/docs/opik/integrations/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"Langfuse Python SDK instrumentation\",\"url\":\"https://langfuse.com/docs/observability/sdk/python/instrumentation\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry integration - Langfuse\",\"url\":\"https://langfuse.com/integrations/native/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"Collector configuration | OpenTelemetry\",\"url\":\"https://opentelemetry.io/docs/collector/configuration/\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"}],\"dateModified\":\"2026-12-17\",\"datePublished\":\"2026-12-02\",\"description\":\"Opik vs Langfuse: pick Langfuse to re-score stored traces, Opik for pre-release pass/fail tests. Compare ownership, self-hosting gates and pricing units.\",\"headline\":\"How to choose: Opik vs langfuse on one bad trace\",\"image\":\"https://api.birchseek.com/m/d8LoFM9QdvZVNXc4y3tkJa_tH7RLN1L_.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/opik-vs-langfuse#webpage\"},\"keywords\":[\"opik vs langfuse\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/opik-vs-langfuse#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q334661\"},{\"@id\":\"https://www.wikidata.org/wiki/Q364\"},{\"@id\":\"https://www.wikidata.org/wiki/Q568494\"},{\"@id\":\"https://www.wikidata.org/wiki/Q22661306\"},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2136322\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1833},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - opik
  - langfuse
  - llm observability
  - opentelemetry
  - self-hosting
  - llm evaluation
title: "How to choose: Opik vs langfuse on one bad trace"
updatedDate: "2026-12-17"
---

**The opik vs langfuse choice turns on ownership, what self-hosting gates, how each prices its unit and which evaluation workflow you need. [Both are open source](https://prefactor.tech/compare/langfuse-vs-opik): [Langfuse is MIT-licensed](https://www.comet.com/site/products/opik/compare/langfuse-vs-opik/) and has belonged to [ClickHouse since January 2026](https://www.aichitect.dev/compare/langfuse/opik), while Opik comes from Comet. Emit standard `gen_ai.*` spans over OpenTelemetry once, send them to both, and keep whichever fits.**

Suppose a support agent makes 14 model calls and gives a customer the wrong answer. To find the fault, you need:

- the prompt and completion at every step
- the arguments passed to each tool
- the tokens and cost per step

A tool that can't show those fields fails before its feature list matters.

The same test applies to a solo operator who wants a first trace in minutes and to a platform team that needs redaction, retention, access control and an audit trail. Either can use it to judge both tools on one bad run.

> **Key Takeaways**
> - Pick Langfuse to re-score stored traces with evaluator backfills; pick Opik for pass/fail Test Suites before release.
> - Langfuse gates enterprise features behind a licence key; Opik keeps user management, and with it SSO, outside its open-source build.
> - The [Opik SDK](https://www.comet.com/docs/opik/tracing/sdk_configuration) sends anonymous analytics by default; `OPIK_ANALYTICS_ENABLE=false` turns it off.

## Opik vs Langfuse: how do licence, ownership and features compare?

Langfuse is MIT-licensed and owned by ClickHouse, Opik is made by Comet, and their evaluation features split between scoring stored runs and pass/fail checks before release.

![Illustration for Opik vs Langfuse: how do licence, ownership and features compare?](/blog/opik-vs-langfuse/image-1-ce25b5f48fc9.webp)

| Criterion | Langfuse | Opik |
| --- | --- | --- |
| Owner | ClickHouse (since January 2026) | Comet |
| Self-hosting | Free to run yourself | Free to run yourself |
| Evaluation style | Evaluator backfills over past data | Test Suites with pass/fail assertions |
| Guardrails and automated prompt optimisation | No | Yes |

[Comet's comparison page](https://www.comet.com/site/products/opik/compare/langfuse-vs-opik/) lists "tracing, prompt management and dashboards" among the reasons to choose Langfuse.

Ownership changed in January 2026. [The aichitect comparison](https://www.aichitect.dev/compare/langfuse/opik) describes Langfuse as an "OSS LLM engineering platform (acquired by ClickHouse, Jan 2026)". The same comparison describes Opik as an open-source LLM tracing and evaluation platform made by Comet.

Comet sells Opik, so weigh its comparison page accordingly. Before you commit, read the Langfuse licensing page, Opik's repository and the ClickHouse acquisition announcement for the current licence terms and major versions.

On licence and features, the Opik vs Langfuse fit looks like this:

- Langfuse suits teams that want an MIT-licensed core and the ability to run evaluators over runs they have already stored.

- Opik suits teams that want pass/fail test suites, guardrails and automated prompt optimisation in the same open-source tool.

## What does self-hosting involve, and where does each tool gate teams?

Self-hosting Langfuse or Opik means running a small data stack, and the two split at the point where a team needs user management and governance.

| Criterion | Langfuse | Opik |
| --- | --- | --- |
| Stack | Postgres, ClickHouse, Redis or Valkey, S3-compatible storage | MySQL, ClickHouse, Redis, ZooKeeper, backend |
| Production deployment | Docker Compose or Kubernetes | Kubernetes |
| Team features | Enterprise features need a licence key | User management outside the open-source build |

[Langfuse's self-hosting docs](https://langfuse.com/self-hosting) list Postgres, ClickHouse, Redis or Valkey, and S3-compatible blob storage as its components, with Docker Compose and Kubernetes as deployment routes. Its enterprise features, which the [licence key docs](https://langfuse.com/self-hosting/license-key) list, only switch on with a licence key.

[Opik's self-hosting docs](https://www.comet.com/docs/opik/self-host/overview) describe MySQL, ClickHouse, Redis, ZooKeeper and the Opik backend, with Kubernetes as the production route. They place user management, and with it SSO, outside the open-source build.

For a solo operator, either stack is a small cluster of services to start before the first trace appears. Neither gating point matters on day one, because one person needs no roles.

For a platform team, the gate arrives with the first auditor question. Before you commit, check these against each vendor's docs:

- RBAC
- audit logs
- masking
- retention
- SCIM

With Langfuse, the route to those features is a licence key.

For self-hosting, the Opik vs Langfuse fit looks like this:

- Langfuse suits platform teams that want governance features and will pay for a licence key to get them.

- Opik suits solo operators and small teams that don't need user management and can set the analytics variable themselves.

## How does a trace get into each tool, and what must it carry?

A trace reaches Langfuse or Opik as OpenTelemetry spans over HTTP or through a Python decorator, and each model-call span must carry the model name, the token counts, and the prompt and completion text. For the 14-call support run, that means one root span with a child span per model call and per tool call.

The OpenTelemetry route needs one setting, `OTEL_EXPORTER_OTLP_ENDPOINT`. [Langfuse's OpenTelemetry page](https://langfuse.com/integrations/native/opentelemetry) documents an OTLP/HTTP endpoint at `/api/public/otel` and says gRPC isn't supported, so use an HTTP exporter.

[Opik's OpenTelemetry integration page](https://www.comet.com/docs/opik/integrations/opentelemetry) documents an HTTP endpoint at `https://www.comet.com/opik/api/v1/private/otel`. Pointed at mcpd, the exporter settings read:

```shell
OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

One model-call span from that run, written with both conventions and made-up values, looks like this:

```json
{
  "gen_ai.request.model": "example-model",
  "gen_ai.usage.input_tokens": 812,
  "gen_ai.usage.output_tokens": 96,
  "openinference.span.kind": "LLM",
  "llm.model_name": "example-model",
  "llm.token_count.prompt": 812,
  "llm.token_count.completion": 96
}
```

Prompt and completion text travel as message attributes in both conventions. A backend that ignores them shows a span with a model name and no evidence.

The native route skips OpenTelemetry. In Python, [Langfuse's SDK](https://langfuse.com/docs/observability/sdk/python/instrumentation) wraps a function with `@observe()`, and [Opik's SDK](https://www.comet.com/docs/opik/tracing/log_traces) wraps one with `@track`.

mcpd reads both `gen_ai.*` and `llm.*` on its [OpenTelemetry endpoint](https://mcpd.sh/docs/opentelemetry), so existing instrumentation works unchanged. The [integration guide](https://mcpd.sh/docs/integrating) covers the other routes, and [mcpd's search](https://mcpd.sh/docs/searching) finds the bad run by what the model said.

## Opik vs Langfuse evaluation: how do the tools differ in practice?

On evaluation, Opik vs Langfuse splits cleanly: Opik leans towards checks before release, while Langfuse leans towards scoring data you've already collected.

[Comet describes Opik's Test Suites](https://www.comet.com/site/products/opik/compare/langfuse-vs-opik/) as a way to "write assertions in plain English and get pass/fail results". For the 14-call support run, you would add the wrong-answer case to a suite with an assertion on the final reply. Every prompt change then has to pass that case before it ships.

Comet also lists automatic prompt improvement, and a [Prefactor comparison](https://prefactor.tech/compare/langfuse-vs-opik) says Opik "adds guardrails and automated prompt optimisation". The optimisers act on a prompt after a failure, which suits a team that wants the tool to propose the next version.

Both tools offer experiments, and Prefactor's comparison credits Langfuse with "evaluator backfills over past data". A backfill runs a new evaluator over traces you've already stored.

If the wrong answer reached a customer first, you could define a scorer for it and apply it to last week's runs to see how often it happened.

The choice follows the failure:

- A Test Suite stops the next release from repeating a known mistake.
- A backfill shows how far an unexpected mistake had already spread.

## Opik vs Langfuse pricing: what counts as a billable unit?

Langfuse and Opik bill different units, and self-hosting either one replaces the per-unit bill with the cost of running its data stack. [Langfuse's pricing page](https://langfuse.com/pricing) sets out the split: Langfuse counts traces, observations and scores; Opik counts spans.

| Criterion | Langfuse | Opik |
| --- | --- | --- |
| Free cloud tier | Larger | Smaller |
| Paid retention | Longer | Shorter |
| Self-hosted cost | Infrastructure | Infrastructure |

A usage-metered observability bill grows with the number of units recorded, and an agent run records many of them. In the 14-call support run, each model call and each tool call becomes its own recorded step under one root.

A tool that meters steps charges for every one of those steps, while a tool that meters whole runs charges once.

Online evaluation adds to that usage. An LLM judge that scores live traffic does two things for each run:

- it makes its own model call
- it writes a score back

So heavy evaluation adds recorded data on top of your agent's own.

[Prefactor's comparison](https://prefactor.tech/compare/langfuse-vs-opik) says Langfuse "offers a larger free cloud tier, longer paid retention and evaluator backfills over past data." Read each vendor's live pricing page for the current allowances, overage rates and retention options before you size a plan.

[Comet's comparison page](https://www.comet.com/site/products/opik/compare/langfuse-vs-opik/) says Langfuse and Opik are both "free to self-host", so a self-hosted deployment pays for the servers and storage of the data stack instead of for recorded units.

On pricing, the Opik vs Langfuse fit looks like this:

- Langfuse suits teams that expect long retention on a paid cloud plan or want to re-score stored data.

- Opik suits teams that want a free cloud tier to try the tool, or that already run Comet.

## Frequently asked questions

### Can one exporter send traces to Langfuse and Opik at the same time?

An OpenTelemetry Collector can. Define two OTLP exporters, one per vendor endpoint with its own auth header, and list both in the traces pipeline. The [OpenTelemetry Collector configuration docs](https://opentelemetry.io/docs/collector/configuration/) say "Exporters send data to one or more backends or destinations."

### Which settings change when I move from one tool to the other?

Only the exporter's endpoint and headers. Set them through `OTEL_EXPORTER_OTLP_ENDPOINT` and `OTEL_EXPORTER_OTLP_HEADERS` per environment, and your application code and its `gen_ai.*` spans stay untouched.

### Does the ClickHouse acquisition change how I instrument?

No. [Langfuse was acquired by ClickHouse](https://www.aichitect.dev/compare/langfuse/opik) in January 2026, but standard OTLP spans carry no vendor-specific code, so if terms change you swap the destination and keep the instrumentation. A dual-export period lets you compare both tools before choosing.

## Send the same spans to both tools and read one bad run

Run Langfuse and Opik side by side on the same OpenTelemetry spans and judge each on one bad run.

1. Set the exporter: `OTEL_EXPORTER_OTLP_PROTOCOL=http/json`, with the endpoint pointing at your recorder.
2. Send the same runs to both tools.
3. Open the same bad run in each.
4. Judge each by whether you can read the prompt, completion, tool arguments and cost per step, and whether its gating fits your team.

mcpd can sit at the start of that pipeline. It records locally, in SQLite by default with no database to stand up, and forwards OTLP through its Langfuse and Opik presets, so both tools show the same run.

mcpd's README states that it is [not a gateway and not a proxy](https://github.com/loruorg/mcpd), so nothing sits between the agent and the model. With a default configuration it sends nothing off the machine, as its [security documentation](https://mcpd.sh/docs/security) describes.

The [quickstart](https://mcpd.sh/docs/quickstart) covers the local route. The hosted route is the quickest way to record and forward, with the endpoint `https://api.mcpd.sh`.

[Start free](https://mcpd.sh/app), or build from source at github.com/loruorg/mcpd.

## Sources

[Langfuse vs Opik: Open-Source LLM Platforms Compared (2026)](https://prefactor.tech/compare/langfuse-vs-opik) · [Opik vs. Langfuse: Side-by-Side Comparison - comet.com](https://www.comet.com/site/products/opik/compare/langfuse-vs-opik/) · [Langfuse vs Opik - aichitect.dev](https://www.aichitect.dev/compare/langfuse/opik) · [Opik SDK configuration](https://www.comet.com/docs/opik/tracing/sdk_configuration) · [Self-hosting Langfuse](https://langfuse.com/self-hosting) · [Langfuse licence key](https://langfuse.com/self-hosting/license-key) · [Self-hosting Opik overview](https://www.comet.com/docs/opik/self-host/overview) · [OpenTelemetry integration - Langfuse](https://langfuse.com/integrations/native/opentelemetry). Every other source is linked where the article cites it.
