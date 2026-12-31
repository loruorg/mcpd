---
description: "Langfuse vs Arize Phoenix? Choose by operations: Langfuse needs ClickHouse, Redis and S3, Phoenix starts as one container. Compare licences, then test both."
faq:
  - answer: "You can send the same traces to both tools if your instrumentation exports OTLP. Add a second exporter, or send to an OpenTelemetry Collector that fans out to both backends. Check each tool's docs for the endpoint, protocol and attribute mapping before you switch it on."
    question: Can I send the same traces to Langfuse and Phoenix at once?
  - answer: "Phoenix can be used for production tracing, according to Arize's comparison page, which says both tools support tracing, evaluation, experimentation and prompt management in development and production. It also says Phoenix can be hosted out-of-the-box as a single container. Read the Phoenix deployment docs for storage before you send production volume."
    question: Can Phoenix be used for production tracing?
  - answer: Additional Enterprise features need a licence, while core tracing, evaluation, prompt management and APIs are MIT-licensed, according to Langfuse. The Enterprise edition page in the Langfuse docs lists the gated modules. Check it for SSO, audit logs and access control before you plan a rollout.
    question: Which Langfuse features need an Enterprise licence?
image: /blog/langfuse-vs-arize-phoenix/featured-f139a16e3bf4.webp
image_alt: "Illustration for Langfuse vs arize phoenix: Which should you pick?"
publishDate: "2026-12-30"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/langfuse-vs-arize-phoenix#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\",\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2136322\",\"@type\":\"Thing\",\"description\":\"NoSQL database management software\",\"name\":\"Redis\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Redis\",\"https://www.wikidata.org/wiki/Q2136322\",\"https://www.google.com/search?kgmid=/m/09gnj_f\"]}],\"dateModified\":\"2026-12-31\",\"datePublished\":\"2026-12-30\",\"description\":\"Langfuse vs Arize Phoenix? Choose by operations: Langfuse needs ClickHouse, Redis and S3, Phoenix starts as one container. Compare licences, then test both.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can send the same traces to both tools if your instrumentation exports OTLP. Add a second exporter, or send to an OpenTelemetry Collector that fans out to both backends. Check each tool's docs for the endpoint, protocol and attribute mapping before you switch it on.\"},\"name\":\"Can I send the same traces to Langfuse and Phoenix at once?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Phoenix can be used for production tracing, according to Arize's comparison page, which says both tools support tracing, evaluation, experimentation and prompt management in development and production. It also says Phoenix can be hosted out-of-the-box as a single container. Read the Phoenix deployment docs for storage before you send production volume.\"},\"name\":\"Can Phoenix be used for production tracing?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Additional Enterprise features need a licence, while core tracing, evaluation, prompt management and APIs are MIT-licensed, according to Langfuse. The Enterprise edition page in the Langfuse docs lists the gated modules. Check it for SSO, audit logs and access control before you plan a rollout.\"},\"name\":\"Which Langfuse features need an Enterprise licence?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q2593067\",\"@type\":\"Thing\",\"description\":\"cloud storage service offered by Amazon Web Services\",\"name\":\"Amazon S3\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Amazon_S3\",\"https://www.wikidata.org/wiki/Q2593067\",\"https://www.google.com/search?kgmid=/m/025tp88\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q192490\",\"@type\":\"Thing\",\"description\":\"free and open-source relational database management system\",\"name\":\"PostgreSQL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/PostgreSQL\",\"https://www.wikidata.org/wiki/Q192490\",\"https://www.google.com/search?kgmid=/m/05ynw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q334661\",\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q319417\",\"@type\":\"Thing\",\"description\":\"serverless relational database management system (RDBMS)\",\"name\":\"SQLite\",\"sameAs\":[\"https://en.wikipedia.org/wiki/SQLite\",\"https://www.wikidata.org/wiki/Q319417\",\"https://www.google.com/search?kgmid=/m/01kgq9\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q104835286\",\"@type\":\"Thing\",\"description\":\"software license published by Elastic\",\"name\":\"Elastic License\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q104835286\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q25048844\",\"@type\":\"Organization\",\"description\":\"software technology company\",\"name\":\"Dynatrace\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Dynatrace\",\"https://www.wikidata.org/wiki/Q25048844\",\"https://www.google.com/search?kgmid=/m/012vp28t\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q115305900\",\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]}],\"name\":\"Langfuse vs Arize Phoenix: which should you pick?\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/MQiXOy74DlrYeChuzFChuqKqUCxGZgKZ.webp\"},\"url\":\"https://mcpd.sh/blog/langfuse-vs-arize-phoenix\"},{\"@id\":\"https://mcpd.sh/blog/langfuse-vs-arize-phoenix#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2136322\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Arize vs. Langfuse\",\"url\":\"https://arize.com/compare/arize-vs-langfuse/\"},{\"@type\":\"CreativeWork\",\"name\":\"Langfuse alternative? Arize Phoenix vs Langfuse: Key differences\",\"url\":\"https://arize.com/docs/phoenix/resources/frequently-asked-questions/langfuse-alternative-arize-phoenix-vs-langfuse-key-differences\"},{\"@type\":\"CreativeWork\",\"name\":\"Langfuse vs. Arize AX and Arize Phoenix - Langfuse\",\"url\":\"https://langfuse.com/compare/arize-phoenix\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"How to run a Langfuse alternative without a database\",\"url\":\"https://mcpd.sh/blog/langfuse-alternative-without-database\"}],\"dateModified\":\"2026-12-31\",\"datePublished\":\"2026-12-30\",\"description\":\"Langfuse vs Arize Phoenix? Choose by operations: Langfuse needs ClickHouse, Redis and S3, Phoenix starts as one container. Compare licences, then test both.\",\"headline\":\"Langfuse vs Arize Phoenix: which should you pick?\",\"image\":\"https://api.birchseek.com/m/MQiXOy74DlrYeChuzFChuqKqUCxGZgKZ.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/langfuse-vs-arize-phoenix#webpage\"},\"keywords\":[\"langfuse vs arize phoenix\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/langfuse-vs-arize-phoenix#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q2593067\"},{\"@id\":\"https://www.wikidata.org/wiki/Q192490\"},{\"@id\":\"https://www.wikidata.org/wiki/Q334661\"},{\"@id\":\"https://www.wikidata.org/wiki/Q319417\"},{\"@id\":\"https://www.wikidata.org/wiki/Q104835286\"},{\"@id\":\"https://www.wikidata.org/wiki/Q25048844\"},{\"@id\":\"https://www.wikidata.org/wiki/Q115305900\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":2492},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"large language model company\",\"name\":\"LlamaIndex\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LlamaIndex\",\"https://www.wikidata.org/wiki/Q125446413\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - langfuse
  - arize phoenix
  - llm observability
  - opentelemetry
  - self-hosting
  - llm tracing
title: "Langfuse vs Arize Phoenix: which should you pick?"
updatedDate: "2026-12-31"
---

**For Langfuse vs Arize Phoenix, choose by operations: how many stores you will run, who owns the data, and whether you already use Arize AX. [Arize's comparison page](https://arize.com/compare/arize-vs-langfuse/) says Phoenix is built on OpenTelemetry and OpenInference, so instrumentation that exports OTLP with `gen_ai.*` or `llm.*` attributes can reach either backend. You can add the other tool later or feed both, which keeps the choice reversible.**

A refund agent that calls the same order-lookup tool 30 times before a step cap stops it pushes up the next morning's bill, and a dashboard of averages cannot say why. You need the one run, and the one step, that caused it.

After reading, you can settle Langfuse vs Arize Phoenix for your situation and send the same trace to both tools.

> **Key Takeaways**
> - Feature lists overlap, so self-hosting weight and licence terms decide most Langfuse vs Arize Phoenix choices.
> - Self-hosted Phoenix starts as one container but needs a shared database once a team shares the data.
> - Read the Phoenix LICENSE file yourself, since the Elastic License 2.0 label here comes from Langfuse's comparison page.

## Langfuse vs Arize Phoenix: how do licence, storage and retention differ?

Langfuse and Arize Phoenix differ most in licence terms and in how many stores a self-hosted install needs.

![Illustration for Langfuse vs Arize Phoenix: how do licence, storage and retention differ?](/blog/langfuse-vs-arize-phoenix/image-1-1595ac8f8444.webp)

| Criterion | Langfuse | Arize Phoenix |
| --- | --- | --- |
| Licence | MIT core, Enterprise features need a licence | Elastic License 2.0 (source-available), AX is proprietary |
| Stores to set up | ClickHouse, Redis, S3 | Single container |
| Instrumentation | Outside libraries | Arize-maintained layer on OpenTelemetry |

[Langfuse's comparison page](https://langfuse.com/compare/arize-phoenix) says its core tracing, evaluation, prompt management and APIs are MIT-licensed, and that additional Enterprise features require a licence. The same page describes Phoenix as source-available under Elastic License 2.0, next to the proprietary AX platform.

That is a competitor's summary, so read the LICENSE file in the Phoenix repository before you commit. Give your legal reviewers the licence text itself, not a vendor's summary, and tell them how you plan to run and share the tool.

Ownership also differs. Langfuse's page states that Arize is part of Dynatrace following an acquisition completed on October 1, 2026.

On licence alone, Langfuse suits teams that want an MIT-licensed core covering tracing, prompts, datasets and evaluation. Phoenix suits teams whose legal reviewers accept Elastic License 2.0 terms.

## What does it take to self-host each tool in production?

Self-hosting Langfuse means running separate stores beside the application, while Phoenix starts as one container.

| Criterion | Langfuse | Arize Phoenix |
| --- | --- | --- |
| Stores to set up | ClickHouse, Redis, S3 | Single container |
| Linking work before the first trace | Yes, across separate stores | None |
| Storage once a team shares the data | Already a multi-store stack | Shared database such as PostgreSQL |

[Arize's comparison page](https://arize.com/docs/phoenix/resources/frequently-asked-questions/langfuse-alternative-arize-phoenix-vs-langfuse-key-differences) says Langfuse requires you to set up and link ClickHouse, Redis and S3 separately, while Phoenix can be hosted as a single container. Arize maintains Phoenix, so treat that as a vendor's account of a rival and cost each stack from each project's own deployment docs.

A single container lets a solo engineer start without a database cluster to patch afterwards.

If that container keeps its data in a local file, the file belongs to one host. Once a second replica or a team needs the same data, you move to a shared database such as PostgreSQL, and you then run the kind of store you set out to avoid.

A platform team needs retention, redaction and access control on its own cluster. For that team, a multi-store stack is a known amount of operations work. The guide to [running Langfuse self-hosted or in the cloud](https://mcpd.sh/blog/langfuse-self-hosted-vs-cloud) covers when to run the stack yourself.

Langfuse fits platform teams that already operate ClickHouse, Redis and S3-compatible storage and want retention and access control in one stack on their own cluster. Phoenix fits a solo engineer or a small team that wants a first trace from one container and will add a shared database as the team grows.

## How does each tool ingest OpenTelemetry traces?

Both tools ingest OpenTelemetry traces over OTLP, and they differ in who maintains the instrumentation that produces those traces.

OpenInference defines `llm.*` attributes and span kinds for AI traces, and OpenTelemetry's GenAI conventions define `gen_ai.*` attributes. Both travel over OTLP, so a backend that maps them can read either. 

Phoenix starts from the OpenInference side. [Arize's FAQ](https://arize.com/docs/phoenix/resources/frequently-asked-questions/langfuse-alternative-arize-phoenix-vs-langfuse-key-differences) says the company "maintains its own layer that operates in concert with OpenTelemetry for instrumentation", and [its comparison page](https://arize.com/compare/arize-vs-langfuse/) describes Phoenix as an "OpenTelemetry- and OpenInference-based foundation".

The same FAQ says Langfuse "relies on outside instrumentation libraries to generate traces", so a Langfuse setup usually starts from whichever instrumentation you already run.

In both cases the wire format is OTLP, and the exporter does not know which backend sits on the other end. It reads two standard environment variables:

```shell
# Any OpenTelemetry SDK or auto-instrumentation reads these two variables.
# Swap the values to change backend; the instrumented code stays the same.
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json

# For Langfuse or Phoenix, copy the endpoint and protocol from that tool's
# own OTLP documentation. Do not infer the path from another backend.
```

Because the backend is a configuration value, you can start with one tool and add the other later. A collector, or one hop that forwards, can also feed both at once. You can trial each tool with real traffic and keep the one your team prefers.

| Route | What changes | What stays the same |
| --- | --- | --- |
| One backend | The endpoint value | The instrumented code |
| Switch backend | The endpoint and protocol values | The spans and their attributes |
| Both backends | A second exporter or a collector | The instrumented code |

mcpd can be that hop. Its [OpenTelemetry documentation](https://mcpd.sh/docs/opentelemetry) describes ingestion with support for GenAI and OpenInference semantic conventions, so one trace carrying either prefix is readable in mcpd. If you need one trace in two backends today, an OpenTelemetry Collector with two OTLP exporters does the same job. Confirm the forwarding targets in the [mcpd documentation](https://mcpd.sh/blog/mcpd-documentation) before you rely on that hop.

## How do you trace a looping refund agent to the run that explains it?

A looping refund agent leaves its evidence in one run, and you reach it by starting from the complaint and narrowing to a single step. The same walk works in Langfuse and in Phoenix.

A customer says a refund took far too long, and the next bill is higher than usual. You suspect the run called `lookup_order` 30 times with `{"order_id": "A-1042"}` before a step cap of 30 ended it.

1. Find the run. Filter by the customer's session, user or the time of the complaint, then open that trace.

2. Read the step tree for repetition: the same tool name with identical arguments, step after step. A healthy run changes the arguments or moves on to the next tool. A looping run repeats the same call and gets the same result back.

3. Compare tokens and cost per step. If each call appends the full previous result to the prompt, input tokens climb with every step, and so does the cost.

4. Stop at the first step that diverges, which is the first repeat. Note the tool result that step received.

Open that step and read the prompt the model received and the completion it returned. Often the tool result was empty or ambiguous, so the model asked again.

The fix belongs in the agent. The post on [fixing an agent stuck in a tool call loop](https://mcpd.sh/blog/agent-tool-call-loop) covers three guards: a repeat check on name plus arguments, a step cap, and tool results that say whether retrying helps.

## Langfuse vs Arize Phoenix: how do evals and prompts compare?

Langfuse and Phoenix both cover evaluation, experimentation and prompt management, and they differ in where each one starts.

| Criterion | Langfuse | Arize Phoenix |
| --- | --- | --- |
| Evaluation | Online and offline, plus human review | Spans, traces, agent trajectories, sessions |
| Prompt management | In the MIT-licensed core | Supported |
| Starting point | Packaged workflow | OpenTelemetry and OpenInference foundation |
| Licence | MIT core, Enterprise features need a licence | Elastic License 2.0 |

[Arize's FAQ comparison](https://arize.com/docs/phoenix/resources/frequently-asked-questions/langfuse-alternative-arize-phoenix-vs-langfuse-key-differences) says "Both tools support tracing, evaluation, experimentation, and prompt management, both in development and production."

[Arize's own comparison](https://arize.com/compare/arize-vs-langfuse/) describes Langfuse as giving teams "a packaged workflow for tracing, prompt management, datasets, online and offline evaluation, and human review." Re-scoring traces that are already stored fits that workflow: pick traces, attach a score, and send the odd ones to a person.

The same page describes Phoenix as "an open, OpenTelemetry- and OpenInference-based foundation they can customize around their application, with evaluation workflows that extend from individual spans and traces to agent trajectories and full sessions." For a refund agent, one evaluator can judge a single tool call or the whole looping run.

A machine score and a person's feedback answer different questions. The score says a rule or judge model passed the run; the feedback says a human agreed. Keep them as separate fields in either tool, because an average hides which one disagreed. Check how each tool labels the two fields during your trial.

| Signal | Who sets it | Question it answers |
| --- | --- | --- |
| Score | A rule or a judge model | Did the run pass the check? |
| Feedback | A person | Did a human agree with the result? |

Langfuse fits teams that re-score stored production traces and want datasets, prompts and human review in one packaged workflow. Phoenix fits engineers who test before release and want evaluation that reaches from one span up to a full session.

## Which tool fits a solo engineer, a platform team or an Arize AX user?

The right tool depends on who runs it, and each reader below accepts a different trade-off. Start with the entry that matches you, then test the trade-off it names.

1. Solo engineer: Phoenix. Its single container lets you start with no database cluster. You accept fewer team controls: nobody else needs access yet, so you can skip scopes, SSO and an audit log.

2. A few engineers: Langfuse Cloud, or Phoenix on a shared host. [Langfuse's compare page](https://langfuse.com/compare/arize-phoenix) says its core runs on Cloud, self-hosted and air-gapped, so taking Cloud spares you its three stores. You accept that prompts and completions leave your network. The guide to [Langfuse self-hosted versus Cloud](https://mcpd.sh/blog/langfuse-self-hosted-vs-cloud) covers that sub-choice.

3. Platform team with data residency and audit needs: self-host on your own cluster. Your checklist is redaction before storage, retention in days, access scopes, SSO and an audit log. Langfuse's page says its additional Enterprise features require a licence, so test each item against that boundary and against Phoenix's documentation. You accept the operating cost of the stores.

4. Existing Arize AX user or classical ML team: Phoenix. Langfuse's page places Phoenix beside Arize's proprietary AX platform. [A comparison on aisecurityandsafety.org](https://aisecurityandsafety.org/en/compare/langfuse-vs-arize-phoenix/) lists embedding drift analysis among Phoenix's capabilities, which matters if not all your models are LLMs. You accept a source-available licence.

5. Both: send one OTLP stream to two backends. Point your exporter, or an OpenTelemetry Collector with two OTLP exporters, at Langfuse and Phoenix, and the instrumentation stays the same. You accept the cost of running two systems, each with its own storage, retention setting and access list.

## Where does mcpd fit in the pipeline?

mcpd is a daemon that reads each run and forwards it, so the same trace can end up in Langfuse, Phoenix or both. It replaces neither tool. The [comparison of Langfuse alternatives by licence](https://mcpd.sh/blog/open-source-langfuse-alternative) covers how mcpd differs on licence and storage.

Nothing travels through mcpd to reach a model, so it is one hop for telemetry and never a gateway or proxy for the agent.

mcpd prices cost once, at ingest, per step. It uses a price book of per-million-token rates that covers cached tokens, long-prompt tiers and service tiers, and you can supply your own book. A model missing from the book has no cost, not a cost of zero, so a new model name shows a gap instead of reading as free.

Storage is one SQLite file by default, as the guide to [running a Langfuse alternative without a database](https://mcpd.sh/blog/langfuse-alternative-without-database) describes. A team can use Postgres or ClickHouse instead. Redaction (drop, mask, partial, hash) runs before storage, retention is set in days, and by default no telemetry leaves the machine.

There are three ways to start:

- The hosted version at [mcpd.sh/app](https://mcpd.sh/app).
- The OTLP endpoint, with a key from your project:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

- Your own machine: `docker run --rm -p 4317:4317 ghcr.io/loruorg/mcpd demo` starts it with sample runs at `http://localhost:4317`. The [install guide](https://mcpd.sh/docs/install) has the Helm chart and the install script.

## Frequently asked questions

### Is the Langfuse vs Arize Phoenix choice reversible?

Mostly, if your instrumentation exports OTLP, because the backend is a configuration value. Check each tool's export options for stored traces, scores and prompts before you switch.

### Can I send the same traces to Langfuse and Phoenix at once?

Yes, if your instrumentation exports OTLP. Add a second exporter, or send to an OpenTelemetry Collector that fans out to both backends. Check each tool's docs for the endpoint, protocol and attribute mapping before you switch it on.

### Can Phoenix be used for production tracing?

Arize's comparison page says both tools support tracing, evaluation, experimentation and prompt management in development and production, and that Phoenix can be hosted out-of-the-box as a single container. Read the Phoenix deployment docs for storage before you send production volume.

### Which Langfuse features need an Enterprise licence?

Langfuse says its core tracing, evaluation, prompt management and APIs are MIT-licensed, and that additional Enterprise features require a licence. The Enterprise edition page in the Langfuse docs lists the gated modules, so check it for SSO, audit logs and access control before you plan a rollout.

## Point one OTLP exporter at both backends and read the same run

Set `OTEL_EXPORTER_OTLP_ENDPOINT` and `OTEL_EXPORTER_OTLP_PROTOCOL` once, send the same bad run to each backend, and compare the span tree, the exact prompt and completion, and the cost of each step.

Langfuse requires you to separately set up and link ClickHouse, Redis and S3, so find out who on your team would run them before you commit. If licence and data ownership decide it for you, read each project's licence file before the first trace.

## Sources

[Arize vs. Langfuse](https://arize.com/compare/arize-vs-langfuse/) · [Langfuse vs. Arize AX and Arize Phoenix - Langfuse](https://langfuse.com/compare/arize-phoenix) · [Langfuse alternative? Arize Phoenix vs Langfuse: Key…](https://arize.com/docs/phoenix/resources/frequently-asked-questions/langfuse-alternative-arize-phoenix-vs-langfuse-key-differences) · [OpenTelemetry · mcpd](https://mcpd.sh/docs/opentelemetry) · [How to run a Langfuse alternative without a database](https://mcpd.sh/blog/langfuse-alternative-without-database)

Facts checked on 23 December 2026 against 5 sources.
