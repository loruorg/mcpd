---
description: "LLM as a judge scoring you can trust: parse every score against its scale, compare it with human ratings, and re-check after any judge or rubric change."
faq:
  - answer: "When it's parsed against a stated scale, checked against a labelled human sample with Pearson or Spearman correlation, and re-checked whenever the judge model or rubric changes. Until then, use it only as a hint about where to look."
    question: "When can I trust an LLM judge's score?"
  - answer: "Ask for the rationale first. G-Eval pairs chain-of-thought with form-filling, so the model works through evaluation steps before it fills in the score. Store the rationale with the score."
    question: "Does the judge need to write its reasoning before the score?"
  - answer: "Yes, over plain OTLP."
    question: "Can I send judged runs to mcpd without installing an SDK?"
  - answer: "They keep the scale they were measured on, so compare only like with like. After a change, start a new series and re-judge a fixed sample under both versions."
    question: "What happens to old scores when I change the rubric or the scale?"
image: /blog/llm-judge-scoring/featured-ff315f1c0fdb.webp
image_alt: Illustration for How to set up LLM as a judge scoring you can trust
publishDate: "2026-12-12"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/llm-judge-scoring#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q742736\",\"@type\":\"Thing\",\"description\":\"partiality that prevents objective or alternative consideration of an issue or situation\",\"name\":\"Bias\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Bias\",\"https://www.wikidata.org/wiki/Q742736\",\"https://www.google.com/search?kgmid=/m/0b56z\"]}],\"datePublished\":\"2026-12-12\",\"description\":\"LLM as a judge scoring you can trust: parse every score against its scale, compare it with human ratings, and re-check after any judge or rubric change.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"When it's parsed against a stated scale, checked against a labelled human sample with Pearson or Spearman correlation, and re-checked whenever the judge model or rubric changes. Until then, use it only as a hint about where to look.\"},\"name\":\"When can I trust an LLM judge's score?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Ask for the rationale first. G-Eval pairs chain-of-thought with form-filling, so the model works through evaluation steps before it fills in the score. Store the rationale with the score.\"},\"name\":\"Does the judge need to write its reasoning before the score?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes, over plain OTLP.\"},\"name\":\"Can I send judged runs to mcpd without installing an SDK?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"They keep the scale they were measured on, so compare only like with like. After a change, start a new series and re-judge a fixed sample under both versions.\"},\"name\":\"What happens to old scores when I change the rubric or the scale?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q135305651\",\"@type\":\"Thing\",\"description\":\"prompt technique for AI models\",\"name\":\"chain-of-thought prompting\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q135305651\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q118398\",\"@type\":\"Thing\",\"description\":\"online digital archive for electronic preprints of scientific papers\",\"name\":\"ArXiv\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ArXiv\",\"https://www.wikidata.org/wiki/Q118398\",\"https://www.google.com/search?kgmid=/m/09nzd\"]}],\"name\":\"How to set up LLM as a judge scoring you can trust\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/1cofgCjd4ltI8oloQw_RmyNYUpmpqbBC.webp\"},\"url\":\"https://mcpd.sh/blog/llm-judge-scoring\"},{\"@id\":\"https://mcpd.sh/blog/llm-judge-scoring#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q742736\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Judging LLM-as-a-Judge with MT-Bench and Chatbot Arena\",\"url\":\"https://arxiv.org/abs/2306.05685\"},{\"@type\":\"CreativeWork\",\"name\":\"Evaluation · mcpd\",\"url\":\"https://mcpd.sh/docs/evaluation\"},{\"@type\":\"CreativeWork\",\"name\":\"Alerting · mcpd\",\"url\":\"https://mcpd.sh/docs/alerting\"},{\"@type\":\"CreativeWork\",\"name\":\"G-Eval: NLG Evaluation using GPT-4 with Better Human Alignment\",\"url\":\"https://arxiv.org/abs/2303.16634\"},{\"@type\":\"CreativeWork\",\"name\":\"G-Eval: NLG Evaluation using GPT-4 with Better Human Alignment\",\"url\":\"https://arxiv.org/pdf/2303.16634\"},{\"@type\":\"CreativeWork\",\"name\":\"LLM-as-a-Judge Scoring | AI Eval Scorers - Inngest Docs\",\"url\":\"https://www.inngest.com/docs/agent-evals/guides/llm-judge\"},{\"@type\":\"CreativeWork\",\"name\":\"Evaluating Scoring Bias in LLM-as-a-Judge - Springer\",\"url\":\"https://arxiv.org/abs/2506.22316\"},{\"@type\":\"CreativeWork\",\"name\":\"Evaluating Scoring Bias in LLM-as-a-Judge - Springer\",\"url\":\"https://link.springer.com/chapter/10.1007/978-981-92-0372-7_2\"},{\"@type\":\"CreativeWork\",\"name\":\"Regression testing · mcpd\",\"url\":\"https://mcpd.sh/docs/testing\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"url\":\"https://www.emergentmind.com/topics/llm-as-a-judge-scoring\"}],\"dateModified\":\"2026-12-12\",\"datePublished\":\"2026-12-12\",\"description\":\"LLM as a judge scoring you can trust: parse every score against its scale, compare it with human ratings, and re-check after any judge or rubric change.\",\"headline\":\"How to set up LLM as a judge scoring you can trust\",\"image\":\"https://api.birchseek.com/m/1cofgCjd4ltI8oloQw_RmyNYUpmpqbBC.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/llm-judge-scoring#webpage\"},\"keywords\":[\"llm as a judge scoring\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/llm-judge-scoring#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q135305651\"},{\"@id\":\"https://www.wikidata.org/wiki/Q118398\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1496},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - llm as a judge
  - llm evaluation
  - judge bias
  - human calibration
  - opentelemetry
  - agent monitoring
title: "How to set up LLM as a judge scoring you can trust"
---

With LLM as a judge scoring, a model grades an output against a rubric and returns a number on a stated scale. Trust that number only when you parse it against its scale, check it against human ratings, and re-check it after any judge or rubric change. Where a deterministic check can answer, use that and keep the judge for the rest.

A common failure is a mean score that climbs release after release while the agent hasn't improved. Check length first: the [MT-Bench and Chatbot Arena paper](https://arxiv.org/abs/2306.05685) (Zheng et al.) lists verbosity bias among the limitations it examines. Plot score against answer length to see whether longer answers are earning the points.

## When is a judge the right tool?

![Illustration for What is LLM as a judge scoring, and when is a judge the wrong tool?](/blog/llm-judge-scoring/image-1-1b807cc3c5ca.webp)

| Mode | What the judge sees | What it returns |
|---|---|---|
| Pointwise | One answer | A score on its own scale, such as 4 out of 5 |
| Pairwise | Two answers | Which one is better |

Use a judge for open-ended text, for what [Inngest's guide](https://www.inngest.com/docs/agent-evals/guides/llm-judge) calls qualities with "no single right answer", such as helpfulness or conciseness. Word-overlap metrics miss meaning there. The [G-Eval paper](https://arxiv.org/abs/2303.16634) says "Conventional reference-based metrics, such as BLEU and ROUGE, have been shown to have relatively low correlation with human judgments".

Don't use one when a single right answer exists. An observed outcome, such as a refund that was actually issued, beats any opinion about it.

A pairwise ranking assumes transitivity: if A beats B and B beats C, then A beats C. G-Eval refines the pointwise mode by using the probabilities of the output tokens to "take their weighted summation as the final results" ([PDF](https://arxiv.org/pdf/2303.16634)).

## How do you build a judge that rejects bad output?

You need an anchored rubric, JSON output, a strict parser, and a score stored with its scale.

```python
import json
from opentelemetry import trace

SCALE = (1, 5)
RUBRIC = """Grade the answer for helpfulness, 1 to 5.
1 = off topic or wrong.
2 = on topic, misses the main request.
3 = answers the request, with gaps.
4 = answers fully, minor padding.
5 = answers fully and concisely.
Length earns no points.
Reply with JSON only: {"score": <integer>, "rationale": "<one sentence>"}"""

def parse(text):
    try:
        data = json.loads(text)
    except json.JSONDecodeError as e:
        raise ValueError(f"not JSON: {e}")
    if not isinstance(data, dict) or "score" not in data or "rationale" not in data:
        raise ValueError("missing score or rationale")
    s = data["score"]
    if isinstance(s, bool) or not isinstance(s, int) or not SCALE[0] <= s <= SCALE[1]:
        raise ValueError(f"score {s!r} outside {SCALE}")
    return s, data["rationale"]

tracer = trace.get_tracer("judge")

def judge(question, answer):
    prompt = f"{RUBRIC}\n\nQuestion: {question}\nAnswer: {answer}"
    with tracer.start_as_current_span("judge helpfulness") as span:
        text, usage = call_model(prompt)  # your provider call
        span.set_attribute("gen_ai.request.model", JUDGE_MODEL)
        span.set_attribute("gen_ai.usage.input_tokens", usage.input)
        span.set_attribute("gen_ai.usage.output_tokens", usage.output)
        span.set_attribute("judge.prompt", prompt)
        score, why = parse(text)
        span.set_attribute("judge.rationale", why)
        return {"name": "helpfulness", "value": score,
                "scale_min": SCALE[0], "scale_max": SCALE[1]}
```

1. Write one sentence per score level. Leaving levels 2 and 4 undefined is the usual mistake. To test it, judge the same answer twice and expect the same integer.
2. Raise in the parser. Prose around the JSON, a missing `rationale` or a `7` on a 1 to 5 scale should all throw. Defaulting to 3 hides the failure inside your mean.
3. Return the scale with the value. A bare 4 is ambiguous. [mcpd stores both](https://mcpd.sh/docs/evaluation).
4. Export the spans over [OpenTelemetry](https://mcpd.sh/docs/opentelemetry), with your project key as a header:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

The judged run then has `judge helpfulness` as a child span, with the prompt the judge saw, its rationale and its token counts. When a score surprises you, open that span.

If you'd rather not write one, mcpd ships judged scorers such as `answer_relevance` and `faithfulness`. They [need a judge model in the daemon's config](https://mcpd.sh/docs/testing), and each score keeps a link to the judge's own call.

## Which biases skew the score?

The MT-Bench paper examined "position, verbosity, and self-enhancement biases":

1. Verbosity. The judge rewards the longer answer. Record the token length beside every score, and compare means only between answers of similar length.
2. Position, in pairwise mode. The judge favours one slot. Run each pair twice with the order swapped, and count a win only when it holds both ways.
3. Preference for its own model family. Use a judge from a different family than the agent, and record the judge model with the score.

["Evaluating Scoring Bias in LLM-as-a-Judge"](https://link.springer.com/chapter/10.1007/978-981-92-0372-7_2) looks at biases "originating from the scoring prompt itself":

4. Reference answer score. When the prompt shows a reference answer with its score, the judge drifts toward that number. Show the reference text without a score.
5. Rubric order. The order in which the levels are listed changes the score.
6. Score labels. So do the labels on the levels (1 to 5, A to E, words).

To test for the last three, take 40 answers you've already scored, change one thing (reverse the rubric order, say), re-run the judge and compare the two means. A gap larger than your run-to-run noise means the prompt is moving the number. The authors published a dataset, KMdsy/scoring_bias, for the same kind of check.

Store the rubric order, the labels and the judge model with every score, so you can [tell an agent change from a judge change](https://mcpd.sh/docs/testing).

## How do you check the judge against human ratings?

The MT-Bench paper reports that strong judges reach "over 80% agreement, the same level of agreement between humans". That figure comes from their benchmark, so measure your own rubric.

1. Take runs a person has already rated in the review queue, with a spread of good and bad ones.
2. Judge the same runs with one judge model and one rubric version, and put both ratings on the same scale first.
3. Compute agreement. Pearson measures linear fit, and Spearman measures whether the two rank runs in the same order.

```python
from scipy.stats import pearsonr, spearmanr

judge = [0.8, 0.4, 1.0, 0.6, 0.2]   # machine scores, rescaled
human = [0.75, 0.5, 1.0, 0.5, 0.25] # review-queue feedback, rescaled

r, _ = pearsonr(judge, human)
rho, _ = spearmanr(judge, human)
```

4. Set the minimum acceptable `r` and `rho` before you look at the numbers. A floor chosen afterwards only confirms them.
5. Repeat whenever the judge model or the rubric text changes.

With the judge and rubric fixed, a score difference between two versions of your agent comes from the agent.

## How do you run it in production?

Judge a sample of runs, after the response and never inside the user's request. In mcpd, an evaluation rule names the scorers and the share of finished runs to score, and caps the judged calls per minute.

Budget the judge like any other model call. mcpd [prices it at ingest](https://mcpd.sh/docs/cost), and a new judge model missing from the price book shows as unpriced.

Run `no_tool_loop`, `tool_efficiency`, `json_valid` and `cost_budget` on the same runs. Inngest describes a deterministic tool-use check "that costs nothing to run." If those stay flat while the judge mean moves, suspect the judge. Often someone swapped the judge model.

A [monitor](https://mcpd.sh/docs/alerting) on `score_mean`, in the config file of a daemon you run, is evaluated every 60 s and calls your webhook once when the mean crosses your line. It resolves only on a real reading, so a gap in data can't close it. When it fires, open a run that scored lower and read the judge's rationale. If it now penalises terse answers the old judge accepted, re-check the judge against your human-rated sample.

## Frequently asked questions

### When can I trust an LLM judge's score?

When it's parsed against a stated scale, checked against a labelled human sample with Pearson or Spearman correlation, and re-checked whenever the judge model or rubric changes. Until then, use it only as a hint about where to look.

### Does the judge need to write its reasoning before the score?

Ask for the rationale first. [G-Eval](https://arxiv.org/abs/2303.16634) pairs chain-of-thought with form-filling, so the model works through evaluation steps before it fills in the score. Store the rationale with the score.

### Can I send judged runs to mcpd without installing an SDK?

Yes, over plain OTLP.

### What happens to old scores when I change the rubric or the scale?

They keep the scale they were measured on, so compare only like with like. After a change, start a new series and re-judge a fixed sample under both versions.

## Start with one run

Judge one run, open the judge span and read the prompt and rationale. Then label a spread of runs in the review queue and compute agreement before you act on the mean. You can do this on the [hosted version](https://mcpd.sh/app) or on [a daemon you run](https://github.com/loruorg/mcpd).

## Sources

[Judging LLM-as-a-Judge with MT-Bench and Chatbot Arena](https://arxiv.org/abs/2306.05685) · [Evaluation · mcpd](https://mcpd.sh/docs/evaluation) · [Alerting · mcpd](https://mcpd.sh/docs/alerting) · [G-Eval: NLG Evaluation using GPT-4 with Better Human…](https://arxiv.org/abs/2303.16634) · [LLM-as-a-Judge Scoring | AI Eval Scorers - Inngest Docs](https://www.inngest.com/docs/agent-evals/guides/llm-judge) · [Evaluating Scoring Bias in LLM-as-a-Judge - Springer](https://arxiv.org/abs/2506.22316) · [Evaluating Scoring Bias in LLM-as-a-Judge - Springer](https://link.springer.com/chapter/10.1007/978-981-92-0372-7_2) · [emergentmind.com](https://www.emergentmind.com/topics/llm-as-a-judge-scoring).
