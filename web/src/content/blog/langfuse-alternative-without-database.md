---
description: Need a Langfuse alternative without a database? mcpd is one static binary that writes to a SQLite file, with no Postgres or ClickHouse. Send a first trace now.
faq:
  - answer: "mcpd needs no database to stand up. It ships as one static binary with storage and the web interface built in, and writes to a single SQLite file by default, or :memory: to keep nothing. Postgres or ClickHouse are optional once a team outgrows one file, and the operations guide covers the move."
    question: Is a SQLite file enough for a team, or do I need a database?
  - answer: mcpd can forward traces to Langfuse, because it forwards what it stores as OTLP to any endpoint you name and Langfuse is one of the forwarding presets. You can run both side by side during a trial and leave your instrumentation unchanged.
    question: Can mcpd forward traces to Langfuse while I try it?
  - answer: "mcpd needs no model proxy or gateway. It is a daemon and does not call models for you. Nothing travels through it to reach a model, so if mcpd is slow or down, your agent isn't slowed or broken."
    question: Do I need a model proxy or gateway to use mcpd?
  - answer: "mcpd is free, and the hosted and self-hosted versions are the same product. No registry installs exist today. Start from the hosted version at mcpd.sh/app, send OTLP to https://api.mcpd.sh, or build the source at github.com/loruorg/mcpd, which needs Rust and Node."
    question: Is mcpd paid, and how do I install it?
image: /blog/langfuse-alternative-without-database/featured-ebcf7510244d.webp
image_alt: Illustration for How to run a Langfuse alternative without a database
publishDate: "2026-11-30"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/langfuse-alternative-without-database#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q107381745\",\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q141164091\",\"@type\":\"Organization\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]}],\"datePublished\":\"2026-11-30\",\"description\":\"Need a Langfuse alternative without a database? mcpd is one static binary that writes to a SQLite file, with no Postgres or ClickHouse. Send a first trace now.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"mcpd needs no database to stand up. It ships as one static binary with storage and the web interface built in, and writes to a single SQLite file by default, or :memory: to keep nothing. Postgres or ClickHouse are optional once a team outgrows one file, and the operations guide covers the move.\"},\"name\":\"Is a SQLite file enough for a team, or do I need a database?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"mcpd can forward traces to Langfuse, because it forwards what it stores as OTLP to any endpoint you name and Langfuse is one of the forwarding presets. You can run both side by side during a trial and leave your instrumentation unchanged.\"},\"name\":\"Can mcpd forward traces to Langfuse while I try it?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"mcpd needs no model proxy or gateway. It is a daemon and does not call models for you. Nothing travels through it to reach a model, so if mcpd is slow or down, your agent isn't slowed or broken.\"},\"name\":\"Do I need a model proxy or gateway to use mcpd?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"mcpd is free, and the hosted and self-hosted versions are the same product. No registry installs exist today. Start from the hosted version at mcpd.sh/app, send OTLP to https://api.mcpd.sh, or build the source at github.com/loruorg/mcpd, which needs Rust and Node.\"},\"name\":\"Is mcpd paid, and how do I install it?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1130645\",\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\",\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q17052116\",\"@type\":\"Organization\",\"description\":\"American cloud infrastructure provider\",\"name\":\"DigitalOcean\",\"sameAs\":[\"https://en.wikipedia.org/wiki/DigitalOcean\",\"https://www.wikidata.org/wiki/Q17052116\",\"https://www.google.com/search?kgmid=/m/0wyqzs4\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q334661\",\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q22661306\",\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\",\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2136322\",\"@type\":\"Thing\",\"description\":\"NoSQL database management software\",\"name\":\"Redis\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Redis\",\"https://www.wikidata.org/wiki/Q2136322\",\"https://www.google.com/search?kgmid=/m/09gnj_f\"]}],\"name\":\"How to run a Langfuse alternative without a database\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/VZSqMGu_h-gZ5y15izaaeonCOhPov2bn.webp\"},\"url\":\"https://mcpd.sh/blog/langfuse-alternative-without-database\"},{\"@id\":\"https://mcpd.sh/blog/langfuse-alternative-without-database#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q107381745\"},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"},{\"@id\":\"https://www.wikidata.org/wiki/Q141164091\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"9 Best Langfuse Alternatives for LLM Observability in 2027\",\"url\":\"https://www.digitalocean.com/resources/articles/langfuse-alternatives\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh\"},{\"@type\":\"CreativeWork\",\"name\":\"Arize Phoenix repository, LICENSE\",\"url\":\"https://github.com/Arize-ai/phoenix/blob/main/LICENSE\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"Langfuse alternative\",\"url\":\"https://www.cekura.ai/blogs/langfuse-alternative\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd repository\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"Running it · mcpd\",\"url\":\"https://mcpd.sh/docs/operations\"},{\"@type\":\"CreativeWork\",\"name\":\"Langfuse alternatives: Top 5 competitors compared (2026)\",\"url\":\"https://www.braintrust.dev/articles/langfuse-alternatives-2026\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh/\"},{\"@type\":\"CreativeWork\",\"name\":\"Forwarding · mcpd\",\"url\":\"https://mcpd.sh/docs/forwarding\"}],\"dateModified\":\"2026-11-30\",\"datePublished\":\"2026-11-30\",\"description\":\"Need a Langfuse alternative without a database? mcpd is one static binary that writes to a SQLite file, with no Postgres or ClickHouse. Send a first trace now.\",\"headline\":\"How to run a Langfuse alternative without a database\",\"image\":\"https://api.birchseek.com/m/VZSqMGu_h-gZ5y15izaaeonCOhPov2bn.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/langfuse-alternative-without-database#webpage\"},\"keywords\":[\"langfuse alternative without database\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/langfuse-alternative-without-database#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1130645\"},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\"},{\"@id\":\"https://www.wikidata.org/wiki/Q17052116\"},{\"@id\":\"https://www.wikidata.org/wiki/Q334661\"},{\"@id\":\"https://www.wikidata.org/wiki/Q22661306\"},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2136322\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":2663},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"AI-based tool made by Anthropic\",\"name\":\"Claude Code\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_Code\",\"https://www.wikidata.org/wiki/Q138457287\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - langfuse
  - llm observability
  - opentelemetry
  - sqlite
  - self-hosting
  - ai agents
title: How to run a Langfuse alternative without a database
---

**The Langfuse alternative without database setup is mcpd: [one static binary](https://mcpd.sh) with storage and the web interface built in, writing to a single SQLite file by default (or `:memory:`). [DigitalOcean's comparison](https://www.digitalocean.com/resources/articles/langfuse-alternatives) counts what a production self-hosted Langfuse runs: two application containers plus Postgres, ClickHouse, Redis and object storage. mcpd stands up without any of them, and Postgres or ClickHouse stay optional for a team.**

Your agent loops on a tool call in production, and you want to read that run today, before anyone stands up a database cluster. That is the job for a Langfuse alternative without database overhead. You need the prompt, the completion and the tool result for each repeated step. You need them before the next deploy, not after a week of infrastructure work.

After reading, you can sort the options by what must be running and where the data lives, send a first trace by setting `OTEL_EXPORTER_OTLP_ENDPOINT`, run a new backend beside Langfuse, and apply redaction, retention and access control to the data you keep.

> **Key Takeaways**
> - Arize Phoenix ships under [Elastic License 2.0](https://github.com/Arize-ai/phoenix/blob/main/LICENSE), which is source-available rather than open source.
> - mcpd [reads `gen_ai.*` and OpenInference `llm.*` attributes](https://mcpd.sh/docs/opentelemetry) and forwards OTLP with a [Langfuse preset](https://mcpd.sh/docs/forwarding), so you can leave in either direction.
> - [Redaction](https://mcpd.sh/docs/privacy) (drop, mask, partial, keyed hash) runs before storage.
> - mcpd sits outside the request path, so a stopped daemon costs you new traces while the agent keeps answering.

## Which services does a production Langfuse deployment run?

A production self-hosted Langfuse runs six services: a web container, a worker container and four stores that hold state. [DigitalOcean's Langfuse alternatives article](https://www.digitalocean.com/resources/articles/langfuse-alternatives) lists "two application containers, Postgres, ClickHouse, Redis, and object storage", and says that is all before the first trace arrives.

![Illustration for Which services does a production Langfuse deployment run?](/blog/langfuse-alternative-without-database/image-1-cd2d387c1934.webp)

A Docker Compose or Kubernetes deployment needs all six running:

1. Web container
2. Worker container
3. Postgres
4. ClickHouse
5. Redis
6. Object storage

[Cekura's roundup](https://www.cekura.ai/blogs/langfuse-alternative) describes the self-hosting cost as running "four stateful services". Items 3 to 6 are those four, and the two application containers are the only entries not counted as stateful.

Each stateful service needs its own disk, its own backup and its own upgrade step. Running all four means owning four separate plans for the day one of them fills up or goes down.

### Who owns Langfuse now

Langfuse changed hands this year. DigitalOcean writes that Langfuse "joined ClickHouse in 2026". Cekura gives the sequence: ClickHouse bought it in January, alerts and code evaluators arrived mid-year, and v4 followed in August.

Cekura also reports that the core is still MIT licensed. The service list is the same whichever release you run, so the operating footprint is what to weigh before you choose.

Counting stateful services is the test for whether an option needs a database to operate. Langfuse needs four. A tool that stores runs in one file inside one process needs none. That count is the simplest way to compare a Langfuse alternative without database dependencies with the stack you'd otherwise operate.

## Which Langfuse alternative without database overhead fits your team?

mcpd needs no database to stand up, because it is one binary with its storage built in, while a production Langfuse starts with four stateful services.

| | Langfuse | mcpd |
| --- | --- | --- |
| Licence | MIT (core) | Apache-2.0 |
| What must be running | Web and worker containers, Postgres, ClickHouse, Redis, object storage | One static binary |
| Default storage | Postgres, ClickHouse and object storage | One SQLite file |
| Database to stand up first | Yes | No |

Langfuse's core licence is MIT, so the cost of self-hosting it is the work of operating those six services.

[mcpd's repository](https://github.com/loruorg/mcpd) describes it as Apache-2.0, shipped as one static Rust binary with the storage and the web interface built in. A team can use Postgres or ClickHouse instead.

The SQLite file is still storage: what you skip is standing up a database server. That default suits one instance, and the [operations guide](https://mcpd.sh/docs/operations) documents the single-instance limits and the route to Postgres or ClickHouse once a team outgrows the file.

mcpd is a daemon, and its README says it is neither a gateway nor a proxy: "Nothing travels through mcpd to reach a model, so mcpd being slow or down cannot slow your agent or break it."

Your code exports spans to it over [OpenTelemetry](https://mcpd.sh/docs/opentelemetry) and calls the model directly. If the daemon stops, you lose new traces for that period, and the agent keeps answering.

Proxy tools do a different job. [Braintrust's comparison](https://www.braintrust.dev/articles/langfuse-alternatives-2026) describes Helicone as a "Multi-provider proxy with cost tracking". A proxy sits between your code and the model, so it can see and shape every request, and it becomes part of the request path. If the proxy slows down, so does every call your agent makes.

Which one fits depends on what you already run:

- Langfuse suits teams that already run Postgres, ClickHouse and Redis and want its feature set on infrastructure they operate.
- mcpd suits a solo operator or a small team that wants to read the bad run today from one file, with Postgres or ClickHouse available later.
- Helicone suits teams that want a proxy in front of several model providers, with cost tracking at that point.

## How do you send a first trace to a Langfuse alternative without database setup?

A first trace with plain OpenTelemetry needs the standard OTLP exporter variables pointed at mcpd and one span that carries `gen_ai.*` attributes. A good first run to read is the one where a tool call repeats until the bill rises.

1. Pick a route and meet its prerequisites. For the hosted version, sign up at [mcpd.sh/app](https://mcpd.sh/app) and copy the project key.

 To self-host, install both Rust and Node, because the interface is compiled into the binary and `make build` fails without either. Clone github.com/loruorg/mcpd, run `make build`, then `./target/release/mcpd demo`.

 Open http://localhost:4317 to see demo runs.

2. Set the exporter. Hosted:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

 Send the project key in the exporter's authentication header, as the [OpenTelemetry page](https://mcpd.sh/docs/opentelemetry) describes. A self-hosted daemon takes the same two variables with its own address in place of `https://api.mcpd.sh`. Run your agent once, and a new run appears in the interface within seconds.

3. Check the `gen_ai.*` attributes. Open a step: if the model name, token counts and cost appear, the attributes arrived.

 A step with no cost usually means the model name is missing or unknown, and an unknown model has no cost, not a cost of zero.

4. Find the looping run. Filter by the `no_tool_loop` scorer, sort by cost per run, and open the lowest-scoring run in the waterfall.

 Read the prompt and the completion on each repeated step. If every completion asks for the same tool call with the same arguments, the tool result isn't changing the model's mind. Check what the tool returned on the first call: an empty result or an error message the model can't act on is worth ruling out first. Fix that, run the agent once more, and compare the new run with the old one.

Because nothing reaches the model through mcpd, recording spans adds no failure path to the agent. The [quickstart](https://mcpd.sh/docs/quickstart) walks the same route with your own agent, and you can [start free on the hosted version](https://mcpd.sh/app).

## How do you migrate to a Langfuse alternative without a database?

Migrating to mcpd means changing one exporter endpoint, keeping your instrumentation as it is, and forwarding the same spans on to Langfuse until you have compared runs.

The [OpenTelemetry ingestion docs](https://mcpd.sh/docs/opentelemetry) say mcpd reads both the OpenTelemetry `gen_ai.*` and the OpenInference `llm.*` attributes, so existing instrumentation works unchanged.

1. Change the exporter endpoint. Set the two standard variables, restart the agent and leave the instrumentation code alone. If you used the [HTTP API or an SDK](https://mcpd.sh/docs/integrating) instead, this step does not apply.

   ```shell
   # previously: your Langfuse OTLP endpoint
   export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
   export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
   ```

2. Confirm that spans arrive with model, tokens and cost. Run one agent task, open the run, and check that each model step shows the model name, input and output tokens, and a cost. A missing cost usually means the model isn't in the price book.

3. Enable forwarding to Langfuse for the trial. The [forwarding docs](https://mcpd.sh/docs/forwarding) say mcpd forwards what it stores as OTLP to any endpoint you name, and Langfuse is one of the forwarding presets.

 Before you switch it on, read Langfuse's OpenTelemetry endpoint documentation, which says how it ingests traces and which attributes it maps. Attributes it doesn't map won't appear there.

4. Compare the same runs in both. Pick 5 to 10 runs, including one failure, and check that the prompt, the completion, the token counts and the tool calls match. Differences in cost usually trace back to different price tables.

5. Keep or drop the forward. Keep it while another team still reads Langfuse, and remove it when nobody opens those traces any more. Don't rush this step: the forward is the safety net that lets you check a Langfuse alternative without database servers against the tool your team already trusts. When you do remove it, tell the people who read Langfuse first, so nobody goes looking for a run that isn't there.

The route also runs the other way. The same OTLP stream can leave mcpd for any endpoint, so you can move off mcpd later without touching the agent's instrumentation.

If agents run in several places, run mcpd in [relay mode](https://mcpd.sh/docs/relay) on a collector beside them.

## How do you keep self-hosted trace data under control?

Self-hosted trace data stays under control through five settings on the same mcpd binary a solo operator runs on a SQLite file: redaction, retention, key scopes, sign-in and an audit log. A platform team turns on more of that one product, and the [security documentation](https://mcpd.sh/docs/security) covers each control.

Redaction comes first, because it decides what exists to be protected. If a secret never reaches the store, you don't have to guard it, back it up or explain it to an auditor later. The [mcpd privacy docs](https://mcpd.sh/docs/privacy) put the rule this way: "Redaction runs before the write, because a secret deleted afterwards was still written down."

Four modes apply to every signal:

- drop
- mask
- partial
- keyed hash
 A keyed hash still lets you group runs by the same customer address without storing the address.

Retention is set in days, so old prompts and completions age out on a schedule. mcpd handles an erasure request about a person as a request about that person.

Access control starts with API keys, each carrying one of these scopes:

- ingest
- read
- write
- execute
- worker
- admin
 With no keys set, ingest and reads are open, which suits a laptop and nothing else. Before a second person or a shared server can reach the daemon, create keys and give each one the narrowest scope that does the job. An agent that only sends traces needs ingest, and a dashboard that only displays runs needs read.

A team adds accounts on top:

- Organisations, with the roles viewer, member, admin and owner.
- Single sign-on with any OpenID Connect provider, plus SCIM for provisioning.
- Quotas per account.
- An audit log, which is what you open when an auditor asks who saw what.

These run on the hosted service (started with `--signup`) or on your own cluster (started with `--accounts`), with Postgres or ClickHouse as the store.

Forwarding to another endpoint happens only when you name one. With a Langfuse alternative without database servers to guard, your trace data stays in the file or store you chose until you decide otherwise. Before you name a forwarding target, check that the receiving side applies the same redaction and retention rules you set here.

## When is staying on Langfuse the right call?

Staying on Langfuse is the right call when your team already runs its stack and trusts it. If Postgres, ClickHouse, Redis and object storage are already in your runbooks and on your pager rota, the operating cost is paid, and a move would swap one set of tools for another.

Langfuse has also kept shipping. If the features you rely on are already in your release, a Langfuse alternative without database servers has to offer something your team values more than those features. For some teams that's the time saved on operations, and for others it's nothing at all.

Match your situation to an option:

- Stay on Langfuse if the ClickHouse-backed stack is already operated and trusted, and you want its alerts and code evaluators without a move.
- Pick a no-database daemon such as mcpd if you are a solo operator or a team of two or three, and reading the one bad run today matters more than owning a stack.
- Pick mcpd on your own cluster, backed by Postgres or ClickHouse, if you are a platform team that needs redaction, retention, access control and an audit log on infrastructure you already run.
- Check Phoenix or MLflow if their documented storage and licence terms fit your organisation's rules.

The deciding cost is who operates the system, not which product has the longer feature list. A team with a database engineer on call and a team of one pay differently for the same six services.

## Frequently asked questions

### Is a SQLite file enough for a team, or do I need a database?

mcpd needs no database to stand up. Postgres or ClickHouse are optional once a team outgrows one file, and the [operations guide](https://mcpd.sh/docs/operations) covers the move.

### Can mcpd forward traces to Langfuse while I try it?

mcpd forwards what it stores as OTLP to any endpoint you name, and Langfuse is one of the [forwarding presets](https://mcpd.sh/docs/forwarding). You can run both side by side during a trial and leave your instrumentation unchanged.

### Do I need a model proxy or gateway to use mcpd?

mcpd needs no model proxy. The [mcpd README](https://github.com/loruorg/mcpd) says it is a daemon, not a gateway, and it doesn't call models for you. Nothing travels through it to reach a model, so if mcpd is slow or down, your agent isn't slowed or broken.

### Is mcpd paid, and how do I install it?

[mcpd's home page](https://mcpd.sh/) says mcpd is free, and the hosted and self-hosted versions are the same product. No registry installs exist today, so start from the hosted version at mcpd.sh/app, send OTLP to https://api.mcpd.sh, or build the source at github.com/loruorg/mcpd, which needs Rust and Node.

## Send one trace to mcpd and read the run

Pick the one run that misbehaved, the looping tool call or the wrong answer a user reported, and send only that trace. It is the quickest test of whether a Langfuse alternative without database setup fits your stack.

Two start routes work today:

- For the hosted version, sign up at [mcpd.sh/app](https://mcpd.sh/app), create a project key, and set `OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh` and `OTEL_EXPORTER_OTLP_PROTOCOL=http/json` in your agent's environment.
- To self-host, build from [github.com/loruorg/mcpd](https://github.com/loruorg/mcpd) with Rust and Node installed. You stand up no database.

Run the agent once, open the bad run, and read the prompt and the completion on the step that repeated. If the answer is on the screen, you've learned what you needed without standing up a single database server. If it isn't, you've lost very little, and you can point the exporter back where it was.

If Langfuse stays in the picture, switch on its forwarding preset and run both tools on the same traffic before you decide which one to keep. Reading the same run in both is the fairest way to judge a Langfuse alternative without database servers against the tool you already have.

[Start free](https://mcpd.sh/app) and read your first run today.

## Sources

[mcpd · The unopinionated agent observatory.](https://mcpd.sh) · [9 Best Langfuse Alternatives for LLM Observability in 2027](https://www.digitalocean.com/resources/articles/langfuse-alternatives) · [Arize Phoenix repository, LICENSE](https://github.com/Arize-ai/phoenix/blob/main/LICENSE) · [OpenTelemetry · mcpd](https://mcpd.sh/docs/opentelemetry) · [Privacy · mcpd](https://mcpd.sh/docs/privacy) · [Langfuse alternative](https://www.cekura.ai/blogs/langfuse-alternative) · [mcpd repository](https://github.com/loruorg/mcpd) · [Running it · mcpd](https://mcpd.sh/docs/operations). Every other source is linked where the article cites it.
