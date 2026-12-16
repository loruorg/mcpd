---
description: Which deterministic scorers for LLM output catch real failures? Use exact match, regex, JSON schema and run checks that never call a model. Start scoring free.
faq:
  - answer: "Start with the checks that cost nothing and catch hard failures: answered, no_errors and json_valid on every run, then latency_budget and cost_budget. Agents also get no_tool_loop added to that set, and tool_efficiency applies to any runs that take too many steps."
    question: What should I score first?
  - answer: Edit distance is a deterministic scorer, because the same two strings always give the same ratio. You still have to choose a threshold, such as a minimum ratio, and declare it alongside the score so a pass means the same thing next month. It measures spelling closeness and says nothing about whether the meaning matches.
    question: Is edit distance or Levenshtein similarity a deterministic scorer?
  - answer: The same scorers can gate a prompt change before release. The mcpd testing docs describe a dataset built from production runs and an experiment that compares two versions. Run the same scorers over both versions on the same cases, then read the pass rates side by side before you ship the change.
    question: Can the same scorers gate a prompt change before release?
image: /blog/deterministic-scorers-llm-output/featured-277ff0982d45.webp
image_alt: Illustration for How to use deterministic scorers for LLM output
publishDate: "2026-12-16"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/deterministic-scorers-llm-output#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1417149\",\"@type\":\"Thing\",\"description\":\"curated rule set to store and manipulate knowledge and interpret information\",\"name\":\"Rule-based system\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Rule-based_system\",\"https://www.wikidata.org/wiki/Q1417149\",\"https://www.google.com/search?kgmid=/m/04q8sg9\"]}],\"datePublished\":\"2026-12-16\",\"description\":\"Which deterministic scorers for LLM output catch real failures? Use exact match, regex, JSON schema and run checks that never call a model. Start scoring free.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Start with the checks that cost nothing and catch hard failures: answered, no_errors and json_valid on every run, then latency_budget and cost_budget. Agents also get no_tool_loop added to that set, and tool_efficiency applies to any runs that take too many steps.\"},\"name\":\"What should I score first?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Edit distance is a deterministic scorer, because the same two strings always give the same ratio. You still have to choose a threshold, such as a minimum ratio, and declare it alongside the score so a pass means the same thing next month. It measures spelling closeness and says nothing about whether the meaning matches.\"},\"name\":\"Is edit distance or Levenshtein similarity a deterministic scorer?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The same scorers can gate a prompt change before release. The mcpd testing docs describe a dataset built from production runs and an experiment that compares two versions. Run the same scorers over both versions on the same cases, then read the pass rates side by side before you ship the change.\"},\"name\":\"Can the same scorers gate a prompt change before release?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q125919502\",\"@type\":\"Thing\",\"description\":\"family of multimodal artificial intelligence models developed by OpenAI\",\"name\":\"GPT-4o\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GPT-4o\",\"https://www.wikidata.org/wiki/Q125919502\",\"https://www.google.com/search?kgmid=/g/11vxhg1zhp\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q118876059\",\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]}],\"name\":\"How to use deterministic scorers for LLM output\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/KqHTEyfsWtXBjfe72vMw4uRuMds4WVpF.webp\"},\"url\":\"https://mcpd.sh/blog/deterministic-scorers-llm-output\"},{\"@id\":\"https://mcpd.sh/blog/deterministic-scorers-llm-output#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1417149\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Evaluation · mcpd\",\"url\":\"https://mcpd.sh/docs/evaluation\"},{\"@type\":\"CreativeWork\",\"name\":\"Alerting · mcpd\",\"url\":\"https://mcpd.sh/docs/alerting\"},{\"@type\":\"CreativeWork\",\"name\":\"Measuring Determinism in Large Language Models for Software Code Review\",\"url\":\"https://arxiv.org/html/2502.20747\"},{\"@type\":\"CreativeWork\",\"name\":\"JSON Schema\",\"url\":\"https://json-schema.org/\"},{\"@type\":\"CreativeWork\",\"name\":\"f1_score — scikit-learn\",\"url\":\"https://scikit-learn.org/stable/modules/generated/sklearn.metrics.f1_score.html\"},{\"@type\":\"CreativeWork\",\"name\":\"json — JSON encoder and decoder\",\"url\":\"https://docs.python.org/3/library/json.html\"},{\"@type\":\"CreativeWork\",\"name\":\"RFC 8259: The JavaScript Object Notation (JSON) Data Interchange Format\",\"url\":\"https://www.rfc-editor.org/rfc/rfc8259\"},{\"@type\":\"CreativeWork\",\"name\":\"loruorg/mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"Deterministic AI: Definitions, Limits, and LLM Consistency\",\"url\":\"https://www.perplexity.ai/hub/blog/deterministic-ai\"},{\"@type\":\"CreativeWork\",\"name\":\"Regression testing · mcpd\",\"url\":\"https://mcpd.sh/docs/testing\"}],\"dateModified\":\"2026-12-16\",\"datePublished\":\"2026-12-16\",\"description\":\"Which deterministic scorers for LLM output catch real failures? Use exact match, regex, JSON schema and run checks that never call a model. Start scoring free.\",\"headline\":\"How to use deterministic scorers for LLM output\",\"image\":\"https://api.birchseek.com/m/KqHTEyfsWtXBjfe72vMw4uRuMds4WVpF.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/deterministic-scorers-llm-output#webpage\"},\"keywords\":[\"deterministic scorers for llm output\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/deterministic-scorers-llm-output#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q125919502\"},{\"@id\":\"https://www.wikidata.org/wiki/Q118876059\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":2474},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - llm evaluation
  - deterministic scorers
  - ai agents
  - json validation
  - observability
  - monitoring
title: How to use deterministic scorers for LLM output
---

**Deterministic scorers for LLM output are checks that return the same verdict for the same output and never call a model to judge it. They cover single replies (exact match, contains, regex, JSON validity, JSON schema, length) and whole agent runs (answered, no errors, tool-call loops, tool efficiency, latency and cost budgets). They can't judge meaning, helpfulness or tone.**

A model reply that should be JSON arrives with a line of chat in front of it, and the parser downstream throws. A refund agent calls the same tool again and again, then returns a polite final answer. Both pass a glance at the output.

With the checks described here, you can pick the scorers that fit your agent, write your own, run them on production runs and get an alert when the pass rate falls.

> **Key Takeaways**
> - A scorer is deterministic even when the model isn't, so temperature and scorer design are separate decisions.
> - No model is called, so one scorer can run on every production run without model cost.
> - A score declares its scale and is never averaged with human feedback, as [mcpd's evaluation docs](https://mcpd.sh/docs/evaluation) set out.
> - A monitor on `score_mean` turns a falling pass rate into one latched alert that resolves only on a real reading ([mcpd alerting](https://mcpd.sh/docs/alerting)).

## What is a deterministic scorer for LLM output?

A deterministic scorer for LLM output is a check that returns the same verdict every time it sees the same output, and never calls a model to decide. Exact match, regex, JSON validity and length limits are examples.

![Illustration for What is a deterministic scorer for LLM output?](/blog/deterministic-scorers-llm-output/image-1-1ce39843d8cd.webp)

Scorer determinism and model determinism are separate properties. The scorer is deterministic when the same text in gives the same verdict out, which is always achievable: a regex run over the same string can't disagree with itself.

The model is deterministic when the same prompt gives the same output, and no scorer can promise that.

Research measures the second property. [Klishevich and colleagues](https://arxiv.org/html/2502.20747) tested four models (GPT-4o mini, GPT-4o, Claude 3.5 Sonnet and LLaMA 3.2 90B Vision) on 70 Java commits.

They set each model's temperature to zero, cleared the context and repeated the same prompts five times, then compared the code-review assessments. Their abstract calls the ability to produce consistent assessments "an open question". The result applies to that setup only.

The difference decides how far you can trust a quality signal. A judge model is itself a model, so its verdict can vary between two looks at the same output, and that variance lands on top of the variance in the answers you grade.

A deterministic check adds no variance of its own. If its pass rate moves, the outputs changed.

In mcpd's vocabulary, set out in its [evaluation docs](https://mcpd.sh/docs/evaluation), a **score** is machine evaluation and **feedback** is human evaluation, and each is recorded against a run. The [concepts page](https://mcpd.sh/docs/concepts) defines traces, spans and the other signals.

## Which checks catch which failures in a single model reply?

Six deterministic checks cover most single-reply failures, and each one catches a different break between the model and the code that reads its reply. Three are built into mcpd; write the other three as custom scorers.

1. **Exact match** checks that the reply equals the expected string. It catches a router or classifier that must return one label and returns a sentence. Built in as `exact_match`.

```text
expected: refund
pass:     refund
fail:     Sure, I'd route this to refund.
```

2. **Contains** checks that the reply includes a required substring. It catches a reply that drops an order number or a mandatory disclaimer. Built in as `contains`.

```text
required: order #1042
pass:     Your refund for order #1042 is on its way.
fail:     Your refund is on its way.
```

3. **Regex** checks the reply against a pattern. It catches a format drift that breaks downstream code, such as a date written in words. Custom scorer.

```text
pattern: ^\d{4}-\d{2}-\d{2}$
pass:    2026-03-14
fail:    14 March 2026
```

4. **JSON validity** checks that the reply parses. [RFC 8259](https://www.rfc-editor.org/rfc/rfc8259) says "A JSON text is a serialized value." Chat text before the object, a Markdown fence around it or a trailing comma all break that. Python's `json.loads` then fails: [its json documentation](https://docs.python.org/3/library/json.html) says "a JSONDecodeError will be raised" for invalid data. The built-in `json_valid` scorer flags the run before a user reports the crash.

```text
pass: {"status": "ok"}
fail: {"status": "ok",}
fail: Here is the JSON: {"status": "ok"}
```

5. **JSON schema** checks fields and types. [json-schema.org](https://json-schema.org/) describes JSON Schema as "the vocabulary that enables JSON data consistency, validity, and interoperability at scale." Valid JSON only says the reply parses, while a schema says it has the right fields and types. Custom scorer.

```json
{"status": "ok", "amount": 12.5}
{"status": "ok", "amount": "12.5"}
```

The first object passes a schema that requires a numeric `amount`. The second parses but fails it.

6. **Length** checks a character or token limit. It catches a reply that rambles past a 280-character display field, or one cut off mid-sentence. A 120-character reply passes; a 400-character reply fails. Custom scorer.

## Overlap metrics

Overlap metrics such as BLEU and ROUGE are deterministic scorers that count word overlap with a reference text, so a high score shows shared wording and says nothing about correctness.

ROUGE F1 is the harmonic mean of precision (P) and recall (R), 2PR/(P+R). [scikit-learn's documentation](https://scikit-learn.org/stable/modules/generated/sklearn.metrics.f1_score.html) says F1 "can be interpreted as a harmonic mean of the precision and recall."

## What can you check across a whole agent run?

Across a whole agent run you can check for failures that no single reply shows: no answer, an error inside a step, a tool called in circles, a slow run or an expensive one. mcpd's built-in run-level scorers (answered, no_errors, no_tool_loop, tool_efficiency, latency_budget and cost_budget) read the spans of a run and never call a model.

A refund agent that calls its order-lookup tool nine times and then writes a polite final answer passes every check on that string. The run shows nine near-identical tool spans before the reply.

You find that run with the [full-text search over the payload](https://mcpd.sh/docs/searching), by searching what the model said, then trace the failing step in the [runs view](https://mcpd.sh/docs/runs).

Each scorer records its result with the scale it was measured against. mcpd's evaluation documentation lists the scale of each built-in.

1. **answered** reads the final output of the run. It catches a run that ends with an empty reply or stops on a tool call. On a fail, open the last step and check whether the run was cut off.
2. **no_errors** reads the status of every span, including those below the root span. It catches a failed step that the agent recovered from or covered with a confident final reply. On a fail, open the errored span and read its payload.
3. **no_tool_loop** reads the sequence of tool calls in the run. It catches the same tool called again and again, as in the refund run. On a fail, read the tool result at each repeat to see what the model kept rejecting.
4. **tool_efficiency** reads the number of tool calls the run made. It catches detours that don't repeat a call, which no_tool_loop misses. On a fail, compare the run with a passing run of the same task.
5. **latency_budget** reads the elapsed time of the run against a budget you set. It catches runs that are correct but too slow. On a fail, open the waterfall and find the longest step.
6. **cost_budget** reads the summed cost of the steps in the run against a budget you set. mcpd prices each step once at ingest from a price book, and you can supply your own book.

An unknown model has no cost, not a cost of zero, so an unpriced step can make a run look cheaper than it was. When cost_budget fails, open the run to find the step that spent the tokens. When it passes, check that every model in the run is in the price book.

## How do you write a deterministic scorer and run it on production runs?

You write a deterministic scorer by sending your runs to mcpd over OpenTelemetry, then applying a built-in or custom scorer to the recorded runs. The route installs no package.

1. **Send spans to mcpd.** Sign up at the [hosted version](https://mcpd.sh/app), create a project, and make a project key. Then set the exporter variables in the environment of the process that runs your agent:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

 Add the project key the way the [OpenTelemetry page of the docs](https://mcpd.sh/docs/opentelemetry) describes. Restart the agent: the exporter should report no errors.

2. **Open the run in the interface.** Trigger one agent request and look for it in your project. You should see a tree of model and tool calls, with the prompt and the answer on each step. If nothing appears, check that the project key belongs to the project you're viewing.

3. **Apply the built-in scorers to recorded runs.** The evaluation docs list scorers such as `answered`, `no_errors`, `json_valid`, `latency_budget` and `no_tool_loop`. Start with `no_errors` and `json_valid` on the runs you already have. Each scored run should now carry a verdict.

4. **Define a custom scorer.** Take the check your parser depends on, for example a JSON schema check or a maximum reply length. Write it in the form the [evaluation docs](https://mcpd.sh/docs/evaluation) specify, and declare its scale: a score declares its own min and max, which default to 0 and 1. A scorer without a declared scale can't be compared across runs.

5. **Read the scores on the run.** Open a scored run and find the score beside the spans, with the scale it was measured against. Human feedback sits next to it as a separate signal. The same docs say "mcpd keeps them as two signals and never averages one into the other," so a thumbs-down from a customer can't hide inside a healthy machine pass rate.

Scoring adds no risk to the agent itself. [mcpd's README](https://github.com/loruorg/mcpd) states that mcpd is not in the request path: "Nothing travels through mcpd to reach a model, so mcpd being slow or down cannot slow your agent or break it."

If your data can't leave your network, build mcpd from source in that same repository and point the same exporter variables at your own daemon.

When the first scores appear, [start free on the hosted version](https://mcpd.sh/app) and score your own runs.

## Where do scores go, and how does a falling pass rate alert you?

Each score is stored on the run it measured, with its declared scale, and a monitor on the mean of those scores alerts you when the pass rate falls.

The scale comes first, because a bare 0.8 means nothing. A pass/fail check records 1 for a pass and 0 for a fail on a declared scale, and [mcpd's evaluation docs](https://mcpd.sh/docs/evaluation) say a score declares its own min and max, which default to 0 and 1.

A numeric score, such as a budget ratio, declares its range in the same way. Anyone reading the run later knows what the number was measured against.

Average the 1s and 0s over many runs and you get a pass rate: if 90 of 100 runs pass, `score_mean` is 0.9.

The [alerting docs](https://mcpd.sh/docs/alerting) describe monitors on that value. Monitors are evaluated every 60 s, on `error_rate`, `latency_p95`, cost, `score_mean`, `trace_count` and step-count divergence.

A monitor latches: it fires once when the pass rate drops, then stays quiet instead of paging you every minute. It calls your webhook.

It resolves only on a real reading. If traffic stops and no scored runs arrive, there is nothing to read, so the monitor stays fired. Silence is not recovery.

Keep scores apart from feedback. mcpd's documentation puts it this way: "A score is what a machine thought. Feedback is what a person thought."

## What can a scorer that never calls a model not judge?

A scorer that never calls a model can confirm form, budget and behaviour, but it can't judge whether an answer is right, helpful or in the right tone. A reply can be valid JSON, under the length limit, fast and cheap, and still quote the wrong refund policy.

A [write-up on deterministic AI from Perplexity](https://www.perplexity.ai/hub/blog/deterministic-ai) makes the general point: rule-based systems "only cover the cases someone wrote a rule for."

Overlap metrics hit the same limit. A correct answer phrased differently from the reference scores low on BLEU or ROUGE.

Use this decision rule:

1. Keep deterministic scorers as the cheap, always-on floor on every run.
2. Add a model as the judge for criteria that need language understanding, such as whether the answer addresses the question. mcpd supports this, and [setting up LLM as a judge scoring](https://mcpd.sh/blog/llm-judge-scoring) walks through it.
3. Add human feedback through the review queue for what you can't define in advance.

Then close the loop. When a production run fails, add it to an [evaluation dataset built from real runs](https://mcpd.sh/blog/llm-evaluation-dataset), then run an experiment that compares two versions of your agent on those cases. The [regression testing docs](https://mcpd.sh/docs/testing) cover converting failed production runs into test cases and comparing agent versions.

## Frequently asked questions

### What should I score first?

Start with checks that cost nothing and catch hard failures: answered, no_errors and json_valid on every run, then latency_budget and cost_budget. Add no_tool_loop for agents and tool_efficiency for runs that take too many steps.

### Is edit distance or Levenshtein similarity a deterministic scorer?

Edit distance is a deterministic scorer, because the same two strings always give the same ratio. You still have to choose a threshold, such as a minimum ratio, and declare it alongside the score so a pass means the same thing next month. It measures how close the spelling is, and a match in spelling can hide a change in meaning.

### Can the same scorers gate a prompt change before release?

Yes, the same scorers can gate a prompt change. The [mcpd testing docs](https://mcpd.sh/docs/testing) describe a dataset built from production runs and an experiment that compares two versions. Run the same scorers over both versions on the same cases, then read the pass rates side by side before you ship the change.

## Start scoring your agent's runs with mcpd

Start by sending your traces to `https://api.mcpd.sh` over OpenTelemetry, then apply `answered`, `no_errors` and `json_valid` to the recorded runs.

Once the scores appear, put a monitor on `score_mean`, so a falling pass rate becomes one latched alert instead of a hunt through logs. Then write a custom scorer for the check your parser depends on, with a declared scale.

If you'd rather run it yourself, build from source at [github.com/loruorg/mcpd](https://github.com/loruorg/mcpd). Hosted and self-hosted are the same product.

[Start free](https://mcpd.sh/app) and score your agent's runs with mcpd.

## Sources

[Evaluation · mcpd](https://mcpd.sh/docs/evaluation) · [Alerting · mcpd](https://mcpd.sh/docs/alerting) · [Measuring Determinism in Large Language Models for Software…](https://arxiv.org/html/2502.20747) · [RFC 8259: The JavaScript Object Notation (JSON) Data…](https://www.rfc-editor.org/rfc/rfc8259) · [json — JSON encoder and decoder](https://docs.python.org/3/library/json.html) · [JSON Schema](https://json-schema.org/) · [f1_score — scikit-learn](https://scikit-learn.org/stable/modules/generated/sklearn.metrics.f1_score.html) · [Regression testing · mcpd](https://mcpd.sh/docs/testing). Every other source is linked where the article cites it.
