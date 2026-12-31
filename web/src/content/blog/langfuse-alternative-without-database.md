---
description: "mcpd is a Langfuse alternative without a database server: one static binary that writes to a SQLite file. How to send a first trace and run both tools."
faq:
  - answer: "One file is enough to start. Postgres or ClickHouse are optional once a team outgrows it, and the operations guide covers the move."
    question: "Is a SQLite file enough for a team, or do I need a database?"
  - answer: "Yes, from a daemon you run. Langfuse is one of the forwarding presets, so you can run both side by side and leave your instrumentation unchanged."
    question: "Can mcpd forward traces to Langfuse while I try it?"
  - answer: "No. mcpd is a daemon beside your agent and doesn't call models for you. If it is slow or down, your agent isn't slowed or broken."
    question: "Do I need a model proxy or gateway to use mcpd?"
  - answer: "Self-hosting is free, with every feature. Use the image ghcr.io/loruorg/mcpd, the Helm chart oci://ghcr.io/loruorg/charts/mcpd, or the binary from curl -fsSL https://mcpd.sh/install.sh | sh. The hosted version is free up to 100,000 events a month, and paid plans start at $49."
    question: "Is mcpd paid, and how do I install it?"
image: /blog/langfuse-alternative-without-database/featured-ebcf7510244d.webp
image_alt: Illustration for How to run a Langfuse alternative without a database
publishDate: "2026-11-30"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/langfuse-alternative-without-database#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q107381745\",\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q141164091\",\"@type\":\"Organization\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]}],\"datePublished\":\"2026-11-30\",\"description\":\"mcpd is a Langfuse alternative without a database server: one static binary that writes to a SQLite file. How to send a first trace and run both tools.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"One file is enough to start. Postgres or ClickHouse are optional once a team outgrows it, and the operations guide covers the move.\"},\"name\":\"Is a SQLite file enough for a team, or do I need a database?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes, from a daemon you run. Langfuse is one of the forwarding presets, so you can run both side by side and leave your instrumentation unchanged.\"},\"name\":\"Can mcpd forward traces to Langfuse while I try it?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. mcpd is a daemon beside your agent and doesn't call models for you. If it is slow or down, your agent isn't slowed or broken.\"},\"name\":\"Do I need a model proxy or gateway to use mcpd?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Self-hosting is free, with every feature. Use the image ghcr.io/loruorg/mcpd, the Helm chart oci://ghcr.io/loruorg/charts/mcpd, or the binary from curl -fsSL https://mcpd.sh/install.sh | sh. The hosted version is free up to 100,000 events a month, and paid plans start at $49.\"},\"name\":\"Is mcpd paid, and how do I install it?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1130645\",\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\",\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q17052116\",\"@type\":\"Organization\",\"description\":\"American cloud infrastructure provider\",\"name\":\"DigitalOcean\",\"sameAs\":[\"https://en.wikipedia.org/wiki/DigitalOcean\",\"https://www.wikidata.org/wiki/Q17052116\",\"https://www.google.com/search?kgmid=/m/0wyqzs4\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q334661\",\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q22661306\",\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\",\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2136322\",\"@type\":\"Thing\",\"description\":\"NoSQL database management software\",\"name\":\"Redis\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Redis\",\"https://www.wikidata.org/wiki/Q2136322\",\"https://www.google.com/search?kgmid=/m/09gnj_f\"]}],\"name\":\"How to run a Langfuse alternative without a database\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/VZSqMGu_h-gZ5y15izaaeonCOhPov2bn.webp\"},\"url\":\"https://mcpd.sh/blog/langfuse-alternative-without-database\"},{\"@id\":\"https://mcpd.sh/blog/langfuse-alternative-without-database#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q107381745\"},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"},{\"@id\":\"https://www.wikidata.org/wiki/Q141164091\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"9 Best Langfuse Alternatives for LLM Observability in 2027\",\"url\":\"https://www.digitalocean.com/resources/articles/langfuse-alternatives\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh\"},{\"@type\":\"CreativeWork\",\"name\":\"Arize Phoenix repository, LICENSE\",\"url\":\"https://github.com/Arize-ai/phoenix/blob/main/LICENSE\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"Langfuse alternative\",\"url\":\"https://www.cekura.ai/blogs/langfuse-alternative\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd repository\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"Running it · mcpd\",\"url\":\"https://mcpd.sh/docs/operations\"},{\"@type\":\"CreativeWork\",\"name\":\"Langfuse alternatives: Top 5 competitors compared (2026)\",\"url\":\"https://www.braintrust.dev/articles/langfuse-alternatives-2026\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh/\"},{\"@type\":\"CreativeWork\",\"name\":\"Forwarding · mcpd\",\"url\":\"https://mcpd.sh/docs/forwarding\"}],\"dateModified\":\"2026-11-30\",\"datePublished\":\"2026-11-30\",\"description\":\"mcpd is a Langfuse alternative without a database server: one static binary that writes to a SQLite file. How to send a first trace and run both tools.\",\"headline\":\"How to run a Langfuse alternative without a database\",\"image\":\"https://api.birchseek.com/m/VZSqMGu_h-gZ5y15izaaeonCOhPov2bn.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/langfuse-alternative-without-database#webpage\"},\"keywords\":[\"langfuse alternative without database\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/langfuse-alternative-without-database#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1130645\"},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\"},{\"@id\":\"https://www.wikidata.org/wiki/Q17052116\"},{\"@id\":\"https://www.wikidata.org/wiki/Q334661\"},{\"@id\":\"https://www.wikidata.org/wiki/Q22661306\"},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2136322\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1185},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"AI-based tool made by Anthropic\",\"name\":\"Claude Code\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_Code\",\"https://www.wikidata.org/wiki/Q138457287\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - langfuse
  - llm observability
  - opentelemetry
  - sqlite
  - self-hosting
  - ai agents
title: How to run a Langfuse alternative without a database
updatedDate: "2026-12-31"
---

[mcpd](https://mcpd.sh) is a Langfuse alternative that needs no database server. It is one static binary with storage and the web interface built in, and it [writes to a single SQLite file](https://mcpd.sh/blog/agent-observability-sqlite) by default. [DigitalOcean's comparison](https://www.digitalocean.com/resources/articles/langfuse-alternatives) counts what a production self-hosted Langfuse runs: two application containers plus Postgres, ClickHouse, Redis and object storage.

That matters when your agent loops on a tool call in production and you want to read that run today, before anyone stands up a cluster.

## Which services does a production Langfuse deployment run?

![Illustration for Which services does a production Langfuse deployment run?](/blog/langfuse-alternative-without-database/image-1-cd2d387c1934.webp)

1. Web container
2. Worker container
3. Postgres
4. ClickHouse
5. Redis
6. Object storage

[Cekura's roundup](https://www.cekura.ai/blogs/langfuse-alternative) counts the last four as "four stateful services". Each needs its own disk, its own backup, its own upgrade step and a plan for the day it fills up or goes down.

Langfuse also changed hands. Cekura gives the sequence: ClickHouse bought it in January 2026, alerts and code evaluators arrived mid-year, and v4 followed in August. The core is still MIT licensed, and the service list is the same whichever release you run.

## How does mcpd compare?

| | Langfuse | mcpd |
| --- | --- | --- |
| Licence | MIT (core) | Apache-2.0 |
| What must be running | Web and worker containers, Postgres, ClickHouse, Redis, object storage | One static binary |
| Default storage | Postgres, ClickHouse and object storage | One SQLite file |
| Database to stand up first | Yes | No |

The SQLite file suits one instance. When a team outgrows it, [the same binary](https://github.com/loruorg/mcpd) uses Postgres or ClickHouse. The [operations guide](https://mcpd.sh/docs/operations) documents the single-instance limits.

mcpd is neither a gateway nor a proxy. Your code calls the model directly and exports spans over [OpenTelemetry](https://mcpd.sh/docs/opentelemetry). If the daemon stops, you lose new traces for that period, and the agent keeps answering. Helicone, which [Braintrust's comparison](https://www.braintrust.dev/articles/langfuse-alternatives-2026) describes as a "Multi-provider proxy with cost tracking", works the other way: it sees every request, and if it slows down, so does every call your agent makes.

Arize Phoenix also comes up in these lists. It ships under [Elastic License 2.0](https://github.com/Arize-ai/phoenix/blob/main/LICENSE), which is source-available, not open source.

## How do you send a first trace?

1. Start mcpd. On your own machine, run `docker run -p 4317:4317 -v mcpd-data:/data ghcr.io/loruorg/mcpd` and open http://localhost:4317. For the binary, use `curl -fsSL https://mcpd.sh/install.sh | sh`. Or create a project on the [hosted version](https://mcpd.sh/app) and copy its key.

2. Set the exporter. For the hosted version:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

 Send the project key in the authentication header, as the [OpenTelemetry page](https://mcpd.sh/docs/opentelemetry) describes. A daemon of your own takes the same two variables with its own address. Run your agent once, and the run appears within seconds.

3. Open a step and check that the model name, token counts and cost are there. A step with no cost usually means the model name is missing or unknown.

4. Find the looping run. Filter by the `no_tool_loop` scorer, sort by cost, and open the run in the waterfall. If every completion asks for the same tool call with the same arguments, check what the tool returned on the first call. An empty result, or an error message the model can't act on, is worth ruling out first.

The [quickstart](https://mcpd.sh/docs/quickstart) walks the same route.

## How do you move from Langfuse without a hard cutover?

mcpd reads `gen_ai.*` and OpenInference `llm.*` attributes, so OpenTelemetry instrumentation works unchanged.

1. Change the exporter endpoint and restart the agent. If you send data through Langfuse's own SDK, look at the [integration routes](https://mcpd.sh/docs/integrating) first.

   ```shell
   # previously: your Langfuse OTLP endpoint
   export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
   export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
   ```

2. Run one task and check the model, tokens and cost on each step.

3. Forward to Langfuse for the trial. A daemon you run has a [Langfuse preset](https://mcpd.sh/docs/forwarding) that writes the attributes Langfuse reads.

4. Compare 5 to 10 runs in both, including one failure. The prompt, completion, token counts and tool calls should match. Differences in cost usually come from different price tables.

5. Keep the forward while another team still reads Langfuse, and tell them before you remove it.

You can leave mcpd the same way, because the same OTLP stream can go to any endpoint. If agents run in several places, put mcpd in [relay mode](https://mcpd.sh/docs/relay) beside them.

## How do you keep the trace data under control?

These are settings on the same binary, covered in the [security documentation](https://mcpd.sh/docs/security):

- Redaction (drop, mask, partial or keyed hash) runs [before the write](https://mcpd.sh/docs/privacy), "because a secret deleted afterwards was still written down." With a keyed hash you can still group runs by the same customer address without storing it.
- Retention is set in days, and you can send an erasure request about one person.
- API keys carry one of six scopes: ingest, read, write, execute, worker or admin. An agent that only sends traces needs ingest. With no keys set, ingest and reads are open, so create keys before anyone else can reach the port.
- With `--accounts`, a team gets organisations with roles, single sign-on through any OpenID Connect provider, SCIM, quotas and an audit log.

On your own daemon all of it is free. On the hosted version, single sign-on, SCIM and the audit log start with the Scale plan. If you forward to another tool, check that it applies the same redaction and retention rules.

## When is staying on Langfuse the right call?

When your team already runs its stack and trusts it. If Postgres, ClickHouse, Redis and object storage are in your runbooks and on your pager rota, the operating cost is already paid, and you keep its alerts and code evaluators without a move.

mcpd makes more sense for one engineer or a team of two or three who don't want to own that stack, or for a platform team that wants redaction, retention and an audit log on the Postgres or ClickHouse it already has.

## Frequently asked questions

### Is a SQLite file enough for a team, or do I need a database?

One file is enough to start. Postgres or ClickHouse are optional once a team outgrows it, and the [operations guide](https://mcpd.sh/docs/operations) covers the move.

### Can mcpd forward traces to Langfuse while I try it?

Yes, from a daemon you run. Langfuse is one of the [forwarding presets](https://mcpd.sh/docs/forwarding), so you can run both side by side and leave your instrumentation unchanged.

### Do I need a model proxy or gateway to use mcpd?

No. mcpd is a daemon beside your agent and doesn't call models for you. If it is slow or down, your agent isn't slowed or broken.

### Is mcpd paid, and how do I install it?

Self-hosting is free, with every feature. Use the image `ghcr.io/loruorg/mcpd`, the Helm chart `oci://ghcr.io/loruorg/charts/mcpd`, or the binary from `curl -fsSL https://mcpd.sh/install.sh | sh`. The hosted version is free up to 100,000 events a month, and paid plans start at $49.

## Sources

[mcpd · The unopinionated agent observatory.](https://mcpd.sh) · [9 Best Langfuse Alternatives for LLM Observability in 2027](https://www.digitalocean.com/resources/articles/langfuse-alternatives) · [Arize Phoenix repository, LICENSE](https://github.com/Arize-ai/phoenix/blob/main/LICENSE) · [OpenTelemetry · mcpd](https://mcpd.sh/docs/opentelemetry) · [Privacy · mcpd](https://mcpd.sh/docs/privacy) · [Langfuse alternative](https://www.cekura.ai/blogs/langfuse-alternative) · [mcpd repository](https://github.com/loruorg/mcpd) · [Running it · mcpd](https://mcpd.sh/docs/operations).
