---
description: "An agent feedback loop is two loops: one inside each run and one across runs. How to set up both with OpenTelemetry, from a complaint to a tested release."
faq:
  - answer: "The agent loop is the cycle inside one run: call the model, run a tool, observe the result, repeat until done or capped. The feedback loop spans many runs: collect evidence, change one thing, compare against a baseline, release."
    question: "What's the difference between an agent loop and an agent feedback loop?"
  - answer: "No. Point the standard OpenTelemetry exporter variables, such as OTEL_EXPORTER_OTLP_ENDPOINT, at an endpoint. Any framework, language or model provider that emits spans works."
    question: "Do I need an SDK or a specific framework to build an agent feedback loop?"
  - answer: "Only partly. Microsoft's agent framework docs warn that an evaluator can be probabilistic. Use deterministic scorers wherever a rule can decide, and check the judge against human feedback on a sample."
    question: "Can I trust an LLM judge to score my agent?"
  - answer: "It depends on the task. Read step counts from real runs, then set a cap on every loop."
    question: "How many iterations should an agent be allowed?"
  - answer: "Usually not. Most fixes change the prompt, a tool, retrieval or routing, and you compare the candidate with the baseline on a dataset before release."
    question: "Does improving an agent mean retraining the model?"
image: /blog/agent-feedback-loop/featured-019f938648f8.webp
image_alt: "Illustration for Agent feedback loop: From bad run to safe release"
publishDate: "2026-11-09"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/agent-feedback-loop#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q183635\",\"@type\":\"Thing\",\"description\":\"process in which information about the past or the present influences the same phenomenon in the present or future; it occurs when outputs of a system are routed back as inputs as part of a chain of cause-and-effect that forms a circuit or loop\",\"name\":\"Feedback\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Feedback\",\"https://www.wikidata.org/wiki/Q183635\",\"https://www.google.com/search?kgmid=/m/03232\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q115305900\",\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]}],\"datePublished\":\"2026-11-09\",\"description\":\"An agent feedback loop is two loops: one inside each run and one across runs. How to set up both with OpenTelemetry, from a complaint to a tested release.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The agent loop is the cycle inside one run: call the model, run a tool, observe the result, repeat until done or capped. The feedback loop spans many runs: collect evidence, change one thing, compare against a baseline, release.\"},\"name\":\"What's the difference between an agent loop and an agent feedback loop?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. Point the standard OpenTelemetry exporter variables, such as OTEL_EXPORTER_OTLP_ENDPOINT, at an endpoint. Any framework, language or model provider that emits spans works.\"},\"name\":\"Do I need an SDK or a specific framework to build an agent feedback loop?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Only partly. Microsoft's agent framework docs warn that an evaluator can be probabilistic. Use deterministic scorers wherever a rule can decide, and check the judge against human feedback on a sample.\"},\"name\":\"Can I trust an LLM judge to score my agent?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"It depends on the task. Read step counts from real runs, then set a cap on every loop.\"},\"name\":\"How many iterations should an agent be allowed?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Usually not. Most fixes change the prompt, a tool, retrieval or routing, and you compare the candidate with the baseline on a dataset before release.\"},\"name\":\"Does improving an agent mean retraining the model?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q2283\",\"@type\":\"Organization\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q146768\",\"@type\":\"Thing\",\"description\":\"computer software that provides services to software applications\",\"name\":\"Middleware\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Middleware\",\"https://www.wikidata.org/wiki/Q146768\",\"https://www.google.com/search?kgmid=/m/0j2b7zq\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q7574597\",\"@type\":\"Thing\",\"description\":\"ACM Special Interest Group\",\"name\":\"Special Interest Group on Information Retrieval\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Special_Interest_Group_on_Information_Retrieval\",\"https://www.wikidata.org/wiki/Q7574597\",\"https://www.google.com/search?kgmid=/m/03ctz3h\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q11660\",\"@type\":\"Thing\",\"description\":\"field that develops and studies software enabling machines to exhibit intelligent behavior\",\"name\":\"Artificial intelligence\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Artificial_intelligence\",\"https://www.wikidata.org/wiki/Q11660\",\"https://www.google.com/search?kgmid=/m/0mkz\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]}],\"name\":\"Agent feedback loop: From bad run to safe release\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/btgtBOxXWX4PE9e2cAXa-TUFzDRyTVV0.webp\"},\"url\":\"https://mcpd.sh/blog/agent-feedback-loop\"},{\"@id\":\"https://mcpd.sh/blog/agent-feedback-loop#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q183635\"},{\"@id\":\"https://www.wikidata.org/wiki/Q115305900\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Scores and feedback · mcpd\",\"url\":\"https://mcpd.sh/docs/evaluation\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"The AI Agent Feedback Loop: From Evaluation to Continuous Improvement\",\"url\":\"https://dev.to/imshashank/the-ai-agent-feedback-loop-from-evaluation-to-continuous-improvement-5hm4\"},{\"@type\":\"CreativeWork\",\"name\":\"Agent Looping | Microsoft Agent Framework\",\"url\":\"https://learn.microsoft.com/en-us/agent-framework/agents/looping\"},{\"@type\":\"CreativeWork\",\"name\":\"Agentic Feedback Loop Modeling Improves Recommendation and User Simulation\",\"url\":\"https://arxiv.org/html/2410.20027v2\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"Alerting · mcpd\",\"url\":\"https://mcpd.sh/docs/alerting\"}],\"dateModified\":\"2026-11-09\",\"datePublished\":\"2026-11-09\",\"description\":\"An agent feedback loop is two loops: one inside each run and one across runs. How to set up both with OpenTelemetry, from a complaint to a tested release.\",\"headline\":\"Agent feedback loop: From bad run to safe release\",\"image\":\"https://api.birchseek.com/m/btgtBOxXWX4PE9e2cAXa-TUFzDRyTVV0.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/agent-feedback-loop#webpage\"},\"keywords\":[\"agent feedback loop\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/agent-feedback-loop#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q2283\"},{\"@id\":\"https://www.wikidata.org/wiki/Q146768\"},{\"@id\":\"https://www.wikidata.org/wiki/Q364\"},{\"@id\":\"https://www.wikidata.org/wiki/Q7574597\"},{\"@id\":\"https://www.wikidata.org/wiki/Q11660\"},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1945},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology company, a subsidiary of Alphabet Inc.\",\"name\":\"Google\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Google\",\"https://www.wikidata.org/wiki/Q95\",\"https://www.google.com/search?kgmid=/m/045c7b\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"French AI company\",\"name\":\"Mistral AI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Mistral_AI\",\"https://www.wikidata.org/wiki/Q119718658\",\"https://www.google.com/search?kgmid=/g/11kqf7g_rz\"]},{\"@type\":\"Thing\",\"description\":\"Chinese artificial intelligence company\",\"name\":\"DeepSeek\",\"sameAs\":[\"https://en.wikipedia.org/wiki/DeepSeek\",\"https://www.wikidata.org/wiki/Q131577453\",\"https://www.google.com/search?kgmid=/g/11wvrb0s91\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"defined sequence of activities of an organizational entity, enabled by the systematic organization of resources into processes that transform materials, provide services, or process information\",\"name\":\"Workflow\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Workflow\",\"https://www.wikidata.org/wiki/Q627335\",\"https://www.google.com/search?kgmid=/m/0k5rb\"]},{\"@type\":\"Thing\",\"description\":\"maximum number of tokens that a large language model can process at one time\",\"name\":\"Context window\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Context_window\",\"https://www.wikidata.org/wiki/Q125619872\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"chatbot developed by SpaceXAI\",\"name\":\"Grok\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Grok_(chatbot)\",\"https://www.wikidata.org/wiki/Q123361035\",\"https://www.google.com/search?kgmid=/g/11l6lp1dv3\"]},{\"@type\":\"Thing\",\"description\":\"collection of data, publication type\",\"name\":\"Data set\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Data_set\",\"https://www.wikidata.org/wiki/Q1172284\",\"https://www.google.com/search?kgmid=/m/02cck\"]},{\"@type\":\"Thing\",\"description\":\"artificial intelligence tool for code autocompletion\",\"name\":\"GitHub Copilot\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub_Copilot\",\"https://www.wikidata.org/wiki/Q107435063\",\"https://www.google.com/search?kgmid=/g/11q83qbj3d\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - llm agents
  - opentelemetry
  - agent evaluation
  - observability
  - regression testing
  - tool loops
title: "Agent feedback loop: From bad run to safe release"
---

An agent feedback loop is two loops. The inner one runs inside a single run: act, observe, verify, repeat, within a bound. The outer one spans many runs: collect evidence from production, make one change, compare it with a baseline, release. Traces, scores and feedback sent over OpenTelemetry show what happened in both.

A refund agent calls the same order-lookup tool on every iteration until the provider bill spikes. Every call succeeds, so no error log points to the run, and the only evidence is a customer complaint with no run attached.

This guide goes from that complaint to the run behind it, keeps the run as a test, and ships one change against it.

## The two loops

![A split process illustration shows a chaotic, fiery loop refining debris on the left, which connects to a clean, optimized](/blog/agent-feedback-loop/image-1-4394a658468a.webp)

### Inside one run

The agent calls the model, calls a tool, reads the result, checks it and goes round again. [Microsoft's Agent Framework documentation](https://learn.microsoft.com/en-us/agent-framework/agents/looping) describes agent looping as re-invoking an agent "until a completion condition is satisfied".

You see this loop as one trace, with repeated model and tool spans under a single root span. A refund agent stuck on one order lookup shows up as the same tool span stacked down the page. The [concepts guide](https://mcpd.sh/docs/concepts) defines traces and spans.

### Across many runs

No single trace contains the outer loop. It is made of scores, feedback, datasets and experiment comparisons gathered from production. [A dev.to write-up](https://dev.to/imshashank/the-ai-agent-feedback-loop-from-evaluation-to-continuous-improvement-5hm4) says to "propose one bounded change and compare the candidate with the baseline under recorded conditions."

The change is usually a new prompt, a revised tool definition, a different retrieval setup or a new routing rule. It can also be retraining the model, though most teams never get that far.

Researchers use the term for something else. The [SIGIR '25 paper](https://arxiv.org/html/2410.20027v2) "Agentic Feedback Loop Modeling Improves Recommendation and User Simulation" is about recommender systems and user simulation.

## How do you instrument the loop with OpenTelemetry?

Point an exporter at an endpoint and emit one span per agent run, model call, tool call and retrieval. You need no SDK of ours and no framework middleware.

1. Set the exporter:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
export OTEL_EXPORTER_OTLP_HEADERS="authorization=Bearer $MCPD_KEY"
```

Create the project key at [mcpd.sh/app](https://mcpd.sh/app). If nothing appears later, check this header first.

2. Emit the span tree. The refund agent's run should look like this:

```text
invoke_agent refund_agent
├─ chat gpt-4o
├─ execute_tool lookup_order
├─ retrieval
└─ chat gpt-4o
```

3. Record the model, the token counts, the prompt and the completion on every model span. A repeated tool call shows up in the intermediate completions, so the final answer alone is not enough.

4. Open the run. The trace should list every step with its payload and tokens. A span with no model name can't be priced.

Pin the instrumentation version you deploy.

mcpd reads both `gen_ai.*` and OpenInference `llm.*` attributes, so existing instrumentation works unchanged. The [OpenTelemetry guide](https://mcpd.sh/docs/opentelemetry) lists what it accepts. You don't send cost: [mcpd prices each step](https://mcpd.sh/docs/cost) once at ingest from a price book of per-million-token rates, which covers cached tokens, long-prompt tiers and service tiers.

## How do you get from a complaint to the one bad run?

1. Search for the model's words. When a customer says the agent refunded the wrong order, take a phrase from the reply they saw, such as "I've refunded order". [mcpd searches prompts and completions](https://mcpd.sh), so this works even when no label or user ID was attached. A label search would not help here: the wrong refund carries the same labels as a correct one.

2. Narrow the matches with aspect notes. An aspect note is one sentence about a finished run along one axis: goal, sentiment, behaviour or outcome. Filter for a behaviour note that mentions repeated lookups, or an outcome note that mentions a refund. The note is a summary, so confirm it in the trace.

3. Open the trace and read the prompt and completion. The [runs documentation](https://mcpd.sh/docs/runs) covers reading a run. Here, the tool returns two orders and the model refunds the first without asking which one:

```text
step 2  tool_call  lookup_order {"customer": "c_1042"}
        result     {"orders": ["A-77", "A-81"]}
step 3  tool_call  lookup_order {"customer": "c_1042"}
        result     {"orders": ["A-77", "A-81"]}
step 4  completion "I've refunded order A-77."
```

Two steps went wrong: the repeated call in step 3 and the unchecked choice in step 4.

4. Save the run as a regression case before you change the prompt, so the fix is tested against the exact input that failed. The [testing guide](https://mcpd.sh/docs/testing) covers building datasets from production runs.

5. If you want an agent to do this part, `mcpd mcp` exposes `find_runs`, `get_run` and `run_stats` over the Model Context Protocol, with the same key scopes.

## Why keep scores and feedback apart?

Average a passing score with a negative review and you get a middling number that hides the disagreement.

| | Deterministic scorer | LLM judge | Review queue |
| --- | --- | --- | --- |
| Source | A rule in code | A model | A person |
| Calls a model | No | Yes | No |
| Cost to produce | Compute only | A model call per judgement | A person's time |
| Catches | One narrow condition | Open-ended quality | What mattered to the user |

[mcpd's evaluation docs](https://mcpd.sh/docs/evaluation) put the split this way: "A score is what a machine thought. Feedback is what a person thought." mcpd stores them as two signals, and each score declares its scale, so a pass/fail check can't be mistaken for a rating.

In the refund case, `no_tool_loop` marks down the run that repeats the order lookup. It says nothing about whether the refund amount was right. You can define your own scorer for a check like that.

A judge model covers open questions, such as whether the answer addressed the complaint. It can be wrong, so compare its verdicts with human feedback on a sample of runs before you rely on it at volume.

A review queue is slow, but it tells you what mattered to people. When a reviewer marks a run as unhelpful that every scorer passed, look there first.

## How do you stop a loop from running away?

Four layers, each of which catches something the others miss.

1. Set an iteration cap in the runtime. Microsoft's [Agent looping page](https://learn.microsoft.com/en-us/agent-framework/agents/looping), which labels the feature experimental, says "Always bound autonomous loops" because "a completion condition can fail, a model can stall, and an evaluator can be probabilistic." Read the default for your version and set an explicit number.

2. Detect repeated tool calls. Compare each new call's tool name and arguments with the last few, and stop the run or hand it to a person when the same pair repeats. Every call in a refund loop can succeed, so the error rate stays flat. On finished runs, mcpd's [`no_tool_loop` scorer](https://mcpd.sh/docs/evaluation) flags the same pattern.

3. Put a ceiling on cost, and check that your model has a price. In [mcpd's price book](https://mcpd.sh/docs/cost) an unknown model has no cost, which is different from a cost of zero, so it shows up as a gap. Add a rate before you rely on the ceiling.

4. Add a monitor on step count. mcpd [evaluates monitors every 60 s](https://mcpd.sh/docs/alerting), and `step_count_divergence` reports durable runs that take an unusual number of steps for their own definition. Give it a webhook.

Monitors latch: one fires once and resolves only on a real reading. If it re-fired every minute, you'd stop reading the pages. If it cleared when traffic went quiet, an outage would look like recovery.

## How do you release a change safely?

Run the candidate and the baseline on the same dataset, with one difference between them.

1. Pick one change: a prompt version, a tool description, a retrieval setting or a routing rule. If you edit the prompt and the retrieval top-k together, you can't tell which one moved the score.

2. Tie every step to a version. Keep the prompt as a labelled, versioned object fetched at runtime, so each step links to the version that wrote it ([prompts documentation](https://mcpd.sh/docs/prompts)). If you edit a prompt in place, baseline and candidate share a name.

3. Use the same cases, scorers and scale for both. Record the model, the temperature and the dataset version next to each result.

4. Count missing results separately: passed, failed, missing. A candidate that fails to run on 10 cases hasn't improved, and folding those cases into the pass rate hides that. The same [dev.to write-up](https://dev.to/imshashank/the-ai-agent-feedback-loop-from-evaluation-to-continuous-improvement-5hm4) says to "review regressions and missing results before release."

5. Read each delta with its sample size. "+0.08 on 12 cases" and "+0.08 on 400 cases" are different findings. Look first at the cases that got worse.

6. Test on ordinary traffic too. A dataset built from failures measures recovery on known bad cases. Tail sampling skews it further, because it keeps every errored trace and only a fraction of the rest. Before you release, run the candidate on ordinary runs drawn by a ratio or deterministic sampling mode.

The release record can be a short table: the change, two version labels, the three counts for each, and the deltas with their case counts.

## How do you keep feedback data private and avoid lock-in?

Prompts, completions, judge inputs and a person's comments are sensitive. Decide three things before the loop starts:

- which fields are dropped, masked, partially shown or replaced with a keyed hash before anything is written
- how many days each kind of data is kept
- how you find and delete everything about one person when they ask

[mcpd redacts before the write](https://mcpd.sh/docs/privacy), "because a secret deleted afterwards was still written down." Apply the same rules to judge inputs and feedback text as to spans, and remember that a judge endpoint receives your payload. The [security documentation](https://mcpd.sh/docs/security) has the details.

A daemon you run also [forwards what it stores](https://github.com/loruorg/mcpd), as OTLP, to any endpoint you name, so you can leave without re-instrumenting.

## Frequently asked questions

### What's the difference between an agent loop and an agent feedback loop?

The agent loop is the cycle inside one run: call the model, run a tool, observe the result, repeat until done or capped. The feedback loop spans many runs: collect evidence, change one thing, compare against a baseline, release.

### Do I need an SDK or a specific framework to build an agent feedback loop?

No. Point the standard OpenTelemetry exporter variables, such as `OTEL_EXPORTER_OTLP_ENDPOINT`, at an endpoint. Any framework, language or model provider that emits spans works.

### Can I trust an LLM judge to score my agent?

Only partly. [Microsoft's agent framework docs](https://learn.microsoft.com/en-us/agent-framework/agents/looping) warn that an evaluator can be probabilistic. Use deterministic scorers wherever a rule can decide, and check the judge against human feedback on a sample.

### How many iterations should an agent be allowed?

It depends on the task. Read step counts from real runs, then set a cap on every loop.

### Does improving an agent mean retraining the model?

Usually not. Most fixes change the prompt, a tool, retrieval or routing, and you compare the candidate with the baseline on a dataset before release.

## Where to start

Set the exporter variables with a key from [mcpd.sh/app](https://mcpd.sh/app), run the agent once and read a prompt with its completion. When you find a bad run, save it as a regression case and turn on `no_tool_loop` and `cost_budget`. To run mcpd yourself, `docker run --rm -p 4317:4317 ghcr.io/loruorg/mcpd demo` starts it with sample data.

## Sources

[Scores and feedback · mcpd](https://mcpd.sh/docs/evaluation) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [The AI Agent Feedback Loop: From Evaluation to Continuous…](https://dev.to/imshashank/the-ai-agent-feedback-loop-from-evaluation-to-continuous-improvement-5hm4) · [OpenTelemetry · mcpd](https://mcpd.sh/docs/opentelemetry) · [mcpd README](https://github.com/loruorg/mcpd) · [Agent Looping | Microsoft Agent Framework](https://learn.microsoft.com/en-us/agent-framework/agents/looping) · [Agentic Feedback Loop Modeling Improves Recommendation and…](https://arxiv.org/html/2410.20027v2) · [Alerting · mcpd](https://mcpd.sh/docs/alerting).
