---
description: "Langfuse self hosted vs cloud? Self-host if payloads can't leave your network, use Cloud if you can't run the stack. Learn 3 checks and how to switch later."
faq:
  - answer: "Yes, self-hosted Langfuse needs ClickHouse, and you run that ClickHouse yourself. Langfuse's own advice is to choose self-hosting when you \"already operate ClickHouse-class infrastructure\". For the supported ClickHouse version, check the self-hosting docs for the specific release you deploy, and use the version stated there."
    question: Does self-hosted Langfuse need ClickHouse?
  - answer: Yes, you can send the same traces to Langfuse and another backend, either by fanning OpenTelemetry out from a collector or by forwarding from one backend to the other. If the two get different sampling, each keeps a different subset, so a trace can arrive split or missing on one side. Keep the sampling rule identical.
    question: Can I send the same traces to Langfuse and another backend?
  - answer: When Langfuse and another backend get different sampling, each keeps a different subset of traces, so a trace can arrive split or missing on one side. Keep the sampling rule identical on both backends so that each one holds the same traces.
    question: What happens if Langfuse and another backend use different sampling?
image: /blog/langfuse-self-hosted-vs-cloud/featured-0eadd814ffe0.webp
image_alt: "A developer viewed from behind contemplates two setups on a desk: local servers and cloud architecture on screens."
publishDate: "2026-12-20"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/langfuse-self-hosted-vs-cloud#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q483639\",\"@type\":\"Thing\",\"description\":\"form of Internet-based computing, whereby shared resources, software and information are provided to computers and other devices\",\"name\":\"Cloud computing\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cloud_computing\",\"https://www.wikidata.org/wiki/Q483639\",\"https://www.google.com/search?kgmid=/m/02y_9m3\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\",\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q606563\",\"@type\":\"Thing\",\"description\":\"United States federal law concerning health information\",\"name\":\"Health Insurance Portability and Accountability Act\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Health_Insurance_Portability_and_Accountability_Act\",\"https://www.wikidata.org/wiki/Q606563\",\"https://www.google.com/search?kgmid=/m/021zj6\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q334661\",\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]}],\"datePublished\":\"2026-12-20\",\"description\":\"Langfuse self hosted vs cloud? Self-host if payloads can't leave your network, use Cloud if you can't run the stack. Learn 3 checks and how to switch later.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes, self-hosted Langfuse needs ClickHouse, and you run that ClickHouse yourself. Langfuse's own advice is to choose self-hosting when you \\\"already operate ClickHouse-class infrastructure\\\". For the supported ClickHouse version, check the self-hosting docs for the specific release you deploy, and use the version stated there.\"},\"name\":\"Does self-hosted Langfuse need ClickHouse?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes, you can send the same traces to Langfuse and another backend, either by fanning OpenTelemetry out from a collector or by forwarding from one backend to the other. If the two get different sampling, each keeps a different subset, so a trace can arrive split or missing on one side. Keep the sampling rule identical.\"},\"name\":\"Can I send the same traces to Langfuse and another backend?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"When Langfuse and another backend get different sampling, each keeps a different subset of traces, so a trace can arrive split or missing on one side. Keep the sampling rule identical on both backends so that each one holds the same traces.\"},\"name\":\"What happens if Langfuse and another backend use different sampling?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q568494\",\"@type\":\"Thing\",\"description\":\"property of access control whereby a single login is used to gain access to any of several related systems\",\"name\":\"Single sign-on\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Single_sign-on\",\"https://www.wikidata.org/wiki/Q568494\",\"https://www.google.com/search?kgmid=/m/03qqn0\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q22661306\",\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2136322\",\"@type\":\"Thing\",\"description\":\"NoSQL database management software\",\"name\":\"Redis\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Redis\",\"https://www.wikidata.org/wiki/Q2136322\",\"https://www.google.com/search?kgmid=/m/09gnj_f\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q17\",\"@type\":\"Place\",\"description\":\"island country in East Asia\",\"name\":\"Japan\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Japan\",\"https://www.wikidata.org/wiki/Q17\",\"https://www.google.com/search?kgmid=/m/03_3d\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q1935155\",\"@type\":\"Thing\",\"description\":\"policies for meeting archival requirements of persistent data and records management\",\"name\":\"Data retention\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Data_retention\",\"https://www.wikidata.org/wiki/Q1935155\",\"https://www.google.com/search?kgmid=/m/05_5wh8\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q19599791\",\"@type\":\"Thing\",\"description\":\"Application Programming Interface for user provisioning\",\"name\":\"System for Cross-domain Identity Management\",\"sameAs\":[\"https://en.wikipedia.org/wiki/System_for_Cross-domain_Identity_Management\",\"https://www.wikidata.org/wiki/Q19599791\",\"https://www.google.com/search?kgmid=/m/012gbhvw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2593067\",\"@type\":\"Thing\",\"description\":\"cloud storage service offered by Amazon Web Services\",\"name\":\"Amazon S3\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Amazon_S3\",\"https://www.wikidata.org/wiki/Q2593067\",\"https://www.google.com/search?kgmid=/m/025tp88\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q125195483\",\"@type\":\"Thing\",\"description\":\"NoSQL database management software forked from Redis\",\"name\":\"Valkey\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Valkey\",\"https://www.wikidata.org/wiki/Q125195483\"]}],\"name\":\"How to choose between langfuse self-hosted and cloud\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/jyP5RqpFoElgkAIvByXmWwcZLW3jrK8S.webp\"},\"url\":\"https://mcpd.sh/blog/langfuse-self-hosted-vs-cloud\"},{\"@id\":\"https://mcpd.sh/blog/langfuse-self-hosted-vs-cloud#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q483639\"},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\"},{\"@id\":\"https://www.wikidata.org/wiki/Q606563\"},{\"@id\":\"https://www.wikidata.org/wiki/Q334661\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Langfuse self-hosted vs Cloud: how to choose - Langfuse\",\"url\":\"https://langfuse.com/resources/engineering/self-hosted-vs-cloud\"},{\"@type\":\"CreativeWork\",\"name\":\"Langfuse self-host vs Cloud: three thresholds that decide it\",\"url\":\"https://bonnevilledata.com/blog/langfuse-self-host-vs-cloud/\"},{\"@type\":\"CreativeWork\",\"name\":\"Self-host Langfuse\",\"url\":\"https://langfuse.com/self-hosting\"},{\"@type\":\"CreativeWork\",\"name\":\"Langfuse Self Host Pricing\",\"url\":\"https://langfuse.com/pricing-self-host\"},{\"@type\":\"CreativeWork\",\"name\":\"ClickHouse acquires Langfuse\",\"url\":\"https://clickhouse.com/blog/clickhouse-acquires-langfuse-open-source-llm-observability\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"LANGFUSE_HOST: cloud vs self-hosted - theneuralbase.com\",\"url\":\"https://theneuralbase.com/langfuse/learn/beginner/langfuse-host-cloud-vs-self-hosted/\"}],\"dateModified\":\"2026-12-20\",\"datePublished\":\"2026-12-20\",\"description\":\"Langfuse self hosted vs cloud? Self-host if payloads can't leave your network, use Cloud if you can't run the stack. Learn 3 checks and how to switch later.\",\"headline\":\"How to choose between langfuse self-hosted and cloud\",\"image\":\"https://api.birchseek.com/m/jyP5RqpFoElgkAIvByXmWwcZLW3jrK8S.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/langfuse-self-hosted-vs-cloud#webpage\"},\"keywords\":[\"langfuse self hosted vs cloud\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/langfuse-self-hosted-vs-cloud#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q568494\"},{\"@id\":\"https://www.wikidata.org/wiki/Q22661306\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2136322\"},{\"@id\":\"https://www.wikidata.org/wiki/Q17\"},{\"@id\":\"https://www.wikidata.org/wiki/Q1935155\"},{\"@id\":\"https://www.wikidata.org/wiki/Q19599791\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2593067\"},{\"@id\":\"https://www.wikidata.org/wiki/Q125195483\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1489},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - langfuse
  - llm observability
  - self-hosting
  - opentelemetry
  - data retention
title: How to choose between langfuse self-hosted and cloud
---

**For langfuse self hosted vs cloud, run three checks in order and stop at the first one that decides it: if trace payloads can't leave your network, self-host Langfuse, and if your team can't own the stack, use Cloud. If neither applies, compare costs. Instrument with OpenTelemetry instead of a vendor SDK, and moving later means changing two settings: the endpoint and the auth header.**

This choice meets two readers. A small team wants a first trace in minutes with no cluster to run, while a platform team needs retention, access control and a cost ceiling inside its own network.

Both are deciding where a trace lives, and a trace holds the full prompt, completion and tool output. After reading, you can run the checks, size the self-hosted stack and the bill, and keep the choice reversible.

> **Key Takeaways**
> - [Langfuse Cloud](https://langfuse.com/resources/engineering/self-hosted-vs-cloud) runs in the EU, US, Japan and a HIPAA region. 
> - Self-hosting means running six components, including Postgres, ClickHouse and Redis or Valkey.
> - Audit logs, data retention and SCIM on a self-hosted instance need an Enterprise licence.
> - Redaction, retention in days and erasure act on the payload; a region choice only decides where Cloud stores it.

## Langfuse self-hosted vs cloud: which constraint decides first?

For Langfuse self hosted vs cloud, data location decides first, team capacity second and cost last.

![Illustration for Langfuse self-hosted vs cloud: which constraint decides first?](/blog/langfuse-self-hosted-vs-cloud/image-1-8c56deabe52c.webp)

| Criterion | Cloud | Self-hosted |
| --- | --- | --- |
| Where payloads live | Langfuse-run region | Your network |
| Who operates it | Langfuse | Your team |
| Before the first trace | Account and key | Your own infrastructure |
| Cost shape | Cloud bill | Running it yourself |

[Langfuse's own guide](https://langfuse.com/resources/engineering/self-hosted-vs-cloud) says both options use "the same code and the same architecture", so the decision is about who operates the stack and where the data lives.

Run the checks in this order and stop at the first one that decides it:

1. Must payloads stay inside your network? If yes, self-host. The guide says to self-host "when data may not leave your network".
2. Does your team already operate ClickHouse-class infrastructure? If no, use Cloud.
3. Only then compare cost. [Bonneville Data](https://bonnevilledata.com/blog/langfuse-self-host-vs-cloud/) lists one cost threshold: "your Cloud bill outgrows running Langfuse yourself."

The same order explains the usual split. A solo operator with no cluster exits at step 2 on Cloud, and a platform team whose traces can't leave the network exits at step 1 on its own cluster.

Cloud suits a small team that wants a first trace without running a database. Self-hosting suits a team with a network boundary and people who already run the infrastructure.

For a lighter open-source option to run beside either, see the [licence comparison of open source Langfuse alternatives](https://mcpd.sh/blog/open-source-langfuse-alternative).

## What does running Langfuse yourself involve?

On the self-hosted side of Langfuse self hosted vs cloud, you're operating six components, not one container. [Langfuse's self-hosting docs](https://langfuse.com/self-hosting) list Langfuse Web, Langfuse Worker, Postgres, ClickHouse, Redis or Valkey, and S3-compatible blob storage.

Web serves the UI and API, the Worker processes events asynchronously, and ClickHouse stores traces, observations and scores.

The docs offer three routes: Docker Compose for trying it out, Helm for Kubernetes production, and Terraform modules for AWS, Azure and GCP.

Engineer time goes to three recurring tasks:

- Upgrades: a new release can touch the Web, Worker and database layers together.
- Disk growth: ClickHouse and blob storage grow with every trace, so you watch capacity on both.
- Retention: without a retention policy, payloads stay on disk until you delete them.

If six components is more than you want to run, a [Langfuse alternative without a database](https://mcpd.sh/blog/langfuse-alternative-without-database) is one route. Another is [self-hosted LLM tracing on Postgres](https://mcpd.sh/blog/self-hosted-llm-tracing-postgres).

The open-source build is MIT-licensed, according to [Langfuse's comparison page](https://langfuse.com/resources/engineering/self-hosted-vs-cloud). It includes tracing, evaluation, prompt management, datasets and dashboards, plus SSO and SSO enforcement.

Audit logs, data retention, project-level roles, server-side masking and SCIM need an Enterprise licence, per [Langfuse's licence key and pricing pages](https://langfuse.com/pricing-self-host).

[ClickHouse has since acquired Langfuse](https://clickhouse.com/blog/clickhouse-acquires-langfuse-open-source-llm-observability).

## Langfuse Cloud vs self-hosted cost: what does each bill count?

A Langfuse Cloud bill follows the shape of your agent, and a self-hosted bill follows the size of your stack.

The count per request depends on how many calls you record. If one refund request makes 1 search call, 2 lookup calls and 3 model calls, and you record each call as an observation, that request is 1 trace holding 6 observations.

A chatbot that answers with a single completion holds 1. Add a judge model that scores the answer, and its output is recorded too.

At 10,000 requests a day, the refund agent produces 10,000 traces but 60,000 observations. If the agent retries one tool 30 times, that single trace gains 30 more observations.

Self-hosting changes what you pay for, and that's the real cost line in Langfuse self hosted vs cloud. You cover the servers, databases and blob storage that hold those observations, plus the engineer who handles upgrades, disk growth and retention.

## Where do Langfuse traces live, and what controls the payload?

Langfuse traces live in whichever deployment receives them, and the payload they carry matters as much as the server's location. A trace holds the full prompt, the completion and the tool output, so a customer's address or a pasted API key sits in storage as plain text.

[Langfuse's own guide](https://langfuse.com/resources/engineering/self-hosted-vs-cloud) says Cloud "runs in the EU, US, Japan, and a HIPAA region". A region choice tells you where Cloud stores data.

Your application code, your logs and any second tracing backend keep their own copies, and the region rule doesn't reach those. The same guide says to self-host "when data may not leave your network", which means running Langfuse in your own infrastructure.

Three controls act on the payload itself:

- Redaction before storage. [The mcpd privacy docs](https://mcpd.sh/docs/privacy) say redaction runs before the write, with the modes drop, mask, partial and keyed hash. 
- Retention in days, so old payloads expire on a schedule.
- Erasure requests, so when a person asks to be deleted, you can find their runs and remove them.

Redaction comes first because a secret deleted afterwards was still written down. You can also redact in the exporter, before a span leaves the process.

## Can you switch between Langfuse Cloud and self-hosted later?

You can switch between Langfuse Cloud and a self-hosted instance later if your agent exports OpenTelemetry `gen_ai.*` attributes instead of calling a vendor SDK, because the move then comes down to an endpoint and a key. The destination changes, but the shape of the data doesn't.

Three failures break a switch:

- A self-hosted database fills and the backend stops accepting writes, so traces vanish while the agent keeps answering.
- A wrong host sends spans to an instance nobody reads.
- A half-finished migration leaves one session's spans on two backends, neither showing the whole run.

Host settings can mislead you too. [A theneuralbase course note](https://theneuralbase.com/langfuse/learn/beginner/langfuse-host-cloud-vs-self-hosted/) says the Python SDK reads `LANGFUSE_HOST` at client creation and that changing it afterwards has "no effect on existing client instances".

Whichever option you pick, export through a non-blocking, bounded exporter: a fixed-size queue, a short timeout, and spans dropped when the queue is full. The agent should never wait on the tracing backend or grow its memory because of it.

Traces you already sent stay in the deployment that received them, so an endpoint change moves new data only.

To test a destination before committing, point the same exporter at [mcpd's OpenTelemetry endpoint](https://mcpd.sh/docs/opentelemetry) with a project key, or [try the hosted version free](https://mcpd.sh/app):

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

You can also build mcpd from source at github.com/loruorg/mcpd and run it on your own machine.

## Frequently asked questions

### Does self-hosted Langfuse need ClickHouse?

Self-hosted Langfuse expects you to run ClickHouse yourself. [Langfuse advises self-hosting](https://langfuse.com/resources/engineering/self-hosted-vs-cloud) when you "already operate ClickHouse-class infrastructure". Take the supported version from the self-hosting docs for the release you deploy.

### Can I send the same traces to Langfuse and another backend?

You can, by fanning OpenTelemetry out from a collector. If the two backends get different sampling, each keeps a different subset and a trace can arrive split or missing on one side, so keep the sampling rule identical.

## Langfuse self hosted vs cloud: pick your constraint, then send one trace

Write down your answer to the data-location question first, then check whether anyone on the team already runs ClickHouse, Postgres and Redis or Valkey in production. Only if both answers leave the choice open, price your daily observation count against the servers and engineer time a self-hosted stack needs.

Before you commit to a cluster or a bill, instrument with OpenTelemetry `gen_ai.*` attributes and send one trace. [Start free at mcpd.sh/app](https://mcpd.sh/app), point your exporter at `https://api.mcpd.sh` and read the payload.

## Sources

[Langfuse self-hosted vs Cloud: how to choose - Langfuse](https://langfuse.com/resources/engineering/self-hosted-vs-cloud) · [Langfuse self-host vs Cloud: three thresholds that decide it](https://bonnevilledata.com/blog/langfuse-self-host-vs-cloud/) · [Self-host Langfuse](https://langfuse.com/self-hosting) · [Langfuse Self Host Pricing](https://langfuse.com/pricing-self-host) · [ClickHouse acquires Langfuse](https://clickhouse.com/blog/clickhouse-acquires-langfuse-open-source-llm-observability) · [Privacy · mcpd](https://mcpd.sh/docs/privacy) · [LANGFUSE_HOST: cloud vs self-hosted - theneuralbase.com](https://theneuralbase.com/langfuse/learn/beginner/langfuse-host-cloud-vs-self-hosted/)

Facts checked on 17 December 2026 against 7 sources.
