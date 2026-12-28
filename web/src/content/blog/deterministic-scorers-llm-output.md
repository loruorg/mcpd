---
description: "Deterministic scorers for LLM output that catch real failures: exact match, regex, JSON schema and checks on whole agent runs, with no model call."
faq:
  - answer: "Start with answered, no_errors and json_valid on every run, then latency_budget and cost_budget. Add no_tool_loop for agents, and tool_efficiency for runs that make too many tool calls."
    question: "What should I score first?"
  - answer: "Yes, because the same two strings always give the same ratio. In mcpd it is the similarity scorer. You still have to choose a threshold. It measures how close the spelling is, and a match in spelling can hide a change in meaning."
    question: "Is edit distance or Levenshtein similarity a deterministic scorer?"
  - answer: "Yes. Build a dataset from production runs, run both versions of the prompt on it, score both with the same scorers, and read the pass rates side by side. The mcpd testing docs describe the steps."
    question: "Can the same scorers gate a prompt change before release?"
image: /blog/deterministic-scorers-llm-output/featured-277ff0982d45.webp
image_alt: Illustration for How to use deterministic scorers for LLM output
publishDate: "2026-12-16"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/deterministic-scorers-llm-output#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1417149\",\"@type\":\"Thing\",\"description\":\"curated rule set to store and manipulate knowledge and interpret information\",\"name\":\"Rule-based system\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Rule-based_system\",\"https://www.wikidata.org/wiki/Q1417149\",\"https://www.google.com/search?kgmid=/m/04q8sg9\"]}],\"datePublished\":\"2026-12-16\",\"description\":\"Deterministic scorers for LLM output that catch real failures: exact match, regex, JSON schema and checks on whole agent runs, with no model call.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Start with answered, no_errors and json_valid on every run, then latency_budget and cost_budget. Add no_tool_loop for agents, and tool_efficiency for runs that make too many tool calls.\"},\"name\":\"What should I score first?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes, because the same two strings always give the same ratio. In mcpd it is the similarity scorer. You still have to choose a threshold. It measures how close the spelling is, and a match in spelling can hide a change in meaning.\"},\"name\":\"Is edit distance or Levenshtein similarity a deterministic scorer?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes. Build a dataset from production runs, run both versions of the prompt on it, score both with the same scorers, and read the pass rates side by side. The mcpd testing docs describe the steps.\"},\"name\":\"Can the same scorers gate a prompt change before release?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q125919502\",\"@type\":\"Thing\",\"description\":\"family of multimodal artificial intelligence models developed by OpenAI\",\"name\":\"GPT-4o\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GPT-4o\",\"https://www.wikidata.org/wiki/Q125919502\",\"https://www.google.com/search?kgmid=/g/11vxhg1zhp\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q118876059\",\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]}],\"name\":\"How to use deterministic scorers for LLM output\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/KqHTEyfsWtXBjfe72vMw4uRuMds4WVpF.webp\"},\"url\":\"https://mcpd.sh/blog/deterministic-scorers-llm-output\"},{\"@id\":\"https://mcpd.sh/blog/deterministic-scorers-llm-output#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1417149\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Evaluation · mcpd\",\"url\":\"https://mcpd.sh/docs/evaluation\"},{\"@type\":\"CreativeWork\",\"name\":\"Alerting · mcpd\",\"url\":\"https://mcpd.sh/docs/alerting\"},{\"@type\":\"CreativeWork\",\"name\":\"Measuring Determinism in Large Language Models for Software Code Review\",\"url\":\"https://arxiv.org/html/2502.20747\"},{\"@type\":\"CreativeWork\",\"name\":\"JSON Schema\",\"url\":\"https://json-schema.org/\"},{\"@type\":\"CreativeWork\",\"name\":\"f1_score — scikit-learn\",\"url\":\"https://scikit-learn.org/stable/modules/generated/sklearn.metrics.f1_score.html\"},{\"@type\":\"CreativeWork\",\"name\":\"json — JSON encoder and decoder\",\"url\":\"https://docs.python.org/3/library/json.html\"},{\"@type\":\"CreativeWork\",\"name\":\"RFC 8259: The JavaScript Object Notation (JSON) Data Interchange Format\",\"url\":\"https://www.rfc-editor.org/rfc/rfc8259\"},{\"@type\":\"CreativeWork\",\"name\":\"loruorg/mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"Deterministic AI: Definitions, Limits, and LLM Consistency\",\"url\":\"https://www.perplexity.ai/hub/blog/deterministic-ai\"},{\"@type\":\"CreativeWork\",\"name\":\"Regression testing · mcpd\",\"url\":\"https://mcpd.sh/docs/testing\"}],\"dateModified\":\"2026-12-16\",\"datePublished\":\"2026-12-16\",\"description\":\"Deterministic scorers for LLM output that catch real failures: exact match, regex, JSON schema and checks on whole agent runs, with no model call.\",\"headline\":\"How to use deterministic scorers for LLM output\",\"image\":\"https://api.birchseek.com/m/KqHTEyfsWtXBjfe72vMw4uRuMds4WVpF.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/deterministic-scorers-llm-output#webpage\"},\"keywords\":[\"deterministic scorers for llm output\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/deterministic-scorers-llm-output#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q125919502\"},{\"@id\":\"https://www.wikidata.org/wiki/Q118876059\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1344},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - llm evaluation
  - deterministic scorers
  - ai agents
  - json validation
  - observability
  - monitoring
title: "How to use deterministic scorers for LLM output"
---

A deterministic scorer returns the same verdict for the same output and never calls a model to judge it. Some check a single reply: exact match, contains, regex, JSON validity, JSON schema, length. Others check a whole agent run: whether it answered, errored, looped on a tool, or went over a latency or cost budget. None of them can judge meaning, helpfulness or tone.

They catch failures that pass a glance at the output. A reply that should be JSON arrives with a line of chat in front of it, and the parser downstream throws. A refund agent calls the same tool again and again, then returns a polite final answer.

## Scorer determinism is separate from model determinism

![Illustration for What is a deterministic scorer for LLM output?](/blog/deterministic-scorers-llm-output/image-1-1ce39843d8cd.webp)

A regex run over the same string can't disagree with itself. A model gives no such promise about its output, even at temperature zero. [Klishevich and colleagues](https://arxiv.org/html/2502.20747) tested four models (GPT-4o mini, GPT-4o, Claude 3.5 Sonnet and LLaMA 3.2 90B Vision) on 70 Java commits. They set temperature to zero, cleared the context, repeated the same prompts five times and compared the code-review assessments. Their abstract calls the ability to produce consistent assessments "an open question".

A judge model adds its own variance on top of the variance in the answers you grade. A deterministic check adds none, so if its pass rate moves, the outputs changed. And because no model is called, you can run it on every production run without a model bill.

## Which checks catch which failures in a single reply?

All six are built into mcpd. Its [testing docs](https://mcpd.sh/docs/testing) list the settings each one reads.

1. Exact match (`exact_match`): the reply equals the expected string. It catches a router that must return one label and returns a sentence.

```text
expected: refund
pass:     refund
fail:     Sure, I'd route this to refund.
```

2. Contains (`contains`): the reply includes a required substring, such as an order number or a mandatory disclaimer.

```text
required: order #1042
pass:     Your refund for order #1042 is on its way.
fail:     Your refund is on its way.
```

3. Regex (`matches_pattern`): the reply matches a pattern. It catches format drift, such as a date written in words.

```text
pattern: ^\d{4}-\d{2}-\d{2}$
pass:    2026-03-14
fail:    14 March 2026
```

4. JSON validity (`json_valid`): the reply parses. [RFC 8259](https://www.rfc-editor.org/rfc/rfc8259) says "A JSON text is a serialized value." Chat text before the object, a Markdown fence around it or a trailing comma all break that, and in Python `json.loads` then [raises a JSONDecodeError](https://docs.python.org/3/library/json.html).

```text
pass: {"status": "ok"}
fail: {"status": "ok",}
fail: Here is the JSON: {"status": "ok"}
```

5. JSON schema (`json_schema`): the reply has the right fields and types. [JSON Schema](https://json-schema.org/) calls itself "the vocabulary that enables JSON data consistency, validity, and interoperability at scale."

```json
{"status": "ok", "amount": 12.5}
{"status": "ok", "amount": "12.5"}
```

The first object passes a schema that requires a numeric `amount`. The second parses but fails it.

6. Length (`answer_length`): the reply stays between two character counts. For a 280-character display field, a 120-character reply passes and a 400-character reply fails.

Overlap metrics such as BLEU and ROUGE are deterministic too. They count shared words with a reference text, so a correct answer in different words scores low. ROUGE F1 is 2PR/(P+R), which ["can be interpreted as a harmonic mean of the precision and recall."](https://scikit-learn.org/stable/modules/generated/sklearn.metrics.f1_score.html)

## What can you check across a whole agent run?

A refund agent that calls its order-lookup tool nine times and then writes a polite final answer passes every check on that string. The run shows nine tool spans before the reply. Run-level scorers read those spans:

1. `answered` catches a run that ends with an empty reply. Open the last step and check whether the run was cut off.
2. `no_errors` reads the status of every span. It catches a failed step that the agent covered with a confident final reply.
3. `no_tool_loop` catches a tool called twice with the same input. Read the tool result at each repeat to see what the model kept rejecting.
4. `tool_efficiency` checks the number of tool calls against a budget. It catches detours that don't repeat a call.
5. `latency_budget` checks the elapsed time. On a fail, find the longest step in the waterfall.
6. `cost_budget` checks the summed cost of the steps. An unpriced step can make a run look cheaper than it was, because an unknown model has no cost, so check that every model in the run is in the price book.

To get to a bad run in the first place, [search what the model said](https://mcpd.sh/docs/searching), then trace the failing step in the [runs view](https://mcpd.sh/docs/runs).

## How do you run them on production runs?

1. Send spans to mcpd. Create a project and a key on the [hosted version](https://mcpd.sh/app), then set the exporter variables in the environment of your agent. If your data can't leave your network, [run your own daemon](https://github.com/loruorg/mcpd) and use its address.

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

 Add the project key the way the [OpenTelemetry page](https://mcpd.sh/docs/opentelemetry) describes, and restart the agent.

2. Trigger one request and look for it in your project. You should see a tree of model and tool calls. If nothing appears, check that the key belongs to the project you're viewing.

3. Score the runs you already have, starting with `no_errors` and `json_valid`. To score new runs as they finish, store an evaluation rule with the scorers and the share of runs to score.

4. Fix the settings of the check your parser depends on, for example `json_schema` with your schema, and save it as a scorer definition of your own. Each change to it is a new version, and the version goes on every score.

5. Read the score beside the spans. Human feedback sits next to it as a separate signal, and [mcpd never averages one into the other](https://mcpd.sh/docs/evaluation), so a customer's thumbs-down can't hide inside a healthy pass rate.

## How does a falling pass rate alert you?

A score declares its own min and max, which default to 0 and 1. A pass/fail check records 1 or 0, and the average is the pass rate: if 90 of 100 runs pass, `score_mean` is 0.9.

Put a [monitor](https://mcpd.sh/docs/alerting) on `score_mean` in the config file of a daemon you run. It is evaluated every 60 s, fires once when the pass rate drops, and calls your webhook. It resolves only on a real reading, so it stays fired if traffic stops and no scored runs arrive.

## What can these scorers not judge?

Whether an answer is right, helpful or in the right tone. A reply can be valid JSON, under the length limit, fast and cheap, and still quote the wrong refund policy. A [write-up from Perplexity](https://www.perplexity.ai/hub/blog/deterministic-ai) makes the general point: rule-based systems "only cover the cases someone wrote a rule for."

Keep the deterministic checks on every run. Add [LLM as a judge scoring](https://mcpd.sh/blog/llm-judge-scoring) for criteria that need reading, and human review for what you can't define in advance. When a run fails, add it to an [evaluation dataset built from real runs](https://mcpd.sh/blog/llm-evaluation-dataset) and compare two versions of your agent on it.

## Frequently asked questions

### What should I score first?

Start with `answered`, `no_errors` and `json_valid` on every run, then `latency_budget` and `cost_budget`. Add `no_tool_loop` for agents, and `tool_efficiency` for runs that make too many tool calls.

### Is edit distance or Levenshtein similarity a deterministic scorer?

Yes, because the same two strings always give the same ratio. In mcpd it is the `similarity` scorer. You still have to choose a threshold. It measures how close the spelling is, and a match in spelling can hide a change in meaning.

### Can the same scorers gate a prompt change before release?

Yes. Build a dataset from production runs, run both versions of the prompt on it, score both with the same scorers, and read the pass rates side by side. The [mcpd testing docs](https://mcpd.sh/docs/testing) describe the steps.

## Sources

[Evaluation · mcpd](https://mcpd.sh/docs/evaluation) · [Alerting · mcpd](https://mcpd.sh/docs/alerting) · [Measuring Determinism in Large Language Models for Software…](https://arxiv.org/html/2502.20747) · [RFC 8259: The JavaScript Object Notation (JSON) Data…](https://www.rfc-editor.org/rfc/rfc8259) · [json - JSON encoder and decoder](https://docs.python.org/3/library/json.html) · [JSON Schema](https://json-schema.org/) · [f1_score - scikit-learn](https://scikit-learn.org/stable/modules/generated/sklearn.metrics.f1_score.html) · [Regression testing · mcpd](https://mcpd.sh/docs/testing).
