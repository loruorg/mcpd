---
description: "AI agent tracing for audit compliance: record each run as OpenTelemetry spans, redact personal data, set retention and forward a copy you can't edit."
faq:
  - answer: "No. Any OpenTelemetry exporter works. Set OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh and OTEL_EXPORTER_OTLP_PROTOCOL=http/json with a project key, and mcpd reads the gen_ai.* attributes your instrumentation already emits."
    question: "Do I need an SDK to produce these traces?"
  - answer: "No. It is not a gateway or a proxy, and nothing travels through it to reach a model."
    question: "Can mcpd slow down or break my agent?"
  - answer: "Yes. A daemon you run forwards what it stores as OTLP to any endpoint you name, with presets for Datadog, Elastic and Grafana, among others."
    question: "Can I keep my existing observability vendor as well?"
  - answer: "On a daemon you run, in one SQLite file by default, or in Postgres or ClickHouse."
    question: "Where is the data stored?"
image: /blog/ai-agent-tracing-audit-compliance/featured-218a2336456a.webp
image_alt: An IT professional works on illuminated server racks with digital code visualizations in a modern data center.
publishDate: "2026-12-18"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/ai-agent-tracing-audit-compliance#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1047174\",\"@type\":\"Thing\",\"description\":\"chronological record keeping track of a sequence of activities for security purposes\",\"name\":\"Audit trail\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Audit_trail\",\"https://www.wikidata.org/wiki/Q1047174\",\"https://www.google.com/search?kgmid=/m/0b4tm\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q626741\",\"@type\":\"Thing\",\"description\":\"organizational efforts to comply with relevant laws, policies, and regulations\",\"name\":\"Regulatory compliance\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Regulatory_compliance\",\"https://www.wikidata.org/wiki/Q626741\",\"https://www.google.com/search?kgmid=/m/053ldb\"]}],\"datePublished\":\"2026-12-18\",\"description\":\"AI agent tracing for audit compliance: record each run as OpenTelemetry spans, redact personal data, set retention and forward a copy you can't edit.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. Any OpenTelemetry exporter works. Set OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh and OTEL_EXPORTER_OTLP_PROTOCOL=http/json with a project key, and mcpd reads the gen_ai.* attributes your instrumentation already emits.\"},\"name\":\"Do I need an SDK to produce these traces?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. It is not a gateway or a proxy, and nothing travels through it to reach a model.\"},\"name\":\"Can mcpd slow down or break my agent?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes. A daemon you run forwards what it stores as OTLP to any endpoint you name, with presets for Datadog, Elastic and Grafana, among others.\"},\"name\":\"Can I keep my existing observability vendor as well?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"On a daemon you run, in one SQLite file by default, or in Postgres or ClickHouse.\"},\"name\":\"Where is the data stored?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q949532\",\"@type\":\"Thing\",\"description\":\"chronological record of computer operations\",\"name\":\"Logging\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Logging_(computing)\",\"https://www.wikidata.org/wiki/Q949532\",\"https://www.google.com/search?kgmid=/m/02qxqnj\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q5936775\",\"@type\":\"Thing\",\"description\":\"method, design principle\",\"name\":\"Human-in-the-loop\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Human-in-the-loop\",\"https://www.wikidata.org/wiki/Q5936775\",\"https://www.google.com/search?kgmid=/m/063yj3b\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q16248637\",\"@type\":\"Organization\",\"description\":\"US IT company\",\"name\":\"Datadog\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Datadog\",\"https://www.wikidata.org/wiki/Q16248637\",\"https://www.google.com/search?kgmid=/m/0wfvvyq\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2593067\",\"@type\":\"Thing\",\"description\":\"cloud storage service offered by Amazon Web Services\",\"name\":\"Amazon S3\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Amazon_S3\",\"https://www.wikidata.org/wiki/Q2593067\",\"https://www.google.com/search?kgmid=/m/025tp88\"]}],\"name\":\"How to set up AI agent tracing for audit compliance\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/4apLo-zwhCXQilTlxMjmJhpJ5Un_J6_v.webp\"},\"url\":\"https://mcpd.sh/blog/ai-agent-tracing-audit-compliance\"},{\"@id\":\"https://mcpd.sh/blog/ai-agent-tracing-audit-compliance#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1047174\"},{\"@id\":\"https://www.wikidata.org/wiki/Q626741\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Article 12: Record-Keeping | EU Artificial Intelligence Act\",\"url\":\"https://artificialintelligenceact.eu/article/12/\"},{\"@type\":\"CreativeWork\",\"name\":\"Article 19: Automatically generated logs | EU Artificial Intelligence Act\",\"url\":\"https://artificialintelligenceact.eu/article/19/\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: privacy\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"Regulation (EU) 2024/1689 (Artificial Intelligence Act), EUR-Lex\",\"url\":\"https://eur-lex.europa.eu/eli/reg/2024/1689/oj\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: cost\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: OpenTelemetry\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: evaluation\",\"url\":\"https://mcpd.sh/blog/ai-agent-infinite-loop-detection\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: evaluation\",\"url\":\"https://mcpd.sh/docs/evaluation\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: workflows\",\"url\":\"https://mcpd.sh/docs/workflows\"},{\"@type\":\"CreativeWork\",\"name\":\"Regulation (EU) 2016/679 (General Data Protection Regulation)\",\"url\":\"https://eur-lex.europa.eu/eli/reg/2016/679/oj\"},{\"@type\":\"CreativeWork\",\"name\":\"Locking objects with Object Lock - Amazon S3\",\"url\":\"https://docs.aws.amazon.com/AmazonS3/latest/userguide/object-lock.html\"},{\"@type\":\"CreativeWork\",\"name\":\"AI Agent Audit Trail: The Complete Guide (2026) - Praesidia\",\"url\":\"https://praesidia.ai/guides/ai-agent-audit-trail\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd sampling docs\",\"url\":\"https://mcpd.sh/docs/sampling\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd forwarding docs\",\"url\":\"https://mcpd.sh/docs/forwarding\"},{\"@type\":\"CreativeWork\",\"name\":\"Object Lock overview - Amazon S3\",\"url\":\"https://docs.aws.amazon.com/AmazonS3/latest/userguide/object-lock-overview.html\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd security docs\",\"url\":\"https://mcpd.sh/docs/security\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd accounts docs\",\"url\":\"https://mcpd.sh/docs/accounts\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: configuration\",\"url\":\"https://mcpd.sh/docs/configuration\"}],\"dateModified\":\"2026-12-18\",\"datePublished\":\"2026-12-18\",\"description\":\"AI agent tracing for audit compliance: record each run as OpenTelemetry spans, redact personal data, set retention and forward a copy you can't edit.\",\"headline\":\"How to set up AI agent tracing for audit compliance\",\"image\":\"https://api.birchseek.com/m/4apLo-zwhCXQilTlxMjmJhpJ5Un_J6_v.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/ai-agent-tracing-audit-compliance#webpage\"},\"keywords\":[\"ai agent tracing for audit compliance\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/ai-agent-tracing-audit-compliance#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q949532\"},{\"@id\":\"https://www.wikidata.org/wiki/Q5936775\"},{\"@id\":\"https://www.wikidata.org/wiki/Q16248637\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2593067\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1785},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - ai agents
  - tracing
  - audit compliance
  - opentelemetry
  - eu ai act
  - data retention
title: "How to set up AI agent tracing for audit compliance"
---

For an audit, record each agent run as an OpenTelemetry trace, where every model call, tool call and retrieval is a span with its prompt, completion and cost. Redact personal data before storage, set retention in days, restrict who can read, and forward a copy to a store the operator can't quietly edit. The EU AI Act's logging duties ([Articles 12, 19, 26](https://artificialintelligenceact.eu/article/12/)) apply to high-risk systems only.

An auditor asks why your refund agent paid the same refund twice, and your application log answers with one line: `refund ok, status 200`. The prompt, the tool arguments and the cost aren't there.

## What do EU AI Act Articles 12, 19 and 26 require you to log?

They require high-risk AI systems to record events automatically, and require providers and deployers to keep those logs for at least six months, as far as the logs are under their control. The binding text is [Regulation (EU) 2024/1689 on EUR-Lex](https://eur-lex.europa.eu/eli/reg/2024/1689/oj).

![Illustration for What do EU AI Act Articles 12, 19 and 26 require you to log?](/blog/ai-agent-tracing-audit-compliance/image-1-219997ba5a0e.webp)

Article 12(1) says "High-risk AI systems shall technically allow for the automatic recording of events (logs) over the lifetime of the system." Article 12(2) names three purposes: spotting situations that may present a risk or amount to a substantial modification, facilitating post-market monitoring, and monitoring the system's operation by deployers.

[Article 19](https://artificialintelligenceact.eu/article/19/) covers providers. They must keep the automatically generated logs "to the extent such logs are under their control", for a period appropriate to the intended purpose and "of at least six months". Article 26(6) sets the same floor for deployers. If you run the system and the trace store, the logs are under your control.

Both add "unless provided otherwise in applicable Union or national law", so a sector rule can require longer. Article 26(6) tells deployers that are financial institutions to "maintain the logs as part of the documentation kept pursuant to the relevant Union financial service law".

Check first whether your agent counts as high-risk under Article 6 and Annex III. The Act also applies in phases, so read the current dates on the [Commission's AI Act page](https://digital-strategy.ec.europa.eu/en/policies/regulatory-framework-ai). For what such a record contains, see the guide to building an [LLM audit log](https://mcpd.sh/blog/llm-audit-log).

## What should the trace record?

A refund agent's run is a root span with three kinds of child:

| Span | What the auditor reads | Attributes |
|---|---|---|
| Root: `invoke_agent` | Who ran, when it started and ended | `gen_ai.operation.name`, `gen_ai.agent.name`, span start and end time |
| Model call: `chat` | Model, parameters, tokens, prompt, completion | `gen_ai.request.model`, `gen_ai.request.temperature`, `gen_ai.usage.input_tokens`, `gen_ai.usage.output_tokens`, `gen_ai.input.messages`, `gen_ai.output.messages` |
| Tool call: `execute_tool` | The refund call and what came back | `gen_ai.tool.name`, `gen_ai.tool.call.arguments`, `gen_ai.tool.call.result` |
| Retrieval | The query and the source it hit | `gen_ai.retrieval.query.text`, `gen_ai.data_source.id` |

Your agent doesn't send cost. mcpd [prices each step once at ingest](https://mcpd.sh/docs/cost) from a price book, and leaves an unknown model without a cost.

Set two variables on the agent and send a key from your project:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

mcpd [reads both `gen_ai.*` and OpenInference `llm.*`](https://mcpd.sh/docs/opentelemetry), so existing instrumentation works unchanged. Turn on content capture for audited agents. A span without the prompt and completion cannot show why the agent acted.

## How do you answer a question about one refund?

1. Find the run. Filter by step count or cost: a looping run has more of both than its siblings. If all you have is what the customer was told, [search for it](https://mcpd.sh). A phrase like "refund processed" works even when no order ID was set as a label.
2. Open the waterfall and look for the same tool span repeated down the page.
3. Read the model call just before the first repeat: the exact messages it received, including the system prompt and the earlier tool result. Leave the final step until later, because by then the context has grown and hides the cause.
4. Read the tool-call arguments and result. A repeated call with the same arguments and an unchanged result is a loop, and mcpd's `no_tool_loop` scorer checks for it ([more on loop detection](https://mcpd.sh/blog/ai-agent-infinite-loop-detection)).
5. Read the completion and the cost of each step, so you can state what the extra calls cost.

In a run that refunded one order twice, the third `issue_refund` span carries the same `order_id` and `amount` as the first, and its result is identical. The prompt before that span still reads "refund not yet confirmed", so the model retried. That run, with the cost of the two extra steps, is your answer to the auditor.

The guide to [finding one bad agent run](https://mcpd.sh/blog/find-one-bad-agent-run) covers more filters.

## How do you record human review next to a machine score?

Store them as two signals on the same run. [mcpd's evaluation docs](https://mcpd.sh/docs/evaluation) put it this way: "A score is what a machine thought. Feedback is what a person thought. mcpd keeps them as two signals and never averages one into the other."

If a judge scores a run 0.9 and a reviewer rejects it, a mean of 0.45 matches neither opinion and hides that a person overrode the machine. That override is what a human-in-the-loop record has to show.

Approvals can be part of the trace too. In a durable workflow every run is also a trace, so the refund case reads as one tree:

```text
refund_case
  triage_agent
  subworkflow: refund_agent
    tool: issue_refund
  wait_event: manager_approval
  task: notify_customer
```

The approval is a `wait_event` step. [The daemon holds the cursor](https://mcpd.sh/docs/workflows) while the run waits, for a week if needed. The span shows when the wait began, when the event arrived and what it carried, so you can see who released the refund and how long it sat.

## How do you keep personal data out of stored prompts?

Verbatim prompts and completions are the evidence, and they also carry names, emails and order details. [GDPR Article 5(1)(e)](https://eur-lex.europa.eu/eli/reg/2016/679/oj) says personal data must be "kept in a form which permits identification of data subjects for no longer than is necessary for the purposes for which the personal data are processed". Article 17 gives the data subject "the right to obtain from the controller the erasure of personal data concerning him or her without undue delay". The AI Act's six-month minimum gives way to "Union law on the protection of personal data".

1. Pick a redaction mode for each field, by what the auditor must still be able to follow. [mcpd redacts before the write](https://mcpd.sh/docs/privacy), on every signal of the trace:
 - Drop removes the value. You can't tell that two runs involved the same person.
 - Mask swaps in a placeholder. You see that a value existed, not what it was.
 - Partial keeps a fragment, such as the last characters. You keep a clue and leak a little.
 - Keyed hash swaps in a stable token. You can follow one person's runs without reading the value.
2. Set retention in days: the shortest period your purpose supports, and no shorter than a rule that applies to you requires.
3. When someone invokes Article 17, file an erasure request about that person. The runs about them stop being evidence, so record the decision somewhere else.

mcpd's durable-run store is not redacted, because later steps read those values back. Keep personal data out of workflow inputs, or protect that store accordingly.

## Is a trace enough for audit compliance?

Only when it is complete, access-controlled, kept for a stated period and held where the operator can't quietly edit it. [Praesidia's guide](https://praesidia.ai/guides/ai-agent-audit-trail) says an audit trail has to "show whether the record changed after it was written".

Completeness starts with sampling. A ratio of 0.1 drops nine runs in 10, and the dropped ones can include the refund your auditor asks about. [mcpd keeps everything by default](https://mcpd.sh/docs/sampling). Leave it that way for every audited agent.

mcpd [sits outside the agent's path](https://github.com/loruorg/mcpd), so a recording failure leaves a gap in the evidence but doesn't change what the agent did.

For a copy the operator can't edit, forward the trace as OTLP and treat the destination as the record. [Amazon S3 Object Lock](https://docs.aws.amazon.com/AmazonS3/latest/userguide/object-lock.html), for example, stores objects using a "write-once-read-many (WORM) model". [It has two retention modes](https://docs.aws.amazon.com/AmazonS3/latest/userguide/object-lock-overview.html). In governance mode, users can't overwrite or delete an object version "unless they have special permissions". In compliance mode, a protected version "can't be overwritten or deleted by any user, including the root user in your AWS account". The retention period is a setting on that store, so your auditor can read it there.

## How do you show who saw which trace?

1. API key scopes. [mcpd has six](https://mcpd.sh/docs/security): `ingest`, `read`, `write`, `execute`, `worker` and `admin`. A key that only holds `ingest` can't read a prompt back, so the auditor lists which keys hold `read`.
2. Organisation roles. `viewer`, `member`, `admin` and `owner` set what a person can do ([accounts docs](https://mcpd.sh/docs/accounts)). The auditor checks who holds the top two.
3. Single sign-on through any OpenID Connect provider, so access follows the identities you already govern.
4. SCIM, so your identity provider removes leavers. The auditor compares the HR leaver list with the member list.
5. The audit log. It records which key opened a stored payload, every deletion, and changes to who has access.

On your own daemon all of this is included. On the hosted version, single sign-on, SCIM and the audit log start with the Scale plan. With no keys set, ingest and reads are open, which is for a laptop only. The guide to [SSO for LLM observability](https://mcpd.sh/blog/sso-llm-observability) covers the sign-in side.

## Frequently asked questions

### Do I need an SDK to produce these traces?

No. Any OpenTelemetry exporter works. Set OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh and OTEL_EXPORTER_OTLP_PROTOCOL=http/json with a project key, and mcpd [reads the gen_ai.* attributes](https://mcpd.sh/docs/opentelemetry) your instrumentation already emits.

### Can mcpd slow down or break my agent?

No. It is not a gateway or a proxy, and [nothing travels through it](https://github.com/loruorg/mcpd) to reach a model.

### Can I keep my existing observability vendor as well?

Yes. A daemon you run forwards what it stores as OTLP to any endpoint you name, with [presets](https://mcpd.sh/docs/forwarding) for Datadog, Elastic and Grafana, among others.

### Where is the data stored?

On a daemon you run, in one SQLite file by default, or in [Postgres or ClickHouse](https://mcpd.sh/docs/configuration).

## Where to start

Pick one audited agent, point its exporter at mcpd and run it on one real task:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

Read the prompt, the arguments of each tool call and the cost of each step. Before more traffic arrives, choose a redaction mode, a retention period and a forwarding destination. You can use the [hosted version](https://mcpd.sh/app) or [run mcpd yourself](https://mcpd.sh/blog/mcpd-github).

## Sources

[Regulation (EU) 2024/1689 (Artificial Intelligence Act)…](https://eur-lex.europa.eu/eli/reg/2024/1689/oj) · [mcpd docs: OpenTelemetry](https://mcpd.sh/docs/opentelemetry) · [mcpd · The unopinionated agent observatory.](https://mcpd.sh) · [Regulation (EU) 2016/679 (General Data Protection…](https://eur-lex.europa.eu/eli/reg/2016/679/oj) · [mcpd docs: privacy](https://mcpd.sh/docs/privacy) · [mcpd README](https://github.com/loruorg/mcpd) · [mcpd sampling docs](https://mcpd.sh/docs/sampling) · [mcpd forwarding docs](https://mcpd.sh/docs/forwarding).
