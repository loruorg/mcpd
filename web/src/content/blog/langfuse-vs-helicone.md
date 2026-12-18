---
description: "Langfuse vs Helicone: pick Langfuse for multi-step agents. It traces nested spans and is MIT-licensed; Helicone is a proxy in maintenance mode. Compare both."
faq:
  - answer: Langfuse suits most new projects. It is MIT-licensed and records nested spans through SDKs or OpenTelemetry, while Helicone logs requests as a proxy in the request path. Langfuse joined ClickHouse in January 2026, and Helicone has been in maintenance mode since March 2026 with no new cloud sign-ups.
    question: Which is better, Langfuse or Helicone?
  - answer: "Plan names and unit limits change, so read the current prices for Langfuse and Helicone on each vendor's own pricing page. Helicone has been in maintenance mode since March 2026 with no new cloud sign-ups, and Langfuse is MIT-licensed, so weigh both facts alongside any plan prices."
    question: How much do Langfuse and Helicone cost?
  - answer: You can run both at once by sending the same OpenTelemetry spans to two OTLP endpoints through a forwarder. Each tool then receives identical runs, so you can compare both views of those runs side by side. Langfuse records nested spans through SDKs or OpenTelemetry.
    question: Can I run both at once to compare them?
image: /blog/langfuse-vs-helicone/featured-2979e64fb017.webp
image_alt: "Illustration for Langfuse vs Helicone: Which fits a multi-step agent?"
publishDate: "2026-12-03"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/langfuse-vs-helicone#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q11189\",\"@type\":\"Thing\",\"description\":\"computer server that makes and receives requests on behalf of a user\",\"name\":\"Proxy server\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Proxy_server\",\"https://www.wikidata.org/wiki/Q11189\",\"https://www.google.com/search?kgmid=/m/0kjbp\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\",\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]}],\"datePublished\":\"2026-12-03\",\"description\":\"Langfuse vs Helicone: pick Langfuse for multi-step agents. It traces nested spans and is MIT-licensed; Helicone is a proxy in maintenance mode. Compare both.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Langfuse suits most new projects. It is MIT-licensed and records nested spans through SDKs or OpenTelemetry, while Helicone logs requests as a proxy in the request path. Langfuse joined ClickHouse in January 2026, and Helicone has been in maintenance mode since March 2026 with no new cloud sign-ups.\"},\"name\":\"Which is better, Langfuse or Helicone?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Plan names and unit limits change, so read the current prices for Langfuse and Helicone on each vendor's own pricing page. Helicone has been in maintenance mode since March 2026 with no new cloud sign-ups, and Langfuse is MIT-licensed, so weigh both facts alongside any plan prices.\"},\"name\":\"How much do Langfuse and Helicone cost?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can run both at once by sending the same OpenTelemetry spans to two OTLP endpoints through a forwarder. Each tool then receives identical runs, so you can compare both views of those runs side by side. Langfuse records nested spans through SDKs or OpenTelemetry.\"},\"name\":\"Can I run both at once to compare them?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1130645\",\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q334661\",\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]}],\"name\":\"Langfuse vs Helicone: Which fits a multi-step agent?\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/HOiajZaVVd5zjCFeOmZQyuZ-R-CKY6Tc.webp\"},\"url\":\"https://mcpd.sh/blog/langfuse-vs-helicone\"},{\"@id\":\"https://mcpd.sh/blog/langfuse-vs-helicone#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q11189\"},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Langfuse vs Helicone - aichitect.dev\",\"url\":\"https://www.aichitect.dev/compare/langfuse/helicone\"},{\"@type\":\"CreativeWork\",\"name\":\"Helicone vs Langfuse: Which to Choose (2026) | Prefactor\",\"url\":\"https://prefactor.tech/compare/helicone-vs-langfuse\"},{\"@type\":\"CreativeWork\",\"name\":\"Helicone vs Langfuse (2026): LLM Observability Compared, Honestly\",\"url\":\"https://relayplane.com/blog/helicone-vs-langfuse-2026\"},{\"@type\":\"CreativeWork\",\"name\":\"Langfuse vs Helicone: which LLM observability platform wins in 2026?\",\"url\":\"https://promtable.com/compare/langfuse-vs-helicone\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry integration - Langfuse\",\"url\":\"https://langfuse.com/docs/opentelemetry/get-started\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/security\"}],\"dateModified\":\"2026-12-03\",\"datePublished\":\"2026-12-03\",\"description\":\"Langfuse vs Helicone: pick Langfuse for multi-step agents. It traces nested spans and is MIT-licensed; Helicone is a proxy in maintenance mode. Compare both.\",\"headline\":\"Langfuse vs Helicone: Which fits a multi-step agent?\",\"image\":\"https://api.birchseek.com/m/HOiajZaVVd5zjCFeOmZQyuZ-R-CKY6Tc.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/langfuse-vs-helicone#webpage\"},\"keywords\":[\"langfuse vs helicone\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/langfuse-vs-helicone#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1130645\"},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"},{\"@id\":\"https://www.wikidata.org/wiki/Q334661\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1345},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - langfuse
  - helicone
  - llm observability
  - opentelemetry
  - agent tracing
  - llm proxy
title: "Langfuse vs Helicone: Which fits a multi-step agent?"
---

**In Langfuse vs Helicone, choose Langfuse for multi-step agents: it traces nested spans, is MIT-licensed, and [was acquired by ClickHouse in January 2026](https://www.aichitect.dev/compare/langfuse/helicone) while still shipping. Helicone is a request-path proxy that gives a flat, per-request view, has been [in maintenance mode since March 2026](https://prefactor.tech/compare/helicone-vs-langfuse) and is not taking new cloud sign-ups.**

The choice affects two kinds of reader. A solo operator wants a first trace in minutes. A platform team wants control over where trace data lives.

After reading, you can match each tool to your agent and instrument it so that a later switch needs no new code.

> **Key Takeaways**
> - [Langfuse's nested spans](https://relayplane.com/blog/helicone-vs-langfuse-2026) show which agent step looped; a flat per-request list shows only similar rows.
> - A proxy sits in the request path; an SDK or OTLP exporter doesn't, so only a proxy outage reaches your model calls.
> - [Langfuse's OTLP endpoint](https://langfuse.com/docs/opentelemetry/get-started) is HTTP, so a gRPC exporter needs a collector or a protocol change.
> - Instrumenting with OpenTelemetry keeps the backend an endpoint setting, so the choice stays reversible.

## Langfuse vs Helicone: what is the status of each project?

Langfuse is still shipping under ClickHouse, while Helicone, according to [Prefactor's comparison](https://prefactor.tech/compare/helicone-vs-langfuse), has been in maintenance mode since March 2026 and takes no new cloud sign-ups.

![Illustration for Langfuse vs Helicone: what is the status of each project?](/blog/langfuse-vs-helicone/image-1-2116c23d691f.webp)

| | Langfuse | Helicone |
| --- | --- | --- |
| Status | Shipping under ClickHouse | Maintenance mode since March 2026 |
| Data in | SDK or OpenTelemetry | Base URL change to a proxy |
| Licence | MIT | Open source |

[aichitect.dev lists Langfuse](https://www.aichitect.dev/compare/langfuse/helicone) as an open-source LLM engineering platform "acquired by ClickHouse, Jan 2026". [Promtable gives its licence](https://promtable.com/compare/langfuse-vs-helicone) as MIT.

A new project cannot start on Helicone's hosted cloud.

- **Langfuse** fits new projects that need nested traces and a hosted or self-hosted option under an MIT licence.

- **Helicone** fits an existing deployment already routing through its proxy, where it only has to keep logging while you plan a move.

## Langfuse vs Helicone: what does a request log show that a trace tree does not?

A request log shows what each model call received and returned, while a trace tree also shows which step caused it.

[Promtable's comparison](https://promtable.com/compare/langfuse-vs-helicone) describes Helicone's setup as a base URL change that routes calls through a proxy and logs per request. Langfuse takes spans from an SDK wrapper or from OpenTelemetry.

A looping support agent shows the difference. In this example trace, the agent asks about order 1042 and then calls the same tool twice:

```text
support-agent (root span)
├─ model call  prompt: "Where is order 1042?"
│              completion: lookup_order(1042)
├─ tool call   lookup_order(1042) -> {"status":"pending"}
└─ tool call   lookup_order(1042) -> {"status":"pending"}
```

In a flat request list, the repeat is two similar rows with no parent. In the tree, the same tool span appears twice under one root.

The [concepts page](https://mcpd.sh/docs/concepts) defines traces and spans, and [full-text search over payloads](https://mcpd.sh/docs/searching) finds such a run by what the model said.

Where a tool sits decides how it fails. [RelayPlane's comparison](https://relayplane.com/blog/helicone-vs-langfuse-2026) states it directly: "A proxy sits in the request path; an SDK or OTLP exporter doesn't." A slow or down proxy therefore slows or breaks the model call itself.

[mcpd prices each step](https://mcpd.sh/docs/cost) once at ingest from a price book. An unknown model has no cost, not a cost of zero.

## Langfuse vs Helicone: which one covers evaluation, prompts and datasets?

Langfuse covers evaluation and datasets in more depth than Helicone, and both tools handle prompt versioning.

| | Langfuse | Helicone |
| --- | --- | --- |
| Evaluation | First-class: datasets, scorers, runs | Basic eval scoring |
| Datasets | Built in | Limited |
| Status | Still shipping | Maintenance mode since March 2026 |

[Promtable lists Langfuse's evaluation](https://promtable.com/compare/langfuse-vs-helicone) as first-class, built around datasets, scorers and runs, and it adds offline and online evaluation. Helicone is listed with basic eval scoring and limited datasets.

Whichever tool you pick, keep machine scores and human feedback as separate signals. Averaging them into one number hides which of the two moved.

## Can you self-host Langfuse and Helicone, and under which licence?

Yes, you can self-host both, and Langfuse's licence is MIT, according to [Promtable's comparison](https://promtable.com/compare/langfuse-vs-helicone).

| | Langfuse | Helicone |
| --- | --- | --- |
| Self-host | Yes | Yes |
| Licence | MIT | Open source |
| Data in | SDK or OpenTelemetry | Base URL change to a proxy |
| Status | Still shipping | Maintenance mode since March 2026 |

[Prefactor's comparison](https://prefactor.tech/compare/helicone-vs-langfuse) describes them as "open-source tools you can self-host" for logging, cost tracking and prompt versioning.

The two deployments sit in different places. Helicone's setup is a base URL change that routes calls through a proxy, so a self-hosted copy sits in your agent's request path.

Langfuse takes spans from an SDK or OpenTelemetry, so your model calls don't pass through it.

Because Helicone takes no new cloud sign-ups, running it yourself is the only route to a new Helicone deployment. That suits teams already routing calls through its proxy who accept a project in maintenance mode.

- **Langfuse**: teams that want an MIT-licensed tracing store outside the request path fit Langfuse.

## Can you move between Langfuse and Helicone without re-instrumenting?

Yes, you can move between the two without re-instrumenting if your agent emits OpenTelemetry spans and a forwarder picks the destination.

The native routes differ. [Promtable's comparison](https://promtable.com/compare/langfuse-vs-helicone) gives Helicone's own setup as a base URL change to a proxy, while Langfuse takes SDK wrapped calls or OpenTelemetry. Standard OpenTelemetry spans remove that difference.

1. Emit standard attributes: use `gen_ai.*` or OpenInference `llm.*` names, as the [integration guide](https://mcpd.sh/docs/integrating) describes. Drop any proxy base URL override at this point, or requests will still route through it.
2. Point the exporter at mcpd. Create a project key at [mcpd.sh/app](https://mcpd.sh/app) first, and keep the protocol on HTTP:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

3. Forward to Langfuse: choose its preset in mcpd, send one run, and check that the nested spans arrive.
4. Check any other destination before you switch: a forwarder can only send spans to a backend that accepts OTLP, and Helicone's own setup is a proxy base URL change.
5. Carry state over: export prompts and feedback before you close either account, because spans don't contain them. The [OpenTelemetry docs](https://mcpd.sh/docs/opentelemetry) list the accepted attributes.

## Frequently asked questions

### Which is better, Langfuse or Helicone?

Langfuse suits most new projects. It's MIT-licensed and records nested spans through SDKs or OpenTelemetry, while Helicone logs requests as a proxy in the request path.

### How much do Langfuse and Helicone cost?

Plan names and unit limits change, so check them on each vendor's own pricing page before you commit.

### Can I run both at once to compare them?

Only if each destination accepts OTLP. A forwarder can send the same OpenTelemetry spans to two OTLP endpoints, so check each vendor's docs before you rely on it.

## Settle Langfuse vs Helicone with your own traces

If you work alone, send a first trace today. Sign up at the hosted version, point `OTEL_EXPORTER_OTLP_ENDPOINT` at `https://api.mcpd.sh` and read a run within minutes, with no cluster to run. The [quickstart](https://mcpd.sh/docs/quickstart) walks through the same steps.

If you need a hosted account on the other side of the comparison, open it with Langfuse.

On a platform team, check retention, redaction, access control and a cost ceiling before you commit. In mcpd, [redaction runs before the write](https://mcpd.sh/docs/security) (modes: drop, mask, partial, hash), so a secret is never stored and then deleted.

The same security page covers keys, roles and single sign-on. Hosted and self-hosted are the same free product.

Instrument once with OpenTelemetry and open one failing run in mcpd. Then forward the same spans to any backend that accepts OTLP and compare views with your own data. You can leave at any point, because OpenTelemetry comes in and OTLP goes out.

## Sources

[Langfuse vs Helicone: which LLM observability platform wins…](https://promtable.com/compare/langfuse-vs-helicone) · [Helicone vs Langfuse (2026): LLM Observability Compared…](https://relayplane.com/blog/helicone-vs-langfuse-2026) · [Langfuse vs Helicone - aichitect.dev](https://www.aichitect.dev/compare/langfuse/helicone) · [Helicone vs Langfuse: Which to Choose (2026) | Prefactor](https://prefactor.tech/compare/helicone-vs-langfuse) · [OpenTelemetry integration - Langfuse](https://langfuse.com/docs/opentelemetry/get-started) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [Privacy · mcpd](https://mcpd.sh/docs/security)
