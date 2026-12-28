---
description: "Open source Langfuse alternatives by licence and weight: mcpd is Apache-2.0 and one binary, OpenLIT is Apache-2.0. How to run one beside Langfuse."
faq:
  - answer: "mcpd is Apache-2.0 and runs as one binary with built-in SQLite storage and a web interface. You have no database or queue to stand up."
    question: "What is the lightest open source Langfuse alternative to self-host?"
  - answer: "Its core is MIT licensed, according to a 2026 comparison of its alternatives. The ee/ folders in its repository have commercial terms."
    question: "Is Langfuse open source?"
  - answer: "Yes. Keep your exporter pointed at a daemon you run and let its Langfuse preset send the same traces onward while you compare."
    question: "Can I run mcpd and Langfuse side by side?"
  - answer: "No. Your agent calls the model provider directly and sends only telemetry to mcpd, so if mcpd is slow or down the agent keeps working."
    question: "Is mcpd a proxy?"
  - answer: "In one SQLite file by default. A team can use Postgres or ClickHouse with the same binary, as the operations guide describes."
    question: "Where does mcpd keep its data?"
image: /blog/open-source-langfuse-alternative/featured-ab5fb1f414a3.webp
image_alt: "Illustration for Open source Langfuse alternative: Licences compared"
publishDate: "2026-11-18"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/open-source-langfuse-alternative#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\",\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]}],\"datePublished\":\"2026-11-18\",\"description\":\"Open source Langfuse alternatives by licence and weight: mcpd is Apache-2.0 and one binary, OpenLIT is Apache-2.0. How to run one beside Langfuse.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"mcpd is Apache-2.0 and runs as one binary with built-in SQLite storage and a web interface. You have no database or queue to stand up.\"},\"name\":\"What is the lightest open source Langfuse alternative to self-host?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Its core is MIT licensed, according to a 2026 comparison of its alternatives. The ee/ folders in its repository have commercial terms.\"},\"name\":\"Is Langfuse open source?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes. Keep your exporter pointed at a daemon you run and let its Langfuse preset send the same traces onward while you compare.\"},\"name\":\"Can I run mcpd and Langfuse side by side?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. Your agent calls the model provider directly and sends only telemetry to mcpd, so if mcpd is slow or down the agent keeps working.\"},\"name\":\"Is mcpd a proxy?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"In one SQLite file by default. A team can use Postgres or ClickHouse with the same binary, as the operations guide describes.\"},\"name\":\"Where does mcpd keep its data?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q117340550\",\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q334661\",\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q134366868\",\"@type\":\"Thing\",\"name\":\"OpenLit\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q134366868\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q21708200\",\"@type\":\"Organization\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q125446413\",\"@type\":\"Organization\",\"description\":\"large language model company\",\"name\":\"LlamaIndex\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LlamaIndex\",\"https://www.wikidata.org/wiki/Q125446413\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q22661306\",\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]}],\"name\":\"Open source Langfuse alternatives: Licences compared\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/OU8a4tmRI_Kah5yyOy9bkaGnhA_FY81P.webp\"},\"url\":\"https://mcpd.sh/blog/open-source-langfuse-alternative\"},{\"@id\":\"https://mcpd.sh/blog/open-source-langfuse-alternative#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh\"},{\"@type\":\"CreativeWork\",\"name\":\"9 Best Langfuse Alternatives for LLM Observability in 2026\",\"url\":\"https://www.cekura.ai/blogs/langfuse-alternative\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"Best Langfuse alternatives (open source, 2026) | OpenLIT\",\"url\":\"https://openlit.io/blogs/langfuse-alternatives\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"loruorg/mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"Integrating · mcpd\",\"url\":\"https://mcpd.sh/docs/integrating\"},{\"@type\":\"CreativeWork\",\"name\":\"Running it · mcpd\",\"url\":\"https://mcpd.sh/docs/operations\"},{\"@type\":\"CreativeWork\",\"name\":\"Evaluation · mcpd\",\"url\":\"https://mcpd.sh/docs/evaluation\"},{\"@type\":\"CreativeWork\",\"name\":\"Alerting · mcpd\",\"url\":\"https://mcpd.sh/docs/alerting\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd security documentation\",\"url\":\"https://mcpd.sh/docs/security\"},{\"@type\":\"CreativeWork\",\"name\":\"Forwarding · mcpd\",\"url\":\"https://mcpd.sh/docs/forwarding\"}],\"dateModified\":\"2026-11-18\",\"datePublished\":\"2026-11-18\",\"description\":\"Open source Langfuse alternatives by licence and weight: mcpd is Apache-2.0 and one binary, OpenLIT is Apache-2.0. How to run one beside Langfuse.\",\"headline\":\"Open source Langfuse alternatives: Licences compared\",\"image\":\"https://api.birchseek.com/m/OU8a4tmRI_Kah5yyOy9bkaGnhA_FY81P.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/open-source-langfuse-alternative#webpage\"},\"keywords\":[\"open source langfuse alternative\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/open-source-langfuse-alternative#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q117340550\"},{\"@id\":\"https://www.wikidata.org/wiki/Q334661\"},{\"@id\":\"https://www.wikidata.org/wiki/Q134366868\"},{\"@id\":\"https://www.wikidata.org/wiki/Q21708200\"},{\"@id\":\"https://www.wikidata.org/wiki/Q125446413\"},{\"@id\":\"https://www.wikidata.org/wiki/Q22661306\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1200},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology company, a subsidiary of Alphabet Inc.\",\"name\":\"Google\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Google\",\"https://www.wikidata.org/wiki/Q95\",\"https://www.google.com/search?kgmid=/m/045c7b\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"artificial intelligence tool for code autocompletion\",\"name\":\"GitHub Copilot\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub_Copilot\",\"https://www.wikidata.org/wiki/Q107435063\",\"https://www.google.com/search?kgmid=/g/11q83qbj3d\"]},{\"@type\":\"Thing\",\"description\":\"Chinese artificial intelligence company\",\"name\":\"DeepSeek\",\"sameAs\":[\"https://en.wikipedia.org/wiki/DeepSeek\",\"https://www.wikidata.org/wiki/Q131577453\",\"https://www.google.com/search?kgmid=/g/11wvrb0s91\"]},{\"@type\":\"Thing\",\"description\":\"creation or optimization of a prompt to be given to an artificial intelligence model\",\"name\":\"Prompt engineering\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Prompt_engineering\",\"https://www.wikidata.org/wiki/Q108941486\",\"https://www.google.com/search?kgmid=/g/11p6kpgt_n\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"French AI company\",\"name\":\"Mistral AI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Mistral_AI\",\"https://www.wikidata.org/wiki/Q119718658\",\"https://www.google.com/search?kgmid=/g/11kqf7g_rz\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - langfuse alternative
  - open source
  - llm observability
  - opentelemetry
  - self-hosting
  - mcpd
title: "Open source Langfuse alternatives: Licences compared"
---

If you want an open source Langfuse alternative that is light to self-host, look at mcpd: Apache-2.0, [one static binary](https://mcpd.sh) with storage and the web interface built in. [OpenLIT](https://openlit.io/blogs/langfuse-alternatives) is Apache-2.0 as well. [Langfuse's core](https://www.cekura.ai/blogs/langfuse-alternative) is MIT. All of them take OpenTelemetry data, so you can run one beside Langfuse before you decide.

People usually look for one because they don't want to run a multi-service stack, or because a security team has to read the licence first.

## What does each licence cover?

![Illustration for Which open source Langfuse alternatives are actually open source?](/blog/open-source-langfuse-alternative/image-1-c657dcdda25c.webp)

| Tool | Licence | What the licence covers |
| --- | --- | --- |
| Langfuse | MIT | The core, with commercial `ee/` folders |
| OpenLIT | Apache-2.0 | The self-hosted stack |
| mcpd | Apache-2.0 | The repository at github.com/loruorg/mcpd |

To check any tool yourself, read the top-level `LICENSE` file, then search the tree for more files with that name. A second one in a subdirectory means that directory has its own terms. If the project's licensing page disagrees with the files, assume the narrower reading.

In Langfuse, a self-hosted licence key switches on project-level roles, retention policies, SCIM, audit logs and server-side masking, as of December 2026.

## Which kind of tool do you need?

An instrumentation library wraps your model and tool calls and emits spans. It stores nothing.

A platform receives those spans, stores and indexes them, prices the tokens and draws the waterfall. The [mcpd concepts guide](https://mcpd.sh/docs/concepts) defines the terms.

A proxy or gateway receives every request your agent makes and forwards it to the provider. Each call waits on it, and if it goes down, every call fails even when the model is healthy.

mcpd is a platform that runs as a daemon. [Nothing travels through it](https://github.com/loruorg/mcpd) to reach a model. You can use it with plain OpenTelemetry and no mcpd package, or with one of its [six SDKs](https://mcpd.sh/docs/integrating).

## Is it lighter to run?

| Criterion | Langfuse, self-hosted | mcpd by default | mcpd for a team |
| --- | --- | --- | --- |
| Stateful services | Four | None to stand up | Postgres or ClickHouse |
| Where traces live | Those services | One SQLite file | Your database |
| Core licence | MIT | Apache-2.0 | Apache-2.0 |

[Cekura](https://www.cekura.ai/blogs/langfuse-alternative) lists "not wanting to run four stateful services to self-host" among the reasons teams look elsewhere.

`docker run -p 4317:4317 -v mcpd-data:/data ghcr.io/loruorg/mcpd` starts mcpd, and http://localhost:4317 opens it. To build from source you need Rust and Node:

```shell
git clone https://github.com/loruorg/mcpd
cd mcpd
make build
./target/release/mcpd demo
```

A platform team runs the same binary, with `--accounts` for SSO, SCIM and an audit log. There is a Helm chart at `oci://ghcr.io/loruorg/charts/mcpd`, and the [operations guide](https://mcpd.sh/docs/operations) covers probes and upgrades.

If you rely on Langfuse's prompt and evaluation workflow, four services may be a fair price for it.

## How do you move over OpenTelemetry?

1. Change the exporter variables on an agent that already emits `gen_ai.*` spans, and add your project key in the form the [OpenTelemetry docs](https://mcpd.sh/docs/opentelemetry) give:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

2. List the attributes your spans carry, and check the ones that only one tool reads.

3. Run both. A daemon you run can forward to Langfuse with a [preset](https://mcpd.sh/docs/forwarding), or you can add a second OTLP exporter in your SDK or collector.

4. Pick 10 runs and compare the trace tree, token counts and payloads. Check cost last: a gap in mcpd's cost column means a [model missing from the price book](https://mcpd.sh/docs/cost).

5. When they match, remove the Langfuse target. To go back, point the exporter at Langfuse again.

This works for LangChain, LangGraph, LlamaIndex, CrewAI, the Vercel AI SDK and the OpenAI Agents SDK through their existing instrumentation.

## How do you find one bad run and its cost?

A refund agent calls a `lookup_order` tool again and again, and the day's spend jumps. In mcpd, [search](https://mcpd.sh) for a phrase the model keeps repeating, such as "let me check that order again". Open the hit. The waterfall shows one `lookup_order` span repeated, and the conversation shows the model asking for the same lookup with the same arguments. The `no_tool_loop` scorer flags that pattern.

Each step is priced once, at ingest, from a price book that handles cached tokens, long-prompt tiers and service tiers. On a daemon you run, [monitors](https://mcpd.sh/docs/alerting) check cost, latency, error rate and mean score every 60 s and call your webhook once.

## What do self-hosters need before real prompts arrive?

Read each tool's documentation against this list. mcpd's [security documentation](https://mcpd.sh/docs/security) covers all of it.

1. Redaction before storage.
2. Retention in days.
3. Erasure by person, so a data subject's request doesn't mean deleting everything.
4. Key scopes. mcpd has six: ingest, read, write, execute, worker and admin. With no keys set, ingest and reads are open, which is for a laptop only.
5. Roles, SSO and SCIM. mcpd's roles are viewer, member, admin and owner. Single sign-on works with any OpenID Connect provider (Google, Microsoft Entra ID, Okta, Auth0), and GitHub goes through an OAuth app.
6. An audit log of who opened what.
7. No outbound traffic by default. mcpd makes no update checks, usage reports or telemetry calls.

If agents run in several regions, a [relay](https://mcpd.sh/docs/relay) beside them ships spans to the daemon.

## When should you stay on Langfuse?

When your team edits prompts and evaluators there every day. [OpenLIT's comparison](https://openlit.io/blogs/langfuse-alternatives) credits it with "mature prompt and eval UX, solid self-host options, and a large community." A trace viewer is quick to replace, and a prompt library is not.

If running the stack is your only complaint, Langfuse Cloud may be less work than a new tool. As of December 2026 it is free for 50,000 units a month, and paid plans start at $29.

## Frequently asked questions

### What is the lightest open source Langfuse alternative to self-host?

[mcpd](https://github.com/loruorg/mcpd) is Apache-2.0 and runs as one binary with built-in SQLite storage and a web interface. You have no database or queue to stand up.

### Is Langfuse open source?

Its core is MIT licensed, according to a [2026 comparison of its alternatives](https://www.cekura.ai/blogs/langfuse-alternative). The `ee/` folders in its repository have commercial terms.

### Can I run mcpd and Langfuse side by side?

Yes. Keep your exporter pointed at a daemon you run and let its [Langfuse preset](https://mcpd.sh/docs/forwarding) send the same traces onward while you compare.

### Is mcpd a proxy?

No. Your agent calls the model provider directly and sends only telemetry to mcpd, so if mcpd is slow or down the agent keeps working.

### Where does mcpd keep its data?

In one SQLite file by default. A team can use Postgres or ClickHouse with the same binary, as the [operations guide](https://mcpd.sh/docs/operations) describes.

## Try it

Self-hosting mcpd is free, with every feature. The [hosted version](https://mcpd.sh/app) is free up to 100,000 events a month. Keep Langfuse running until you're sure. The [quickstart](https://mcpd.sh/docs/quickstart) covers the first trace.

## Sources

[9 Best Langfuse Alternatives for LLM Observability in 2026](https://www.cekura.ai/blogs/langfuse-alternative) · [Best Langfuse alternatives (open source, 2026) | OpenLIT](https://openlit.io/blogs/langfuse-alternatives) · [mcpd · The unopinionated agent observatory.](https://mcpd.sh) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [loruorg/mcpd README](https://github.com/loruorg/mcpd) · [Integrating · mcpd](https://mcpd.sh/docs/integrating) · [Evaluation · mcpd](https://mcpd.sh/docs/evaluation) · [mcpd security documentation](https://mcpd.sh/docs/security).
