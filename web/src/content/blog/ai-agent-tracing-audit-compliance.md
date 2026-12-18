---
description: Need AI agent tracing for audit compliance? Record each run as OpenTelemetry spans, redact personal data, set retention, and forward a copy. Learn the steps.
faq:
  - answer: "You don't need an SDK to produce these traces, because any OpenTelemetry exporter works. Set OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh and OTEL_EXPORTER_OTLP_PROTOCOL=http/json with a project key, and mcpd reads the gen_ai.* attributes your instrumentation already emits. Nothing needs to be installed from a package registry."
    question: Do I need an SDK to produce these traces?
  - answer: mcpd cannot slow down or break your agent, because it is not a gateway or a proxy. Nothing travels through it to reach a model, so mcpd being slow or down cannot slow your agent or break it. Recording a span never blocks and never throws.
    question: Can mcpd slow down or break my agent?
  - answer: You can keep your existing observability vendor, because mcpd forwards what it stores as OTLP to any endpoint you name. Forwarding presets cover Datadog, Elastic and Grafana, among others, so the same trace can also land in the vendor your team already uses.
    question: Can I keep my existing observability vendor as well?
  - answer: By default the data lives in one SQLite file, and a team can use Postgres or ClickHouse instead of that file. In a default configuration nothing leaves the machine, so mcpd runs no update check, no usage reporting and no telemetry.
    question: Where is the data stored?
image: /blog/ai-agent-tracing-audit-compliance/featured-218a2336456a.webp
image_alt: An IT professional works on illuminated server racks with digital code visualizations in a modern data center.
publishDate: "2026-12-18"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/ai-agent-tracing-audit-compliance#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1047174\",\"@type\":\"Thing\",\"description\":\"chronological record keeping track of a sequence of activities for security purposes\",\"name\":\"Audit trail\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Audit_trail\",\"https://www.wikidata.org/wiki/Q1047174\",\"https://www.google.com/search?kgmid=/m/0b4tm\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q626741\",\"@type\":\"Thing\",\"description\":\"organizational efforts to comply with relevant laws, policies, and regulations\",\"name\":\"Regulatory compliance\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Regulatory_compliance\",\"https://www.wikidata.org/wiki/Q626741\",\"https://www.google.com/search?kgmid=/m/053ldb\"]}],\"datePublished\":\"2026-12-18\",\"description\":\"Need AI agent tracing for audit compliance? Record each run as OpenTelemetry spans, redact personal data, set retention, and forward a copy. Learn the steps.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You don't need an SDK to produce these traces, because any OpenTelemetry exporter works. Set OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh and OTEL_EXPORTER_OTLP_PROTOCOL=http/json with a project key, and mcpd reads the gen_ai.* attributes your instrumentation already emits. Nothing needs to be installed from a package registry.\"},\"name\":\"Do I need an SDK to produce these traces?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"mcpd cannot slow down or break your agent, because it is not a gateway or a proxy. Nothing travels through it to reach a model, so mcpd being slow or down cannot slow your agent or break it. Recording a span never blocks and never throws.\"},\"name\":\"Can mcpd slow down or break my agent?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can keep your existing observability vendor, because mcpd forwards what it stores as OTLP to any endpoint you name. Forwarding presets cover Datadog, Elastic and Grafana, among others, so the same trace can also land in the vendor your team already uses.\"},\"name\":\"Can I keep my existing observability vendor as well?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"By default the data lives in one SQLite file, and a team can use Postgres or ClickHouse instead of that file. In a default configuration nothing leaves the machine, so mcpd runs no update check, no usage reporting and no telemetry.\"},\"name\":\"Where is the data stored?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q949532\",\"@type\":\"Thing\",\"description\":\"chronological record of computer operations\",\"name\":\"Logging\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Logging_(computing)\",\"https://www.wikidata.org/wiki/Q949532\",\"https://www.google.com/search?kgmid=/m/02qxqnj\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q5936775\",\"@type\":\"Thing\",\"description\":\"method, design principle\",\"name\":\"Human-in-the-loop\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Human-in-the-loop\",\"https://www.wikidata.org/wiki/Q5936775\",\"https://www.google.com/search?kgmid=/m/063yj3b\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q16248637\",\"@type\":\"Organization\",\"description\":\"US IT company\",\"name\":\"Datadog\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Datadog\",\"https://www.wikidata.org/wiki/Q16248637\",\"https://www.google.com/search?kgmid=/m/0wfvvyq\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2593067\",\"@type\":\"Thing\",\"description\":\"cloud storage service offered by Amazon Web Services\",\"name\":\"Amazon S3\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Amazon_S3\",\"https://www.wikidata.org/wiki/Q2593067\",\"https://www.google.com/search?kgmid=/m/025tp88\"]}],\"name\":\"How to set up AI agent tracing for audit compliance\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/4apLo-zwhCXQilTlxMjmJhpJ5Un_J6_v.webp\"},\"url\":\"https://mcpd.sh/blog/ai-agent-tracing-audit-compliance\"},{\"@id\":\"https://mcpd.sh/blog/ai-agent-tracing-audit-compliance#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1047174\"},{\"@id\":\"https://www.wikidata.org/wiki/Q626741\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Article 12: Record-Keeping | EU Artificial Intelligence Act\",\"url\":\"https://artificialintelligenceact.eu/article/12/\"},{\"@type\":\"CreativeWork\",\"name\":\"Article 19: Automatically generated logs | EU Artificial Intelligence Act\",\"url\":\"https://artificialintelligenceact.eu/article/19/\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: privacy\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"Regulation (EU) 2024/1689 (Artificial Intelligence Act), EUR-Lex\",\"url\":\"https://eur-lex.europa.eu/eli/reg/2024/1689/oj\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: cost\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: OpenTelemetry\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: evaluation\",\"url\":\"https://mcpd.sh/blog/ai-agent-infinite-loop-detection\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: evaluation\",\"url\":\"https://mcpd.sh/docs/evaluation\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: workflows\",\"url\":\"https://mcpd.sh/docs/workflows\"},{\"@type\":\"CreativeWork\",\"name\":\"Regulation (EU) 2016/679 (General Data Protection Regulation)\",\"url\":\"https://eur-lex.europa.eu/eli/reg/2016/679/oj\"},{\"@type\":\"CreativeWork\",\"name\":\"Locking objects with Object Lock - Amazon S3\",\"url\":\"https://docs.aws.amazon.com/AmazonS3/latest/userguide/object-lock.html\"},{\"@type\":\"CreativeWork\",\"name\":\"AI Agent Audit Trail: The Complete Guide (2026) - Praesidia\",\"url\":\"https://praesidia.ai/guides/ai-agent-audit-trail\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd sampling docs\",\"url\":\"https://mcpd.sh/docs/sampling\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd forwarding docs\",\"url\":\"https://mcpd.sh/docs/forwarding\"},{\"@type\":\"CreativeWork\",\"name\":\"Object Lock overview - Amazon S3\",\"url\":\"https://docs.aws.amazon.com/AmazonS3/latest/userguide/object-lock-overview.html\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd security docs\",\"url\":\"https://mcpd.sh/docs/security\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd accounts docs\",\"url\":\"https://mcpd.sh/docs/accounts\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: configuration\",\"url\":\"https://mcpd.sh/docs/configuration\"}],\"dateModified\":\"2026-12-18\",\"datePublished\":\"2026-12-18\",\"description\":\"Need AI agent tracing for audit compliance? Record each run as OpenTelemetry spans, redact personal data, set retention, and forward a copy. Learn the steps.\",\"headline\":\"How to set up AI agent tracing for audit compliance\",\"image\":\"https://api.birchseek.com/m/4apLo-zwhCXQilTlxMjmJhpJ5Un_J6_v.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/ai-agent-tracing-audit-compliance#webpage\"},\"keywords\":[\"ai agent tracing for audit compliance\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/ai-agent-tracing-audit-compliance#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q949532\"},{\"@id\":\"https://www.wikidata.org/wiki/Q5936775\"},{\"@id\":\"https://www.wikidata.org/wiki/Q16248637\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2593067\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":2808},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - ai agents
  - tracing
  - audit compliance
  - opentelemetry
  - eu ai act
  - data retention
title: How to set up AI agent tracing for audit compliance
---

**AI agent tracing for audit compliance means recording each run as OpenTelemetry traces, where every model call, tool call and retrieval is a span holding its `gen_ai.*` prompt, completion and cost. You redact personal data before storage, set retention in days, restrict who can read, and forward OTLP to a store the operator can't edit quietly. EU AI Act logging duties ([Articles 12, 19, 26](https://artificialintelligenceact.eu/article/12/)) apply to high-risk systems only.**

An auditor asks why your refund agent looped and paid the same refund twice, and your application log answers with one line: `refund ok, status 200`. The prompt, the tool arguments and the cost aren't there. That gap hits the solo operator shipping one agent and the platform team whose auditor asks who saw what, with data that can't leave the network.

By the end you can set up AI agent tracing for audit compliance: produce the record of a run, protect it, and hand it to the auditor.

> **Key Takeaways**
> - Six months is the AI Act's minimum; a longer [retention period](https://artificialintelligenceact.eu/article/19/) comes from the sector rule that requires it.
> - Ratio and tail sampling drop runs, and each dropped run is a hole in the audit record.
> - Store a reviewer's decision as feedback beside the machine score, so the record shows when a person overrode the machine.
> - Choose a redaction mode per field by what the auditor must still be able to follow.

## What do EU AI Act Articles 12, 19 and 26 require you to log?

EU AI Act Articles 12, 19 and 26 require high-risk AI systems to record events automatically, and require providers and deployers to keep those logs for at least six months, to the extent the logs are under their control. The binding text is [Regulation (EU) 2024/1689 on EUR-Lex](https://eur-lex.europa.eu/eli/reg/2024/1689/oj).

![Illustration for What do EU AI Act Articles 12, 19 and 26 require you to log?](/blog/ai-agent-tracing-audit-compliance/image-1-219997ba5a0e.webp)

Article 12 covers what the system records. Article 12(1) says "High-risk AI systems shall technically allow for the automatic recording of events (logs) over the lifetime of the system."

Article 12(2) says the logging capabilities "shall enable the recording of events relevant for" three purposes: spotting situations that may present a risk or amount to a substantial modification, facilitating post-market monitoring, and monitoring the system's operation by deployers.

Article 19 covers providers. They must keep the automatically generated logs "to the extent such logs are under their control", for a period appropriate to the intended purpose and "of at least six months".

Article 26 covers deployers. Article 26(6) sets the same floor: they keep the logs "to the extent such logs are under their control" for "at least six months". If you run the system and the trace store, the logs are under your control.

Both articles add "unless provided otherwise in applicable Union or national law". Article 26(6) also tells deployers that are financial institutions to "maintain the logs as part of the documentation kept pursuant to the relevant Union financial service law". A financial institution looks up its retention period in that law.

Classification decides whether any of this applies to you. Check whether your agent counts as high-risk under Article 6 and Annex III against the regulation text.

The Act also applies in phases. Read the current dates, and any amendment adopted since, on the [Commission's AI Act page](https://digital-strategy.ec.europa.eu/en/policies/regulatory-framework-ai) and in the Official Journal text. For what such a record contains, see the guide to building an [LLM audit log](https://mcpd.sh/blog/llm-audit-log).

## What does AI agent tracing for audit compliance need to record?

AI agent tracing for audit compliance records each run as a tree of spans: every model call, tool call and retrieval, with its prompt, completion, tool arguments and results, model, parameters, prompt version, timestamps and cost. An auditor reads that tree to reconstruct why the agent acted.

A refund agent's run is a root span with three kinds of child: model calls, tool calls and retrievals.

| Span | What the auditor reads | Attributes |
|---|---|---|
| Root: `invoke_agent` | Who ran, when it started and ended | `gen_ai.operation.name`, `gen_ai.agent.name`, span start and end time |
| Model call: `chat` | Model, parameters, tokens, prompt, completion | `gen_ai.request.model`, `gen_ai.request.temperature`, `gen_ai.usage.input_tokens`, `gen_ai.usage.output_tokens`, `gen_ai.input.messages`, `gen_ai.output.messages` |
| Tool call: `execute_tool` | The refund call and what came back | `gen_ai.tool.name`, `gen_ai.tool.call.arguments`, `gen_ai.tool.call.result` |
| Retrieval | The query and the source it hit | `gen_ai.retrieval.query.text`, `gen_ai.data_source.id` |

Timestamps are the span's own start and end, so no field needs adding. Cost is not an attribute your agent sends: mcpd [prices each step once at ingest](https://mcpd.sh/docs/cost) from a price book, and an unknown model has no cost, not a cost of zero.

Getting spans in needs no package. Set two variables on the agent and send a key from your project:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

If your instrumentation already emits OpenInference `llm.*` attributes, leave it alone. mcpd [reads both `gen_ai.*` and `llm.*`](https://mcpd.sh/docs/opentelemetry), so existing instrumentation works unchanged.

Turn on content capture in the instrumentation for audited agents. A span without the prompt and completion cannot show why the agent acted.

Because the spans arrive as standard OpenTelemetry and leave as OTLP, you can forward the same record to a store you control.

## How do you answer an auditor's question about one refund run?

You answer an auditor's question about one refund run by finding the run, opening its waterfall and reading the prompt, the tool call and the cost at the step where it diverged. The trace you debug with is the evidence.

1. Find the run. Filter runs by step count or cost: a looping run has more steps and a higher bill than its siblings. If all you have is what the customer was told, search for it. [mcpd's home page](https://mcpd.sh) says "Search finds a run by what the model said," so a phrase like "refund processed" works when no order ID was ever set as a label.
2. Open the waterfall. Every step sits on one clock. Look for the same tool span repeated down the page.
3. Read the prompt at the first step that diverged. Open the model call just before the first repeat and read the exact messages it received, including the system prompt and the earlier tool result. Leave the final step until later, because by then the context has grown and hides the cause.
4. Read the tool-call arguments and result. A repeated call with the same arguments and an unchanged result is the loop signature. mcpd's built-in `no_tool_loop` scorer checks for it, and the guide to [AI agent loop detection](https://mcpd.sh/blog/ai-agent-infinite-loop-detection) shows the fingerprinting.
5. Read the completion. It shows, in the model's own words, what it decided to do with that result.
6. Read the cost. Each step carries its tokens and price, so you can state what the extra calls cost.

A run that refunded one order twice shows the pattern plainly. Filter for runs with more steps than the agent normally takes and open the top one. The third `issue_refund` span carries the same `order_id` and `amount` as the first, and its result is identical.

The prompt before that span still reads "refund not yet confirmed", so the model retried. Read that completion, note the cost of the two extra steps, and send the auditor the run.

If step count doesn't surface the run, the guide to [finding one bad agent run](https://mcpd.sh/blog/find-one-bad-agent-run) covers more filters. To try this on your own agent, [start free](https://mcpd.sh/app).

## How do you record human review next to a machine score?

You record human review next to a machine score by storing them as two separate signals on the same run: a score for what a machine thought and feedback for what a person thought. [mcpd's evaluation docs](https://mcpd.sh/docs/evaluation) put it this way: "A score is what a machine thought. Feedback is what a person thought. mcpd keeps them as two signals and never averages one into the other."

Delegation belongs in the same record. A handoff between agents is a child span, or a `subworkflow` run, under the same trace. In a durable workflow every run is also a trace, so the refund case reads as one tree:

```text
refund_case
  triage_agent
  subworkflow: refund_agent
    tool: issue_refund
  wait_event: manager_approval
  task: notify_customer
```

The approval is a `wait_event` step. [The daemon holds the cursor](https://mcpd.sh/docs/workflows) while the run waits, and the wait may last a week. The span shows when the wait began, when the event arrived and what the event carried, so an engineer can see who released the refund and how long it sat.

The machine's opinion goes in as a score. Deterministic scorers such as `no_tool_loop` or `cost_budget` never call a model, and a judge model can also score a run.

The person's decision goes in as feedback, held in a review queue. You can add an aspect note, one sentence about the finished run along one axis (goal, sentiment, behaviour or outcome), such as "Second refund blocked by manager."

In AI agent tracing for audit compliance, averaging the two destroys the evidence. If a judge scores a run 0.9 and a reviewer rejects it, a mean of 0.45 matches neither opinion. The average also hides that a person overrode the machine, which is what a human-in-the-loop record has to show.

## How do you keep personal data out of stored prompts?

You keep personal data out of stored prompts by redacting every signal before it is written, setting retention in days, and filing an erasure request when a person asks. Verbatim prompts and completions are the evidence, and they also carry names, emails and order details.

[GDPR Article 5(1)(e)](https://eur-lex.europa.eu/eli/reg/2016/679/oj) says personal data must be "kept in a form which permits identification of data subjects for no longer than is necessary for the purposes for which the personal data are processed".

Article 17 gives the data subject "the right to obtain from the controller the erasure of personal data concerning him or her without undue delay".

The AI Act defers to that law. [Its Article 19](https://eur-lex.europa.eu/eli/reg/2024/1689/oj) sets a six-month minimum for logs "unless provided otherwise in the applicable Union or national law, in particular in Union law on the protection of personal data".

1. Pick a redaction mode for each field. [mcpd's privacy docs](https://mcpd.sh/docs/privacy) explain the order: "Redaction runs before the write, because a secret deleted afterwards was still written down." Apply the rule to every signal, since logs and feedback text echo the same data as spans. Each mode has a cost:
 - Drop removes the value. You can't tell that two runs involved the same person.
 - Mask swaps in a placeholder. You see that a value existed, not what it was.
 - Partial keeps a fragment, such as the last characters. You keep a clue and leak a little.
 - Keyed hash swaps in a stable token. You can follow one person's runs without reading the value.
2. Set retention in days. Choose the shortest period your purpose supports, and no shorter than a rule that applies to you requires. Runs older than the limit are deleted, evidence included.
3. File an erasure request about a person when someone invokes Article 17. The runs about that person stop being evidence, so record the decision somewhere else.

If a support agent's completion echoes a customer's email address, a mask rule replaces it before the write, and the stored span never holds the address. With keyed hash on the same field, one token opens every run for that customer. The exact setting names are on the privacy page.

## Is AI agent tracing enough for audit compliance?

A trace is enough for audit compliance only when the record is complete, access-controlled, retained for a stated period and held where the operator can't quietly edit it. [Praesidia's guide](https://praesidia.ai/guides/ai-agent-audit-trail) says an audit trail has to "show whether the record changed after it was written". Tracing produces the record; where you keep it supplies the rest.

mcpd records the trace without sitting in the agent's path. The [mcpd README](https://github.com/loruorg/mcpd) says: "Nothing travels through mcpd to reach a model, so mcpd being slow or down cannot slow your agent or break it." A recording failure leaves a gap in the evidence and leaves the agent's behaviour alone.

Gaps are why sampling is an audit decision. It is the first setting to check in AI agent tracing for audit compliance. [mcpd's sampling docs](https://mcpd.sh/docs/sampling) list five modes: always, never, ratio, deterministic and tail. A ratio of 0.1 keeps about one run in 10 and drops the other nine, and the dropped runs can include the looping refund your auditor asks about. Set `always` for every audited agent.

To get a copy the operator can't edit quietly, forward one. They list presets such as Datadog and Elastic, plus a relay mode for a collector beside your agents.

Treat mcpd's own store as the working copy and the OTLP destination as the record. The guide to an [LLM audit log](https://mcpd.sh/blog/llm-audit-log) covers the recording side.

The destination is where enforcement lives. [Amazon's S3 documentation](https://docs.aws.amazon.com/AmazonS3/latest/userguide/object-lock.html) says Object Lock lets you store objects using a "write-once-read-many (WORM) model". Object Lock offers two retention modes.

In governance mode, per [AWS's Object Lock overview](https://docs.aws.amazon.com/AmazonS3/latest/userguide/object-lock-overview.html), users can't overwrite or delete an object version "unless they have special permissions". In compliance mode, a protected version "can't be overwritten or deleted by any user, including the root user in your AWS account". Your retention period is a setting on that store, and your auditor can read it there.

## How do you show who saw which trace?

You show who saw which trace from the access layer: API key scopes, organisation roles, single sign-on, SCIM and the account audit log. Each gives an auditor something to check.

1. API key scopes. [mcpd's security docs](https://mcpd.sh/docs/security) list six: `ingest`, `read`, `write`, `execute`, `worker` and `admin`. A key that only holds `ingest` can't read a prompt back, so the auditor lists which keys hold `read`.
2. Organisation roles. `viewer`, `member`, `admin` and `owner` set what a person can do, per [mcpd's accounts docs](https://mcpd.sh/docs/accounts). The auditor checks who holds the top two.
3. Single sign-on. People sign in through any OpenID Connect provider, so access follows the identities you already govern.
4. SCIM. Your identity provider removes leavers through SCIM. The auditor compares the HR leaver list with the member list.
5. The account audit log. It records account activity, on the hosted version (`--signup`) or on your own cluster (`--accounts`), so the auditor can read the history of access changes.

With no keys set, ingest and reads are open. That is for a laptop only.

Access control records who read a trace, and it doesn't stop the operator from editing the store. Forward a copy as OTLP to the write-once store your auditor trusts. For the sign-in side, see the guide to [SSO for LLM observability](https://mcpd.sh/blog/sso-llm-observability).

## Frequently asked questions

### Do I need an SDK to produce these traces?

You don't need an SDK, because any OpenTelemetry exporter works. Set OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh and OTEL_EXPORTER_OTLP_PROTOCOL=http/json with a project key, and mcpd [reads the gen_ai.* attributes](https://mcpd.sh/docs/opentelemetry) your instrumentation already emits. Nothing needs installing from a package registry.

### Can mcpd slow down or break my agent?

mcpd can't slow down or break your agent, because it is not a gateway or a proxy. According to the [mcpd README](https://github.com/loruorg/mcpd), nothing travels through it to reach a model, so mcpd being slow or down cannot slow your agent or break it. Recording a span never blocks and never throws.

### Can I keep my existing observability vendor as well?

You can keep your vendor, because mcpd forwards what it stores as OTLP to any endpoint you name. [Forwarding presets](https://mcpd.sh/docs/forwarding) cover Datadog, Elastic and Grafana, among others, so the same trace can also land in the tool your team already uses.

### Where is the data stored?

By default it lives in one SQLite file, and a team can use [Postgres or ClickHouse](https://mcpd.sh/docs/configuration) instead.

## Trace one audited agent and forward a copy to your store

AI agent tracing for audit compliance starts with one agent and one project key. Point the agent's OpenTelemetry exporter at mcpd:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

Send the project key with the exporter, then run the agent on one real task. Open the run and read the exact prompt, the arguments of each tool call and the cost of each step. Those are the first things an auditor asks about.

Set the controls before more traffic arrives. Choose a redaction mode, a retention period in days, and a forwarding destination: an OTLP endpoint in the write-once store your auditor trusts. Keep sampling on `always` for this agent.

To run it on your own machine, [build mcpd from source](https://mcpd.sh/blog/mcpd-github) at github.com/loruorg/mcpd. Hosted and self-hosted are the same product.

[Start free at mcpd.sh/app](https://mcpd.sh/app) and trace your first audited agent.

## Sources

[Regulation (EU) 2024/1689 (Artificial Intelligence Act)…](https://eur-lex.europa.eu/eli/reg/2024/1689/oj) · [mcpd docs: OpenTelemetry](https://mcpd.sh/docs/opentelemetry) · [mcpd · The unopinionated agent observatory.](https://mcpd.sh) · [Regulation (EU) 2016/679 (General Data Protection…](https://eur-lex.europa.eu/eli/reg/2016/679/oj) · [mcpd docs: privacy](https://mcpd.sh/docs/privacy) · [mcpd README](https://github.com/loruorg/mcpd) · [mcpd sampling docs](https://mcpd.sh/docs/sampling) · [mcpd forwarding docs](https://mcpd.sh/docs/forwarding). Every other source is linked where the article cites it.
