---
description: "Set up an AI agent cost budget alert: send OpenTelemetry spans to mcpd, add a cost monitor with a webhook, and get one alert per breach."
faq:
  - answer: "A rule that watches what an agent spends, by run, project or period, and notifies you when a threshold is crossed. It observes spend. A gateway hard cap blocks requests once a limit is reached."
    question: "What is an AI agent cost budget alert?"
  - answer: "Bigeye's guide to agent costs says provider dashboards show total usage but offer limited per-agent, per-workflow attribution. An mcpd monitor works from cost priced per step, so you can go from the alert to the run behind it."
    question: "How does a provider console differ from a monitor?"
  - answer: "No. mcpd isn't a gateway or proxy, and nothing travels through it to reach a model."
    question: "Can the alert path slow down or break my agent?"
  - answer: "Yes, on a daemon you run. Supply your own price book for any model the built-in one leaves unpriced."
    question: "Can I use my own model prices?"
image: /blog/ai-agent-cost-budget-alert/featured-6d4d74a93b9c.webp
image_alt: Illustration for How to set up an AI agent cost budget alert
publishDate: "2026-12-09"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/ai-agent-cost-budget-alert#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q18350420\",\"@type\":\"Organization\",\"description\":\"American technology company\",\"name\":\"Databricks\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Databricks\",\"https://www.wikidata.org/wiki/Q18350420\",\"https://www.google.com/search?kgmid=/m/0120wgnc\"]}],\"datePublished\":\"2026-12-09\",\"description\":\"Set up an AI agent cost budget alert: send OpenTelemetry spans to mcpd, add a cost monitor with a webhook, and get one alert per breach.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"A rule that watches what an agent spends, by run, project or period, and notifies you when a threshold is crossed. It observes spend. A gateway hard cap blocks requests once a limit is reached.\"},\"name\":\"What is an AI agent cost budget alert?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Bigeye's guide to agent costs says provider dashboards show total usage but offer limited per-agent, per-workflow attribution. An mcpd monitor works from cost priced per step, so you can go from the alert to the run behind it.\"},\"name\":\"How does a provider console differ from a monitor?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. mcpd isn't a gateway or proxy, and nothing travels through it to reach a model.\"},\"name\":\"Can the alert path slow down or break my agent?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes, on a daemon you run. Supply your own price book for any model the built-in one leaves unpriced.\"},\"name\":\"Can I use my own model prices?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q483639\",\"@type\":\"Thing\",\"description\":\"form of Internet-based computing, whereby shared resources, software and information are provided to computers and other devices\",\"name\":\"Cloud computing\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Cloud_computing\",\"https://www.wikidata.org/wiki/Q483639\",\"https://www.google.com/search?kgmid=/m/02y_9m3\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2553302\",\"@type\":\"Thing\",\"description\":\"mechanism for event-driven callbacks used in web development\",\"name\":\"Webhook\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Webhook\",\"https://www.wikidata.org/wiki/Q2553302\",\"https://www.google.com/search?kgmid=/m/0ll4cbr\"]}],\"name\":\"How to set up an AI agent cost budget alert\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/g2XKPWECeB-TKhkf_bZfk3qoAAlQW8O6.webp\"},\"url\":\"https://mcpd.sh/blog/ai-agent-cost-budget-alert\"},{\"@id\":\"https://mcpd.sh/blog/ai-agent-cost-budget-alert#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q18350420\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Alerting · mcpd\",\"url\":\"https://mcpd.sh/docs/alerting\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost accounting · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"Introducing AI spend controls with Unity Gateway - Databricks\",\"url\":\"https://www.databricks.com/blog/introducing-ai-spend-controls-unity-ai-gateway\"},{\"@type\":\"CreativeWork\",\"name\":\"AgentBudget - Real-time cost enforcement for AI agents\",\"url\":\"https://agentbudget.dev/\"},{\"@type\":\"CreativeWork\",\"name\":\"Tutorial: Create and manage Azure budgets - Microsoft Cost Management\",\"url\":\"https://learn.microsoft.com/en-us/azure/cost-management-billing/costs/tutorial-acm-create-budgets\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh/docs/searching\"},{\"@type\":\"CreativeWork\",\"name\":\"How to track AI agent costs and token usage - Bigeye\",\"url\":\"https://www.bigeye.com/blog/how-to-track-ai-agent-costs-and-token-usage\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"}],\"dateModified\":\"2026-12-09\",\"datePublished\":\"2026-12-09\",\"description\":\"Set up an AI agent cost budget alert: send OpenTelemetry spans to mcpd, add a cost monitor with a webhook, and get one alert per breach.\",\"headline\":\"How to set up an AI agent cost budget alert\",\"image\":\"https://api.birchseek.com/m/g2XKPWECeB-TKhkf_bZfk3qoAAlQW8O6.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/ai-agent-cost-budget-alert#webpage\"},\"keywords\":[\"ai agent cost budget alert\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/ai-agent-cost-budget-alert#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q483639\"},{\"@id\":\"https://www.wikidata.org/wiki/Q364\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2553302\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1166},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - ai agents
  - cost monitoring
  - budget alerts
  - webhooks
  - opentelemetry
  - llm observability
title: "How to set up an AI agent cost budget alert"
---

An AI agent cost budget alert watches spend and fires once when a threshold is crossed. In mcpd, [a monitor evaluates cost](https://mcpd.sh/docs/alerting) every 60 seconds and calls your webhook.

Without one, the first sign of trouble is the invoice. The agent hits a tool error, retries, and resends a growing context on each pass. An alert that fires during the loop arrives while the run is still there to read.

## Why does spend grow faster than the number of steps?

Every model call resends the whole conversation so far. Step n carries the history of steps 1 to n-1 plus its own new input, so the total curves upward.

![Illustration for Why does agent spend grow faster than the number of steps?](/blog/ai-agent-cost-budget-alert/image-1-084fc17344ec.webp)

A loop makes it worse. A refund agent calls a payments tool that keeps returning an error. The model reads the error, tries again and gets the same error. Every pass resends the original prompt, every earlier failure and every earlier attempt, so step 30 costs more than step 3 for the same job.

[mcpd prices each step once](https://mcpd.sh/docs/cost), at ingest, from a price book of per-million-token rates that handles cached tokens, long-prompt tiers and service tiers. A model missing from the book has no cost, and you can supply your own book to cover it. Check for this before you rely on a cost alert, because the unpriced spend is not in the total it watches.

## How should the alert behave once it fires?

- It evaluates on a fixed interval, which bounds how long a loop can spend before you hear about it.
- It fires once. A breach that lasts an hour produces one webhook call instead of 60 identical ones.
- It resolves only on a real reading back under the threshold. If ingest stops, there is no data, and that isn't recovery.

mcpd monitors work this way. They can watch `error_rate`, `latency_p95`, `cost`, `score_mean` and `trace_count`, plus two measures of durable runs, step-count divergence and run repetition.

They observe from outside the request path, so they can't refuse a request. A gateway can: [Databricks describes Unity Gateway](https://www.databricks.com/blog/introducing-ai-spend-controls-unity-ai-gateway) spend controls as "proactive budget alerts across users, workspaces, use cases, and entire accounts", and [AgentBudget advertises](https://agentbudget.dev/) a "hard dollar limit" on an agent session. If a request must never exceed a ceiling, use a gateway or a cap inside the agent. Use a monitor to find out quickly that spend crossed a line.

## Which alert catches a looping run, and which catches drift?

| | Per run | Per project | Per month |
| --- | --- | --- | --- |
| Catches | One looping or wasteful run | Model swap, one project drifting | Total overspend |
| Watched by | Deterministic scorers | Cost monitor | Billing budget |
| Fires | Once the run is scored | On the monitor's interval | By billing period |
| Misses | Slow growth across many runs | One loop inside a large total | Everything until money is spent |

Per run, `cost_budget` sets a ceiling, `no_tool_loop` flags repeated tool calls and `tool_efficiency` flags runs over a tool-call budget. They judge one run at a time, so they can't see a thousand runs that each cost slightly more than last week.

A cost monitor reads the total spend of a project in a window, so it sees that drift. When it fires, the [cost breakdown](https://mcpd.sh/docs/cost) by model shows whether a model swap caused it. One loop inside a large project can stay under its line.

A cloud billing budget alerts by billing period. A loop that ran on the 3rd is already on the bill when that alert arrives, so keep it as a backstop for finance.

## How do you set it up?

1. Run mcpd and point the exporter at it. Monitors live in the daemon's config file, so use a daemon you run: `docker run` with `ghcr.io/loruorg/mcpd`, or the binary from `curl -fsSL https://mcpd.sh/install.sh | sh`. Set the endpoint to its address, `http://localhost:4317` on your own machine. To see the cost of a run first without running anything, use the [hosted version](https://mcpd.sh/app) with these values and a project key, as the [OpenTelemetry docs](https://mcpd.sh/docs/opentelemetry) describe:

   ```shell
   OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
   OTEL_EXPORTER_OTLP_PROTOCOL=http/json
   ```

 If your agent isn't instrumented yet, the [integrating guide](https://mcpd.sh/docs/integrating) compares the routes.

2. Open a run and check that each model step shows token counts and a cost. If a step has tokens but no cost, check its model name against the price book.

3. Add a monitor to the [config file](https://mcpd.sh/docs/alerting). Give it an id, the project, `"watch": "cost"`, `"compare": "above"`, a threshold, a window in seconds and a `webhook` URL, then start the daemon with `mcpd serve --config-file ./mcpd.json`. A monitor needs a minimum number of runs in its window before it judges, 20 by default (`min_samples`).

4. Test it with a low threshold and a low `min_samples`. One call should reach your receiver within about a minute, and no second call while the spend stays over the line. The receiver decides where it goes next: a chat channel, a pager or a ticket.

## How do you trace a spike back to the step that caused it?

1. Take the monitor's window and list the runs inside it, sorted by cost. The most expensive run is your suspect.
2. Open its waterfall. Every step sits on one clock, so you see where the tool calls start repeating the same lookup.
3. Read the tokens per step. Each repeat carries a larger input count than the one before.
4. Open the first repeated step. Its prompt and completion show what the model received and what it answered.

If you only remember what the agent said, [full-text search](https://mcpd.sh/docs/searching) finds the run by that phrase. The [runs guide](https://mcpd.sh/docs/runs) covers tracing a step failure in more depth.

## Frequently asked questions

### What is an AI agent cost budget alert?

A rule that watches what an agent spends, by run, project or period, and notifies you when a threshold is crossed. It observes spend. A gateway hard cap blocks requests once a limit is reached.

### How does a provider console differ from a monitor?

[Bigeye's guide to agent costs](https://www.bigeye.com/blog/how-to-track-ai-agent-costs-and-token-usage) says provider dashboards show total usage but offer limited per-agent, per-workflow attribution. An mcpd monitor works from cost priced per step, so you can go from the alert to the run behind it.

### Can the alert path slow down or break my agent?

No. [mcpd isn't a gateway or proxy](https://github.com/loruorg/mcpd), and nothing travels through it to reach a model.

### Can I use my own model prices?

Yes, on a daemon you run. Supply your own price book for any model the built-in one leaves unpriced.

## Sources

[Alerting · mcpd](https://mcpd.sh/docs/alerting) · [Cost accounting · mcpd](https://mcpd.sh/docs/cost) · [Introducing AI spend controls with Unity Gateway…](https://www.databricks.com/blog/introducing-ai-spend-controls-unity-ai-gateway) · [AgentBudget - Real-time cost enforcement for AI agents](https://agentbudget.dev/) · [Tutorial: Create and manage Azure budgets - Microsoft Cost…](https://learn.microsoft.com/en-us/azure/cost-management-billing/costs/tutorial-acm-create-budgets) · [mcpd · The unopinionated agent observatory.](https://mcpd.sh) · [mcpd · The unopinionated agent observatory.](https://mcpd.sh/docs/searching) · [How to track AI agent costs and token usage - Bigeye](https://www.bigeye.com/blog/how-to-track-ai-agent-costs-and-token-usage).
