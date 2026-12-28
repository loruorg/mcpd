---
description: "An LLM trace is personal data under GDPR when it holds text about a person. How to redact before storage, set retention, limit access and handle erasure."
faq:
  - answer: "Yes, when a trace contains information about an identifiable person, as for any other stored data. The trace store then needs redaction, retention, access control, an audit log and a way to find and delete one person's runs."
    question: "Does GDPR apply to LLM traces and logs?"
  - answer: "Usually not. A keyed hash can be re-linked by whoever holds the key, and surrounding text such as order details or names can still point to one person."
    question: "Is masking a prompt enough to make a trace anonymous?"
  - answer: "You need a lawful transfer mechanism, and a processor contract first, because the vendor is your processor. Confirm the mechanism against the vendor's published terms. Self-hosting the trace store avoids the question."
    question: "Can I send traces to a US observability vendor?"
  - answer: "Log the spans that let you debug and show how the agent behaved. Redact personal fields, keep retention short, and keep full payloads only where someone reviews them."
    question: "Do I need to log prompts at all?"
image: /blog/llm-trace-gdpr/featured-a433f4d5bc77.webp
image_alt: "Illustration for LLM trace GDPR: Redact, expire and delete data"
publishDate: "2026-11-13"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/llm-trace-gdpr#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q115305900\",\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q1172506\",\"@type\":\"Thing\",\"description\":\"European Union regulation on the processing of personal data\",\"name\":\"General Data Protection Regulation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/General_Data_Protection_Regulation\",\"https://www.wikidata.org/wiki/Q1172506\",\"https://www.google.com/search?kgmid=/m/0pk_7xs\"]}],\"datePublished\":\"2026-11-13\",\"description\":\"An LLM trace is personal data under GDPR when it holds text about a person. How to redact before storage, set retention, limit access and handle erasure.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes, when a trace contains information about an identifiable person, as for any other stored data. The trace store then needs redaction, retention, access control, an audit log and a way to find and delete one person's runs.\"},\"name\":\"Does GDPR apply to LLM traces and logs?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Usually not. A keyed hash can be re-linked by whoever holds the key, and surrounding text such as order details or names can still point to one person.\"},\"name\":\"Is masking a prompt enough to make a trace anonymous?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You need a lawful transfer mechanism, and a processor contract first, because the vendor is your processor. Confirm the mechanism against the vendor's published terms. Self-hosting the trace store avoids the question.\"},\"name\":\"Can I send traces to a US observability vendor?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Log the spans that let you debug and show how the agent behaved. Redact personal fields, keep retention short, and keep full payloads only where someone reviews them.\"},\"name\":\"Do I need to log prompts at all?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q626741\",\"@type\":\"Thing\",\"description\":\"organizational efforts to comply with relevant laws, policies, and regulations\",\"name\":\"Regulatory compliance\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Regulatory_compliance\",\"https://www.wikidata.org/wiki/Q626741\",\"https://www.google.com/search?kgmid=/m/053ldb\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q63981718\",\"@type\":\"Thing\",\"description\":\"legal term from the GDPR: any information relating to an identified or identifiable natural person\",\"name\":\"personal data\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q63981718\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q456632\",\"@type\":\"Thing\",\"description\":\"appropriate collection, use and dissemination of personal data in products and services, as well as their protection and related legal and political issues\",\"name\":\"Information privacy\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Information_privacy\",\"https://www.wikidata.org/wiki/Q456632\",\"https://www.google.com/search?kgmid=/g/122ntwzb\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q136461020\",\"@type\":\"Thing\",\"name\":\"Schrems II\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Schrems_II\",\"https://www.wikidata.org/wiki/Q136461020\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q26877724\",\"@type\":\"Thing\",\"description\":\"body of the European Union ensure that data privacy laws are consistently applied in the EU countries\",\"name\":\"European Data Protection Board\",\"sameAs\":[\"https://en.wikipedia.org/wiki/European_Data_Protection_Board\",\"https://www.wikidata.org/wiki/Q26877724\",\"https://www.google.com/search?kgmid=/g/11cp8qfz18\"]}],\"name\":\"LLM trace GDPR: Redact, expire and delete data\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/GJkA5Z5DeZpiuPkVUD3NlPUg7tA5_Xsj.webp\"},\"url\":\"https://mcpd.sh/blog/llm-trace-gdpr\"},{\"@id\":\"https://mcpd.sh/blog/llm-trace-gdpr#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q115305900\"},{\"@id\":\"https://www.wikidata.org/wiki/Q1172506\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"Opinion 28/2024 on certain data protection aspects related to the processing of personal data in the context of AI models, EDPB\",\"url\":\"https://www.edpb.europa.eu/our-work-tools/our-documents/opinion-board-art-64/opinion-282024-certain-data-protection-aspects_en\"},{\"@type\":\"CreativeWork\",\"name\":\"Do LLMs 'store' personal data? This is asking the wrong question, IAPP\",\"url\":\"https://iapp.org/news/a/do-llms-store-personal-data-this-is-asking-the-wrong-question\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh\"},{\"@type\":\"CreativeWork\",\"name\":\"Security · mcpd\",\"url\":\"https://mcpd.sh/docs/security\"},{\"@type\":\"CreativeWork\",\"name\":\"Recommendations 01/2020 on measures that supplement transfer tools to ensure compliance with the EU level of protection of personal data\",\"url\":\"https://www.edpb.europa.eu/our-work-tools/our-documents/recommendations/recommendations-012020-measures-supplement-transfer_en\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd repository\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"Regulation (EU) 2016/679 (GDPR)\",\"url\":\"https://www.promptquorum.com/local-llms/data-residency-sovereign-ai-eu-gdpr-enterprise\"}],\"dateModified\":\"2026-11-13\",\"datePublished\":\"2026-11-13\",\"description\":\"An LLM trace is personal data under GDPR when it holds text about a person. How to redact before storage, set retention, limit access and handle erasure.\",\"headline\":\"LLM trace GDPR: Redact, expire and delete data\",\"image\":\"https://api.birchseek.com/m/GJkA5Z5DeZpiuPkVUD3NlPUg7tA5_Xsj.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/llm-trace-gdpr#webpage\"},\"keywords\":[\"llm trace gdpr\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/llm-trace-gdpr#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q626741\"},{\"@id\":\"https://www.wikidata.org/wiki/Q63981718\"},{\"@id\":\"https://www.wikidata.org/wiki/Q456632\"},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"},{\"@id\":\"https://www.wikidata.org/wiki/Q136461020\"},{\"@id\":\"https://www.wikidata.org/wiki/Q26877724\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1477},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology company, a subsidiary of Alphabet Inc.\",\"name\":\"Google\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Google\",\"https://www.wikidata.org/wiki/Q95\",\"https://www.google.com/search?kgmid=/m/045c7b\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"Chinese artificial intelligence company\",\"name\":\"DeepSeek\",\"sameAs\":[\"https://en.wikipedia.org/wiki/DeepSeek\",\"https://www.wikidata.org/wiki/Q131577453\",\"https://www.google.com/search?kgmid=/g/11wvrb0s91\"]},{\"@type\":\"Thing\",\"description\":\"French AI company\",\"name\":\"Mistral AI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Mistral_AI\",\"https://www.wikidata.org/wiki/Q119718658\",\"https://www.google.com/search?kgmid=/g/11kqf7g_rz\"]},{\"@type\":\"Thing\",\"description\":\"artificial intelligence tool for code autocompletion\",\"name\":\"GitHub Copilot\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub_Copilot\",\"https://www.wikidata.org/wiki/Q107435063\",\"https://www.google.com/search?kgmid=/g/11q83qbj3d\"]},{\"@type\":\"Thing\",\"description\":\"defined sequence of activities of an organizational entity, enabled by the systematic organization of resources into processes that transform materials, provide services, or process information\",\"name\":\"Workflow\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Workflow\",\"https://www.wikidata.org/wiki/Q627335\",\"https://www.google.com/search?kgmid=/m/0k5rb\"]},{\"@type\":\"Thing\",\"description\":\"maximum number of tokens that a large language model can process at one time\",\"name\":\"Context window\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Context_window\",\"https://www.wikidata.org/wiki/Q125619872\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"process in which information about the past or the present influences the same phenomenon in the present or future; it occurs when outputs of a system are routed back as inputs as part of a chain of cause-and-effect that forms a circuit or loop\",\"name\":\"Feedback\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Feedback\",\"https://www.wikidata.org/wiki/Q183635\",\"https://www.google.com/search?kgmid=/m/03232\"]},{\"@type\":\"Thing\",\"description\":\"chatbot developed by SpaceXAI\",\"name\":\"Grok\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Grok_(chatbot)\",\"https://www.wikidata.org/wiki/Q123361035\",\"https://www.google.com/search?kgmid=/g/11l6lp1dv3\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - gdpr
  - llm observability
  - data retention
  - pii redaction
  - erasure requests
  - opentelemetry
title: "LLM trace GDPR: Redact, expire and delete data"
---

An LLM trace is personal data under GDPR whenever a prompt, completion, tool argument or retrieved document is about a person. So the tracing layer has to redact before the write, expire data on a schedule, limit and log who reads payloads, and find and delete one person's runs.

Most GDPR writing about LLMs stops at the model, yet the trace store keeps a second copy of every prompt and answer. A refund agent misreads order numbers, someone turns tracing on, and weeks later the store holds customers' emails and order histories with no expiry.

## Which GDPR duties apply to a trace?

![Illustration for Is an LLM trace personal data under GDPR?](/blog/llm-trace-gdpr/image-1-df713b8bddda.webp)

- Article 15, access: you must be able to find and return one person's runs.
- Article 17, erasure: you must be able to delete those runs, wherever the text sits.
- Article 28, processors: a hosted trace vendor processes on your behalf and needs a contract.
- Articles 44-49, transfers: forwarding traces to another region or vendor is a transfer.

Masking doesn't take you out of scope. A keyed hash is pseudonymisation: whoever holds the key can re-link the value.

There is a separate debate about whether model weights contain personal data. [The EDPB's Opinion 28/2024](https://www.edpb.europa.eu/our-work-tools/our-documents/opinion-board-art-64/opinion-282024-certain-data-protection-aspects_en) (December 2024) covers it, and the [IAPP has published analysis](https://iapp.org/news/a/do-llms-store-personal-data-this-is-asking-the-wrong-question) disputing the Hamburg DPA's discussion paper. For traces it doesn't matter, because a trace holds the prompt and completion text itself.

## Where does personal data land inside a trace?

A support agent that looks up orders produces spans like these:

```text
invoke_agent support_agent       root: session or user id, if you attach one
├─ chat                          gen_ai.input.messages   <- email
│                                gen_ai.output.messages  <- reply naming the customer
├─ execute_tool lookup_orders    gen_ai.tool.call.arguments <- email
│                                gen_ai.tool.call.result    <- order history
└─ retrieval                     document text <- note naming the customer
```

```yaml
# illustrative, not a real capture
- name: chat
  attributes:
    gen_ai.input.messages: '[{"role":"user","parts":[{"type":"text","content":"Where is my refund? ana@example.com"}]}]'
- name: execute_tool lookup_orders
  attributes:
    gen_ai.tool.call.result: '{"orders":[{"id":"A-1042","item":"Kettle"}]}'
```

[mcpd reads both naming schemes](https://mcpd.sh/docs/opentelemetry), so a redaction rule must cover `gen_ai.*` and `llm.*`. A log line linked to a span can repeat the same email, so include the run's logs in every rule and every deletion.

## How do you trace without storing everything?

No prompt logs at all leaves you unable to debug or account for the agent. Payloads kept forever work against Article 5(1)(c) and 5(1)(e).

1. Redact before the write. A clean-up job leaves a window in which the value already sits in the store. [mcpd redacts before storage](https://mcpd.sh/docs/privacy), on every signal of the trace, in four modes. Set them on the prompt and completion of the model span, and on the arguments and results of tool spans.

 - Drop, for values you never need, such as card numbers and credentials.
 - Partial, when a fragment helps a human, such as the last four characters of an order number.
 - Mask, when you only need to know a value was there.
 - Keyed hash, when you need to see that two runs involve the same customer without reading the email.

2. Set retention in days, with a number you can defend for your purpose. mcpd deletes the whole run when it expires. If you need timings, token counts and cost for longer, forward a copy without payloads to a store that keeps them.

3. Restrict who reads payloads. mcpd has [six API key scopes](https://mcpd.sh/docs/security) (ingest, read, write, execute, worker, admin) and four roles (viewer, member, admin, owner). Give agents ingest-only keys, so a leaked key can write spans but not read them.

4. Keep an audit log of who opened which payload. Self-hosted mcpd has one. On the hosted version it starts with the Scale plan.

A solo operator can start with steps 1 and 2. If you use mcpd's durable workflows, note that the run store keeps each step's input and output unredacted, because later steps read them. Retention and erasure still reach it.

## How do you answer an erasure or access request?

A customer's email is in a prompt and their order history is in a tool result. An Article 17 request arrives naming that email.

1. List every project and environment that receives payloads, and every OTLP forwarding destination. Staging is the one people miss, because it often holds real customer text too.
2. Search the payloads for the address and the order number. A user id label won't carry the email, but [mcpd's search](https://mcpd.sh) covers the text, and the `find_runs` MCP tool does the same under the same key scopes. Try variants such as plus-addressing. Anything redacted before the write won't match.
3. Open each match and confirm it concerns this person. For an Article 15 request, export those runs after removing other people's data.
4. Delete. mcpd's [erasure request](https://mcpd.sh/docs/privacy) takes the user id your instrumentation sends and removes that person's runs, with their logs, scores and feedback. It also empties dataset cases captured from them. Delete a run you found only by its text by its trace id. Then repeat the search from step 2 and expect zero runs.
5. Check downstream copies: forwarding destinations and backups. Send the request to each destination's owner.
6. Record the date, the identifier type, the runs found and deleted, and each copy you chased.

To make this work, set a user id on every run from the start. By default mcpd stores it as a keyed hash and applies the same hash to the id in the request. Use your own redaction key, because the built-in one is public, and keep the old one if you rotate it, since rows written under it can't be matched with the new one.

## Is your tracing vendor a processor, and where does the data go?

| | Hosted tracing | Self-hosted tracing | OTLP forwarding on top |
| --- | --- | --- | --- |
| Your processor | The hosting vendor | Your own infrastructure provider | Each destination you name |
| Article 28 contract | Yes, with sub-processor flow-down | Only with your cloud or storage provider | Yes, one per destination |
| Chapter V transfer | If vendor or its hosting is outside the EEA | Only if your own hosting is | If the destination is outside the EEA |
| Leaves your network by default | Yes, that is the service | No | Only once you configure it |
| Who controls data location | The vendor, by contract | You | You, by the endpoint you name |

If you rely on an adequacy decision for a US vendor, check that it still applies and covers that vendor. Where there is none, the [EDPB's Recommendations 01/2020](https://www.edpb.europa.eu/our-work-tools/our-documents/recommendations/recommendations-012020-measures-supplement-transfer_en) on supplementary measures, issued after the Schrems II ruling, apply.

mcpd runs either way: [hosted](https://mcpd.sh/app), or [on your own machines](https://github.com/loruorg/mcpd) with storage in one SQLite file, Postgres or ClickHouse. It isn't a gateway, so no prompt travels through it to reach a model.

## What is a safe default?

### Solo operator

1. Pick a redaction mode for the prompt and completion attributes.
2. Set a short retention period you can justify.
3. Run mcpd on your own machine and forward nowhere until you can name the destination. The [quickstart](https://mcpd.sh/docs/quickstart) covers it.
4. Search one customer's email and see what comes back.

### Platform team

1. Self-host on your own Kubernetes cluster with `--accounts`, backed by Postgres or ClickHouse.
2. Sign in through OpenID Connect, with roles for each organisation.
3. Issue scoped keys per project, and keep the audit log.
4. Set retention per project.
5. Add an Article 30 entry that names the trace store and every forwarding destination.

Before go-live, ask your data protection officer whether a DPIA is needed for the agent.

## Frequently asked questions

### Does GDPR apply to LLM traces and logs?

Yes, when a trace contains information about an identifiable person, as for any other stored data. The trace store then needs redaction, retention, access control, an audit log and a way to find and delete one person's runs.

### Is masking a prompt enough to make a trace anonymous?

Usually not. A keyed hash can be re-linked by whoever holds the key, and surrounding text such as order details or names can still point to one person.

### Can I send traces to a US observability vendor?

You need a lawful transfer mechanism, and a processor contract first, because the vendor is your processor. Confirm the mechanism against the vendor's published terms. Self-hosting the trace store avoids the question.

### Do I need to log prompts at all?

Log the spans that let you debug and show how the agent behaved. Redact personal fields, keep retention short, and keep full payloads only where someone reviews them.

## Sources

[Privacy · mcpd](https://mcpd.sh/docs/privacy) · [Regulation (EU) 2016/679 (GDPR)](https://www.promptquorum.com/local-llms/data-residency-sovereign-ai-eu-gdpr-enterprise) · [Opinion 28/2024 on certain data protection aspects related…](https://www.edpb.europa.eu/our-work-tools/our-documents/opinion-board-art-64/opinion-282024-certain-data-protection-aspects_en) · [Do LLMs 'store' personal data? This is asking the wrong…](https://iapp.org/news/a/do-llms-store-personal-data-this-is-asking-the-wrong-question) · [OpenTelemetry · mcpd](https://mcpd.sh/docs/opentelemetry) · [mcpd · The unopinionated agent observatory.](https://mcpd.sh) · [Security · mcpd](https://mcpd.sh/docs/security) · [Recommendations 01/2020 on measures that supplement…](https://www.edpb.europa.eu/our-work-tools/our-documents/recommendations/recommendations-012020-measures-supplement-transfer_en).
