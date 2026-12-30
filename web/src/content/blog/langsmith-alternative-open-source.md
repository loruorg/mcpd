---
description: "Open source LangSmith alternatives by licence: Langfuse is MIT, Opik, Laminar, MLflow and mcpd are Apache-2.0, Phoenix is source-available. How to migrate."
faq:
  - answer: "Langfuse (MIT, except its ee folders), Comet Opik, Laminar, MLflow, OpenLLMetry and mcpd (all Apache-2.0). Arize Phoenix is source-available under Elastic License 2.0."
    question: "Which open source LangSmith alternatives are there?"
  - answer: "Not by the OSI definition. You can read and self-host the code under Elastic License 2.0. If your policy requires an OSI-approved licence, pick from the other tools."
    question: "Does Arize Phoenix count as open source?"
  - answer: "No. Self-hosting LangSmith needs an Enterprise contract. Langfuse, Opik, Laminar, MLflow, OpenLLMetry and mcpd run on your own infrastructure with no plan to buy."
    question: "Is self-hosted LangSmith free?"
  - answer: "Yes, when the new tool reads the attributes your spans already carry. mcpd reads gen_ai.* and llm.*, so you change only the exporter endpoint and key."
    question: "Can I keep my OpenTelemetry instrumentation when I leave LangSmith?"
  - answer: "Only if the tool sits in the request path or blocks while exporting. mcpd proxies no model traffic, so if it is unreachable the agent carries on."
    question: "Will tracing slow my agent down?"
image: /blog/langsmith-alternative-open-source/featured-67acb4e34d25.webp
image_alt: A back view of a person at a multi-monitor desk working with hardware and software in a tech-filled room.
publishDate: "2026-11-19"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/langsmith-alternative-open-source#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q115305900\",\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]}],\"datePublished\":\"2026-11-19\",\"description\":\"Open source LangSmith alternatives by licence: Langfuse is MIT, Opik, Laminar, MLflow and mcpd are Apache-2.0, Phoenix is source-available. How to migrate.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Langfuse (MIT, except its ee folders), Comet Opik, Laminar, MLflow, OpenLLMetry and mcpd (all Apache-2.0). Arize Phoenix is source-available under Elastic License 2.0.\"},\"name\":\"Which open source LangSmith alternatives are there?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Not by the OSI definition. You can read and self-host the code under Elastic License 2.0. If your policy requires an OSI-approved licence, pick from the other tools.\"},\"name\":\"Does Arize Phoenix count as open source?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. Self-hosting LangSmith needs an Enterprise contract. Langfuse, Opik, Laminar, MLflow, OpenLLMetry and mcpd run on your own infrastructure with no plan to buy.\"},\"name\":\"Is self-hosted LangSmith free?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes, when the new tool reads the attributes your spans already carry. mcpd reads gen_ai.* and llm.*, so you change only the exporter endpoint and key.\"},\"name\":\"Can I keep my OpenTelemetry instrumentation when I leave LangSmith?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Only if the tool sits in the request path or blocks while exporting. mcpd proxies no model traffic, so if it is unreachable the agent carries on.\"},\"name\":\"Will tracing slow my agent down?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q334661\",\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\",\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\",\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q978185\",\"@type\":\"Thing\",\"description\":\"programming language, superset of JavaScript that compiles to JavaScript\",\"name\":\"TypeScript\",\"sameAs\":[\"https://en.wikipedia.org/wiki/TypeScript\",\"https://www.wikidata.org/wiki/Q978185\",\"https://www.google.com/search?kgmid=/m/0n50hxv\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q104835286\",\"@type\":\"Thing\",\"description\":\"software license published by Elastic\",\"name\":\"Elastic License\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q104835286\"]}],\"name\":\"Open source LangSmith alternatives: How to choose\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/qoYkHyZFYyD0ScERTddTU7vCyz0Aswa_.webp\"},\"url\":\"https://mcpd.sh/blog/langsmith-alternative-open-source\"},{\"@id\":\"https://mcpd.sh/blog/langsmith-alternative-open-source#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"},{\"@id\":\"https://www.wikidata.org/wiki/Q115305900\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"phoenix/LICENSE at main · Arize-ai/phoenix\",\"url\":\"https://github.com/Arize-ai/phoenix/blob/main/LICENSE\"},{\"@type\":\"CreativeWork\",\"name\":\"langfuse/LICENSE at main · langfuse/langfuse\",\"url\":\"https://github.com/langfuse/langfuse/blob/main/LICENSE\"},{\"@type\":\"CreativeWork\",\"name\":\"LangSmith Alternatives: The Best Open Source Options (2026)\",\"url\":\"https://openobserve.ai/blog/langsmith-alternatives/\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"Forwarding · mcpd\",\"url\":\"https://mcpd.sh/docs/forwarding\"},{\"@type\":\"CreativeWork\",\"name\":\"Apache License, Version 2.0\",\"url\":\"https://www.apache.org/licenses/LICENSE-2.0\"},{\"@type\":\"CreativeWork\",\"name\":\"OSI Approved Licenses\",\"url\":\"https://opensource.org/licenses\"},{\"@type\":\"CreativeWork\",\"name\":\"Elastic License 2.0\",\"url\":\"https://www.elastic.co/licensing/elastic-license\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd security documentation\",\"url\":\"https://mcpd.sh/docs/security\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd operations guide\",\"url\":\"https://mcpd.sh/docs/operations\"},{\"@type\":\"CreativeWork\",\"name\":\"Evaluation · mcpd\",\"url\":\"https://mcpd.sh/docs/evaluation\"},{\"@type\":\"CreativeWork\",\"name\":\"Evaluation · mcpd\",\"url\":\"https://mcpd.sh/docs/testing\"},{\"@type\":\"CreativeWork\",\"name\":\"Alerting · mcpd\",\"url\":\"https://mcpd.sh/docs/alerting\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenLLMetry LICENSE\",\"url\":\"https://github.com/traceloop/openllmetry/blob/main/LICENSE\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"Integrating · mcpd\",\"url\":\"https://mcpd.sh/docs/integrating\"}],\"dateModified\":\"2026-11-19\",\"datePublished\":\"2026-11-19\",\"description\":\"Open source LangSmith alternatives by licence: Langfuse is MIT, Opik, Laminar, MLflow and mcpd are Apache-2.0, Phoenix is source-available. How to migrate.\",\"headline\":\"Open source LangSmith alternatives: How to choose\",\"image\":\"https://api.birchseek.com/m/qoYkHyZFYyD0ScERTddTU7vCyz0Aswa_.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/langsmith-alternative-open-source#webpage\"},\"keywords\":[\"langsmith alternative open source\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/langsmith-alternative-open-source#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q334661\"},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\"},{\"@id\":\"https://www.wikidata.org/wiki/Q364\"},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\"},{\"@id\":\"https://www.wikidata.org/wiki/Q978185\"},{\"@id\":\"https://www.wikidata.org/wiki/Q104835286\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1350},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology company, a subsidiary of Alphabet Inc.\",\"name\":\"Google\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Google\",\"https://www.wikidata.org/wiki/Q95\",\"https://www.google.com/search?kgmid=/m/045c7b\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"creation or optimization of a prompt to be given to an artificial intelligence model\",\"name\":\"Prompt engineering\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Prompt_engineering\",\"https://www.wikidata.org/wiki/Q108941486\",\"https://www.google.com/search?kgmid=/g/11p6kpgt_n\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"artificial intelligence tool for code autocompletion\",\"name\":\"GitHub Copilot\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub_Copilot\",\"https://www.wikidata.org/wiki/Q107435063\",\"https://www.google.com/search?kgmid=/g/11q83qbj3d\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"Chinese artificial intelligence company\",\"name\":\"DeepSeek\",\"sameAs\":[\"https://en.wikipedia.org/wiki/DeepSeek\",\"https://www.wikidata.org/wiki/Q131577453\",\"https://www.google.com/search?kgmid=/g/11wvrb0s91\"]},{\"@type\":\"Thing\",\"description\":\"French AI company\",\"name\":\"Mistral AI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Mistral_AI\",\"https://www.wikidata.org/wiki/Q119718658\",\"https://www.google.com/search?kgmid=/g/11kqf7g_rz\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - langsmith alternative
  - open source
  - llm observability
  - self-hosting
  - opentelemetry
  - ai agents
title: "LangSmith alternative open source: How to choose"
updatedDate: "2026-12-30"
---

If you want an open source LangSmith alternative you can host yourself, start with the licence. Langfuse is MIT apart from its `ee` folders. Opik, Laminar, MLflow, OpenLLMetry and mcpd are Apache-2.0. Arize Phoenix is Elastic License 2.0, which is source-available. After that, look at what has to run before the first trace, and whether you can move without re-instrumenting.

## What counts as open source here?

![Illustration for What counts as an open source LangSmith alternative?](/blog/langsmith-alternative-open-source/image-1-7b9e8597cc03.webp)

The Open Source Initiative keeps the [list of approved licences](https://opensource.org/licenses). Elastic License 2.0 isn't on it.

A README badge names one licence, while a repository can carry several, so read the LICENSE file in the root and in any subfolder. [Langfuse's](https://github.com/langfuse/langfuse/blob/main/LICENSE) begins "Portions of this software are licensed as follows": most of it is MIT, and the `ee` directories sit under a separate licence. [Phoenix's](https://github.com/Arize-ai/phoenix/blob/main/LICENSE) is [Elastic License 2.0](https://www.elastic.co/licensing/elastic-license), which says you may not provide the software to third parties as a hosted or managed service that gives users access to any substantial set of its features.

These are Apache-2.0 per their licence files: [Comet Opik](https://github.com/comet-ml/opik/blob/main/LICENSE), [Laminar](https://github.com/lmnr-ai/lmnr/blob/main/LICENSE.md), [MLflow](https://github.com/mlflow/mlflow/blob/master/LICENSE.txt), [OpenLLMetry](https://github.com/traceloop/openllmetry/blob/main/LICENSE) and [mcpd](https://github.com/loruorg/mcpd/blob/main/LICENSE).

To self-host for your own team, all of them work. To redistribute or resell, [Apache-2.0](https://www.apache.org/licenses/LICENSE-2.0) and MIT allow it, and Elastic License 2.0 does not allow a managed service.

## What does staying on LangSmith cost?

[OpenObserve's comparison](https://openobserve.ai/blog/langsmith-alternatives/) says "LangSmith is a closed platform, self-hosting is an Enterprise-only arrangement, and per-seat billing applies to every engineer you add."

As of December 2026, the free Developer plan has one seat and 5,000 base traces a month, kept 14 days. Plus is $39 per seat with 10,000 base traces, and $0.005 for each one after that. Self-hosting and custom SSO need Enterprise. If those terms are fine for your team, you may not need to move.

## Which alternative fits your team?

| Constraint | Solo operator | Platform team | Stay on LangSmith |
| --- | --- | --- | --- |
| Storage | One SQLite file | Postgres or ClickHouse | Hosted |
| Data residency | Your machine | Your cluster | Self-hosting is Enterprise-only |
| Self-hosting effort | No account, no database | A cluster to run | An Enterprise arrangement |
| Licence | Apache-2.0 (mcpd) | Apache-2.0 (mcpd) | Closed platform |

Look at where the tool sits. A gateway carries every model request, so its outage is your agent's outage. An SDK runs inside your process, so its blocking calls and exceptions are yours. A daemon that receives OpenTelemetry sits beside the agent: [nothing travels through mcpd](https://github.com/loruorg/mcpd) to reach a model.

Then check that it covers the languages and frameworks your agents use, and read its latest release notes and commit activity for signs of maintenance mode or a change of owner.

## What does self-hosting involve?

Ask three questions of each candidate:

| Question | What to look up | mcpd |
| --- | --- | --- |
| Which storage backend? | The database named in the install docs | SQLite file by default |
| What runs before the first trace? | Every service in the compose file or chart | One binary |
| Is any feature missing from the self-hosted build? | Folders or docs marked enterprise or cloud-only | Nothing |

A tool that needs a database cluster, a queue and an object store is a small platform you'll have to run.

To try mcpd, `docker run --rm -p 4317:4317 ghcr.io/loruorg/mcpd demo` starts it with sample runs at `http://localhost:4317`. You can also build it from source with Rust and Node:

```shell
make build
./target/release/mcpd demo
```

Storage is a SQLite file by default, with Postgres or ClickHouse for a team ([operations guide](https://mcpd.sh/docs/operations)). Start it with `--accounts` on your own cluster and you get accounts, SSO, SCIM, quotas and an audit log, with no separate enterprise build. With no keys set, ingest and reads are open, so [set keys](https://mcpd.sh/docs/security) before anyone else can reach the daemon.

## How do you migrate?

1. Keep your instrumentation, if it emits OpenTelemetry `gen_ai.*` or OpenInference `llm.*` attributes. mcpd [reads both](https://mcpd.sh/docs/opentelemetry), over OTLP, Zipkin or Jaeger.

2. Create a project and a key at [mcpd.sh/app](https://mcpd.sh/app), or run the daemon yourself.

3. Set the two standard variables, and add the key through `OTEL_EXPORTER_OTLP_HEADERS` in the format the OpenTelemetry guide gives:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

4. Do the same for services in other languages. A TypeScript service on the OpenTelemetry Node SDK picks up the same variables. A Go service uses `OTEL_EXPORTER_OTLP_PROTOCOL=http/protobuf`, which mcpd also accepts. If the first run never appears, check the protocol value before the key.

5. If you run the daemon yourself, [forward](https://mcpd.sh/docs/forwarding) what it stores to your current tool while you compare them. There are presets for LangSmith, Langfuse, Phoenix and Braintrust. You can leave mcpd the same way.

The first run appears a few seconds after it finishes, as a waterfall of model calls and tool calls. Each step has the exact prompt and completion, the tokens and the cost.

## What should you compare in cost tracking and evaluation?

| Question | mcpd | Ask of any other tool |
| --- | --- | --- |
| Where is cost priced? | Once, at ingest, per step | At ingest, on read, or in a gateway? |
| What if the model is unknown? | No cost, not zero | Zero, a guess, or blank? |
| Machine scores and human feedback | Two signals, never averaged | One blended number or two? |
| Deterministic checks | Never call a model | Does every scorer call an LLM? |
| Alerts on cost or loops | Monitors latch, fire once | Does it re-fire every interval? |

Pricing at ingest means a later price change doesn't rewrite the cost of old runs. The unknown-model case matters because [a blank](https://mcpd.sh/docs/cost) can be found and fixed, while a false zero sits quietly in your totals. Ask about cached tokens and pricing tiers too.

In mcpd, [deterministic scorers](https://mcpd.sh/docs/evaluation) such as `no_tool_loop`, `cost_budget` and `json_valid` never call a model, and a model can also act as the judge. The [testing guide](https://mcpd.sh/docs/testing) covers datasets built from production runs and experiments that compare two versions. [Monitors](https://mcpd.sh/docs/alerting) check `error_rate`, `latency_p95`, `cost`, `score_mean` and `trace_count` every 60 s on a daemon you run, and call your webhook.

If a refund agent repeats the same lookup, `no_tool_loop` marks each looping run and the cost monitor fires once. You then [search by what the model said](https://mcpd.sh/docs/searching) to open the first bad run.

## Frequently asked questions

### Which open source LangSmith alternatives are there?

Langfuse (MIT, except its ee folders), Comet Opik, Laminar, MLflow, OpenLLMetry and mcpd (all Apache-2.0). Arize Phoenix is source-available under Elastic License 2.0.

### Does Arize Phoenix count as open source?

Not by the OSI definition. You can read and self-host the code under Elastic License 2.0. If your policy requires an OSI-approved licence, pick from the other tools.

### Is self-hosted LangSmith free?

No. Self-hosting LangSmith needs an Enterprise contract. Langfuse, Opik, Laminar, MLflow, OpenLLMetry and mcpd run on your own infrastructure with no plan to buy.

### Can I keep my OpenTelemetry instrumentation when I leave LangSmith?

Yes, when the new tool reads the attributes your spans already carry. mcpd reads `gen_ai.*` and `llm.*`, so you change only the exporter endpoint and key.

### Will tracing slow my agent down?

Only if the tool sits in the request path or blocks while exporting. mcpd proxies no model traffic, so if it is unreachable the agent carries on.

## Where to start

Point your agent at the hosted version or your own daemon, open one run, and compare it with the same run in LangSmith. The [quickstart](https://mcpd.sh/docs/quickstart) covers both routes.

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

For each other tool on your shortlist, open its licence file and write down what must be running before its first trace.

## Sources

[langfuse/LICENSE at main · langfuse/langfuse](https://github.com/langfuse/langfuse/blob/main/LICENSE) · [phoenix/LICENSE at main · Arize-ai/phoenix](https://github.com/Arize-ai/phoenix/blob/main/LICENSE) · [Elastic License 2.0](https://www.elastic.co/licensing/elastic-license) · [LangSmith Alternatives: The Best Open Source Options (2026)](https://openobserve.ai/blog/langsmith-alternatives/) · [mcpd operations guide](https://mcpd.sh/docs/operations) · [Evaluation · mcpd](https://mcpd.sh/docs/testing)

Facts checked on 30 December 2026 against 6 sources.
