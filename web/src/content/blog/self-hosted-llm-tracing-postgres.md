---
description: "Self-hosted LLM tracing on Postgres with one daemon: set its storage to Postgres, send OpenTelemetry spans, and configure redaction, retention and access."
faq:
  - answer: "A daemon receives OpenTelemetry spans from your agent and stores prompts, completions, timings and cost in a Postgres database you run. With mcpd that is one binary plus Postgres, with the interface built in."
    question: "What is self-hosted LLM tracing on Postgres?"
  - answer: "Yes. Set OTEL_EXPORTER_OTLP_ENDPOINT and OTEL_EXPORTER_OTLP_PROTOCOL on the exporter your agent already uses. Spans with gen_ai.* or OpenInference llm.* attributes arrive as runs."
    question: "Can I trace an agent without a vendor SDK?"
  - answer: "No, only the daemon and Postgres. ClickHouse is an optional store for a team whose main workload becomes aggregates over very large trace volumes."
    question: "Do I need ClickHouse, Redis or S3 to self-host mcpd?"
  - answer: "No. Nothing travels through mcpd to reach a model, and its SDKs never block or throw."
    question: "Does tracing slow down or break my agent if the daemon is down?"
  - answer: "Yes. A daemon you run forwards what it stores as OTLP to any endpoint you name, with presets for Langfuse, LangSmith, Datadog and others."
    question: "Can I forward traces to Langfuse or another backend later?"
image: /blog/self-hosted-llm-tracing-postgres/featured-a75e09923cd1.webp
image_alt: "Illustration for Self hosted LLM tracing on Postgres: One daemon"
publishDate: "2026-11-04"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/self-hosted-llm-tracing-postgres#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"datePublished\":\"2026-11-04\",\"description\":\"Self-hosted LLM tracing on Postgres with one daemon: set its storage to Postgres, send OpenTelemetry spans, and configure redaction, retention and access.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"A daemon receives OpenTelemetry spans from your agent and stores prompts, completions, timings and cost in a Postgres database you run. With mcpd that is one binary plus Postgres, with the interface built in.\"},\"name\":\"What is self-hosted LLM tracing on Postgres?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes. Set OTEL_EXPORTER_OTLP_ENDPOINT and OTEL_EXPORTER_OTLP_PROTOCOL on the exporter your agent already uses. Spans with gen_ai.* or OpenInference llm.* attributes arrive as runs.\"},\"name\":\"Can I trace an agent without a vendor SDK?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No, only the daemon and Postgres. ClickHouse is an optional store for a team whose main workload becomes aggregates over very large trace volumes.\"},\"name\":\"Do I need ClickHouse, Redis or S3 to self-host mcpd?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. Nothing travels through mcpd to reach a model, and its SDKs never block or throw.\"},\"name\":\"Does tracing slow down or break my agent if the daemon is down?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes. A daemon you run forwards what it stores as OTLP to any endpoint you name, with presets for Langfuse, LangSmith, Datadog and others.\"},\"name\":\"Can I forward traces to Langfuse or another backend later?\"}],\"name\":\"Self-hosted LLM tracing on Postgres: One daemon\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/I4wsgaP9ttqikI71Sh3BAQqMeP5EwgV_.webp\"},\"url\":\"https://mcpd.sh/blog/self-hosted-llm-tracing-postgres\"},{\"@id\":\"https://mcpd.sh/blog/self-hosted-llm-tracing-postgres#article\",\"@type\":\"BlogPosting\",\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"Langfuse Self-Hosted LLM Tracing (Docker Compose + Python SDK)\",\"url\":\"https://ossaihub.com/code/langfuse-self-hosted-tracing/\"},{\"@type\":\"CreativeWork\",\"name\":\"loruorg/mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"Integrating · mcpd\",\"url\":\"https://mcpd.sh/docs/integrating\"},{\"@type\":\"CreativeWork\",\"name\":\"Self-host Langfuse (Open Source LLM Observability) - Langfuse\",\"url\":\"https://langfuse.com/self-hosting\"},{\"@type\":\"CreativeWork\",\"name\":\"Forwarding · mcpd\",\"url\":\"https://mcpd.sh/docs/forwarding\"},{\"@type\":\"CreativeWork\",\"name\":\"Configuration · mcpd\",\"url\":\"https://mcpd.sh/docs/configuration\"},{\"@type\":\"CreativeWork\",\"name\":\"PostgreSQL Documentation: Continuous Archiving and Point-in-Time Recovery (PITR)\",\"url\":\"https://www.postgresql.org/docs/current/continuous-archiving.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Operations · mcpd\",\"url\":\"https://mcpd.sh/docs/operations\"},{\"@type\":\"CreativeWork\",\"name\":\"PostgreSQL Documentation: Table Partitioning\",\"url\":\"https://www.postgresql.org/docs/current/ddl-partitioning.html\"},{\"@type\":\"CreativeWork\",\"name\":\"PostgreSQL Documentation: Preferred Index Types for Text Search\",\"url\":\"https://www.postgresql.org/docs/current/textsearch-indexes.html\"},{\"@type\":\"CreativeWork\",\"name\":\"PostgreSQL Documentation: pg_dump\",\"url\":\"https://www.postgresql.org/docs/current/app-pgdump.html\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd privacy documentation\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"Security · mcpd\",\"url\":\"https://mcpd.sh/docs/security\"}],\"dateModified\":\"2026-11-04\",\"datePublished\":\"2026-11-04\",\"description\":\"Self-hosted LLM tracing on Postgres with one daemon: set its storage to Postgres, send OpenTelemetry spans, and configure redaction, retention and access.\",\"headline\":\"Self-hosted LLM tracing on Postgres: One daemon\",\"image\":\"https://api.birchseek.com/m/I4wsgaP9ttqikI71Sh3BAQqMeP5EwgV_.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/self-hosted-llm-tracing-postgres#webpage\"},\"keywords\":[\"self hosted llm tracing postgres\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/self-hosted-llm-tracing-postgres#webpage\"},\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1307},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"defined sequence of activities of an organizational entity, enabled by the systematic organization of resources into processes that transform materials, provide services, or process information\",\"name\":\"Workflow\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Workflow\",\"https://www.wikidata.org/wiki/Q627335\",\"https://www.google.com/search?kgmid=/m/0k5rb\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"collection of data, publication type\",\"name\":\"Data set\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Data_set\",\"https://www.wikidata.org/wiki/Q1172284\",\"https://www.google.com/search?kgmid=/m/02cck\"]},{\"@type\":\"Thing\",\"description\":\"benchmark in natural language understanding\",\"name\":\"General Language Understanding Evaluation benchmark\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q64711428\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology company, a subsidiary of Alphabet Inc.\",\"name\":\"Google\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Google\",\"https://www.wikidata.org/wiki/Q95\",\"https://www.google.com/search?kgmid=/m/045c7b\"]},{\"@type\":\"Thing\",\"description\":\"large language model company\",\"name\":\"LlamaIndex\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LlamaIndex\",\"https://www.wikidata.org/wiki/Q125446413\"]},{\"@type\":\"Thing\",\"description\":\"French AI company\",\"name\":\"Mistral AI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Mistral_AI\",\"https://www.wikidata.org/wiki/Q119718658\",\"https://www.google.com/search?kgmid=/g/11kqf7g_rz\"]},{\"@type\":\"Thing\",\"description\":\"language understanding across multiple domains\",\"name\":\"MMLU\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MMLU\",\"https://www.wikidata.org/wiki/Q123721276\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"a lightweight markup language with plain-text formatting syntax that is popularly used\",\"name\":\"Markdown\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Markdown\",\"https://www.wikidata.org/wiki/Q1193600\",\"https://www.google.com/search?kgmid=/m/0jt0gkj\"]},{\"@type\":\"Thing\",\"description\":\"artificial intelligence chatbot developed by Google\",\"name\":\"Google Gemini\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Google_Gemini\",\"https://www.wikidata.org/wiki/Q116698014\",\"https://www.google.com/search?kgmid=/g/11ts49p01g\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - llm tracing
  - postgres
  - opentelemetry
  - self hosting
  - observability
  - data retention
title: "Self-hosted LLM tracing on Postgres: One daemon"
---

For self-hosted LLM tracing on Postgres, run mcpd, one binary, and point its storage at the Postgres you already have. Your agent sends spans over [OTLP](https://mcpd.sh/docs/opentelemetry) with `gen_ai.*` or OpenInference `llm.*` attributes, so you need no vendor SDK and no other services.

This fits when your prompts can't leave your network and you want one daemon and one database to operate.

## How do you set it up?

![Illustration for How do you send a first LLM trace with only OpenTelemetry env vars?](/blog/self-hosted-llm-tracing-postgres/image-1-7f87f2c16352.webp)

1. Start the daemon with your connection string and two keys:

 `docker run -d -p 4317:4317 -e MCPD_POSTGRES_URL="$DATABASE_URL" -e MCPD_INGEST_KEYS="$INGEST_KEY" -e MCPD_READ_KEYS="$READ_KEY" ghcr.io/loruorg/mcpd`

 The binary takes the same settings, and there is a Helm chart at `oci://ghcr.io/loruorg/charts/mcpd`. The [configuration page](https://mcpd.sh/docs/configuration) lists every flag.

2. Point your agent's exporter at it. For your own daemon, use its address in place of the hosted one here:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
python agent.py   # any agent that already exports OpenTelemetry spans
```

3. Pass the ingest key through `OTEL_EXPORTER_OTLP_HEADERS`, as the OpenTelemetry docs show.

4. Run the agent once and open the interface. The run is a span tree, and each step has its prompt, completion, tokens and cost.

If the run doesn't show up, check the protocol. The daemon takes OTLP over HTTP (JSON and protobuf) and gRPC, plus Zipkin and Jaeger.

[mcpd isn't a proxy](https://github.com/loruorg/mcpd), so if the daemon stops, your agent keeps calling the model. You can also look at a first trace on the [hosted version](https://mcpd.sh/app) before you run anything ([quickstart](https://mcpd.sh/docs/quickstart)).

## How does it compare with Langfuse?

| Criterion | mcpd with Postgres | Langfuse on Docker Compose | Langfuse on Kubernetes |
| --- | --- | --- | --- |
| Application processes | One daemon | Web and worker | Web and worker |
| Databases holding traces | Postgres | Postgres and ClickHouse | Postgres and ClickHouse |
| Documented use | Single node or team | Local use and testing | Production |
| Backups and scaling | Your Postgres routine | None on a single VM | Your infrastructure |

[Langfuse's self-hosting overview](https://langfuse.com/self-hosting) describes Docker Compose as the route for local use and testing, on a single VM without high availability, scaling or backups. A [walkthrough of its production stack](https://ossaihub.com/code/langfuse-self-hosted-tracing/) names web, worker, Postgres and ClickHouse, so you back up and upgrade a second database.

If you later want Langfuse as well, [mcpd forwards to it](https://mcpd.sh/docs/forwarding), and to LangSmith, Braintrust, Arize, Phoenix, Datadog, Honeycomb and others.

## Is Postgres enough?

Yes, while one team writes traces to a database you already back up. To size it, multiply the bytes in one prompt plus its completion by the runs per day and the retention in days, then add room for indexes. Measure your own payloads, because an agent that pastes retrieved documents into every prompt writes far more per run than one that sends short tool arguments.

Move to ClickHouse when:

1. your most frequent queries scan weeks of spans to compute cost, latency or error aggregates,
2. those scans slow ingest or the interface for everyone else, or
3. dumps and restores no longer fit your recovery window.

In mcpd the store is a setting, so your exporters don't change.

If you build your own store on Postgres, two features do most of the work. [Partitioning by time](https://www.postgresql.org/docs/current/ddl-partitioning.html) makes retention cheap: "Bulk loads and deletes can be accomplished by adding or removing partitions". And a [GIN index](https://www.postgresql.org/docs/current/textsearch-indexes.html) speeds up full-text search over prompts and completions.

## How do you back it up?

Use [`pg_dump`](https://www.postgresql.org/docs/current/app-pgdump.html) for a portable copy, and [continuous archiving](https://www.postgresql.org/docs/current/continuous-archiving.html) if you need to restore to the minute before a bad migration. Test a restore into a scratch database on a schedule.

If you use mcpd's durable workflows, their state lives in a separate SQLite file beside the daemon, whatever the trace store is. Give it a volume and back it up too.

The [operations documentation](https://mcpd.sh/docs/operations) covers the `/healthz` and `/readyz` probes and graceful shutdown on SIGTERM.

## How do you find one bad run from a complaint?

A support ticket says the agent "kept calling the refund tool".

1. [Search for the words](https://mcpd.sh). A search on user id or environment alone misses runs where the identifying text is in the completion.
2. Open the run. A loop shows the same tool-call span repeated under one root ([runs documentation](https://mcpd.sh/docs/runs)).
3. Read the prompt and completion on the repeating span. If each tool result tells the model the refund is pending, the model asks again.
4. Check the scorers. `no_tool_loop`, `tool_efficiency` and `cost_budget` never call a model, so they give the same result every time.
5. Check the cost of each step. A blank one means the model is missing from the price book.
6. Keep the run as a [regression case](https://mcpd.sh/docs/testing), and re-run it after you fix the tool result or add a retry cap.

With `mcpd mcp`, an agent can do the search and the reading through `find_runs`, `get_run` and `run_stats`, under the same key scopes.

## How do you set redaction, retention and erasure?

The setting names are in the [privacy documentation](https://mcpd.sh/docs/privacy).

1. Choose a mode for each sensitive field, applied before storage: drop for API keys and card numbers, mask for text you never need, partial to keep a fragment, and keyed hash for identifiers you want to compare across runs.
2. Send a test trace with a fake secret, then search for it. You should get nothing.
3. Set retention to the shortest window that covers your investigations. If support tickets reach you within 30 days, 30 days is enough.
4. Match backup expiry to that window plus a short margin. An expired run still sits in every backup taken before it expired.
5. Put a user id on your spans, because an erasure request finds a person's runs by it.
6. If you forward copies, set retention at the receiving end as well.

## Who can read the traces?

1. Set keys before the first real trace. There are [six scopes](https://mcpd.sh/docs/security): `ingest`, `read`, `write`, `execute`, `worker` and `admin`. With no keys set, ingest and reads are open, which is for a laptop only.
2. Give agents `ingest` only. That key sits in every process that exports spans, so it's the one most likely to leak.
3. When more than a few people look, start the daemon with `--accounts` for roles, single sign-on, SCIM and an audit log. All of that is free when you self-host.
4. The interface, the API and ingest share one port. Put a reverse proxy or VPN in front for people, and let agents reach the port only from their own network.
5. Keep Postgres on a private address. Only the daemon talks to it.

## Frequently asked questions

### What is self-hosted LLM tracing on Postgres?

A daemon receives OpenTelemetry spans from your agent and stores prompts, completions, timings and cost in a Postgres database you run. With mcpd that is one binary plus Postgres, with the interface built in.

### Can I trace an agent without a vendor SDK?

Yes. Set `OTEL_EXPORTER_OTLP_ENDPOINT` and `OTEL_EXPORTER_OTLP_PROTOCOL` on the exporter your agent already uses. Spans with `gen_ai.*` or OpenInference `llm.*` attributes arrive as runs.

### Do I need ClickHouse, Redis or S3 to self-host mcpd?

No, only the daemon and Postgres. ClickHouse is an optional store for a team whose main workload becomes aggregates over very large trace volumes.

### Does tracing slow down or break my agent if the daemon is down?

No. Nothing travels through mcpd to reach a model, and its [SDKs](https://mcpd.sh/docs/integrating) never block or throw.

### Can I forward traces to Langfuse or another backend later?

Yes. A daemon you run forwards what it stores as OTLP to any endpoint you name, with presets for Langfuse, LangSmith, Datadog and others.

## Sources

[OpenTelemetry · mcpd](https://mcpd.sh/docs/opentelemetry) · [Integrating · mcpd](https://mcpd.sh/docs/integrating) · [loruorg/mcpd README](https://github.com/loruorg/mcpd) · [Self-host Langfuse (Open Source LLM Observability)…](https://langfuse.com/self-hosting) · [Langfuse Self-Hosted LLM Tracing (Docker Compose + Python…](https://ossaihub.com/code/langfuse-self-hosted-tracing/) · [Configuration · mcpd](https://mcpd.sh/docs/configuration) · [mcpd · The unopinionated agent observatory.](https://mcpd.sh) · [Security · mcpd](https://mcpd.sh/docs/security).
