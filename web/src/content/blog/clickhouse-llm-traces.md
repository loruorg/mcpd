---
description: Need ClickHouse for LLM traces? Only once cost queries scan many runs; until then SQLite or Postgres is enough. Learn the 3-table design, sort key and TTL.
faq:
  - answer: ClickHouse is a good choice for LLM traces when volume is high and reads are analytical. It stores data by column, so a cost or latency query skips the large prompt and completion columns. At modest volume, a single SQLite file or Postgres answers the same questions with far less to run.
    question: Is ClickHouse a good choice for storing LLM traces?
  - answer: "Langfuse does run on ClickHouse, since ClickHouse's documentation says Langfuse relies on it. That page also describes Langfuse as an open-source platform for debugging and analysing LLM applications. If you adopt Langfuse for tracing, plan for a ClickHouse dependency in your stack."
    question: Does Langfuse run on ClickHouse?
  - answer: "The OpenTelemetry GenAI conventions are not stable yet, since the OpenTelemetry specification marks the GenAI span conventions \"Status: Development\". Because of that status, map gen_ai.* attributes to columns in a single ingest step, so a renamed attribute touches only one mapping."
    question: Are the OpenTelemetry GenAI conventions stable?
image: /blog/clickhouse-llm-traces/featured-caf47deae756.webp
image_alt: Illustration for Do you need ClickHouse for LLM traces or SQLite?
publishDate: "2026-12-19"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/clickhouse-llm-traces#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\",\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]}],\"datePublished\":\"2026-12-19\",\"description\":\"Need ClickHouse for LLM traces? Only once cost queries scan many runs; until then SQLite or Postgres is enough. Learn the 3-table design, sort key and TTL.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"ClickHouse is a good choice for LLM traces when volume is high and reads are analytical. It stores data by column, so a cost or latency query skips the large prompt and completion columns. At modest volume, a single SQLite file or Postgres answers the same questions with far less to run.\"},\"name\":\"Is ClickHouse a good choice for storing LLM traces?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Langfuse does run on ClickHouse, since ClickHouse's documentation says Langfuse relies on it. That page also describes Langfuse as an open-source platform for debugging and analysing LLM applications. If you adopt Langfuse for tracing, plan for a ClickHouse dependency in your stack.\"},\"name\":\"Does Langfuse run on ClickHouse?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The OpenTelemetry GenAI conventions are not stable yet, since the OpenTelemetry specification marks the GenAI span conventions \\\"Status: Development\\\". Because of that status, map gen_ai.* attributes to columns in a single ingest step, so a renamed attribute touches only one mapping.\"},\"name\":\"Are the OpenTelemetry GenAI conventions stable?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q673213\",\"@type\":\"Thing\",\"description\":\"mechanism that limits the lifespan of data in a computer or network\",\"name\":\"Time to live\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Time_to_live\",\"https://www.wikidata.org/wiki/Q673213\",\"https://www.google.com/search?kgmid=/m/07qzc\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q17012863\",\"@type\":\"Thing\",\"description\":\"monitoring and management of performance and availability of software applications\",\"name\":\"Application performance management\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Application_performance_management\",\"https://www.wikidata.org/wiki/Q17012863\",\"https://www.google.com/search?kgmid=/g/1q6j62zct\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q1172506\",\"@type\":\"Thing\",\"description\":\"European Union regulation on the processing of personal data\",\"name\":\"General Data Protection Regulation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/General_Data_Protection_Regulation\",\"https://www.wikidata.org/wiki/Q1172506\",\"https://www.google.com/search?kgmid=/m/0pk_7xs\"]}],\"name\":\"Do you need ClickHouse for LLM traces or SQLite?\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/VDGyrKi0Kb9fPvQtOoBjZQlIsO_DZ9MK.webp\"},\"url\":\"https://mcpd.sh/blog/clickhouse-llm-traces\"},{\"@id\":\"https://mcpd.sh/blog/clickhouse-llm-traces#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\"},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Langfuse - ClickHouse Documentation\",\"url\":\"https://clickhouse.com/docs/products/cloud/features/ai-ml/langfuse\"},{\"@type\":\"CreativeWork\",\"name\":\"loruorg/mcpd\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"ClickHouse Under LLM Observability: Why Trace Backends Converged on One ...\",\"url\":\"https://shirokoff.ca/blog/clickhouse-llm-observability-backend\"},{\"@type\":\"CreativeWork\",\"name\":\"Five ClickHouse Decisions for LLM Trace Analytics\",\"url\":\"https://corentings.dev/blog/clickhouse-decisions-llm-trace-analytics/\"},{\"@type\":\"CreativeWork\",\"name\":\"Manage Data with TTL (Time-to-live) - ClickHouse Documentation\",\"url\":\"https://clickhouse.com/docs/guides/developer/ttl\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"ReplacingMergeTree - ClickHouse Documentation\",\"url\":\"https://clickhouse.com/docs/engines/table-engines/mergetree-family/replacingmergetree\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"ALTER TABLE ... DELETE Statement | ClickHouse Docs\",\"url\":\"https://clickhouse.com/docs/sql-reference/statements/alter/delete\"},{\"@type\":\"CreativeWork\",\"name\":\"Configuration · mcpd\",\"url\":\"https://mcpd.sh/docs/configuration\"}],\"dateModified\":\"2026-12-19\",\"datePublished\":\"2026-12-19\",\"description\":\"Need ClickHouse for LLM traces? Only once cost queries scan many runs; until then SQLite or Postgres is enough. Learn the 3-table design, sort key and TTL.\",\"headline\":\"Do you need ClickHouse for LLM traces or SQLite?\",\"image\":\"https://api.birchseek.com/m/VDGyrKi0Kb9fPvQtOoBjZQlIsO_DZ9MK.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/clickhouse-llm-traces#webpage\"},\"keywords\":[\"clickhouse for llm traces\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/clickhouse-llm-traces#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q364\"},{\"@id\":\"https://www.wikidata.org/wiki/Q673213\"},{\"@id\":\"https://www.wikidata.org/wiki/Q17012863\"},{\"@id\":\"https://www.wikidata.org/wiki/Q1172506\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1462},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - clickhouse
  - llm traces
  - opentelemetry
  - schema design
  - data retention
  - sqlite
title: Do you need ClickHouse for LLM traces or SQLite?
---

**ClickHouse for LLM traces fits team scale because [columnar storage](https://clickhouse.com/docs/products/cloud/features/ai-ml/langfuse) lets cost and latency queries skip the heavy prompt and completion columns. Lead the sort key with project and time, keep payloads apart from metadata, and expire rows with TTL. A solo operator can start on one SQLite file or Postgres and move only when volume demands it.**

A refund agent loops on one tool call overnight, and the next invoice spikes. The total doesn't say which run spent the money. Only that run's steps, with their prompts, tokens and cost, can tell you.

Once trace volume grows, finding that run becomes a storage question. By the end you can design the tables, map `gen_ai.*` span attributes onto their columns, and decide whether you need a cluster at all.

> **Key Takeaways**
> - Write late scores to their own table keyed by trace and span id, never as updates to span rows.
> - Store cost as `Nullable`, so a model missing from the price book stays NULL and sums don't count it as free.
> - Redact prompts before the insert, which keeps later erasure requests small.
> - [Forward OTLP out](https://github.com/loruorg/mcpd), so ClickHouse can sit downstream instead of holding the only copy.

## How do LLM spans differ from ordinary APM spans?

An LLM span differs from an ordinary APM span in three ways:

![Illustration for How do LLM spans differ from ordinary APM spans?](/blog/clickhouse-llm-traces/image-1-309e1bb6de29.webp)

- Its payload is large.
- Sampling it is unsafe.
- Its scores arrive after the span is written.

To find a looping run, you'd filter on step count and cost to narrow thousands of runs to one. Then you read the first step where it diverged. The store has to answer both reads quickly.

Each step carries a full prompt and completion, which outweigh the timings and token counts. [Langfuse's ClickHouse documentation](https://clickhouse.com/docs/products/cloud/features/ai-ml/langfuse) credits the store's columnar storage and fast analytical capabilities for its low-latency reads.

Sampling is the second difference. The [shirokoff.ca write-up on ClickHouse trace backends](https://shirokoff.ca/blog/clickhouse-llm-observability-backend) warns that sampling an LLM system throws away the rare weird outputs you built tracing to find. A run that looped all night is one of those rare runs. [LLM trace sampling: keep the runs that matter](https://mcpd.sh/blog/llm-trace-sampling) covers which runs to keep when volume forces a choice.

Scores come last. A judge model or a reviewer scores a run after it ends. Rewriting a wide span row for each score is wasteful, so write scores to their own table keyed by trace id and span id. Give that table a column for the scale, and join at read time.

## How should you design tables in ClickHouse for LLM traces?

A ClickHouse table for LLM traces is designed around the read it must answer: a project, a time window, then a few narrow columns. Metadata, payloads and scores each get their own table.

```sql
CREATE TABLE spans (
  project_id LowCardinality(String),
  start_time DateTime64(3),
  trace_id String,
  span_id String,
  name LowCardinality(String),
  model LowCardinality(String),
  input_tokens UInt32,
  output_tokens UInt32,
  cost Nullable(Float64),
  duration_ms UInt32
) ENGINE = MergeTree
PARTITION BY toYYYYMM(start_time)
ORDER BY (project_id, start_time, trace_id)
TTL toDateTime(start_time) + INTERVAL 30 DAY;
```

One [write-up on ClickHouse trace schemas](https://corentings.dev/blog/clickhouse-decisions-llm-trace-analytics/) states the rule as "Put its invariant filters at the front of the key." For traces, those filters are the project and the time window. The sparse index can then skip blocks of rows that fall outside both, which a random trace id at the front of the key can't do.

Retention belongs in the table definition. [ClickHouse's TTL guide](https://clickhouse.com/docs/guides/developer/ttl) describes TTL as "the capability of moving, deleting, or rolling up rows or columns after a certain interval of time has passed." Set the interval in the `TTL` clause to your retention period in days.

Prompts and completions go in a `span_payloads` table with the same project and time prefix and the same TTL. Cost and latency queries never read it. Redact the text before the insert.

Decide where searchable text lives before you create the payload table. The same write-up "separated text search from analytical reads."

Scores go into a `scores` table by insert, never by update, and you join them at read time. A ReplacingMergeTree would need FINAL on every read, because [ClickHouse's ReplacingMergeTree docs](https://clickhouse.com/docs/engines/table-engines/mergetree-family/replacingmergetree) say "Data deduplication occurs only during a merge." FINAL forces that work at query time.

## How do gen_ai attributes map onto stored columns?

An OTLP span becomes a queryable row when each `gen_ai.*` attribute is copied into a named column at ingest. To send spans, point any exporter at mcpd's [OpenTelemetry endpoint](https://mcpd.sh/docs/opentelemetry) with JSON over HTTP:

```shell
OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

| Span attribute | Column |
|---|---|
| `gen_ai.operation.name` | `operation` |
| `gen_ai.request.model` | `model` |
| `gen_ai.usage.input_tokens` | `input_tokens` |
| `gen_ai.usage.output_tokens` | `output_tokens` |
| `gen_ai.response.finish_reasons` | `finish_reason` |

Keep the attribute-to-column mapping in one ingest step, so a renamed attribute changes one line.

Prompt and completion messages go to the payload table, keyed by trace and span id, so the spans table stays narrow. mcpd also reads the OpenInference `llm.*` attributes as a second convention.

Cost is a derived column, priced once per step from a [price book of per-million-token rates](https://mcpd.sh/docs/cost). mcpd's cost docs say "An unknown model has no cost, not a cost of zero." Store it as `Nullable` and leave it NULL rather than writing a price that isn't known.

A `sum()` then skips those steps instead of counting them as free. `countIf(cost IS NULL)` tells you how many steps the total leaves out.

## Where do prompts live, and how do you redact them first?

Prompts and completions live in their own payload table, apart from span metadata, and redaction runs before either is written. The [mcpd privacy docs](https://mcpd.sh/docs/privacy) give the reason: "Redaction runs before the write, because a secret deleted afterwards was still written down."

mcpd applies redaction to every signal in four modes: drop, mask, partial and keyed hash. - Drop removes the field.
- Mask replaces the value.
- Partial keeps only part of it.
- Keyed hash swaps the value for a hash, so equal values still match without being readable.

Retention maps directly onto the `TTL` clause on the spans and payload tables.

An erasure request works differently. ClickHouse documents [ALTER TABLE ... DELETE](https://clickhouse.com/docs/sql-reference/statements/alter/delete) as "Implemented as a mutation", so it rewrites stored data. 

Redacting first keeps those requests small, because there's less personal data to find and rewrite. The full workflow for expiring and deleting personal data is in [LLM trace GDPR: redact, expire and delete data](https://mcpd.sh/blog/llm-trace-gdpr).

## Is ClickHouse for LLM traces worth it, or is one file enough?

ClickHouse is worth it once analytical scans across many runs outgrow SQLite and Postgres. Until then, a single SQLite file serves one engineer or a small team, and Postgres serves several people who need a shared server.

Query shape decides the move:

| Query | What it reads | Store that fits |
|---|---|---|
| "Show me the steps of this run" | A handful of rows | SQLite, Postgres or ClickHouse |
| "Total cost per model across every run" | One column from every row | ClickHouse, where columnar storage pays off |

mcpd covers both ends of that ladder as the same binary. Its storage is [one SQLite file by default, with Postgres or ClickHouse for a team](https://mcpd.sh/docs/configuration), so the first trace needs no cluster.

If you already run a ClickHouse pipeline, you don't have to move into it.

The hosted version doesn't need any setup. Sign up at [mcpd.sh/app](https://mcpd.sh/app), then point `OTEL_EXPORTER_OTLP_ENDPOINT` at `https://api.mcpd.sh` with a project key.

## Frequently asked questions

### Is ClickHouse for LLM traces a good choice?

ClickHouse for LLM traces makes sense when volume is high and reads are analytical, such as total cost per model across many runs. At modest volume, a single SQLite file or Postgres answers the same questions with far less to run.

### Does Langfuse run on ClickHouse?

Yes. According to [ClickHouse's documentation](https://clickhouse.com/docs/products/cloud/features/ai-ml/langfuse), Langfuse relies on ClickHouse. That page also describes Langfuse as an open-source platform for debugging and analysing LLM applications, so plan for a ClickHouse dependency.

### How should you handle changes to GenAI attribute names?

Don't scatter `gen_ai.*` names across your code: map them to columns in one ingest step, so a renamed attribute touches a single mapping.

## Send one trace to a single file before sizing a cluster

Send one trace before you size anything. Use the hosted version, or build the daemon from [github.com/loruorg/mcpd](https://github.com/loruorg/mcpd): run `make build`, then `./target/release/mcpd demo`. Find the one run behind your spike and read its steps.

Move to ClickHouse for LLM traces only when your queries need analytical scans across many runs. OTLP goes in, OTLP comes out, and the licence is Apache-2.0, so you can always leave.

## Sources

[Langfuse - ClickHouse Documentation](https://clickhouse.com/docs/products/cloud/features/ai-ml/langfuse) · [loruorg/mcpd](https://github.com/loruorg/mcpd) · [ClickHouse Under LLM Observability: Why Trace Backends…](https://shirokoff.ca/blog/clickhouse-llm-observability-backend) · [Five ClickHouse Decisions for LLM Trace Analytics](https://corentings.dev/blog/clickhouse-decisions-llm-trace-analytics/) · [Manage Data with TTL (Time-to-live) - ClickHouse…](https://clickhouse.com/docs/guides/developer/ttl) · [ReplacingMergeTree - ClickHouse Documentation](https://clickhouse.com/docs/engines/table-engines/mergetree-family/replacingmergetree) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [Privacy · mcpd](https://mcpd.sh/docs/privacy). Every other source is linked where the article cites it.

Facts checked on 16 December 2026 against 11 sources.
