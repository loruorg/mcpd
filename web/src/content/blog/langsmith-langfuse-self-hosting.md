---
description: "LangSmith vs Langfuse self-hosting: Langfuse's core is MIT-licensed, LangSmith self-hosting is Enterprise-only. Compare storage, access and exit routes today."
faq:
  - answer: "Langfuse's core is still MIT-licensed. Core tracing, evaluation, prompt management and APIs run on Cloud, self-hosted and air-gapped installs, so self-hosting needs no licence fee. Additional Enterprise features require a licence, and Langfuse says Enterprise SSO and organisation RBAC are in the free distribution."
    question: Is Langfuse still open source?
  - answer: "Self-hosting LangSmith requires an Enterprise plan, according to Langfuse's comparison page, which lists self-hosting, custom SSO and RBAC as Enterprise-only on LangSmith's side. LangSmith is proprietary, so a self-hosted install starts with an Enterprise agreement, while Langfuse's MIT core starts with a download."
    question: Can you self-host LangSmith without an Enterprise plan?
  - answer: "mcpd replaces neither LangSmith nor Langfuse. It runs as a daemon beside your agent, and nothing travels through it to reach a model, so it being slow or down can't slow your agent. What it stores it also forwards as OTLP to any endpoint you name, so the same spans can reach Langfuse or LangSmith."
    question: Does mcpd replace LangSmith or Langfuse?
image: /blog/langsmith-langfuse-self-hosting/featured-65a261a02026.webp
image_alt: Illustration for How to pick LangSmith vs langfuse self-hosting
publishDate: "2026-12-30"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/langsmith-langfuse-self-hosting#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q132393290\",\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q117340550\",\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\",\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]}],\"dateModified\":\"2026-12-30\",\"datePublished\":\"2026-12-30\",\"description\":\"LangSmith vs Langfuse self-hosting: Langfuse's core is MIT-licensed, LangSmith self-hosting is Enterprise-only. Compare storage, access and exit routes today.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Langfuse's core is still MIT-licensed. Core tracing, evaluation, prompt management and APIs run on Cloud, self-hosted and air-gapped installs, so self-hosting needs no licence fee. Additional Enterprise features require a licence, and Langfuse says Enterprise SSO and organisation RBAC are in the free distribution.\"},\"name\":\"Is Langfuse still open source?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Self-hosting LangSmith requires an Enterprise plan, according to Langfuse's comparison page, which lists self-hosting, custom SSO and RBAC as Enterprise-only on LangSmith's side. LangSmith is proprietary, so a self-hosted install starts with an Enterprise agreement, while Langfuse's MIT core starts with a download.\"},\"name\":\"Can you self-host LangSmith without an Enterprise plan?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"mcpd replaces neither LangSmith nor Langfuse. It runs as a daemon beside your agent, and nothing travels through it to reach a model, so it being slow or down can't slow your agent. What it stores it also forwards as OTLP to any endpoint you name, so the same spans can reach Langfuse or LangSmith.\"},\"name\":\"Does mcpd replace LangSmith or Langfuse?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q132393291\",\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"LangGraph\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393291\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q1702839\",\"@type\":\"Thing\",\"description\":\"access control based on user roles\",\"name\":\"Role-based access control\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Role-based_access_control\",\"https://www.wikidata.org/wiki/Q1702839\",\"https://www.google.com/search?kgmid=/m/0hhw5\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q334661\",\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q1130645\",\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q568494\",\"@type\":\"Thing\",\"description\":\"property of access control whereby a single login is used to gain access to any of several related systems\",\"name\":\"Single sign-on\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Single_sign-on\",\"https://www.wikidata.org/wiki/Q568494\",\"https://www.google.com/search?kgmid=/m/03qqn0\"]}],\"name\":\"LangSmith vs Langfuse self-hosting: which to run\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/wPRrlpqOkXObnG6GluMLGtrFZeLTxQCB.webp\"},\"url\":\"https://mcpd.sh/blog/langsmith-langfuse-self-hosting\"},{\"@id\":\"https://mcpd.sh/blog/langsmith-langfuse-self-hosting#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q132393290\"},{\"@id\":\"https://www.wikidata.org/wiki/Q117340550\"},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"LangSmith Alternative: Langfuse vs. LangSmith - Langfuse\",\"url\":\"https://langfuse.com/compare/langsmith\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"LangSmith vs. Langfuse\",\"url\":\"https://www.langchain.com/resources/langsmith-vs-langfuse\"},{\"@type\":\"CreativeWork\",\"name\":\"LangSmith vs Langfuse in 2026: pricing, self-hosting and evals\",\"url\":\"https://www.evalshift.dev/blog/langsmith-vs-langfuse\"},{\"@type\":\"CreativeWork\",\"name\":\"Accounts · mcpd\",\"url\":\"https://mcpd.sh/docs/accounts\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"Security · mcpd\",\"url\":\"https://mcpd.sh/docs/security\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"How to run a Langfuse alternative without a database\",\"url\":\"https://mcpd.sh/blog/langfuse-alternative-without-database\"},{\"@type\":\"CreativeWork\",\"name\":\"LangSmith vs Langfuse: LLM Observability Compared (2026)\",\"url\":\"https://myengineeringpath.dev/tools/langsmith-vs-langfuse/\"},{\"@type\":\"CreativeWork\",\"name\":\"Self hosted LLM tracing on Postgres: One daemon\",\"url\":\"https://mcpd.sh/blog/self-hosted-llm-tracing-postgres\"}],\"dateModified\":\"2026-12-30\",\"datePublished\":\"2026-12-30\",\"description\":\"LangSmith vs Langfuse self-hosting: Langfuse's core is MIT-licensed, LangSmith self-hosting is Enterprise-only. Compare storage, access and exit routes today.\",\"headline\":\"LangSmith vs Langfuse self-hosting: which to run\",\"image\":\"https://api.birchseek.com/m/wPRrlpqOkXObnG6GluMLGtrFZeLTxQCB.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/langsmith-langfuse-self-hosting#webpage\"},\"keywords\":[\"langsmith vs langfuse self hosting\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/langsmith-langfuse-self-hosting#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"},{\"@id\":\"https://www.wikidata.org/wiki/Q132393291\"},{\"@id\":\"https://www.wikidata.org/wiki/Q1702839\"},{\"@id\":\"https://www.wikidata.org/wiki/Q334661\"},{\"@id\":\"https://www.wikidata.org/wiki/Q364\"},{\"@id\":\"https://www.wikidata.org/wiki/Q1130645\"},{\"@id\":\"https://www.wikidata.org/wiki/Q568494\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":2168},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"large language model company\",\"name\":\"LlamaIndex\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LlamaIndex\",\"https://www.wikidata.org/wiki/Q125446413\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - langsmith
  - langfuse
  - self-hosting
  - llm observability
  - opentelemetry
  - tracing
title: "LangSmith vs Langfuse self-hosting: which to run"
updatedDate: "2026-12-30"
---

**LangSmith vs Langfuse self-hosting starts with the licence. [Langfuse's comparison page](https://langfuse.com/compare/langsmith) says Langfuse's core tracing, evaluation, prompt management and APIs are MIT-licensed and run self-hosted or air-gapped, while additional Enterprise features require a licence. LangSmith self-hosting is Enterprise-only. On either route you also operate the datastore that holds every prompt and completion your agents produce.**

Your traces hold prompts, tool arguments and customer data, so they have to stay inside your network. A free-or-Enterprise label prices the licence and says nothing about what you will run day to day.

You can settle LangSmith vs Langfuse self hosting on paper before you install anything. Check five things:

- components
- licence
- storage
- governance
- an exit route

> **Key Takeaways**
> - Langfuse puts SSO and organisation RBAC in its free distribution, while LangSmith keeps both behind its Enterprise tier.
> - Instrument with OpenTelemetry, so trying or leaving either backend means changing one exporter endpoint.
> - Per [mcpd's README](https://github.com/loruorg/mcpd), mcpd has no data path to the model, so a slow or down mcpd can't slow or break your agent.
> - Size the trace store against your retention window and your own load tests before the first trace.

## LangSmith vs Langfuse self hosting: what does each need to run?

Self-hosted Langfuse needs its MIT-licensed core plus the datastore behind it, while self-hosted LangSmith needs an Enterprise agreement before anything else.

![Illustration for LangSmith vs Langfuse self hosting: what does each need to run?](/blog/langsmith-langfuse-self-hosting/image-1-c6cf877341b7.webp)

| Check | LangSmith | Langfuse |
| --- | --- | --- |
| Licence | Proprietary | MIT core, Enterprise features need a licence |
| Self-hosting route | Enterprise-only | Self-hosted, air-gapped or Cloud |
| SSO and RBAC on your own install | Custom SSO and RBAC are Enterprise-only | Enterprise SSO and organisation RBAC in the free distribution |

Every row comes from [Langfuse's comparison page](https://langfuse.com/compare/langsmith), which is one vendor's account of a competitor. Confirm each row against the vendor's current documentation before you commit.

LangSmith has a case of its own. [LangChain's comparison](https://www.langchain.com/resources/langsmith-vs-langfuse) says "LangSmith covers the full agent engineering lifecycle; Langfuse covers part of it". If you need that wider scope on your own infrastructure, the Enterprise route is the one LangChain offers.

Ask each vendor for its component list. Then size the storage against your retention window before you run a first trace.

LangSmith suits teams that already work under an Enterprise agreement, want the vendor's wider lifecycle tooling and are happy to treat self-hosting as a contract.

Langfuse suits teams that need to self-host without an Enterprise contract. [The evalshift comparison](https://www.evalshift.dev/blog/langsmith-vs-langfuse) reaches the same conclusion: "Choose Langfuse if you need to self-host without an Enterprise contract".

## Which Langfuse features are MIT, and what needs a licence key?

Langfuse's tracing, evaluation, prompt management and APIs are MIT-licensed, and only its additional Enterprise features need a licence key.

[Langfuse's comparison page](https://langfuse.com/compare/langsmith) puts it in these words: its "core tracing, evaluation, prompt management, and APIs are MIT-licensed and run on Cloud, self-hosted, and air-gapped; additional Enterprise features require a license".

With that set you can ingest traces, score them, version prompts and call the API from your own code.

The same page states that "Enterprise SSO and organization RBAC are in the free distribution" of Langfuse, and that for LangSmith "self-hosting, custom SSO, and RBAC are Enterprise-only".

Langfuse wrote that comparison, so run three checks before you settle LangSmith vs Langfuse self hosting:

1. Read the licence file in the repository at the exact version you plan to run.
2. List the features you will switch on and match each against the MIT list and the Enterprise list on Langfuse's self-hosted pricing page.
3. For LangSmith, get the Enterprise self-hosting terms in writing before you size hardware or plan a migration.

If the licence is your main filter, the comparison of [open-source LangSmith alternatives](https://mcpd.sh/blog/langsmith-alternative-open-source) lists licences side by side.

## LangSmith vs Langfuse self hosting: what storage layer must you run?

Both platforms put a database under your traces, and on a self-hosted install you are the one paged when its disk fills or an upgrade stalls.

For Langfuse, start with the self-hosting architecture docs. They list every service in the stack.

The trace store is the service to watch. Every prompt and completion you keep is stored there, and it grows with your traffic. A store built for large analytical tables is a different job from a small relational database.

For self-hosted LangSmith, the storage backend depends on the release you install, so the release notes are the planning document. Before you size a cluster or schedule a migration, read them for three things:

- which trace stores the release supports
- which of those stores is opt-in rather than default
- the release that ends support for the older store

The last item sets your deadline. A data migration has to finish before the release that drops the old store, not before the release that first offers the replacement. 

- Starting fresh: plan for the store the notes point towards.
- Already running one: put the end-of-support release in your calendar and test the upgrade on a copy of your data first.

## What does the agent see when the trace backend is down?

When the trace backend is down or its disk is full at 3am, your agent sees whatever its exporter was built to show it, whichever licence the backend carries.

Three questions settle it:

- Is export asynchronous, so a slow backend never holds up a model call?
- When the backend stops answering, does the exporter drop spans or buffer them, and what caps the buffer?
- Does any request path run through the backend?

A wrong answer to any of them turns a full disk on the backend into a stalled or crashing agent. Read the exporter's own documentation for each before you rely on it.

mcpd runs as a daemon beside the agent. [mcpd's README](https://github.com/loruorg/mcpd) says: "It is not a gateway and not a proxy. Nothing travels through mcpd to reach a model, so mcpd being slow or down cannot slow your agent or break it."

The SDKs follow the same rule. Recording a span never blocks, never throws and never grows without bound, and if mcpd is unreachable the agent does not notice.

The guide to a [Langfuse alternative without a database](https://mcpd.sh/blog/langfuse-alternative-without-database) covers this single-binary route.

The same rules hold for any OTLP exporter:

- keep export asynchronous
- keep the buffer bounded
- keep the backend off the request path

## What does an auditor's question need from a trace store?

An auditor's question needs a trace store to say where payloads live, who can read them, whether the install works inside your network and how long payloads stay.

In LangSmith vs Langfuse self hosting, prompts and tool arguments sit in the datastore you run. If payloads can't leave your network, the guide to [Langfuse self-hosted vs cloud](https://mcpd.sh/blog/langfuse-self-hosted-vs-cloud) covers that choice.

Single sign-on and RBAC decide who can read them. [Langfuse's comparison page](https://langfuse.com/compare/langsmith) says Langfuse's Enterprise SSO and organisation RBAC are in the free distribution, and that LangSmith's self-hosting, custom SSO and RBAC are Enterprise-only.

Langfuse lists air-gapped operation as a supported mode. For LangSmith, ask LangChain whether a self-hosted install runs air-gapped before you commit.

For retention, ask each vendor for the default of the exact plan or install you would run, in writing.

mcpd answers the same questions as configuration on one binary. [mcpd's privacy docs](https://mcpd.sh/docs/privacy) say redaction runs before the write, so a secret is never stored and then deleted. The modes are drop, mask, partial and hash, applied to every signal, and retention is set in days.

For access, [mcpd's API keys](https://mcpd.sh/docs/security) carry six scopes (ingest, read, write, execute, worker, admin).

[mcpd accounts](https://mcpd.sh/docs/accounts) have four roles (viewer, member, admin, owner), with OpenID Connect single sign-on, SCIM and an audit log. These run on your own cluster with `--accounts`.

Storage is a SQLite file, or Postgres or ClickHouse for a team.

## How do you send the same spans to both platforms?

You send the same spans to both platforms by pointing one OpenTelemetry exporter at mcpd and letting mcpd forward them. Your code is instrumented once, and either backend becomes a destination you can add or drop.

1. Set one exporter. Any OpenTelemetry SDK reads these two variables, so you install no mcpd package:

   ```shell
   export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
   export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
   ```

 Send a project key from [mcpd.sh/app](https://mcpd.sh/app) as an exporter header (`OTEL_EXPORTER_OTLP_HEADERS`). Without it the endpoint rejects the spans.

 To stay on your own machine, run `docker run --rm -p 4317:4317 ghcr.io/loruorg/mcpd demo`, open `http://localhost:4317` and use that address as the endpoint. After one agent run, a run appears in the project's list.

2. Check the attributes. Emit either convention:

   ```yaml
   gen_ai.request.model: gpt-4o
   gen_ai.tool.name: lookup_order
   gen_ai.usage.input_tokens: 812
   llm.model_name: gpt-4o
   tool.name: lookup_order
   llm.token_count.prompt: 812
   ```

 The first three are OpenTelemetry GenAI names, and the last three are their OpenInference equivalents. mcpd's [OpenTelemetry docs](https://mcpd.sh/docs/opentelemetry) describe support for both the GenAI and OpenInference semantic conventions, so existing instrumentation needs no renaming. Each step then shows its model and token counts.

3. Add the forwarding presets. In mcpd's forwarding settings, enable the Langfuse preset and point it at your self-hosted Langfuse. Then add the LangSmith preset for your self-hosted LangSmith. The exporter from step 1 stays as it is.

 The same run should now appear in both backends. If one is missing, check that backend's key first, since each preset authenticates separately.

4. Open the failing run. If a support agent calls `lookup_order` with `{"order_id": "A-1041"}` four times in one run, the waterfall shows four identical steps. Open the second step and read the completion: the tool returned an empty result, and the model asked for the same lookup again.

 Then read the next step's prompt to check what the model received from the tool. 

To try the hosted route first, [start free at mcpd.sh/app](https://mcpd.sh/app) and run steps 1 and 2 against it.

## LangSmith vs Langfuse self hosting: which should you pick?

Pick by who will run the install: Langfuse for an open core on your own cluster, LangSmith for teams already under an Enterprise agreement, and mcpd when nobody wants to operate a datastore.

1. One engineer: use the hosted version at mcpd.sh/app, or start the [mcpd container](https://mcpd.sh/docs/install), and read your first trace today.
2. A team of two or three: mcpd is [one static binary that writes to a SQLite file](https://mcpd.sh/blog/langfuse-alternative-without-database), with no Postgres or ClickHouse. 
3. A platform team on Kubernetes that wants an open core: pick Langfuse. [Its comparison page](https://langfuse.com/compare/langsmith) says its core tracing, evaluation, prompt management and APIs are "MIT-licensed and run on Cloud, self-hosted, and air-gapped", with Enterprise features behind a licence.

4. A team already on LangChain with an Enterprise agreement: pick LangSmith. [One comparison](https://myengineeringpath.dev/tools/langsmith-vs-langfuse/) describes it as LangChain's commercial platform with the deepest LangChain and LangGraph integration. Langfuse's own page says self-hosting, custom SSO and RBAC are Enterprise-only, so the agreement is your route to a self-hosted install anyway.
5. Someone answering "who saw what": test every candidate on four points: redaction, retention, access scopes and an audit log. mcpd is a third path here: you [run one binary with its storage set to Postgres](https://mcpd.sh/blog/self-hosted-llm-tracing-postgres) and send it OpenTelemetry spans.

If your instrumentation emits OTLP, moving between backends means changing an exporter endpoint instead of rewriting spans.

## Frequently asked questions

### Is Langfuse still open source?

Langfuse's core is still MIT-licensed. Core tracing, evaluation, prompt management and APIs run on Cloud, self-hosted and air-gapped installs, so self-hosting needs no licence fee. Additional Enterprise features require a licence, and [Langfuse's comparison page](https://langfuse.com/compare/langsmith) says Enterprise SSO and organisation RBAC are in the free distribution.

### Can you self-host LangSmith without an Enterprise plan?

LangSmith is proprietary, and Langfuse's comparison page lists self-hosting, custom SSO and RBAC as Enterprise-only on LangSmith's side. A self-hosted LangSmith install therefore starts with an Enterprise agreement, while Langfuse's MIT core starts with a download.

### Does mcpd replace LangSmith or Langfuse?

mcpd replaces neither. It runs as a daemon beside your agent, and [mcpd's README](https://github.com/loruorg/mcpd) says nothing travels through it to reach a model, so it being slow or down can't slow your agent. What it stores it also forwards as OTLP to any endpoint you name, so the same spans can reach Langfuse or LangSmith.

## Send one trace to your own backend today

Pick one agent and one failing run, then point its OpenTelemetry exporter at a single endpoint:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

Use a key from your project on the hosted version, or [install mcpd with Docker, Helm or the install script](https://mcpd.sh/docs/install) and aim the exporter at your own address.

Run the agent once and open the trace. Read the prompt, the tool arguments and the answer on the step that went wrong.

Take that payload to the three people who settle the backend: whoever will run the datastore, whoever may read the payloads and the auditor who will ask about both.

## Sources

[LangSmith Alternative: Langfuse vs. LangSmith - Langfuse](https://langfuse.com/compare/langsmith) · [mcpd README](https://github.com/loruorg/mcpd) · [LangSmith vs. Langfuse](https://www.langchain.com/resources/langsmith-vs-langfuse) · [LangSmith vs Langfuse in 2026: pricing, self-hosting and…](https://www.evalshift.dev/blog/langsmith-vs-langfuse) · [Privacy · mcpd](https://mcpd.sh/docs/privacy) · [Security · mcpd](https://mcpd.sh/docs/security) · [Accounts · mcpd](https://mcpd.sh/docs/accounts) · [OpenTelemetry · mcpd](https://mcpd.sh/docs/opentelemetry). Every other source is linked where the article cites it.

Facts checked on 27 December 2026 against 11 sources.
