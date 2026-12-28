---
description: "Langfuse vs Helicone for multi-step agents: Langfuse traces nested spans outside the request path, Helicone logs each request through a proxy. Prices compared."
faq:
  - answer: "Langfuse suits most new projects. It records nested spans through SDKs or OpenTelemetry, while Helicone logs requests as a proxy in the request path."
    question: "Which is better, Langfuse or Helicone?"
  - answer: "As of December 2026, Langfuse Cloud is free for 50,000 units a month, then $29 (Core) or $199 (Pro) with 100,000 units. Helicone is free for 10,000 requests, then $79 (Pro) or $799 (Team) plus usage. Both can be self-hosted."
    question: "How much do Langfuse and Helicone cost?"
  - answer: "Yes. A forwarder can send one stream of spans to both. mcpd has a preset for each, and it sends Helicone the model calls only, since Helicone logs requests."
    question: "Can I run both at once to compare them?"
image: /blog/langfuse-vs-helicone/featured-2979e64fb017.webp
image_alt: "Illustration for Langfuse vs Helicone: Which fits a multi-step agent?"
publishDate: "2026-12-03"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/langfuse-vs-helicone#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q11189\",\"@type\":\"Thing\",\"description\":\"computer server that makes and receives requests on behalf of a user\",\"name\":\"Proxy server\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Proxy_server\",\"https://www.wikidata.org/wiki/Q11189\",\"https://www.google.com/search?kgmid=/m/0kjbp\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\",\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]}],\"datePublished\":\"2026-12-03\",\"description\":\"Langfuse vs Helicone for multi-step agents: Langfuse traces nested spans outside the request path, Helicone logs each request through a proxy. Prices compared.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Langfuse suits most new projects. It records nested spans through SDKs or OpenTelemetry, while Helicone logs requests as a proxy in the request path.\"},\"name\":\"Which is better, Langfuse or Helicone?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"As of December 2026, Langfuse Cloud is free for 50,000 units a month, then $29 (Core) or $199 (Pro) with 100,000 units. Helicone is free for 10,000 requests, then $79 (Pro) or $799 (Team) plus usage. Both can be self-hosted.\"},\"name\":\"How much do Langfuse and Helicone cost?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes. A forwarder can send one stream of spans to both. mcpd has a preset for each, and it sends Helicone the model calls only, since Helicone logs requests.\"},\"name\":\"Can I run both at once to compare them?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1130645\",\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q334661\",\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]}],\"name\":\"Langfuse vs Helicone: Which fits a multi-step agent?\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/HOiajZaVVd5zjCFeOmZQyuZ-R-CKY6Tc.webp\"},\"url\":\"https://mcpd.sh/blog/langfuse-vs-helicone\"},{\"@id\":\"https://mcpd.sh/blog/langfuse-vs-helicone#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q11189\"},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Langfuse vs Helicone - aichitect.dev\",\"url\":\"https://www.aichitect.dev/compare/langfuse/helicone\"},{\"@type\":\"CreativeWork\",\"name\":\"Helicone vs Langfuse: Which to Choose (2026) | Prefactor\",\"url\":\"https://prefactor.tech/compare/helicone-vs-langfuse\"},{\"@type\":\"CreativeWork\",\"name\":\"Helicone vs Langfuse (2026): LLM Observability Compared, Honestly\",\"url\":\"https://relayplane.com/blog/helicone-vs-langfuse-2026\"},{\"@type\":\"CreativeWork\",\"name\":\"Langfuse vs Helicone: which LLM observability platform wins in 2026?\",\"url\":\"https://promtable.com/compare/langfuse-vs-helicone\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry integration - Langfuse\",\"url\":\"https://langfuse.com/docs/opentelemetry/get-started\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/security\"}],\"dateModified\":\"2026-12-03\",\"datePublished\":\"2026-12-03\",\"description\":\"Langfuse vs Helicone for multi-step agents: Langfuse traces nested spans outside the request path, Helicone logs each request through a proxy. Prices compared.\",\"headline\":\"Langfuse vs Helicone: Which fits a multi-step agent?\",\"image\":\"https://api.birchseek.com/m/HOiajZaVVd5zjCFeOmZQyuZ-R-CKY6Tc.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/langfuse-vs-helicone#webpage\"},\"keywords\":[\"langfuse vs helicone\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/langfuse-vs-helicone#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1130645\"},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"},{\"@id\":\"https://www.wikidata.org/wiki/Q334661\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":725},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - langfuse
  - helicone
  - llm observability
  - opentelemetry
  - agent tracing
  - llm proxy
title: "Langfuse vs Helicone: Which fits a multi-step agent?"
---

For a multi-step agent, choose Langfuse. It records nested spans, so you can see which step caused which call, and it stays out of the request path. Helicone is a proxy that logs one row per request. [Prefactor's comparison](https://prefactor.tech/compare/helicone-vs-langfuse) also reports that Helicone has been in maintenance mode since March 2026.

If you instrument with OpenTelemetry, the backend is an endpoint setting, and you can change your mind later.

## How do they compare?

![Illustration for Langfuse vs Helicone: what is the status of each project?](/blog/langfuse-vs-helicone/image-1-2116c23d691f.webp)

| | Langfuse | Helicone |
| --- | --- | --- |
| Status | Shipping under ClickHouse | Maintenance mode since March 2026, per Prefactor |
| Data in | SDK or OpenTelemetry | Base URL change to a proxy |
| Evaluation | First-class: datasets, scorers, runs | Basic eval scoring |
| Datasets | Built in | Limited |
| Self-host | Yes | Yes |
| Licence | MIT, except its `ee/` folders | Apache-2.0 |

[aichitect.dev](https://www.aichitect.dev/compare/langfuse/helicone) dates the ClickHouse acquisition to January 2026. The evaluation and dataset rows come from [Promtable's comparison](https://promtable.com/compare/langfuse-vs-helicone). Both tools handle prompt versioning.

Prefactor says Helicone takes no new cloud sign-ups, although its pricing page still listed plans in December 2026. Check before you plan a new project on the hosted version. An existing deployment that already routes through the proxy can keep logging while you plan a move.

## What does a trace tree show that a request log doesn't?

Which step caused the call. In this example trace, a support agent asks about order 1042 and then calls the same tool twice:

```text
support-agent (root span)
├─ model call  prompt: "Where is order 1042?"
│              completion: lookup_order(1042)
├─ tool call   lookup_order(1042) -> {"status":"pending"}
└─ tool call   lookup_order(1042) -> {"status":"pending"}
```

In a flat request list, the repeat is two similar rows with no parent. In the tree, the same tool span appears twice under one root. The [concepts page](https://mcpd.sh/docs/concepts) defines traces and spans.

## What happens when each one fails?

[RelayPlane's comparison](https://relayplane.com/blog/helicone-vs-langfuse-2026) puts it this way: "A proxy sits in the request path; an SDK or OTLP exporter doesn't." A slow Helicone proxy slows the model call, and that includes a copy you host yourself. With Langfuse, an outage costs you traces.

## Can you move between them without re-instrumenting?

Yes, if your agent emits OpenTelemetry spans.

1. Use `gen_ai.*` or OpenInference `llm.*` attribute names, as the [integration guide](https://mcpd.sh/docs/integrating) describes. Remove any proxy base URL, or requests will still route through it.
2. Point the exporter at Langfuse directly, or at a forwarder that can send to several places. [Langfuse's OTLP endpoint](https://langfuse.com/docs/opentelemetry/get-started) is HTTP, so a gRPC exporter needs a collector or a protocol change. To use mcpd as the forwarder, run your own daemon and use its address and key here:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

3. In the daemon's config you can [forward](https://mcpd.sh/docs/forwarding) with a Langfuse preset, a Helicone preset, or both. The Helicone one uses Helicone's logging API, so your model calls stay direct.
4. Export prompts and feedback before you close either account, because spans don't contain them.

mcpd is also a place to read the traces. It has [full-text search](https://mcpd.sh/docs/searching) over prompts and completions, [prices each step](https://mcpd.sh/docs/cost) once at ingest, and [redacts before the write](https://mcpd.sh/docs/security).

## Frequently asked questions

### Which is better, Langfuse or Helicone?

Langfuse suits most new projects. It records nested spans through SDKs or OpenTelemetry, while Helicone logs requests as a proxy in the request path.

### How much do Langfuse and Helicone cost?

As of December 2026, Langfuse Cloud is free for 50,000 units a month, then $29 (Core) or $199 (Pro) with 100,000 units. Helicone is free for 10,000 requests, then $79 (Pro) or $799 (Team) plus usage. Both can be self-hosted.

### Can I run both at once to compare them?

Yes. A forwarder can send one stream of spans to both. mcpd has a preset for each, and it sends Helicone the model calls only, since Helicone logs requests.

## Test with your own traces

Take one failing run, send it to both, and see which view explains it. The [mcpd quickstart](https://mcpd.sh/docs/quickstart) covers the exporter setup.

## Sources

[Langfuse vs Helicone: which LLM observability platform wins…](https://promtable.com/compare/langfuse-vs-helicone) · [Helicone vs Langfuse (2026): LLM Observability Compared…](https://relayplane.com/blog/helicone-vs-langfuse-2026) · [Langfuse vs Helicone - aichitect.dev](https://www.aichitect.dev/compare/langfuse/helicone) · [Helicone vs Langfuse: Which to Choose (2026) | Prefactor](https://prefactor.tech/compare/helicone-vs-langfuse) · [OpenTelemetry integration - Langfuse](https://langfuse.com/docs/opentelemetry/get-started) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [Privacy · mcpd](https://mcpd.sh/docs/security)
