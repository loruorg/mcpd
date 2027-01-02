---
description: "An LLM evaluation dataset is a frozen set of cases from your own production runs, each with input, expected behaviour and metadata. How to build one."
faq:
  - answer: "A benchmark such as GSM8K or MMLU measures a model on a fixed public task (see the llm_benchmarks collection). An evaluation dataset measures your application on cases from your real inputs."
    question: "What is the difference between an LLM evaluation dataset and a benchmark?"
  - answer: "No published figure fits every application. Start with the failures you have seen plus a sample of ordinary traffic, then add one case for each new failure."
    question: "How many rows does an LLM evaluation dataset need?"
  - answer: "No. The MT-bench and Chatbot Arena study names position, verbosity and self-enhancement biases, so check a judge against human labels before you rely on it, and keep the two signals separate."
    question: "Can an LLM judge replace human review?"
  - answer: "Yes. In mcpd, redaction runs before storage, so a case captured from those runs holds only the masked or dropped values."
    question: "Can I build a dataset without storing customer data?"
  - answer: "Not for the hosted version. Point any OpenTelemetry exporter at https://api.mcpd.sh with a project key. To run mcpd yourself, use the image ghcr.io/loruorg/mcpd. The quickstart covers both."
    question: "Do I need to install anything to start?"
image: /blog/llm-evaluation-dataset/featured-638bd46fa433.webp
image_alt: "Illustration for LLM evaluation dataset: Build one from real runs"
publishDate: "2026-10-31"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/llm-evaluation-dataset#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1172284\",\"@type\":\"Thing\",\"description\":\"collection of data, publication type\",\"name\":\"Data set\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Data_set\",\"https://www.wikidata.org/wiki/Q1172284\",\"https://www.google.com/search?kgmid=/m/02cck\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q115305900\",\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q123721276\",\"@type\":\"Thing\",\"description\":\"language understanding across multiple domains\",\"name\":\"MMLU\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MMLU\",\"https://www.wikidata.org/wiki/Q123721276\"]}],\"dateModified\":\"2027-01-02\",\"datePublished\":\"2026-10-31\",\"description\":\"An LLM evaluation dataset is a frozen set of cases from your own production runs, each with input, expected behaviour and metadata. How to build one.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"A benchmark such as GSM8K or MMLU measures a model on a fixed public task (see the llm_benchmarks collection). An evaluation dataset measures your application on cases from your real inputs.\"},\"name\":\"What is the difference between an LLM evaluation dataset and a benchmark?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No published figure fits every application. Start with the failures you have seen plus a sample of ordinary traffic, then add one case for each new failure.\"},\"name\":\"How many rows does an LLM evaluation dataset need?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. The MT-bench and Chatbot Arena study names position, verbosity and self-enhancement biases, so check a judge against human labels before you rely on it, and keep the two signals separate.\"},\"name\":\"Can an LLM judge replace human review?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes. In mcpd, redaction runs before storage, so a case captured from those runs holds only the masked or dropped values.\"},\"name\":\"Can I build a dataset without storing customer data?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Not for the hosted version. Point any OpenTelemetry exporter at https://api.mcpd.sh with a project key. To run mcpd yourself, use the image ghcr.io/loruorg/mcpd. The quickstart covers both.\"},\"name\":\"Do I need to install anything to start?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1156402\",\"@type\":\"Thing\",\"description\":\"type of thought and capacity of consciously making sense of things, applying logic, and adapting or justifying practices, institutions, and beliefs based on new or existing information\",\"name\":\"Reasoning\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Reasoning\",\"https://www.wikidata.org/wiki/Q1156402\",\"https://www.google.com/search?kgmid=/g/121v7773\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q134468621\",\"@type\":\"Thing\",\"description\":\"use of large language models as automated evaluators\",\"name\":\"LLM-as-a-Judge\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LLM-as-a-Judge\",\"https://www.wikidata.org/wiki/Q134468621\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q121360456\",\"@type\":\"Thing\",\"description\":\"grade school math question-answering dataset\",\"name\":\"GSM8K\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q121360456\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q870780\",\"@type\":\"Thing\",\"description\":\"program or set of instructions that simulates conversation with humans\",\"name\":\"Chatbot\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Chatbot\",\"https://www.wikidata.org/wiki/Q870780\",\"https://www.google.com/search?kgmid=/m/01305y\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q79798\",\"@type\":\"Thing\",\"description\":\"use of software for language translation\",\"name\":\"Machine translation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Machine_translation\",\"https://www.wikidata.org/wiki/Q79798\",\"https://www.google.com/search?kgmid=/m/050ls\"]}],\"name\":\"LLM evaluation dataset: Build one from real runs\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/z-4oZ2S_miIh1ihx7DByRvwYZAKlgT76.webp\"},\"url\":\"https://mcpd.sh/blog/llm-evaluation-dataset\"},{\"@id\":\"https://mcpd.sh/blog/llm-evaluation-dataset#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1172284\"},{\"@id\":\"https://www.wikidata.org/wiki/Q115305900\"},{\"@id\":\"https://www.wikidata.org/wiki/Q123721276\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Measuring Massive Multitask Language Understanding\",\"url\":\"https://arxiv.org/abs/2009.03300\"},{\"@type\":\"CreativeWork\",\"name\":\"cais/mmlu · Datasets at Hugging Face\",\"url\":\"https://huggingface.co/datasets/cais/mmlu\"},{\"@type\":\"CreativeWork\",\"name\":\"Evaluating Large Language Models Trained on Code\",\"url\":\"https://arxiv.org/abs/2107.03374\"},{\"@type\":\"CreativeWork\",\"name\":\"Datasets | DeepEval - The LLM Evaluation Framework\",\"url\":\"https://deepeval.com/docs/evaluation-datasets\"},{\"@type\":\"CreativeWork\",\"name\":\"Training Verifiers to Solve Math Word Problems\",\"url\":\"https://arxiv.org/abs/2110.14168\"},{\"@type\":\"CreativeWork\",\"name\":\"openai/gsm8k · Datasets at Hugging Face\",\"url\":\"https://huggingface.co/datasets/openai/gsm8k\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh\"},{\"@type\":\"CreativeWork\",\"name\":\"Scores and feedback · mcpd\",\"url\":\"https://mcpd.sh/docs/evaluation\"},{\"@type\":\"CreativeWork\",\"name\":\"Judging LLM-as-a-Judge with MT-Bench and Chatbot Arena\",\"url\":\"https://arxiv.org/abs/2306.05685\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"Prompts · mcpd\",\"url\":\"https://mcpd.sh/docs/prompts\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd security documentation\",\"url\":\"https://mcpd.sh/docs/security\"},{\"@type\":\"CreativeWork\",\"name\":\"GitHub - leobeeson/llm_benchmarks: A collection of benchmarks and datasets for evaluating LLM\",\"url\":\"https://github.com/leobeeson/llm_benchmarks\"}],\"dateModified\":\"2027-01-02\",\"datePublished\":\"2026-10-31\",\"description\":\"An LLM evaluation dataset is a frozen set of cases from your own production runs, each with input, expected behaviour and metadata. How to build one.\",\"headline\":\"LLM evaluation dataset: Build one from real runs\",\"image\":\"https://api.birchseek.com/m/z-4oZ2S_miIh1ihx7DByRvwYZAKlgT76.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/llm-evaluation-dataset#webpage\"},\"keywords\":[\"llm evaluation dataset\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/llm-evaluation-dataset#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1156402\"},{\"@id\":\"https://www.wikidata.org/wiki/Q364\"},{\"@id\":\"https://www.wikidata.org/wiki/Q134468621\"},{\"@id\":\"https://www.wikidata.org/wiki/Q121360456\"},{\"@id\":\"https://www.wikidata.org/wiki/Q870780\"},{\"@id\":\"https://www.wikidata.org/wiki/Q79798\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1606},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology company, a subsidiary of Alphabet Inc.\",\"name\":\"Google\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Google\",\"https://www.wikidata.org/wiki/Q95\",\"https://www.google.com/search?kgmid=/m/045c7b\"]},{\"@type\":\"Thing\",\"description\":\"defined sequence of activities of an organizational entity, enabled by the systematic organization of resources into processes that transform materials, provide services, or process information\",\"name\":\"Workflow\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Workflow\",\"https://www.wikidata.org/wiki/Q627335\",\"https://www.google.com/search?kgmid=/m/0k5rb\"]},{\"@type\":\"Thing\",\"description\":\"French AI company\",\"name\":\"Mistral AI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Mistral_AI\",\"https://www.wikidata.org/wiki/Q119718658\",\"https://www.google.com/search?kgmid=/g/11kqf7g_rz\"]},{\"@type\":\"Thing\",\"description\":\"collection of data, publication type\",\"name\":\"Data set\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Data_set\",\"https://www.wikidata.org/wiki/Q1172284\",\"https://www.google.com/search?kgmid=/m/02cck\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"benchmark in natural language understanding\",\"name\":\"General Language Understanding Evaluation benchmark\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q64711428\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"large language model company\",\"name\":\"LlamaIndex\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LlamaIndex\",\"https://www.wikidata.org/wiki/Q125446413\"]},{\"@type\":\"Thing\",\"description\":\"Chinese artificial intelligence company\",\"name\":\"DeepSeek\",\"sameAs\":[\"https://en.wikipedia.org/wiki/DeepSeek\",\"https://www.wikidata.org/wiki/Q131577453\",\"https://www.google.com/search?kgmid=/g/11wvrb0s91\"]},{\"@type\":\"Thing\",\"description\":\"language understanding across multiple domains\",\"name\":\"MMLU\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MMLU\",\"https://www.wikidata.org/wiki/Q123721276\"]},{\"@type\":\"Thing\",\"description\":\"family of multimodal artificial intelligence models developed by OpenAI\",\"name\":\"GPT-4o\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GPT-4o\",\"https://www.wikidata.org/wiki/Q125919502\",\"https://www.google.com/search?kgmid=/g/11vxhg1zhp\"]},{\"@type\":\"Thing\",\"description\":\"family of large language models developed by OpenAI\",\"name\":\"GPT-5\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GPT-5\",\"https://www.wikidata.org/wiki/Q135297698\"]},{\"@type\":\"Thing\",\"description\":\"a lightweight markup language with plain-text formatting syntax that is popularly used\",\"name\":\"Markdown\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Markdown\",\"https://www.wikidata.org/wiki/Q1193600\",\"https://www.google.com/search?kgmid=/m/0jt0gkj\"]},{\"@type\":\"Thing\",\"description\":\"data and measurements transferred from a remote location to receiving equipment for monitoring\",\"name\":\"Telemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Telemetry\",\"https://www.wikidata.org/wiki/Q209867\",\"https://www.google.com/search?kgmid=/g/121m7wmb\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - llm evaluation
  - evaluation dataset
  - ai agents
  - llm-as-judge
  - regression testing
  - observability
title: "LLM evaluation dataset: Build one from real runs"
updatedDate: "2027-01-02"
---

An LLM evaluation dataset is a frozen set of cases recorded from your own production runs. Each row holds an input, an expected behaviour or reference answer, and metadata. You use it for regression checks and to compare versions, and you score it with deterministic checks, a judge model and human review, kept as separate signals.

You need one when you change a prompt or swap a model and the agent starts answering differently. A public benchmark or a hand-written list of questions can't tell you whether the change helped, because neither contains your users' traffic.

## How is it different from a benchmark?

![Illustration for What is an LLM evaluation dataset, and how is it different from a benchmark?](/blog/llm-evaluation-dataset/image-1-731aabd41222.webp)

A benchmark tests a model on a public task its authors chose. The [GSM8K paper](https://arxiv.org/abs/2110.14168) introduces "a dataset of 8.5K high quality linguistically diverse grade school math word problems" ([`openai/gsm8k`](https://huggingface.co/datasets/openai/gsm8k)). The [MMLU paper](https://arxiv.org/abs/2009.03300) describes a test that "covers 57 tasks including elementary mathematics, US history, computer science, law, and more" ([`cais/mmlu`](https://huggingface.co/datasets/cais/mmlu)). [HumanEval](https://arxiv.org/abs/2107.03374) was built "to measure functional correctness for synthesizing programs from docstrings". None of them can tell you whether your support agent still refuses out-of-policy refunds after a prompt edit.

Your own dataset can, because each row comes from a run of that agent:

- The input is what the application received. For an agent it can be a whole conversation.
- The expectation is a reference answer or a behaviour, such as "calls the refund tool once".
- The metadata holds the source run id, the date, tags, and the model and prompt version, so you can go back to the original run.

Libraries name the parts differently. The [deepeval documentation](https://deepeval.com/docs/evaluation-datasets) says: "an evaluation dataset, or just dataset, is a collection of goldens. A golden is a precursor to a test case."

## How do you build one from production traffic?

1. Send runs to mcpd, on the [hosted version](https://mcpd.sh/app) or a daemon you run, with a project key as described on the [OpenTelemetry docs page](https://mcpd.sh/docs/opentelemetry). Any framework that exports OpenTelemetry spans works.

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

2. Turn on redaction before you collect anything. [mcpd redacts before the write](https://mcpd.sh/docs/privacy), "because a secret deleted afterwards was still written down."
3. Pick runs by signal: errors, user complaints, low scores, surprising cost or latency. Add a sample of ordinary runs too. A dataset made only of failures can't show whether a change broke the cases that already worked.
4. To find the run behind a complaint, [search by what the model said](https://mcpd.sh). Paste the odd phrase and open the match.
5. Read the prompt, the completion and any tool calls in the [run](https://mcpd.sh/docs/runs), and write down what a correct answer would have been.
6. Capture the run into a dataset. The case keeps the input and a pointer to the source run. mcpd doesn't record the run's own answer as the expected one unless you ask it to, since the runs worth capturing are often the ones that went wrong.

Take a refund agent that calls the same lookup tool again and again. A user complains, you search for a phrase the model produced, and the run shows the repeated calls. Once it is a case, any prompt or model version that still loops on it fails.

## Which scoring method fits?

| | Deterministic checks | Judge model | Human review |
| --- | --- | --- | --- |
| Example checks | `exact_match`, `contains`, `json_valid`, `latency_budget`, `cost_budget`, `answered`, `no_errors` | A rubric for open-ended quality | A reviewer reads the run in the queue |
| Signal produced | Score | Score | Feedback |
| Question answered | Did the run obey a stated rule? | Is the answer good, by this rubric? | Would a person accept this? |
| Applies when | You can write the rule down | The answer is free text | Calibrating the judge, settling disagreements |
| Failure mode | Blind to anything outside the rule | Judge bias | Slow, limited by reviewer time |

Start with the rules you can state as a condition. They return the same result every time and cost nothing in model calls.

Use a judge for what rules can't cover, such as whether a summary is faithful. Zheng et al., in the [MT-bench and Chatbot Arena paper](https://arxiv.org/abs/2306.05685), examined "position, verbosity, and self-enhancement biases, as well as limited reasoning ability", and also report that strong judges such as GPT-4 "can match both controlled and crowdsourced human preferences well, achieving over 80% agreement, the same level of agreement between humans." That was measured on their tasks, so [check the judge against human labels](https://mcpd.sh/blog/llm-judge-scoring) on yours.

Use people to calibrate the judge and to rule on disagreements. Don't average the two signals. If a judge gives a case 0.9 and reviewers give it 0.4, a merged 0.65 looks mediocre, when the finding is that they disagree. Keep the scale with every score too, since 0.7 on a 0 to 1 scale differs from 7 on a 10-point one.

## How do you evaluate an agent, not only its final answer?

An agent can reach the right answer by a wasteful or unsafe route, so check the route as well. The case comes from a recorded run, and a new version of the agent produces a run with the same kind of spans:

1. Tool calls: which tool ran, how many times and with which arguments.
2. Retrieval: what was returned, and whether the answer used it. A judge or a reviewer reads the retrieved documents against the completion.
3. Loops: the [`no_tool_loop` scorer](https://mcpd.sh/docs/evaluation) checks for a tool called twice with the same input.
4. [Cost](https://mcpd.sh/docs/cost), priced per step at ingest. A model without a price has no cost, so a missing rate doesn't read as a free run.

Suppose a support agent answers a refund question correctly but calls an order-lookup tool far more often than it should. `exact_match` on the answer passes. A cap on tool calls fails.

## How do you keep it useful over time?

1. Take cases from failures, surprising runs and ordinary traffic, or the dataset only measures your last incident.
2. Tag cases by failure type and read scores per tag. When one type dominates, the overall score hides regressions elsewhere.
3. Give every case an expected behaviour. Settle disagreements about it through a review queue.
4. Freeze each version and add new cases as a new version, so two experiments compare like with like.
5. Link prompt versions through [mcpd prompts](https://mcpd.sh/docs/prompts), so you can tell a prompt change from a dataset change.
6. Retire cases for features that no longer exist.
7. Re-check the judge against human review on a sample. One that drifts from your reviewers still produces confident numbers.

## How do you keep personal data out of it?

Production runs carry customer messages, email addresses and API keys pasted into prompts. Redact each run before it is stored, and the dataset built from it never holds them. mcpd has four modes: `drop` removes the field, `mask` replaces it with a placeholder, `partial` keeps a fragment, and `hash` gives the same token for the same input, so you can still group cases by customer.

A captured case is a copy, so the retention period on your traces doesn't expire it. An erasure request about a person does reach it: mcpd empties cases captured from that person's runs and tells you which datasets they were in.

A daemon you run sends nothing anywhere by default. The [security documentation](https://mcpd.sh/docs/security) covers the controls.

## How do you turn one bad run into a monitored check?

1. Find the run and read it.
2. Add it to a dataset, with the expected behaviour in your own words. A copied bad answer would pass forever.
3. Attach [deterministic scorers](https://mcpd.sh/blog/deterministic-scorers-llm-output) such as `contains` or `json_valid`, and a judge only for open-ended quality.
4. Run the dataset against the old and the new version, with one difference between them, and compare the scores.
5. Put a [monitor](https://mcpd.sh/docs/alerting) on the mean of that score for production runs, with the threshold from the passing version. Monitors go in the config file of a daemon you run.

You're done when the original complaint is a case that fails on the old version and passes on the new one. The [testing guide](https://mcpd.sh/docs/testing) covers each step.

## Frequently asked questions

### What is the difference between an LLM evaluation dataset and a benchmark?

A benchmark such as GSM8K or MMLU measures a model on a fixed public task (see the [llm_benchmarks collection](https://github.com/leobeeson/llm_benchmarks)). An evaluation dataset measures your application on cases from your real inputs.

### How many rows does an LLM evaluation dataset need?

No published figure fits every application. Start with the failures you have seen plus a sample of ordinary traffic, then add one case for each new failure.

### Can an LLM judge replace human review?

No. The [MT-bench and Chatbot Arena study](https://arxiv.org/abs/2306.05685) names position, verbosity and self-enhancement biases, so check a judge against human labels before you rely on it, and keep the two signals separate.

### Can I build a dataset without storing customer data?

Yes. In mcpd, [redaction runs before storage](https://mcpd.sh/docs/privacy), so a case captured from those runs holds only the masked or dropped values.

### Do I need to install anything to start?

Not for the hosted version. Point any OpenTelemetry exporter at https://api.mcpd.sh with a project key. To run mcpd yourself, use the image `ghcr.io/loruorg/mcpd`. The [quickstart](https://mcpd.sh/docs/quickstart) covers both.

## Sources

[Training Verifiers to Solve Math Word Problems](https://arxiv.org/abs/2110.14168) · [openai/gsm8k · Datasets at Hugging Face](https://huggingface.co/datasets/openai/gsm8k) · [Measuring Massive Multitask Language Understanding](https://arxiv.org/abs/2009.03300) · [cais/mmlu · Datasets at Hugging Face](https://huggingface.co/datasets/cais/mmlu) · [Datasets | DeepEval - The LLM Evaluation Framework](https://deepeval.com/docs/evaluation-datasets) · [Privacy · mcpd](https://mcpd.sh/docs/privacy) · [Judging LLM-as-a-Judge with MT-Bench and Chatbot Arena](https://arxiv.org/abs/2306.05685) · [Scores and feedback · mcpd](https://mcpd.sh/docs/evaluation).
