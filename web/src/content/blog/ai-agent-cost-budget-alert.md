---
description: How do you set up an AI agent cost budget alert? Send OpenTelemetry spans to mcpd, add a cost monitor and a webhook. Get one alert per breach. Start free.
faq:
  - answer: An AI agent cost budget alert is a rule that watches what an agent spends, by run, model, project or period, and notifies you when a threshold is crossed. It observes spend and points to the run that caused it. A gateway hard cap blocks requests once a limit is reached.
    question: What is an AI agent cost budget alert?
  - answer: A provider console shows total usage but offers limited per-agent and per-workflow attribution, while an mcpd monitor works from cost priced per step. Because each step carries a price, a fired alert from the monitor leads to the run behind it.
    question: How does a provider console differ from a monitor?
  - answer: "The alert path can't slow or break your agent, because mcpd isn't a gateway or proxy. Nothing travels through it to reach a model, so your agent's requests to a model never pass through mcpd. The alert observes spend and points to the run that caused it."
    question: Can the alert path slow down or break my agent?
  - answer: You can supply your own price book for any model the built-in one leaves unpriced. An unknown model has no cost, which is different from a cost of zero. A price book you supply covers the models the built-in one leaves out.
    question: Can I use my own model prices?
image: /blog/ai-agent-cost-budget-alert/featured-6d4d74a93b9c.webp
image_alt: Illustration for How to set up an AI agent cost budget alert
publishDate: "2026-12-09"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/ai-agent-cost-budget-alert#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q18350420\",\"@type\":\"Organization\",\"description\":\"American technology company\",\"name\":\"Databricks\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Databricks\",\"https://www.wikidata.org/wiki/Q18350420\",\"https://www.google.com/search?kgmid=/m/0120wgnc\"]}],\"datePublished\":\"2026-12-09\",\"description\":\"How do you set up an AI agent cost budget alert? Send OpenTelemetry spans to mcpd, add a cost monitor and a webhook. Get one alert per breach. Start free.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"An AI agent cost budget alert is a rule that watches what an agent spends, by run, model, project or period, and notifies you when a threshold is crossed. It observes spend and points to the run that caused it. A gateway hard cap blocks requests once a limit is reached.\"},\"name\":\"What is an AI agent cost budget alert?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"A provider console shows total usage but offers limited per-agent and per-workflow attribution, while an mcpd monitor works from cost priced per step. Because each step carries a price, a fired alert from the monitor leads to the run behind it.\"},\"name\":\"How does a provider console differ from a monitor?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The alert path can't slow or break your agent, because mcpd isn't a gateway or proxy. Nothing travels through it to reach a model, so your agent's requests to a model never pass through mcpd. The alert observes spend and points to the run that caused it.\"},\"name\":\"Can the alert path slow down or break my agent?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can supply your own price book for any model the built-in one leaves unpriced. An unknown model has no cost, which is different from a cost of zero. A price book you supply covers the models the built-in one leaves out.\"},\"name\":\"Can I use my own model prices?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q483639\",\"@type\":\"Thing\",\"description\":\"form of Internet-based computing, whereby shared resources, software and information are provided to computers and other devices\",\"name\":\"Cloud computing\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cloud_computing\",\"https://www.wikidata.org/wiki/Q483639\",\"https://www.google.com/search?kgmid=/m/02y_9m3\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2553302\",\"@type\":\"Thing\",\"description\":\"mechanism for event-driven callbacks used in web development\",\"name\":\"Webhook\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Webhook\",\"https://www.wikidata.org/wiki/Q2553302\",\"https://www.google.com/search?kgmid=/m/0ll4cbr\"]}],\"name\":\"How to set up an AI agent cost budget alert\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/g2XKPWECeB-TKhkf_bZfk3qoAAlQW8O6.webp\"},\"url\":\"https://mcpd.sh/blog/ai-agent-cost-budget-alert\"},{\"@id\":\"https://mcpd.sh/blog/ai-agent-cost-budget-alert#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q18350420\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Alerting · mcpd\",\"url\":\"https://mcpd.sh/docs/alerting\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost accounting · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"Introducing AI spend controls with Unity Gateway - Databricks\",\"url\":\"https://www.databricks.com/blog/introducing-ai-spend-controls-unity-ai-gateway\"},{\"@type\":\"CreativeWork\",\"name\":\"AgentBudget - Real-time cost enforcement for AI agents\",\"url\":\"https://agentbudget.dev/\"},{\"@type\":\"CreativeWork\",\"name\":\"Tutorial: Create and manage Azure budgets - Microsoft Cost Management\",\"url\":\"https://learn.microsoft.com/en-us/azure/cost-management-billing/costs/tutorial-acm-create-budgets\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh/docs/searching\"},{\"@type\":\"CreativeWork\",\"name\":\"How to track AI agent costs and token usage - Bigeye\",\"url\":\"https://www.bigeye.com/blog/how-to-track-ai-agent-costs-and-token-usage\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"}],\"dateModified\":\"2026-12-09\",\"datePublished\":\"2026-12-09\",\"description\":\"How do you set up an AI agent cost budget alert? Send OpenTelemetry spans to mcpd, add a cost monitor and a webhook. Get one alert per breach. Start free.\",\"headline\":\"How to set up an AI agent cost budget alert\",\"image\":\"https://api.birchseek.com/m/g2XKPWECeB-TKhkf_bZfk3qoAAlQW8O6.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/ai-agent-cost-budget-alert#webpage\"},\"keywords\":[\"ai agent cost budget alert\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/ai-agent-cost-budget-alert#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q483639\"},{\"@id\":\"https://www.wikidata.org/wiki/Q364\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2553302\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1762},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - ai agents
  - cost monitoring
  - budget alerts
  - webhooks
  - opentelemetry
  - llm observability
title: How to set up an AI agent cost budget alert
---

An AI agent cost budget alert watches spend per run, model, project and period, and fires once when a threshold is crossed. [mcpd monitors evaluate cost](https://mcpd.sh/docs/alerting) every 60 seconds and call your webhook.

The agent passed every test on your laptop. In production it hits a tool error, retries and resends a growing context on each pass, and the first sign is the invoice. A cost alert that fires per run arrives while the run is still there to read.

After reading, you can choose thresholds by scope, set up a latched monitor that calls a webhook, and follow an alert to the exact prompt and completion that caused it.

> **Key Takeaways**
> - Silence is not recovery: a monitor resolves only on a real reading.
> - An unknown model has no cost, not a cost of zero, so a silent zero can't make a monitor under-report.

## Why does agent spend grow faster than the number of steps?

Agent spend grows faster than the step count because every model call resends the whole conversation so far: step n carries the history of steps 1 to n-1 plus its own new input.

![Illustration for Why does agent spend grow faster than the number of steps?](/blog/ai-agent-cost-budget-alert/image-1-084fc17344ec.webp)

Add those inputs up and the total curves upward instead of rising in a straight line. A loop steepens the curve, because each retry appends a tool error and a new attempt to the history. The next retry costs more than the last.

A refund agent calling a payments tool that keeps returning an error shows the effect. The model reads the error, tries again and gets the same error.

Every pass resends the original prompt, every earlier failure and every earlier attempt, so step 30 costs more than step 3 for the same job. A month-end total shows none of this.

A cost budget alert that watches one run, or how fast its cost is climbing, fires while the loop's still running.

mcpd prices each step once, at ingest, from a price book of per-million-token rates. Cached tokens, long-prompt tiers and service tiers are handled, as the [mcpd cost accounting docs](https://mcpd.sh/docs/cost) describe.

A model missing from the price book stays visibly unpriced instead of counting as free. You can supply your own price book to cover it.

## How should an AI agent cost budget alert behave once it fires?

A trustworthy AI agent cost alert evaluates cost on a fixed interval, fires once when the threshold is crossed, stays latched while the breach continues, and resolves only when a real reading falls back under the threshold. In mcpd, [monitors evaluate every 60 seconds](https://mcpd.sh/docs/alerting), and a missing reading never counts as recovery.

Each of those rules prevents a specific failure:

- A fixed interval bounds how long a looping run can spend before you hear about it.
- Firing once means a breach that lasts an hour produces one webhook call instead of 60 identical ones that bury the real signal.
- The latch holds the monitor in the fired state while the breach continues, so a brief dip doesn't reset it and page you again.
- Resolving on a real reading covers stalled ingest: if ingest stops, there's no data, and no data isn't a reading under the threshold.

mcpd monitors cover `error_rate`, `latency_p95`, `cost`, `score_mean`, `trace_count` and step-count divergence, and they call your webhook when they fire (per the mcpd alerting docs).

### What this design trades away

mcpd observes and alerts from outside the request path, so it can't refuse a request.

A gateway sits in the request path, so it can stop a call at a limit. [Databricks describes Unity Gateway](https://www.databricks.com/blog/introducing-ai-spend-controls-unity-ai-gateway) spend controls as "proactive budget alerts across users, workspaces, use cases, and entire accounts". [AgentBudget advertises](https://agentbudget.dev/) a "hard dollar limit" on an agent session.

Use a gateway or in-process cap when a request must never exceed a ceiling. Use a monitor when you need to know, quickly and with the run attached, that spend crossed a line.

## Which AI agent cost budget alert catches a looping run, and which catches drift?

A per-run ceiling catches a single looping run, a cost monitor on model and project totals catches slow drift, and a monthly budget is the slowest net.

| | Per run | Per model and project | Per month |
| --- | --- | --- | --- |
| Catches | One looping or wasteful run | Model swap, one project drifting | Total overspend |
| Watched by | Deterministic scorers | Cost monitor | Billing budget |
| Fires | Once the run is scored | On the monitor's interval | By billing period |
| Misses | Slow growth across many runs | One loop inside a large total | Everything until money is spent |

Per run, the `cost_budget`, `no_tool_loop` and `tool_efficiency` scorers set a ceiling, flag repeated tool calls and flag wasteful step patterns.

The scorers judge one run at a time, so they can't see a thousand runs that each cost slightly more than last week.

Per model and per project, mcpd shows [cost per run, per model and per project](https://mcpd.sh/docs/cost). A cost monitor on those totals catches a model swap or one project drifting. Because it reads totals, one loop inside a large project can stay under the line.

Per month, a cloud billing budget alerts at thresholds by billing period.

Those notifications can feed action groups, but a loop that ran on the 3rd is already on the bill when the alert arrives.

Match the threshold to the failure:

- For a runaway agent, use the per-run scorers.
- For a changed model or a project creeping up, use a cost monitor on model and project totals.
- For the finance backstop, use the monthly budget.

## How do you set up an AI agent cost budget alert with a webhook?

An AI agent cost budget alert in mcpd needs three things: OpenTelemetry spans sent to mcpd, a cost monitor, and a webhook pointed at a receiver you control. You don't need to install a package.

1. Point the exporter at mcpd. Create a project in the hosted version at [mcpd.sh/app](https://mcpd.sh/app), copy its key, and set these two variables as the [OpenTelemetry ingestion docs](https://mcpd.sh/docs/opentelemetry) describe:

   ```shell
   OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
   OTEL_EXPORTER_OTLP_PROTOCOL=http/json
   ```

 Run your agent once and a new run appears in the interface. To self-host, build from source at github.com/loruorg/mcpd and use your own daemon's address as the endpoint. If your agent isn't instrumented yet, the [integrating guide](https://mcpd.sh/docs/integrating) compares the routes.

2. Confirm the token attributes arrived. Check that your model-call spans carry token counts.

 Open the run: each step shows its token counts, and the run shows a cost. If a step has tokens but no cost, check its model name against the price book in the [cost docs](https://mcpd.sh/docs/cost).

3. Create a cost monitor. Choose the `cost` metric, a threshold and a scope such as the project, then save.

4. Add the webhook. When the monitor fires, mcpd calls your URL. The monitor fires once and stays latched, so your receiver isn't flooded while spend stays over the threshold.

 Your receiver decides where the alert goes next: a chat channel, a pager or a ticket. Check the exact payload in the alerting docs before you parse it.

 To test, set the threshold just under the cost of the run from step 1. One call reaches your receiver within about a minute, and no second call follows while the monitor stays latched.

[Start free](https://mcpd.sh/app) and send your first run to see its cost.

## How do you trace a spike back to the exact step that caused it?

A cost spike traces back to its step through three hops: the fired monitor, the run inside its window, and the waterfall step where the loop began. For a refund agent that looks up an order, gets an error back and repeats the same lookup until the monitor fires, the path runs like this:

1. Start at the monitor. Take its evaluation window and list the runs inside it, sorted by cost per run. The most expensive run is your suspect.
2. Open the waterfall. Every step sits on one clock, so you see where the tool-call steps start repeating the same lookup.
3. Read the tokens per step. Each repeat carries a larger input count than the one before, because the whole conversation is resent.
4. Open the first repeated step. Its prompt and completion show what the model received and what it answered.

In the [mcpd interface](https://mcpd.sh), each step shows the exact prompt and answer, the tokens it used and what it cost. If you only remember what the agent said, [full-text search over the payload](https://mcpd.sh/docs/searching) finds the run by that phrase.

Score the same run with `no_tool_loop` and it should fail, so the evidence and the fix target sit in one place. The [runs guide](https://mcpd.sh/docs/runs) covers tracing a step failure in more depth.

## Frequently asked questions

### What is an AI agent cost budget alert?

An AI agent cost budget alert is a rule that watches what an agent spends, by run, model, project or period, and notifies you when a threshold is crossed. It observes spend and points to the run that caused it. A gateway hard cap blocks requests once a limit is reached.

### How does a provider console differ from a monitor?

[Bigeye's guide to agent costs](https://www.bigeye.com/blog/how-to-track-ai-agent-costs-and-token-usage) says provider dashboards show total usage but offer limited per-agent, per-workflow attribution. An mcpd monitor works from cost priced per step, so a fired alert leads to the run behind it.

### Can the alert path slow down or break my agent?

The alert path can't slow or break your agent, because [mcpd isn't a gateway or proxy](https://github.com/loruorg/mcpd). Nothing travels through it to reach a model.

### Can I use my own model prices?

You can supply your own price book for any model the built-in one leaves unpriced. An unknown model has no cost, not a cost of zero.

## Point your exporter at mcpd and set your first cost monitor

- Export the two variables from step 1 of the setup and send one run from your agent.
- Open it and check that cost shows on the run. If it's blank, the model has no price yet, so supply your own price book.
- Create a cost monitor and point its webhook at your receiver.
- Add the `cost_budget` scorer as a per-run ceiling.

The monitor catches slow drift and the scorer catches a looping run.

## Sources

[Alerting · mcpd](https://mcpd.sh/docs/alerting) · [Cost accounting · mcpd](https://mcpd.sh/docs/cost) · [Introducing AI spend controls with Unity Gateway…](https://www.databricks.com/blog/introducing-ai-spend-controls-unity-ai-gateway) · [AgentBudget - Real-time cost enforcement for AI agents](https://agentbudget.dev/) · [Tutorial: Create and manage Azure budgets - Microsoft Cost…](https://learn.microsoft.com/en-us/azure/cost-management-billing/costs/tutorial-acm-create-budgets) · [mcpd · The unopinionated agent observatory.](https://mcpd.sh) · [mcpd · The unopinionated agent observatory.](https://mcpd.sh/docs/searching) · [How to track AI agent costs and token usage - Bigeye](https://www.bigeye.com/blog/how-to-track-ai-agent-costs-and-token-usage). Every other source is linked where the article cites it.
