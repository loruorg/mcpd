---
description: "Opik vs Langfuse: pick Langfuse to re-score stored traces, Opik for pass/fail tests before release. Ownership, self-hosting limits and prices compared."
faq:
  - answer: "An OpenTelemetry Collector can. Define two OTLP exporters, one per vendor endpoint with its own auth header, and list both in the traces pipeline. The Collector docs say \"Exporters send data to one or more backends or destinations.\""
    question: "Can one exporter send traces to Langfuse and Opik at the same time?"
  - answer: "The exporter's endpoint and headers, OTEL_EXPORTER_OTLP_ENDPOINT and OTEL_EXPORTER_OTLP_HEADERS. Your application code and its gen_ai.* spans stay the same."
    question: "Which settings change when I move from one tool to the other?"
  - answer: "No. Standard OTLP spans carry no vendor-specific code, so if terms change you swap the destination."
    question: "Does the ClickHouse acquisition change how I instrument?"
image: /blog/opik-vs-langfuse/featured-071dc551053e.webp
image_alt: "Illustration for How to choose: Opik vs langfuse on one bad trace"
publishDate: "2026-12-02"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/opik-vs-langfuse#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1130645\",\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\",\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]}],\"dateModified\":\"2026-12-17\",\"datePublished\":\"2026-12-02\",\"description\":\"Opik vs Langfuse: pick Langfuse to re-score stored traces, Opik for pass/fail tests before release. Ownership, self-hosting limits and prices compared.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"An OpenTelemetry Collector can. Define two OTLP exporters, one per vendor endpoint with its own auth header, and list both in the traces pipeline. The Collector docs say \\\"Exporters send data to one or more backends or destinations.\\\"\"},\"name\":\"Can one exporter send traces to Langfuse and Opik at the same time?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The exporter's endpoint and headers, OTEL_EXPORTER_OTLP_ENDPOINT and OTEL_EXPORTER_OTLP_HEADERS. Your application code and its gen_ai.* spans stay the same.\"},\"name\":\"Which settings change when I move from one tool to the other?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. Standard OTLP spans carry no vendor-specific code, so if terms change you swap the destination.\"},\"name\":\"Does the ClickHouse acquisition change how I instrument?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q334661\",\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q568494\",\"@type\":\"Thing\",\"description\":\"property of access control whereby a single login is used to gain access to any of several related systems\",\"name\":\"Single sign-on\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Single_sign-on\",\"https://www.wikidata.org/wiki/Q568494\",\"https://www.google.com/search?kgmid=/m/03qqn0\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q22661306\",\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2136322\",\"@type\":\"Thing\",\"description\":\"NoSQL database management software\",\"name\":\"Redis\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Redis\",\"https://www.wikidata.org/wiki/Q2136322\",\"https://www.google.com/search?kgmid=/m/09gnj_f\"]}],\"name\":\"Opik vs Langfuse: How to choose on one bad trace\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/d8LoFM9QdvZVNXc4y3tkJa_tH7RLN1L_.webp\"},\"url\":\"https://mcpd.sh/blog/opik-vs-langfuse\"},{\"@id\":\"https://mcpd.sh/blog/opik-vs-langfuse#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1130645\"},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Langfuse vs Opik: Open-Source LLM Platforms Compared (2026)\",\"url\":\"https://prefactor.tech/compare/langfuse-vs-opik\"},{\"@type\":\"CreativeWork\",\"name\":\"Opik vs. Langfuse: Side-by-Side Comparison - comet.com\",\"url\":\"https://www.comet.com/site/products/opik/compare/langfuse-vs-opik/\"},{\"@type\":\"CreativeWork\",\"name\":\"Langfuse vs Opik - aichitect.dev\",\"url\":\"https://www.aichitect.dev/compare/langfuse/opik\"},{\"@type\":\"CreativeWork\",\"name\":\"Opik SDK configuration\",\"url\":\"https://www.comet.com/docs/opik/tracing/sdk_configuration\"},{\"@type\":\"CreativeWork\",\"name\":\"Self-hosting Langfuse\",\"url\":\"https://langfuse.com/self-hosting\"},{\"@type\":\"CreativeWork\",\"name\":\"Langfuse licence key\",\"url\":\"https://langfuse.com/self-hosting/license-key\"},{\"@type\":\"CreativeWork\",\"name\":\"Security · mcpd\",\"url\":\"https://mcpd.sh/docs/security\"},{\"@type\":\"CreativeWork\",\"name\":\"Self-hosting Opik overview\",\"url\":\"https://www.comet.com/docs/opik/self-host/overview\"},{\"@type\":\"CreativeWork\",\"name\":\"Searching · mcpd\",\"url\":\"https://mcpd.sh/docs/searching\"},{\"@type\":\"CreativeWork\",\"name\":\"Opik OpenTelemetry integration\",\"url\":\"https://www.comet.com/docs/opik/integrations/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"Langfuse Python SDK instrumentation\",\"url\":\"https://langfuse.com/docs/observability/sdk/python/instrumentation\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry integration - Langfuse\",\"url\":\"https://langfuse.com/integrations/native/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"Collector configuration | OpenTelemetry\",\"url\":\"https://opentelemetry.io/docs/collector/configuration/\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"}],\"dateModified\":\"2026-12-17\",\"datePublished\":\"2026-12-02\",\"description\":\"Opik vs Langfuse: pick Langfuse to re-score stored traces, Opik for pass/fail tests before release. Ownership, self-hosting limits and prices compared.\",\"headline\":\"Opik vs Langfuse: How to choose on one bad trace\",\"image\":\"https://api.birchseek.com/m/d8LoFM9QdvZVNXc4y3tkJa_tH7RLN1L_.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/opik-vs-langfuse#webpage\"},\"keywords\":[\"opik vs langfuse\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/opik-vs-langfuse#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q334661\"},{\"@id\":\"https://www.wikidata.org/wiki/Q364\"},{\"@id\":\"https://www.wikidata.org/wiki/Q568494\"},{\"@id\":\"https://www.wikidata.org/wiki/Q22661306\"},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2136322\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1004},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - opik
  - langfuse
  - llm observability
  - opentelemetry
  - self-hosting
  - llm evaluation
title: "Opik vs Langfuse: How to choose on one bad trace"
updatedDate: "2026-12-17"
---

Pick Langfuse if you want to run new evaluators over traces you already stored. Pick Opik if you want pass/fail tests before each release. [Both are open source](https://prefactor.tech/compare/langfuse-vs-opik). Langfuse has belonged to [ClickHouse since January 2026](https://www.aichitect.dev/compare/langfuse/opik), and Opik comes from Comet. Both accept `gen_ai.*` spans over OpenTelemetry, so you can send the same runs to each and compare.

Test them on a real failure. Say a support agent makes 14 model calls and gives a customer the wrong answer. You need the prompt and completion at every step, the arguments passed to each tool, and the tokens and cost per step.

## How do licence, ownership and features compare?

![Illustration for Opik vs Langfuse: how do licence, ownership and features compare?](/blog/opik-vs-langfuse/image-1-ce25b5f48fc9.webp)

| Criterion | Langfuse | Opik |
| --- | --- | --- |
| Owner | ClickHouse (since January 2026) | Comet |
| Licence | MIT, with commercial `ee/` folders | Apache-2.0 |
| Self-hosting | Free to run yourself | Free to run yourself |
| Evaluation style | Evaluator backfills over past data | Test Suites with pass/fail assertions |
| Guardrails and automated prompt optimisation | No | Yes |

[Comet's comparison page](https://www.comet.com/site/products/opik/compare/langfuse-vs-opik/) is a useful source, but Comet sells Opik.

## What does self-hosting involve?

| Criterion | Langfuse | Opik |
| --- | --- | --- |
| Stack | Postgres, ClickHouse, Redis or Valkey, S3-compatible storage | MySQL, ClickHouse, Redis, ZooKeeper, backend |
| Production deployment | Docker Compose or Kubernetes | Kubernetes |
| Team features | Enterprise features need a licence key | User management outside the open-source build |

Both are a small cluster of services before the first trace appears ([Langfuse's docs](https://langfuse.com/self-hosting), [Opik's docs](https://www.comet.com/docs/opik/self-host/overview)).

They differ once a team needs governance. Langfuse has a [licence key](https://langfuse.com/self-hosting/license-key) that switches on project-level roles, retention policies, SCIM, audit logs and server-side masking. Opik's open-source build has no user management, and so no SSO.

If you run the [Opik SDK](https://www.comet.com/docs/opik/tracing/sdk_configuration), note that it sends anonymous analytics by default. `OPIK_ANALYTICS_ENABLE=false` turns that off.

## How does a trace get into each tool?

Over OpenTelemetry, or through a Python decorator: [`@observe()`](https://langfuse.com/docs/observability/sdk/python/instrumentation) in Langfuse and [`@track`](https://www.comet.com/docs/opik/tracing/log_traces) in Opik.

[Langfuse](https://langfuse.com/integrations/native/opentelemetry) takes OTLP/HTTP at `/api/public/otel` and doesn't support gRPC. [Opik](https://www.comet.com/docs/opik/integrations/opentelemetry) takes HTTP at `https://www.comet.com/opik/api/v1/private/otel`.

For the 14-call support run, send one root span with a child span per model call and per tool call. One model-call span, written with both conventions and made-up values:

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

Prompt and completion text travel as message attributes in both conventions. A backend that ignores them shows a span with a model name and no evidence, so check that first.

## How do the evaluation tools differ?

Opik's [Test Suites](https://www.comet.com/site/products/opik/compare/langfuse-vs-opik/) let you "write assertions in plain English and get pass/fail results". You add the wrong-answer case with an assertion on the final reply, and every prompt change has to pass it before it ships. Prefactor says Opik also "adds guardrails and automated prompt optimisation", which proposes the next version of a prompt after a failure.

Prefactor credits Langfuse with "evaluator backfills over past data". You define a scorer for the wrong answer and run it over last week's traces to see how often it happened.

Both have experiments.

## What does each one cost?

As of December 2026:

| | Langfuse Cloud | Opik Cloud |
| --- | --- | --- |
| Billable unit | Trace, observation, score or facet result | Span |
| Free plan | 50,000 units, 30 days, 2 seats | 25,000 spans, 60 days, 10 seats |
| First paid plan | $29 for 100,000 units, 90 days | $19 for 100,000 spans, 60 days |
| More usage | $8 per 100,000 at first | $5 per 100,000 |
| Longest listed retention | 3 years, on Pro at $199 | 400 days, for $29 per 100,000 spans |
| SSO | Pro plus the $300 Teams add-on | Enterprise |

An agent run records many units. In the 14-call run, each model call and each tool call is its own step under one root. Online evaluation adds more, because an LLM judge makes its own model call and writes a score back. Check [Langfuse's pricing page](https://langfuse.com/pricing) and Opik's before you size a plan.

If you self-host, you pay for the servers and storage of the stack, and nothing per unit.

## Frequently asked questions

### Can one exporter send traces to Langfuse and Opik at the same time?

An OpenTelemetry Collector can. Define two OTLP exporters, one per vendor endpoint with its own auth header, and list both in the traces pipeline. The [Collector docs](https://opentelemetry.io/docs/collector/configuration/) say "Exporters send data to one or more backends or destinations."

### Which settings change when I move from one tool to the other?

The exporter's endpoint and headers, `OTEL_EXPORTER_OTLP_ENDPOINT` and `OTEL_EXPORTER_OTLP_HEADERS`. Your application code and its `gen_ai.*` spans stay the same.

### Does the ClickHouse acquisition change how I instrument?

No. Standard OTLP spans carry no vendor-specific code, so if terms change you swap the destination.

## Compare them on one bad run

Send the same runs to both, open the same bad one in each, and see whether you can read the prompt, completion, tool arguments and cost per step.

mcpd can do the fan-out if you run it yourself. It is a [daemon beside your agent](https://github.com/loruorg/mcpd), not a proxy. It stores the runs itself (in SQLite by default), lets you [search them by what the model said](https://mcpd.sh/docs/searching), and forwards them with Langfuse and Opik presets. Point the exporter at its address with your key, as the [OpenTelemetry page](https://mcpd.sh/docs/opentelemetry) shows. These are the hosted values:

```shell
OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

The [quickstart](https://mcpd.sh/docs/quickstart) covers running it locally, and the [integration guide](https://mcpd.sh/docs/integrating) the other routes in.

## Sources

[Langfuse vs Opik: Open-Source LLM Platforms Compared (2026)](https://prefactor.tech/compare/langfuse-vs-opik) · [Opik vs. Langfuse: Side-by-Side Comparison - comet.com](https://www.comet.com/site/products/opik/compare/langfuse-vs-opik/) · [Langfuse vs Opik - aichitect.dev](https://www.aichitect.dev/compare/langfuse/opik) · [Opik SDK configuration](https://www.comet.com/docs/opik/tracing/sdk_configuration) · [Self-hosting Langfuse](https://langfuse.com/self-hosting) · [Langfuse licence key](https://langfuse.com/self-hosting/license-key) · [Self-hosting Opik overview](https://www.comet.com/docs/opik/self-host/overview) · [OpenTelemetry integration - Langfuse](https://langfuse.com/integrations/native/opentelemetry).
