---
description: "You need ClickHouse for LLM traces only once cost queries scan many runs. Until then SQLite or Postgres is enough. A 3-table design, sort key and TTL."
faq:
  - answer: "Yes, when volume is high and reads are analytical, such as total cost per model across many runs. At modest volume, a single SQLite file or Postgres answers the same questions with far less to run."
    question: "Is ClickHouse for LLM traces a good choice?"
  - answer: "Yes. According to ClickHouse's documentation, Langfuse relies on ClickHouse, so plan for that dependency if you self-host it."
    question: "Does Langfuse run on ClickHouse?"
  - answer: "Don't scatter gen_ai.* names across your code. Map them to columns in one ingest step, so a renamed attribute touches a single mapping."
    question: "How should you handle changes to GenAI attribute names?"
image: /blog/clickhouse-llm-traces/featured-caf47deae756.webp
image_alt: Illustration for Do you need ClickHouse for LLM traces or SQLite?
publishDate: "2026-12-19"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/clickhouse-llm-traces#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\",\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]}],\"datePublished\":\"2026-12-19\",\"description\":\"You need ClickHouse for LLM traces only once cost queries scan many runs. Until then SQLite or Postgres is enough. A 3-table design, sort key and TTL.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes, when volume is high and reads are analytical, such as total cost per model across many runs. At modest volume, a single SQLite file or Postgres answers the same questions with far less to run.\"},\"name\":\"Is ClickHouse for LLM traces a good choice?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes. According to ClickHouse's documentation, Langfuse relies on ClickHouse, so plan for that dependency if you self-host it.\"},\"name\":\"Does Langfuse run on ClickHouse?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Don't scatter gen_ai.* names across your code. Map them to columns in one ingest step, so a renamed attribute touches a single mapping.\"},\"name\":\"How should you handle changes to GenAI attribute names?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q673213\",\"@type\":\"Thing\",\"description\":\"mechanism that limits the lifespan of data in a computer or network\",\"name\":\"Time to live\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Time_to_live\",\"https://www.wikidata.org/wiki/Q673213\",\"https://www.google.com/search?kgmid=/m/07qzc\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q17012863\",\"@type\":\"Thing\",\"description\":\"monitoring and management of performance and availability of software applications\",\"name\":\"Application performance management\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Application_performance_management\",\"https://www.wikidata.org/wiki/Q17012863\",\"https://www.google.com/search?kgmid=/g/1q6j62zct\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q1172506\",\"@type\":\"Thing\",\"description\":\"European Union regulation on the processing of personal data\",\"name\":\"General Data Protection Regulation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/General_Data_Protection_Regulation\",\"https://www.wikidata.org/wiki/Q1172506\",\"https://www.google.com/search?kgmid=/m/0pk_7xs\"]}],\"name\":\"Do you need ClickHouse for LLM traces or SQLite?\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/VDGyrKi0Kb9fPvQtOoBjZQlIsO_DZ9MK.webp\"},\"url\":\"https://mcpd.sh/blog/clickhouse-llm-traces\"},{\"@id\":\"https://mcpd.sh/blog/clickhouse-llm-traces#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\"},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Langfuse - ClickHouse Documentation\",\"url\":\"https://clickhouse.com/docs/products/cloud/features/ai-ml/langfuse\"},{\"@type\":\"CreativeWork\",\"name\":\"loruorg/mcpd\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"ClickHouse Under LLM Observability: Why Trace Backends Converged on One ...\",\"url\":\"https://shirokoff.ca/blog/clickhouse-llm-observability-backend\"},{\"@type\":\"CreativeWork\",\"name\":\"Five ClickHouse Decisions for LLM Trace Analytics\",\"url\":\"https://corentings.dev/blog/clickhouse-decisions-llm-trace-analytics/\"},{\"@type\":\"CreativeWork\",\"name\":\"Manage Data with TTL (Time-to-live) - ClickHouse Documentation\",\"url\":\"https://clickhouse.com/docs/guides/developer/ttl\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"ReplacingMergeTree - ClickHouse Documentation\",\"url\":\"https://clickhouse.com/docs/engines/table-engines/mergetree-family/replacingmergetree\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"ALTER TABLE ... DELETE Statement | ClickHouse Docs\",\"url\":\"https://clickhouse.com/docs/sql-reference/statements/alter/delete\"},{\"@type\":\"CreativeWork\",\"name\":\"Configuration · mcpd\",\"url\":\"https://mcpd.sh/docs/configuration\"}],\"dateModified\":\"2026-12-19\",\"datePublished\":\"2026-12-19\",\"description\":\"You need ClickHouse for LLM traces only once cost queries scan many runs. Until then SQLite or Postgres is enough. A 3-table design, sort key and TTL.\",\"headline\":\"Do you need ClickHouse for LLM traces or SQLite?\",\"image\":\"https://api.birchseek.com/m/VDGyrKi0Kb9fPvQtOoBjZQlIsO_DZ9MK.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/clickhouse-llm-traces#webpage\"},\"keywords\":[\"clickhouse for llm traces\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/clickhouse-llm-traces#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q364\"},{\"@id\":\"https://www.wikidata.org/wiki/Q673213\"},{\"@id\":\"https://www.wikidata.org/wiki/Q17012863\"},{\"@id\":\"https://www.wikidata.org/wiki/Q1172506\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1033},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - clickhouse
  - llm traces
  - opentelemetry
  - schema design
  - data retention
  - sqlite
title: "Do you need ClickHouse for LLM traces or SQLite?"
---

You need ClickHouse for LLM traces once your cost and latency queries scan many runs, because its [columnar storage](https://clickhouse.com/docs/products/cloud/features/ai-ml/langfuse) lets them skip the heavy prompt and completion columns. Until then, one SQLite file or Postgres is enough. If you do use ClickHouse, lead the sort key with project and time, keep payloads apart from metadata, and expire rows with TTL.

A refund agent loops on one tool call overnight and the next invoice spikes. The store has to answer two questions quickly: which run spent the money, and what happened at each of its steps.

## How do LLM spans differ from ordinary APM spans?

![Illustration for How do LLM spans differ from ordinary APM spans?](/blog/clickhouse-llm-traces/image-1-309e1bb6de29.webp)

The payload is large. Each step carries a full prompt and completion, which outweigh the timings and token counts. [Langfuse's ClickHouse documentation](https://clickhouse.com/docs/products/cloud/features/ai-ml/langfuse) credits columnar storage for its low-latency reads.

Sampling is risky. The [shirokoff.ca write-up on ClickHouse trace backends](https://shirokoff.ca/blog/clickhouse-llm-observability-backend) warns that sampling an LLM system throws away the rare weird outputs you built tracing to find, such as a run that looped all night. [LLM trace sampling](https://mcpd.sh/blog/llm-trace-sampling) covers which runs to keep when volume forces a choice.

Scores arrive after the span is written. A judge model or a reviewer scores a run once it has ended, and rewriting a wide span row for each score is wasteful. Write scores to their own table keyed by trace id and span id, with a column for the scale, and join at read time.

## How should you design the tables?

Metadata, payloads and scores each get their own table.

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

One [write-up on ClickHouse trace schemas](https://corentings.dev/blog/clickhouse-decisions-llm-trace-analytics/) states the rule as "Put its invariant filters at the front of the key." For traces, those are the project and the time window. The sparse index can then skip blocks of rows outside both, which a random trace id at the front of the key can't do.

[ClickHouse's TTL guide](https://clickhouse.com/docs/guides/developer/ttl) describes TTL as "the capability of moving, deleting, or rolling up rows or columns after a certain interval of time has passed." Set the interval to your retention period in days.

Prompts and completions go in a `span_payloads` table with the same project and time prefix and the same TTL. Cost and latency queries never read it. Decide where searchable text lives before you create it: the same write-up "separated text search from analytical reads."

Scores go into a `scores` table by insert, never by update. A ReplacingMergeTree would need FINAL on every read, because ["Data deduplication occurs only during a merge."](https://clickhouse.com/docs/engines/table-engines/mergetree-family/replacingmergetree)

## How do gen_ai attributes map onto columns?

Copy each attribute into a named column at ingest, in one step, so a renamed attribute changes one line.

| Span attribute | Column |
|---|---|
| `gen_ai.operation.name` | `operation` |
| `gen_ai.request.model` | `model` |
| `gen_ai.usage.input_tokens` | `input_tokens` |
| `gen_ai.usage.output_tokens` | `output_tokens` |
| `gen_ai.response.finish_reasons` | `finish_reason` |

Prompt and completion messages go to the payload table, keyed by trace and span id.

Cost is a derived column. Price each step once from a [price book of per-million-token rates](https://mcpd.sh/docs/cost), and store it as `Nullable`. When the model isn't in the book, leave it NULL. A `sum()` then skips those steps instead of counting them as free, and `countIf(cost IS NULL)` tells you how many the total leaves out.

mcpd does this mapping for you, for both `gen_ai.*` and OpenInference `llm.*`. To send it spans, point any exporter at its [OpenTelemetry endpoint](https://mcpd.sh/docs/opentelemetry):

```shell
OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

## How do you redact and delete prompts?

Redact before the insert, "because a secret deleted afterwards was still written down", as the [mcpd privacy docs](https://mcpd.sh/docs/privacy) put it. mcpd has four modes. Drop removes the field, mask replaces the value, partial keeps part of it, and keyed hash swaps it for a hash, so equal values still match without being readable.

Retention maps onto the `TTL` clause. Erasure is harder: ClickHouse documents [ALTER TABLE ... DELETE](https://clickhouse.com/docs/sql-reference/statements/alter/delete) as "Implemented as a mutation", so it rewrites stored data. Redacting first keeps those requests small. [LLM trace GDPR](https://mcpd.sh/blog/llm-trace-gdpr) covers expiring and deleting personal data.

## Is ClickHouse worth it, or is one file enough?

Query shape decides:

| Query | What it reads | Store that fits |
|---|---|---|
| "Show me the steps of this run" | A handful of rows | SQLite, Postgres or ClickHouse |
| "Total cost per model across every run" | One column from every row | ClickHouse, where columnar storage pays off |

A single SQLite file serves one engineer or a small team, and Postgres serves several people who need a shared server. mcpd runs on all three with the same binary: [one SQLite file by default, Postgres or ClickHouse for a team](https://mcpd.sh/docs/configuration). It also [forwards OTLP](https://github.com/loruorg/mcpd), so an existing ClickHouse pipeline can sit downstream of it.

## Frequently asked questions

### Is ClickHouse for LLM traces a good choice?

Yes, when volume is high and reads are analytical, such as total cost per model across many runs. At modest volume, a single SQLite file or Postgres answers the same questions with far less to run.

### Does Langfuse run on ClickHouse?

Yes. According to [ClickHouse's documentation](https://clickhouse.com/docs/products/cloud/features/ai-ml/langfuse), Langfuse relies on ClickHouse, so plan for that dependency if you self-host it.

### How should you handle changes to GenAI attribute names?

Don't scatter `gen_ai.*` names across your code. Map them to columns in one ingest step, so a renamed attribute touches a single mapping.

## Try it on one file first

Run `docker run --rm -p 4317:4317 ghcr.io/loruorg/mcpd demo`, or use the [hosted version](https://mcpd.sh/app), and send it one agent's traces. If the cost queries get slow as runs pile up, that's the time to size a cluster.

## Sources

[Langfuse - ClickHouse Documentation](https://clickhouse.com/docs/products/cloud/features/ai-ml/langfuse) · [loruorg/mcpd](https://github.com/loruorg/mcpd) · [ClickHouse Under LLM Observability: Why Trace Backends…](https://shirokoff.ca/blog/clickhouse-llm-observability-backend) · [Five ClickHouse Decisions for LLM Trace Analytics](https://corentings.dev/blog/clickhouse-decisions-llm-trace-analytics/) · [Manage Data with TTL (Time-to-live) - ClickHouse…](https://clickhouse.com/docs/guides/developer/ttl) · [ReplacingMergeTree - ClickHouse Documentation](https://clickhouse.com/docs/engines/table-engines/mergetree-family/replacingmergetree) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [Privacy · mcpd](https://mcpd.sh/docs/privacy).

Facts checked on 16 December 2026 against 11 sources.
