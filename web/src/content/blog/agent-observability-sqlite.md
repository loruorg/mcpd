---
description: "Agent observability with SQLite: store runs as span trees, use WAL mode, price tokens at ingest, search prompts with FTS5, and know when to move to Postgres."
faq:
  - answer: "For one engineer or a small team on one machine, yes. WAL mode lets the interface read while the agent writes, but SQLite allows one writer at a time. When several hosts write, or a team needs the data, use Postgres or ClickHouse, or forward it as OTLP."
    question: "Is SQLite enough for agent observability?"
  - answer: "A second writer arrived while another held the write lock. Setting busy_timeout makes the blocked connection wait instead of failing at once. WAL mode keeps readers from adding to the contention."
    question: "Why does SQLite say 'database is locked' during trace ingest?"
  - answer: "It adds no hop to the agent's calls. mcpd isn't a proxy, so nothing travels through it to reach a model, and a slow or stopped daemon cannot slow or break your agent."
    question: "Does recording traces slow my agent down?"
  - answer: "Yes. It reads both the OpenTelemetry gen_ai.* and the OpenInference llm.* conventions. Point your exporter at the daemon with OTEL_EXPORTER_OTLP_ENDPOINT."
    question: "Does mcpd work with OpenInference as well as gen_ai.*?"
image: /blog/agent-observability-sqlite/featured-6e25c7dab28e.webp
image_alt: "Illustration for Agent observability with SQLite: A setup guide"
publishDate: "2026-11-21"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/agent-observability-sqlite#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q319417\",\"@type\":\"Thing\",\"description\":\"serverless relational database management system (RDBMS)\",\"name\":\"SQLite\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SQLite\",\"https://www.wikidata.org/wiki/Q319417\",\"https://www.google.com/search?kgmid=/m/01kgq9\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q627688\",\"@type\":\"Thing\",\"description\":\"technique for providing atomicity and durability in database systems, for crash and transaction recovery, by recording changes in a log written to stable storage before writing changes to the database\",\"name\":\"Write-ahead logging\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Write-ahead_logging\",\"https://www.wikidata.org/wiki/Q627688\",\"https://www.google.com/search?kgmid=/m/01kg_v\"]}],\"datePublished\":\"2026-11-21\",\"description\":\"Agent observability with SQLite: store runs as span trees, use WAL mode, price tokens at ingest, search prompts with FTS5, and know when to move to Postgres.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"For one engineer or a small team on one machine, yes. WAL mode lets the interface read while the agent writes, but SQLite allows one writer at a time. When several hosts write, or a team needs the data, use Postgres or ClickHouse, or forward it as OTLP.\"},\"name\":\"Is SQLite enough for agent observability?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"A second writer arrived while another held the write lock. Setting busy_timeout makes the blocked connection wait instead of failing at once. WAL mode keeps readers from adding to the contention.\"},\"name\":\"Why does SQLite say 'database is locked' during trace ingest?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"It adds no hop to the agent's calls. mcpd isn't a proxy, so nothing travels through it to reach a model, and a slow or stopped daemon cannot slow or break your agent.\"},\"name\":\"Does recording traces slow my agent down?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes. It reads both the OpenTelemetry gen_ai.* and the OpenInference llm.* conventions. Point your exporter at the daemon with OTEL_EXPORTER_OTLP_ENDPOINT.\"},\"name\":\"Does mcpd work with OpenInference as well as gen_ai.*?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2063\",\"@type\":\"Thing\",\"description\":\"text-based open standard designed for human-readable data interchange\",\"name\":\"JSON\",\"sameAs\":[\"https://en.wikipedia.org/wiki/JSON\",\"https://www.wikidata.org/wiki/Q2063\",\"https://www.google.com/search?kgmid=/m/05cntt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q652289\",\"@type\":\"Thing\",\"description\":\"process of removing sensitive information from a document or other message, so that the document may be distributed to a broader audience\",\"name\":\"Redaction\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Redaction\",\"https://www.wikidata.org/wiki/Q652289\",\"https://www.google.com/search?kgmid=/m/07c4qw\"]}],\"name\":\"Agent observability with SQLite: A setup guide\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/p2ACWKIi0ZMwvdsTSIFzFMSEYxY4iDh4.webp\"},\"url\":\"https://mcpd.sh/blog/agent-observability-sqlite\"},{\"@id\":\"https://mcpd.sh/blog/agent-observability-sqlite#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q319417\"},{\"@id\":\"https://www.wikidata.org/wiki/Q627688\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"loruorg/mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"Set A Busy Timeout\",\"url\":\"https://sqlite.org/c3ref/busy_timeout.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"Write-Ahead Logging\",\"url\":\"https://sqlite.org/wal.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"Integrating · mcpd\",\"url\":\"https://mcpd.sh/docs/integrating\"},{\"@type\":\"CreativeWork\",\"name\":\"STRICT Tables - SQLite\",\"url\":\"https://www.sqlite.org/stricttables.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Result and Error Codes\",\"url\":\"https://www.sqlite.org/rescode.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Write-Ahead Logging\",\"url\":\"https://www.sqlite.org/wal.html\"},{\"@type\":\"CreativeWork\",\"name\":\"PRAGMA Statements\",\"url\":\"https://www.sqlite.org/pragma.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Set A Busy Timeout\",\"url\":\"https://www.sqlite.org/c3ref/busy_timeout.html\"},{\"@type\":\"CreativeWork\",\"name\":\"SQLite FTS5 Extension\",\"url\":\"https://www.sqlite.org/fts5.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Alerting · mcpd\",\"url\":\"https://mcpd.sh/docs/alerting\"},{\"@type\":\"CreativeWork\",\"name\":\"VACUUM, SQLite documentation\",\"url\":\"https://www.sqlite.org/lang_vacuum.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Appropriate Uses For SQLite\",\"url\":\"https://sqlite.org/whentouse.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Relay and regions · mcpd\",\"url\":\"https://mcpd.sh/docs/relay\"},{\"@type\":\"CreativeWork\",\"name\":\"Running it · mcpd\",\"url\":\"https://mcpd.sh/docs/operations\"}],\"dateModified\":\"2026-11-21\",\"datePublished\":\"2026-11-21\",\"description\":\"Agent observability with SQLite: store runs as span trees, use WAL mode, price tokens at ingest, search prompts with FTS5, and know when to move to Postgres.\",\"headline\":\"Agent observability with SQLite: A setup guide\",\"image\":\"https://api.birchseek.com/m/p2ACWKIi0ZMwvdsTSIFzFMSEYxY4iDh4.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/agent-observability-sqlite#webpage\"},\"keywords\":[\"agent observability with sqlite\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/agent-observability-sqlite#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2063\"},{\"@id\":\"https://www.wikidata.org/wiki/Q652289\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1850},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology company, a subsidiary of Alphabet Inc.\",\"name\":\"Google\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Google\",\"https://www.wikidata.org/wiki/Q95\",\"https://www.google.com/search?kgmid=/m/045c7b\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"creation or optimization of a prompt to be given to an artificial intelligence model\",\"name\":\"Prompt engineering\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Prompt_engineering\",\"https://www.wikidata.org/wiki/Q108941486\",\"https://www.google.com/search?kgmid=/g/11p6kpgt_n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - agent observability
  - sqlite
  - opentelemetry
  - llm tracing
  - wal mode
  - redaction
title: "Agent observability with SQLite: A setup guide"
---

One SQLite file is enough to observe an agent on one machine. Store each run as a span tree, run the file in WAL mode with a single writing process, price tokens once at ingest, and keep the prompts and completions searchable. You can build that yourself with the SQL below, or run mcpd, a daemon that does it and [forwards what it stores as OTLP](https://github.com/loruorg/mcpd).

The case in this guide: a refund agent calls the same order-lookup tool again and again before answering, a customer sends you the duplicate message it produced, and nothing among thousands of runs says which one caused it.

## Do you need a framework?

No. Point any OpenTelemetry exporter at the mcpd daemon and it records each model call, tool call and retrieval in a SQLite file by default.

![Illustration for Do you need a framework for agent observability with SQLite?](/blog/agent-observability-sqlite/image-1-5cede56bea1c.webp)

To run it locally, use `docker run -p 4317:4317 -v mcpd-data:/data ghcr.io/loruorg/mcpd` and send spans to `http://localhost:4317`. The hosted version needs two environment variables and a key from your project:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

mcpd reads both `gen_ai.*` and OpenInference `llm.*` attributes ([OpenTelemetry guide](https://mcpd.sh/docs/opentelemetry)). It [isn't a gateway or a proxy](https://github.com/loruorg/mcpd), so a slow or stopped daemon can't slow or break a model call. If you prefer an SDK, there are six, and recording a span with them never blocks and never throws ([integration guide](https://mcpd.sh/docs/integrating)).

## What schema do you need?

One `spans` table in which every row carries its own timings and points at its parent. A flat audit table can list events but can't draw a run.

1. Create the table as STRICT. [The keyword](https://www.sqlite.org/stricttables.html) after the closing parenthesis applies strict typing, so a stray string can't land in a token column.

```sql
CREATE TABLE spans (
  trace_id       TEXT NOT NULL,
  span_id        TEXT NOT NULL,
  parent_span_id TEXT,
  name           TEXT NOT NULL,
  start_ns       INTEGER NOT NULL,
  end_ns         INTEGER,
  status         TEXT,
  operation      TEXT,
  model          TEXT,
  input_tokens   INTEGER,
  output_tokens  INTEGER,
  cost_usd       REAL,
  input          TEXT,
  output         TEXT,
  attrs          TEXT,
  PRIMARY KEY (trace_id, span_id)
) STRICT;
CREATE INDEX spans_parent ON spans (trace_id, parent_span_id);
```

2. Write the `gen_ai.*` or `llm.*` attribute into `operation`, `model`, `input_tokens` and `output_tokens`, so one column serves both conventions. Do this in one place at ingest, so a renamed attribute doesn't touch the table.

3. Keep everything else in `attrs` as JSON text and read it with `json_extract(attrs, '$."tool.name"')`. Promote a key to a column only when you filter on it often.

4. Rebuild the tree with a recursive query. Start time gives the rows of a waterfall, and `depth` gives the indent.

```sql
WITH RECURSIVE tree(span_id, name, start_ns, end_ns, depth) AS (
  SELECT span_id, name, start_ns, end_ns, 0
  FROM spans WHERE trace_id = ?1 AND parent_span_id IS NULL
  UNION ALL
  SELECT s.span_id, s.name, s.start_ns, s.end_ns, t.depth + 1
  FROM spans s JOIN tree t ON s.parent_span_id = t.span_id
  WHERE s.trace_id = ?1
)
SELECT depth, name, start_ns, end_ns FROM tree ORDER BY start_ns;
```

A looping refund agent appears as the same tool span repeated under one parent, each bar starting where the last ended.

## How do you configure SQLite for trace ingest?

1. Turn on WAL. In the default rollback-journal mode, the interface stalls while the agent is writing spans. The [SQLite WAL documentation](https://www.sqlite.org/wal.html) says "WAL provides more concurrency as readers do not block writers and a writer does not block readers." The mode is persistent: it ["stays in effect across multiple database connections and after closing and reopening the database."](https://www.sqlite.org/pragma.html)

2. Send every write through one process. The WAL documentation says "since there is only one WAL file, there can only be one writer at a time." With one ingest path, writers never queue behind each other. Every reader opens the file read-only.

3. Set `busy_timeout` on each connection. Without it, a second writer gets SQLITE_BUSY at once, which most drivers show as "database is locked" ([result codes](https://www.sqlite.org/rescode.html)). The timeout ["sets a busy handler that sleeps for a specified amount of time when a table is locked."](https://www.sqlite.org/c3ref/busy_timeout.html) It belongs to the connection, so run the pragma every time you open one.

4. Keep readers short. SQLite checkpoints "whenever a COMMIT occurs that causes the WAL file to be 1000 pages or more in size", but if there is always at least one active reader, "no checkpoints will be able to complete and hence the WAL file will grow without bound." Close read transactions when a query finishes.

```sql
PRAGMA journal_mode=WAL;   -- persistent, set once
PRAGMA busy_timeout=5000;  -- milliseconds, set on every connection
```

Afterwards, `PRAGMA journal_mode;` should return `wal`, and the log should show no "database is locked" errors.

## How do you find the one bad run?

The queries assume a `spans` table with `trace_id`, `span_id`, `name`, `status`, `cost_usd`, `input` and `output`.

1. If a monitor fired, start from its window. [mcpd evaluates monitors](https://mcpd.sh/docs/alerting) every 60 s on error_rate, latency_p95, cost, score_mean and trace_count, among others. A monitor fires once, so that alert marks the start of the incident.

2. Rank traces by span count and cost:

```sql
SELECT trace_id, COUNT(*) AS spans, SUM(cost_usd) AS cost
FROM spans
WHERE status = 'ok'
GROUP BY trace_id
ORDER BY spans DESC, cost DESC
LIMIT 10;
```

If a refund run normally has 6 spans and one shows 40, that run is your candidate. Run it again with `status = 'error'`, since a loop that ends in a timeout won't be marked ok.

3. Search the payload with [FTS5](https://www.sqlite.org/fts5.html), "an SQLite virtual table module that provides full-text search functionality to database applications." Index the text once:

```sql
CREATE VIRTUAL TABLE span_text USING fts5(
  trace_id UNINDEXED, span_id UNINDEXED, input, output
);
INSERT INTO span_text
  SELECT trace_id, span_id, input, output FROM spans;

SELECT trace_id, span_id FROM span_text
WHERE span_text MATCH 'lookup_order AND "no orders found"';
```

Rows added after the first load need their own insert at ingest, or the index goes stale.

4. Order that trace's spans by start time. If the same `lookup_order` span repeats 8 times back to back, you have the loop.

5. Read the repeated step's prompt and completion. If the tool returned an empty list and the completion says the lookup "may have failed" and asks again, the model misread an empty result as an error. A summary line such as "tool call, 212 ms" can't show you that.

mcpd does the same with [the search in its interface](https://mcpd.sh/docs/searching).

## How do you work out what a run cost?

Price each step once, when its span is ingested, from the model name, its token counts and a price book, and store the result on that span. If you price when the page loads, a rate change rewrites the cost of every old run. If you trust a number sent by the producer, every producer has to get it right.

[mcpd's cost docs](https://mcpd.sh/docs/cost) say an unknown model is stored with no cost, not a cost of zero. In SQL that is NULL. `SUM` skips NULL, so count the gaps next to the total:

```sql
SELECT SUM(cost_usd) AS priced_cost,
       COUNT(*) FILTER (WHERE cost_usd IS NULL) AS unpriced_spans
FROM spans
WHERE trace_id = ? AND model IS NOT NULL;
```

If `unpriced_spans` isn't 0, the total is a floor. In mcpd you can supply your own price book to fill the gaps.

## How do you redact traces and keep the file from growing?

Prompts and completions carry names, email addresses and keys that users paste into chats, and they are the biggest rows in the file.

Redact before the write. A later `DELETE` doesn't reach the WAL copy or a backup taken in between. [mcpd has four modes](https://mcpd.sh/docs/privacy), applied to every signal: drop removes the field, mask swaps it for a placeholder, partial keeps a few characters, and keyed hash gives the same token for the same value, so you can count runs per user without storing the address.

Deleting rows doesn't shrink a SQLite file: freed pages are reused by new rows, so with retention set in days the file settles at a plateau. ["The VACUUM command rebuilds the database file, repacking it into a minimal amount of disk space."](https://www.sqlite.org/lang_vacuum.html) It rewrites the whole file, so run it off-peak. Do the same after an erasure request: delete that person's runs, then vacuum so the freed pages are rewritten.

A backup is a copy of the file, with whatever was in it. The [operations docs](https://mcpd.sh/docs/operations) cover backups, and the [security docs](https://mcpd.sh/docs/security) cover who can read the data.

## When is one file not enough?

When several hosts write, or when people without access to your machine need the same traces.

| Need | One SQLite file | Postgres or ClickHouse in mcpd | OTLP forwarding | Relay beside the agents |
| --- | --- | --- | --- | --- |
| Writers on several hosts | One writer at a time | Database server takes concurrent clients | Each sender exports on its own | Spools, then ships in order |
| Shared team access | One file, one machine | Yes | In the destination's tool | In the daemon behind it |
| Extra infrastructure | None | A database server | A destination endpoint | A relay process per region |

[SQLite's own advice](https://sqlite.org/whentouse.html) is: "If there are many client programs sending SQL to the same database over a network, then use a client/server database engine instead of SQLite." Workers on three hosts writing to one file over a network share is that case.

If the traces must also land in a tool you already run, forward them. mcpd has presets for Langfuse, LangSmith and others. If agents run in several regions and ingest must survive a daemon outage, put a [relay](https://mcpd.sh/docs/relay) in each region. The [operations guide](https://mcpd.sh/docs/operations) covers the limits of a single instance.

## Frequently asked questions

### Is SQLite enough for agent observability?

For one engineer or a small team on one machine, yes. [WAL mode](https://www.sqlite.org/wal.html) lets the interface read while the agent writes, but SQLite allows one writer at a time. When several hosts write, or a team needs the data, use Postgres or ClickHouse, or forward it as OTLP.

### Why does SQLite say 'database is locked' during trace ingest?

A second writer arrived while another held the write lock. [Setting `busy_timeout`](https://www.sqlite.org/c3ref/busy_timeout.html) makes the blocked connection wait instead of failing at once. WAL mode keeps readers from adding to the contention.

### Does recording traces slow my agent down?

It adds no hop to the agent's calls. [mcpd isn't a proxy](https://github.com/loruorg/mcpd), so nothing travels through it to reach a model, and a slow or stopped daemon cannot slow or break your agent.

### Does mcpd work with OpenInference as well as `gen_ai.*`?

Yes. It reads both the OpenTelemetry `gen_ai.*` and the OpenInference `llm.*` conventions. Point your exporter at the daemon with `OTEL_EXPORTER_OTLP_ENDPOINT`.

## Where to start

Follow the [mcpd quickstart](https://mcpd.sh/docs/quickstart), which takes about five minutes to a first trace. Set redaction and retention within the first week, then look at how large the file has grown and decide whether one file still fits. The [hosted version](https://mcpd.sh/app) is there if you'd rather not run anything.

## Sources

[loruorg/mcpd README](https://github.com/loruorg/mcpd) · [Write-Ahead Logging](https://sqlite.org/wal.html) · [Write-Ahead Logging](https://www.sqlite.org/wal.html) · [Integrating · mcpd](https://mcpd.sh/docs/integrating) · [PRAGMA Statements](https://www.sqlite.org/pragma.html) · [Set A Busy Timeout](https://www.sqlite.org/c3ref/busy_timeout.html) · [Privacy · mcpd](https://mcpd.sh/docs/privacy) · [Set A Busy Timeout](https://sqlite.org/c3ref/busy_timeout.html).
