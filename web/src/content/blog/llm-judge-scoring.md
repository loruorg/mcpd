---
description: How do you trust LLM as a judge scoring? Parse every score against its scale, compare it with human ratings, and re-check after any change. Start with one run.
faq:
  - answer: You can trust a judge score when it is parsed against a stated scale, checked for agreement with a labelled human sample using Pearson or Spearman correlation, and re-checked whenever the judge model or rubric changes. Until those checks are in place, the score is a signal.
    question: "When can I trust an LLM judge's score?"
  - answer: The judge should write its rationale before the score. G-Eval pairs chain-of-thought with a form-filling paradigm, so the model works through evaluation steps before it fills in the score. Store the rationale, so a surprising score has an explanation you can read.
    question: Does the judge need to write its reasoning before the score?
  - answer: "You can send judged runs to mcpd over plain OTLP without an SDK. Set the endpoint variable OTEL_EXPORTER_OTLP_ENDPOINT to https://api.mcpd.sh and the protocol variable OTEL_EXPORTER_OTLP_PROTOCOL to http/json, and use a key from your project. The OpenTelemetry docs on mcpd.sh describe the setup."
    question: Can I send judged runs to mcpd without installing an SDK?
  - answer: Old scores keep the scale they were measured on, so compare only like with like. After a change to the rubric or scale, start a new series and re-judge a fixed sample under both versions before you read a trend across the boundary.
    question: What happens to old scores when I change the rubric or the scale?
image: /blog/llm-judge-scoring/featured-ff315f1c0fdb.webp
image_alt: Illustration for How to set up LLM as a judge scoring you can trust
publishDate: "2026-12-12"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/llm-judge-scoring#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q742736\",\"@type\":\"Thing\",\"description\":\"partiality that prevents objective or alternative consideration of an issue or situation\",\"name\":\"Bias\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Bias\",\"https://www.wikidata.org/wiki/Q742736\",\"https://www.google.com/search?kgmid=/m/0b56z\"]}],\"datePublished\":\"2026-12-12\",\"description\":\"How do you trust LLM as a judge scoring? Parse every score against its scale, compare it with human ratings, and re-check after any change. Start with one run.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can trust a judge score when it is parsed against a stated scale, checked for agreement with a labelled human sample using Pearson or Spearman correlation, and re-checked whenever the judge model or rubric changes. Until those checks are in place, the score is a signal.\"},\"name\":\"When can I trust an LLM judge's score?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The judge should write its rationale before the score. G-Eval pairs chain-of-thought with a form-filling paradigm, so the model works through evaluation steps before it fills in the score. Store the rationale, so a surprising score has an explanation you can read.\"},\"name\":\"Does the judge need to write its reasoning before the score?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can send judged runs to mcpd over plain OTLP without an SDK. Set the endpoint variable OTEL_EXPORTER_OTLP_ENDPOINT to https://api.mcpd.sh and the protocol variable OTEL_EXPORTER_OTLP_PROTOCOL to http/json, and use a key from your project. The OpenTelemetry docs on mcpd.sh describe the setup.\"},\"name\":\"Can I send judged runs to mcpd without installing an SDK?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Old scores keep the scale they were measured on, so compare only like with like. After a change to the rubric or scale, start a new series and re-judge a fixed sample under both versions before you read a trend across the boundary.\"},\"name\":\"What happens to old scores when I change the rubric or the scale?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q135305651\",\"@type\":\"Thing\",\"description\":\"prompt technique for AI models\",\"name\":\"chain-of-thought prompting\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q135305651\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q118398\",\"@type\":\"Thing\",\"description\":\"online digital archive for electronic preprints of scientific papers\",\"name\":\"ArXiv\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ArXiv\",\"https://www.wikidata.org/wiki/Q118398\",\"https://www.google.com/search?kgmid=/m/09nzd\"]}],\"name\":\"How to set up LLM as a judge scoring you can trust\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/1cofgCjd4ltI8oloQw_RmyNYUpmpqbBC.webp\"},\"url\":\"https://mcpd.sh/blog/llm-judge-scoring\"},{\"@id\":\"https://mcpd.sh/blog/llm-judge-scoring#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q742736\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Judging LLM-as-a-Judge with MT-Bench and Chatbot Arena\",\"url\":\"https://arxiv.org/abs/2306.05685\"},{\"@type\":\"CreativeWork\",\"name\":\"Evaluation · mcpd\",\"url\":\"https://mcpd.sh/docs/evaluation\"},{\"@type\":\"CreativeWork\",\"name\":\"Alerting · mcpd\",\"url\":\"https://mcpd.sh/docs/alerting\"},{\"@type\":\"CreativeWork\",\"name\":\"G-Eval: NLG Evaluation using GPT-4 with Better Human Alignment\",\"url\":\"https://arxiv.org/abs/2303.16634\"},{\"@type\":\"CreativeWork\",\"name\":\"G-Eval: NLG Evaluation using GPT-4 with Better Human Alignment\",\"url\":\"https://arxiv.org/pdf/2303.16634\"},{\"@type\":\"CreativeWork\",\"name\":\"LLM-as-a-Judge Scoring | AI Eval Scorers - Inngest Docs\",\"url\":\"https://www.inngest.com/docs/agent-evals/guides/llm-judge\"},{\"@type\":\"CreativeWork\",\"name\":\"Evaluating Scoring Bias in LLM-as-a-Judge - Springer\",\"url\":\"https://arxiv.org/abs/2506.22316\"},{\"@type\":\"CreativeWork\",\"name\":\"Evaluating Scoring Bias in LLM-as-a-Judge - Springer\",\"url\":\"https://link.springer.com/chapter/10.1007/978-981-92-0372-7_2\"},{\"@type\":\"CreativeWork\",\"name\":\"Regression testing · mcpd\",\"url\":\"https://mcpd.sh/docs/testing\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"url\":\"https://www.emergentmind.com/topics/llm-as-a-judge-scoring\"}],\"dateModified\":\"2026-12-12\",\"datePublished\":\"2026-12-12\",\"description\":\"How do you trust LLM as a judge scoring? Parse every score against its scale, compare it with human ratings, and re-check after any change. Start with one run.\",\"headline\":\"How to set up LLM as a judge scoring you can trust\",\"image\":\"https://api.birchseek.com/m/1cofgCjd4ltI8oloQw_RmyNYUpmpqbBC.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/llm-judge-scoring#webpage\"},\"keywords\":[\"llm as a judge scoring\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/llm-judge-scoring#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q135305651\"},{\"@id\":\"https://www.wikidata.org/wiki/Q118398\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":2238},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - llm as a judge
  - llm evaluation
  - judge bias
  - human calibration
  - opentelemetry
  - agent monitoring
title: How to set up LLM as a judge scoring you can trust
---

**LLM as a judge scoring means a model grades an output against a rubric and returns a number on a stated scale. You can trust that number only when you parse it against its scale, check it against human ratings, and re-check it after any judge or rubric change. Where a deterministic check can answer, run it first and keep the judge for the rest.**

Your LLM as a judge scoring dashboard shows the mean climbing release after release, but the agent hasn't improved. Check length first: the [MT-Bench and Chatbot Arena judge paper](https://arxiv.org/abs/2306.05685) (Zheng et al.) lists verbosity bias among the limitations it examines. Plot score against answer length to see whether longer answers are earning the points.

You'll be able to build a judge that rejects malformed output, test it against human ratings, and follow any surprising score back to the prompt and rationale the judge saw, because the judge's own model call is a span on the run.

> **Key Takeaways**
> - A score must carry its scale: a 4 means little until you know it was out of 5, so [mcpd stores both](https://mcpd.sh/docs/evaluation).
> - Machine scores and human feedback stay two signals. mcpd never averages one into the other.
> - A `score_mean` monitor resolves only on a real reading, so a gap in data can't close an alert ([mcpd alerting](https://mcpd.sh/docs/alerting)).

## What is LLM as a judge scoring, and when is a judge the wrong tool?

LLM as a judge scoring prompts a model to grade another model's output against a rubric and return a number on a stated scale, and it is the wrong tool wherever a deterministic check can give the answer. It suits open-ended text, and it needs validation against human ratings before you rely on it.

![Illustration for What is LLM as a judge scoring, and when is a judge the wrong tool?](/blog/llm-judge-scoring/image-1-1b807cc3c5ca.webp)

| Mode | What the judge sees | What it returns |
|---|---|---|
| Pointwise | One answer | A score on its own scale, such as 4 out of 5 |
| Pairwise | Two answers | Which one is better |

A pairwise ranking relies on transitivity: if A beats B and B beats C, the ranking assumes A beats C.

The judge exists because word-overlap metrics miss meaning. The [G-Eval paper](https://arxiv.org/abs/2303.16634) says that "Conventional reference-based metrics, such as BLEU and ROUGE, have been shown to have relatively low correlation with human judgments".

G-Eval also changes how the number is read. Its scoring step uses the probabilities of the output tokens to "take their weighted summation as the final results" ([G-Eval PDF](https://arxiv.org/pdf/2303.16634)), rather than the single most likely number.

A judge isn't the right tool when a single right answer exists. An observed outcome, such as a refund that was actually issued, beats any opinion about it.

Keep the judge for what Inngest describes as qualities with "no single right answer", such as helpfulness or conciseness. Judges carry their own biases, so record the result as a score on the run, as described in [mcpd's concepts guide](https://www.inngest.com/docs/agent-evals/guides/llm-judge).

## How do you build an LLM as a judge scoring step that rejects bad output?

A judge step that rejects bad output has four parts: an anchored rubric, JSON output, a strict parser, and a score stored with its scale. The [Inngest LLM judge guide](https://www.inngest.com/docs/agent-evals/guides/llm-judge) follows the same rubric-and-score pattern, where the judge "returns a 0 to 1 verdict". This Python version adds validation and keeps the scale beside the value.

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

1. Write one sentence per score level. Anchors stop the judge from drifting between runs, and leaving levels 2 and 4 undefined is the usual mistake. To test it, judge the same answer twice: both calls should return the same integer.
2. Raise in the parser. Prose around the JSON, a missing `rationale` or a `7` on a 1 to 5 scale all throw. Catching the error and defaulting to 3 hides the failure inside your mean. To test it, feed in `{"score": 7}` and expect an exception.

Then make the score easy to audit.

3. Return the scale with the value. A bare 4 is ambiguous, so the dict carries `scale_min` and `scale_max`, and every stored score reads "4 of 1 to 5".
4. Export the spans over OpenTelemetry. The [OpenTelemetry route](https://mcpd.sh/docs/opentelemetry) needs no SDK: set these variables and pass a key from your project as an OTLP header.

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

The judged run then appears with `judge helpfulness` as a child span, carrying the prompt the judge saw, its rationale and its token counts. A surprising 2 traces back to that prompt.

## Which biases skew LLM as a judge scoring, and what counters each?

Six biases skew a judge's score, and each has a check you can run: three come from how answers are compared or graded, three from the scoring prompt itself. The [MT-Bench and Chatbot Arena paper](https://arxiv.org/abs/2306.05685) by Zheng et al. examined "position, verbosity, and self-enhancement biases".

A separate paper, ["Evaluating Scoring Bias in LLM-as-a-Judge"](https://link.springer.com/chapter/10.1007/978-981-92-0372-7_2), shifts the focus to biases "originating from the scoring prompt itself".

1. Verbosity. The judge rewards the longer answer even when it isn't better. Record the token length beside every score, and compare means only between answers of similar length.
2. Position (pairwise only). The judge favours whichever answer sits in a particular slot. Run each pair twice with the order swapped, and count a win only when it holds both ways. A pointwise score has no second answer, so this bias doesn't apply to it.
3. Preference for its own model family. The judge favours text its own family wrote. Use a judge from a different family than the agent, and keep the judge model name in the score's metadata.
The other three come from the scoring prompt itself.

4. Reference answer score bias. When the prompt shows a reference answer together with its score, the judge's own score drifts toward that number. Re-run a sample with the reference score changed, and show the reference text without a score if the means differ.
5. Rubric order bias. The order in which the score levels are listed changes the score. Reverse the rubric on a sample and compare the means.
6. Score ID bias. The labels attached to the levels (1 to 5, A to E, words) change the score. Re-run a sample with different labels, map them back to one scale, and compare.

Take 40 answers you've already scored, reverse the rubric order, re-run the judge and compare the two means. A gap larger than your run-to-run noise means the prompt is moving the number. The authors of the scoring-bias paper published a dataset at [KMdsy/scoring_bias](https://link.springer.com/chapter/10.1007/978-981-92-0372-7_2) you can use to try the same checks.

Store the rubric order, the score labels and the judge model with every score. A change in any of them then shows up in the record, and [version comparisons with a fixed judge](https://mcpd.sh/docs/testing) tell an agent change from a prompt change.

## How do you check LLM as a judge scoring against human ratings?

A judge is calibrated when its scores track human ratings of the same runs, which you check by pairing the two and computing a correlation. The [MT-Bench and Chatbot Arena paper](https://arxiv.org/abs/2306.05685) by Zheng et al. reports that strong judges reach "over 80% agreement, the same level of agreement between humans". That figure comes from their benchmark, so measure your own rubric.

1. Draw a labelled sample. Take runs a person has already rated in the review queue, with a spread of good and bad ones. A sample of only good runs can't show whether the judge separates them.
2. Judge the same runs. Use one judge model and one rubric version, and put both ratings on the same scale first. Mixing a 1 to 5 human rating with a 0 to 1 score gives a meaningless correlation.
3. Compute agreement. Pearson measures linear fit; Spearman measures whether the two rank runs in the same order.

```python
from scipy.stats import pearsonr, spearmanr

judge = [0.8, 0.4, 1.0, 0.6, 0.2]   # machine scores, rescaled
human = [0.75, 0.5, 1.0, 0.5, 0.25] # review-queue feedback, rescaled

r, _ = pearsonr(judge, human)
rho, _ = spearmanr(judge, human)
```

4. Set a floor before you look. Pick the minimum acceptable `r` and `rho`, and record them with the judge model id and a rubric version. A floor chosen after seeing the numbers only confirms them.
5. Re-run on every change. Repeat steps 1 to 3 whenever the judge model or the rubric text changes, because a score that moves after a model swap reflects the judge.

For agent changes, build a dataset from production runs and compare two versions in an experiment, as the [regression testing docs](https://mcpd.sh/docs/testing) describe. With the judge model and rubric held fixed, a score difference comes from the agent.

## How do you run LLM as a judge scoring in production without judging every run?

Running a judge in production means scoring a sample of runs, budgeting the judge call like any other model call, and watching the mean score with a monitor. The failure to plan for: the mean score drops overnight, nobody changed the agent, and someone swapped the judge model.

Choose which runs the judge sees, such as a ratio of all runs or only the failed ones. Cost and latency then grow with the sample instead of with traffic. Run the judge after the agent's response, never inside the user's request.

The judge's call is a span with its prompt, its rationale and its cost. Cost is priced once at ingest from the price book, and per the [mcpd cost docs](https://mcpd.sh/docs/cost), "An unknown model has no cost, not a cost of zero." A new judge model missing from the book shows as unpriced.

Show `no_tool_loop`, `tool_efficiency`, `json_valid` and `cost_budget` in the same view as the judge score. The [Inngest guide](https://www.inngest.com/docs/agent-evals/guides/llm-judge) describes a deterministic tool-use check "that costs nothing to run." If those scorers stay flat while the judge mean moves, the agent didn't change.

Define a `score_mean` monitor on the judge score. [mcpd evaluates monitors](https://mcpd.sh/docs/alerting) every 60 s, and they "latch, fire once, resolve only on a real reading" and call your webhook.

When the monitor fires and the deterministic scorers are flat, suspect the judge. Search by what the model said to open a run that scored lower, then open its judge span. If the rationale now penalises terse answers the old judge accepted, re-check the judge against your human-rated sample.

To try this on your own runs, [start free on the hosted version](https://mcpd.sh/app) and send spans to the OpenTelemetry endpoint.

## Frequently asked questions

### When can I trust an LLM judge's score?

A judge score is trustworthy when it's parsed against a stated scale, checked for agreement with a labelled human sample using Pearson or Spearman correlation, and re-checked whenever the judge model or rubric changes. Until then, it's only a signal to investigate.

### Does the judge need to write its reasoning before the score?

Ask for the rationale first. [G-Eval](https://arxiv.org/abs/2303.16634) pairs chain-of-thought with a form-filling paradigm, so the model works through evaluation steps before it fills in the score. Store the rationale, so a surprising score has an explanation you can read.

### Can I send judged runs to mcpd without installing an SDK?

You can send them over plain OTLP.

### What happens to old scores when I change the rubric or the scale?

Old scores keep the scale they were measured on, so compare only like with like. After a change, start a new series and re-judge a fixed sample under both versions before you read a trend across the boundary.

## Start scoring your own agent runs with a judge you can audit

Start with one run. Point your OpenTelemetry exporter at `https://api.mcpd.sh`, send the run with its `gen_ai.*` attributes, and attach a score parsed against its scale, so a 4 is stored as 4 out of 5. Then open the judge span behind that score and read the prompt the judge saw and the rationale it returned.

Next:

- Add the deterministic scorers to the same runs.
- Label a spread of runs in the review queue.
- Compute agreement against your floor.
- Once the judge passes, define a `score_mean` monitor on it.

You can run it on the hosted version or build it from source at [github.com/loruorg/mcpd](https://github.com/loruorg/mcpd).

## Sources

[Judging LLM-as-a-Judge with MT-Bench and Chatbot Arena](https://arxiv.org/abs/2306.05685) · [Evaluation · mcpd](https://mcpd.sh/docs/evaluation) · [Alerting · mcpd](https://mcpd.sh/docs/alerting) · [G-Eval: NLG Evaluation using GPT-4 with Better Human…](https://arxiv.org/abs/2303.16634) · [LLM-as-a-Judge Scoring | AI Eval Scorers - Inngest Docs](https://www.inngest.com/docs/agent-evals/guides/llm-judge) · [Evaluating Scoring Bias in LLM-as-a-Judge - Springer](https://arxiv.org/abs/2506.22316) · [Evaluating Scoring Bias in LLM-as-a-Judge - Springer](https://link.springer.com/chapter/10.1007/978-981-92-0372-7_2) · [emergentmind.com](https://www.emergentmind.com/topics/llm-as-a-judge-scoring). Every other source is linked where the article cites it.
