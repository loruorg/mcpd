---
description: "Langfuse self-hosted vs Cloud: self-host if payloads can't leave your network, use Cloud if you can't run the stack. Three checks and how to switch later."
faq:
  - answer: "Yes, you run it yourself. Langfuse advises self-hosting when you \"already operate ClickHouse-class infrastructure\". Take the supported version from the self-hosting docs for the release you deploy."
    question: "Does self-hosted Langfuse need ClickHouse?"
  - answer: "Yes, by fanning OpenTelemetry out from a collector."
    question: "Can I send the same traces to Langfuse and another backend?"
  - answer: "Each keeps a different subset, and a trace can arrive split or missing on one side. Keep the sampling rule identical."
    question: "What happens if Langfuse and another backend use different sampling?"
image: /blog/langfuse-self-hosted-vs-cloud/featured-0eadd814ffe0.webp
image_alt: "A developer viewed from behind contemplates two setups on a desk: local servers and cloud architecture on screens."
publishDate: "2026-12-20"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/langfuse-self-hosted-vs-cloud#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q483639\",\"@type\":\"Thing\",\"description\":\"form of Internet-based computing, whereby shared resources, software and information are provided to computers and other devices\",\"name\":\"Cloud computing\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cloud_computing\",\"https://www.wikidata.org/wiki/Q483639\",\"https://www.google.com/search?kgmid=/m/02y_9m3\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\",\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q606563\",\"@type\":\"Thing\",\"description\":\"United States federal law concerning health information\",\"name\":\"Health Insurance Portability and Accountability Act\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Health_Insurance_Portability_and_Accountability_Act\",\"https://www.wikidata.org/wiki/Q606563\",\"https://www.google.com/search?kgmid=/m/021zj6\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q334661\",\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]}],\"datePublished\":\"2026-12-20\",\"description\":\"Langfuse self-hosted vs Cloud: self-host if payloads can't leave your network, use Cloud if you can't run the stack. Three checks and how to switch later.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes, you run it yourself. Langfuse advises self-hosting when you \\\"already operate ClickHouse-class infrastructure\\\". Take the supported version from the self-hosting docs for the release you deploy.\"},\"name\":\"Does self-hosted Langfuse need ClickHouse?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes, by fanning OpenTelemetry out from a collector.\"},\"name\":\"Can I send the same traces to Langfuse and another backend?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Each keeps a different subset, and a trace can arrive split or missing on one side. Keep the sampling rule identical.\"},\"name\":\"What happens if Langfuse and another backend use different sampling?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q568494\",\"@type\":\"Thing\",\"description\":\"property of access control whereby a single login is used to gain access to any of several related systems\",\"name\":\"Single sign-on\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Single_sign-on\",\"https://www.wikidata.org/wiki/Q568494\",\"https://www.google.com/search?kgmid=/m/03qqn0\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q22661306\",\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2136322\",\"@type\":\"Thing\",\"description\":\"NoSQL database management software\",\"name\":\"Redis\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Redis\",\"https://www.wikidata.org/wiki/Q2136322\",\"https://www.google.com/search?kgmid=/m/09gnj_f\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q17\",\"@type\":\"Place\",\"description\":\"island country in East Asia\",\"name\":\"Japan\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Japan\",\"https://www.wikidata.org/wiki/Q17\",\"https://www.google.com/search?kgmid=/m/03_3d\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q1935155\",\"@type\":\"Thing\",\"description\":\"policies for meeting archival requirements of persistent data and records management\",\"name\":\"Data retention\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Data_retention\",\"https://www.wikidata.org/wiki/Q1935155\",\"https://www.google.com/search?kgmid=/m/05_5wh8\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q19599791\",\"@type\":\"Thing\",\"description\":\"Application Programming Interface for user provisioning\",\"name\":\"System for Cross-domain Identity Management\",\"sameAs\":[\"https://en.wikipedia.org/wiki/System_for_Cross-domain_Identity_Management\",\"https://www.wikidata.org/wiki/Q19599791\",\"https://www.google.com/search?kgmid=/m/012gbhvw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2593067\",\"@type\":\"Thing\",\"description\":\"cloud storage service offered by Amazon Web Services\",\"name\":\"Amazon S3\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Amazon_S3\",\"https://www.wikidata.org/wiki/Q2593067\",\"https://www.google.com/search?kgmid=/m/025tp88\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q125195483\",\"@type\":\"Thing\",\"description\":\"NoSQL database management software forked from Redis\",\"name\":\"Valkey\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Valkey\",\"https://www.wikidata.org/wiki/Q125195483\"]}],\"name\":\"How to choose between Langfuse self-hosted and Cloud\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/jyP5RqpFoElgkAIvByXmWwcZLW3jrK8S.webp\"},\"url\":\"https://mcpd.sh/blog/langfuse-self-hosted-vs-cloud\"},{\"@id\":\"https://mcpd.sh/blog/langfuse-self-hosted-vs-cloud#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q483639\"},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\"},{\"@id\":\"https://www.wikidata.org/wiki/Q606563\"},{\"@id\":\"https://www.wikidata.org/wiki/Q334661\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Langfuse self-hosted vs Cloud: how to choose - Langfuse\",\"url\":\"https://langfuse.com/resources/engineering/self-hosted-vs-cloud\"},{\"@type\":\"CreativeWork\",\"name\":\"Langfuse self-host vs Cloud: three thresholds that decide it\",\"url\":\"https://bonnevilledata.com/blog/langfuse-self-host-vs-cloud/\"},{\"@type\":\"CreativeWork\",\"name\":\"Self-host Langfuse\",\"url\":\"https://langfuse.com/self-hosting\"},{\"@type\":\"CreativeWork\",\"name\":\"Langfuse Self Host Pricing\",\"url\":\"https://langfuse.com/pricing-self-host\"},{\"@type\":\"CreativeWork\",\"name\":\"ClickHouse acquires Langfuse\",\"url\":\"https://clickhouse.com/blog/clickhouse-acquires-langfuse-open-source-llm-observability\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"LANGFUSE_HOST: cloud vs self-hosted - theneuralbase.com\",\"url\":\"https://theneuralbase.com/langfuse/learn/beginner/langfuse-host-cloud-vs-self-hosted/\"}],\"dateModified\":\"2026-12-20\",\"datePublished\":\"2026-12-20\",\"description\":\"Langfuse self-hosted vs Cloud: self-host if payloads can't leave your network, use Cloud if you can't run the stack. Three checks and how to switch later.\",\"headline\":\"How to choose between Langfuse self-hosted and Cloud\",\"image\":\"https://api.birchseek.com/m/jyP5RqpFoElgkAIvByXmWwcZLW3jrK8S.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/langfuse-self-hosted-vs-cloud#webpage\"},\"keywords\":[\"langfuse self hosted vs cloud\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/langfuse-self-hosted-vs-cloud#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q568494\"},{\"@id\":\"https://www.wikidata.org/wiki/Q22661306\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2136322\"},{\"@id\":\"https://www.wikidata.org/wiki/Q17\"},{\"@id\":\"https://www.wikidata.org/wiki/Q1935155\"},{\"@id\":\"https://www.wikidata.org/wiki/Q19599791\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2593067\"},{\"@id\":\"https://www.wikidata.org/wiki/Q125195483\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":936},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - langfuse
  - llm observability
  - self-hosting
  - opentelemetry
  - data retention
title: "How to choose between Langfuse self-hosted and Cloud"
---

Self-host Langfuse if trace payloads can't leave your network. Use Cloud if your team can't own the stack. If neither decides it, compare costs. Instrument with OpenTelemetry instead of a vendor SDK, and moving later means changing the endpoint and the auth header.

## Which constraint decides first?

![Illustration for Langfuse self-hosted vs cloud: which constraint decides first?](/blog/langfuse-self-hosted-vs-cloud/image-1-8c56deabe52c.webp)

| Criterion | Cloud | Self-hosted |
| --- | --- | --- |
| Where payloads live | Langfuse-run region | Your network |
| Who operates it | Langfuse | Your team |
| Before the first trace | Account and key | Your own infrastructure |
| Cost shape | Cloud bill | Running it yourself |

[Langfuse's own guide](https://langfuse.com/resources/engineering/self-hosted-vs-cloud) says both options use "the same code and the same architecture". Stop at the first check that decides it:

1. Must payloads stay inside your network? Then self-host. The guide says to do so "when data may not leave your network".
2. Does your team already operate ClickHouse-class infrastructure? If not, use Cloud.
3. Only then compare cost. [Bonneville Data](https://bonnevilledata.com/blog/langfuse-self-host-vs-cloud/) puts the threshold where "your Cloud bill outgrows running Langfuse yourself."

For lighter options to run beside either, see the [licence comparison of open source Langfuse alternatives](https://mcpd.sh/blog/open-source-langfuse-alternative).

## What does running Langfuse yourself involve?

Six components. [The self-hosting docs](https://langfuse.com/self-hosting) list Langfuse Web, Langfuse Worker, Postgres, ClickHouse, Redis or Valkey, and S3-compatible blob storage. Web serves the UI and API, the Worker processes events asynchronously, and ClickHouse stores traces, observations and scores. You can deploy them with Docker Compose for a trial, Helm for production on Kubernetes, or Terraform modules for AWS, Azure and GCP.

After that, engineer time goes to upgrades, which can touch the Web, Worker and database layers together, and to disk growth in ClickHouse and blob storage. Without a retention policy, payloads stay on disk until you delete them.

The open-source build is MIT-licensed. It includes tracing, evaluation, prompt management, datasets and dashboards, plus SSO and SSO enforcement. Audit logs, data retention, project-level roles, server-side masking and SCIM [need an Enterprise licence](https://langfuse.com/pricing-self-host).

[ClickHouse has since acquired Langfuse](https://clickhouse.com/blog/clickhouse-acquires-langfuse-open-source-llm-observability).

If six components is more than you want to run, look at a [Langfuse alternative without a database](https://mcpd.sh/blog/langfuse-alternative-without-database) or [self-hosted LLM tracing on Postgres](https://mcpd.sh/blog/self-hosted-llm-tracing-postgres).

## What does each bill count?

Cloud bills units, and a unit is a trace, an observation, a score or a facet result. As of December 2026, Core costs $29 a month and Pro $199, each with 100,000 units, and more units cost $8 per 100,000 at first. The free Hobby plan has 50,000 units and 30 days of data.

So the bill follows the shape of your agent. If one refund request makes 1 search call, 2 lookup calls and 3 model calls, that request is 1 trace holding 6 observations. At 10,000 requests a day, that is 10,000 traces and 60,000 observations. If the agent retries one tool 30 times, that single trace gains 30 more. A judge model that scores each answer adds to the count as well.

A self-hosted bill follows the size of your stack: the servers, databases and blob storage, plus the engineer who handles upgrades, disk growth and retention.

## Where do traces live, and what controls the payload?

A trace holds the full prompt, the completion and the tool output, so a customer's address or a pasted API key sits in storage as plain text. Cloud ["runs in the EU, US, Japan, and a HIPAA region"](https://langfuse.com/resources/engineering/self-hosted-vs-cloud), which tells you where Cloud stores it. Your application logs and any second tracing backend keep their own copies.

Three controls act on the payload itself, wherever it lives:

- redaction before storage, or in the exporter before a span leaves the process, because a secret deleted afterwards was still written down ([how mcpd does it](https://mcpd.sh/docs/privacy))
- retention in days
- erasure requests, so you can find and remove one person's runs

## Can you switch later?

Yes, if your agent exports OpenTelemetry `gen_ai.*` attributes. The move is then an endpoint and a key. Traces you already sent stay where they are.

Things that go wrong:

- A self-hosted database fills and the backend stops accepting writes, so traces vanish while the agent keeps answering.
- A wrong host sends spans to an instance nobody reads. [A theneuralbase course note](https://theneuralbase.com/langfuse/learn/beginner/langfuse-host-cloud-vs-self-hosted/) says the Python SDK reads `LANGFUSE_HOST` at client creation and that changing it afterwards has "no effect on existing client instances".
- A half-finished migration leaves one session's spans on two backends.

Export through a fixed-size queue with a short timeout, and drop spans when the queue is full. The agent should never wait on the tracing backend.

To try another destination before you commit, point the same exporter at [mcpd](https://mcpd.sh/docs/opentelemetry). It is free up to 100,000 events a month [hosted](https://mcpd.sh/app), or free without limits if you run `ghcr.io/loruorg/mcpd` yourself:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

## Frequently asked questions

### Does self-hosted Langfuse need ClickHouse?

Yes, you run it yourself. [Langfuse advises self-hosting](https://langfuse.com/resources/engineering/self-hosted-vs-cloud) when you "already operate ClickHouse-class infrastructure". Take the supported version from the self-hosting docs for the release you deploy.

### Can I send the same traces to Langfuse and another backend?

Yes, by fanning OpenTelemetry out from a collector.

### What happens if Langfuse and another backend use different sampling?

Each keeps a different subset, and a trace can arrive split or missing on one side. Keep the sampling rule identical.

## Sources

[Langfuse self-hosted vs Cloud: how to choose - Langfuse](https://langfuse.com/resources/engineering/self-hosted-vs-cloud) · [Langfuse self-host vs Cloud: three thresholds that decide it](https://bonnevilledata.com/blog/langfuse-self-host-vs-cloud/) · [Self-host Langfuse](https://langfuse.com/self-hosting) · [Langfuse Self Host Pricing](https://langfuse.com/pricing-self-host) · [ClickHouse acquires Langfuse](https://clickhouse.com/blog/clickhouse-acquires-langfuse-open-source-llm-observability) · [Privacy · mcpd](https://mcpd.sh/docs/privacy) · [LANGFUSE_HOST: cloud vs self-hosted - theneuralbase.com](https://theneuralbase.com/langfuse/learn/beginner/langfuse-host-cloud-vs-self-hosted/)

Facts checked on 17 December 2026 against 7 sources.
