---
description: "Durable workflow debugging starts with the complaint: search by what a step returned, then read its timer, lease or retry count on one trace."
faq:
  - answer: "Open its trace and read the last step's state. A timer or wait_event step means the run is waiting by design, a step with an expired lease means a worker died, and a rising retry count means the step is retrying."
    question: "How do I debug a stuck durable run?"
  - answer: "Filter by status or time window, or search the step payloads for a phrase the user saw or a value a step returned."
    question: "How do I find a workflow run without its ID?"
  - answer: "Look for two attempts of the same step in the trace. A retry, or a pickup after a lease expired, leaves a second attempt with its own timing, input and output. If the step sent an email or a refund, check that system too."
    question: "How can I tell whether a step ran twice?"
  - answer: "No, it needs OpenTelemetry traces. Point an exporter at mcpd and pass the trace context to each worker."
    question: "Does durable workflow debugging need a specific framework?"
image: /blog/durable-workflow-debugging/featured-5134d3c0a70f.webp
image_alt: "Illustration for Durable workflow debugging: Find the bad run fast"
publishDate: "2026-11-23"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/durable-workflow-debugging#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q845566\",\"@type\":\"Thing\",\"description\":\"process of finding and resolving defects or problems within a computer program\",\"name\":\"Debugging\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Debugging\",\"https://www.wikidata.org/wiki/Q845566\",\"https://www.google.com/search?kgmid=/m/01vtxk\"]}],\"datePublished\":\"2026-11-23\",\"description\":\"Durable workflow debugging starts with the complaint: search by what a step returned, then read its timer, lease or retry count on one trace.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Open its trace and read the last step's state. A timer or wait_event step means the run is waiting by design, a step with an expired lease means a worker died, and a rising retry count means the step is retrying.\"},\"name\":\"How do I debug a stuck durable run?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Filter by status or time window, or search the step payloads for a phrase the user saw or a value a step returned.\"},\"name\":\"How do I find a workflow run without its ID?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Look for two attempts of the same step in the trace. A retry, or a pickup after a lease expired, leaves a second attempt with its own timing, input and output. If the step sent an email or a refund, check that system too.\"},\"name\":\"How can I tell whether a step ran twice?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No, it needs OpenTelemetry traces. Point an exporter at mcpd and pass the trace context to each worker.\"},\"name\":\"Does durable workflow debugging need a specific framework?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2063\",\"@type\":\"Thing\",\"description\":\"text-based open standard designed for human-readable data interchange\",\"name\":\"JSON\",\"sameAs\":[\"https://en.wikipedia.org/wiki/JSON\",\"https://www.wikidata.org/wiki/Q2063\",\"https://www.google.com/search?kgmid=/m/05cntt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q111031095\",\"@type\":\"Thing\",\"description\":\"quality of a system evolving solely based on its initial conditions, without randomness\",\"name\":\"determinism\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q111031095\"]}],\"name\":\"Durable workflow debugging: Find the bad run fast\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/McKb2qT5LfMNyQN9dKpt9U8cmwVr0l8I.webp\"},\"url\":\"https://mcpd.sh/blog/durable-workflow-debugging\"},{\"@id\":\"https://mcpd.sh/blog/durable-workflow-debugging#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q845566\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Diagnose and troubleshoot issues in Durable Functions\",\"url\":\"https://learn.microsoft.com/en-us/azure/durable-task/durable-functions/durable-functions-diagnostics\"},{\"@type\":\"CreativeWork\",\"name\":\"Trace Context, W3C Recommendation\",\"url\":\"https://www.w3.org/TR/trace-context/\"},{\"@type\":\"CreativeWork\",\"name\":\"Debugging Workflows - Durable execution for workflows and agents\",\"url\":\"https://conductor-oss.github.io/conductor/devguide/how-tos/Workflows/debugging-workflows.html\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh\"},{\"@type\":\"CreativeWork\",\"name\":\"Durable Functions Troubleshooting Guide | Microsoft Learn\",\"url\":\"https://learn.microsoft.com/en-us/azure/durable-task/durable-functions/durable-functions-troubleshooting-guide\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"Alerting · mcpd\",\"url\":\"https://mcpd.sh/docs/alerting\"}],\"dateModified\":\"2026-11-23\",\"datePublished\":\"2026-11-23\",\"description\":\"Durable workflow debugging starts with the complaint: search by what a step returned, then read its timer, lease or retry count on one trace.\",\"headline\":\"Durable workflow debugging: Find the bad run fast\",\"image\":\"https://api.birchseek.com/m/McKb2qT5LfMNyQN9dKpt9U8cmwVr0l8I.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/durable-workflow-debugging#webpage\"},\"keywords\":[\"durable workflow debugging\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/durable-workflow-debugging#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q364\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2063\"},{\"@id\":\"https://www.wikidata.org/wiki/Q111031095\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1710},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology company, a subsidiary of Alphabet Inc.\",\"name\":\"Google\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Google\",\"https://www.wikidata.org/wiki/Q95\",\"https://www.google.com/search?kgmid=/m/045c7b\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"creation or optimization of a prompt to be given to an artificial intelligence model\",\"name\":\"Prompt engineering\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Prompt_engineering\",\"https://www.wikidata.org/wiki/Q108941486\",\"https://www.google.com/search?kgmid=/g/11p6kpgt_n\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - durable workflows
  - debugging
  - opentelemetry
  - idempotency
  - payload redaction
  - monitoring
title: "Durable workflow debugging: Find the bad run fast"
---

Durable workflow debugging goes from a complaint to one run, then to one step's exact input and output. A run that looks stuck is waiting on a timer or event, waiting for a dead worker's lease to expire, or retrying. Its trace shows which. It also shows whether a step ran twice, since a retry can repeat a side effect such as a refund.

The hard case is a workflow that sleeps for a week, waits on an event or calls a model, and then returns a wrong answer or never finishes. You have thousands of runs and a complaint, but no run ID.

## How do you get workflow runs into one trace?

![Illustration for How do you set up durable workflow debugging without a framework?](/blog/durable-workflow-debugging/image-1-0f5eadd00053.webp)

1. Get a project key from the hosted version at [mcpd.sh/app](https://mcpd.sh/app), or run your own daemon from `ghcr.io/loruorg/mcpd`.
2. Set the exporter variables on the process that starts runs and on every worker. The [mcpd OpenTelemetry guide](https://mcpd.sh/docs/opentelemetry) shows how to send the key.

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

3. Pass `traceparent` to the worker. The [W3C Trace Context specification](https://www.w3.org/TR/trace-context/) shows the header as four dash-separated fields (version, trace id, parent id, trace flags), such as `00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01`. If the worker starts a fresh root span instead of reading it, the step lands in a separate trace and the run looks incomplete.

4. Run one workflow and open it. The worker's spans should be nested under the run, on one timeline. The run shows position, retries and waits. The worker's span shows what the model received and returned.

The [integration guide](https://mcpd.sh/docs/integrating) covers other ways to instrument your code. For comparison, [Microsoft's Durable Functions diagnostics page](https://learn.microsoft.com/en-us/azure/durable-task/durable-functions/durable-functions-diagnostics) covers how to "configure tracking and logging" before you "inspect distributed traces".

## How do you find the one bad run?

[Conductor's debugging page](https://conductor-oss.github.io/conductor/devguide/how-tos/Workflows/debugging-workflows.html) begins with `conductor workflow get-execution <workflow-id> -c`. That is the fastest way when you hold a workflow ID. When all you have is a sentence from a user:

1. Filter by status or time. For a wrong answer, look past status: a run that finished with success can still be the bad one.

2. [Search by what a step said](https://mcpd.sh). Type words you expect in the input or output, such as `order 4471` or the error text a tool returned. The [searching docs](https://mcpd.sh/docs/searching) list the filters.

3. Read the step tree. Find the first step that failed, ran long or shows more than one attempt. A long gap before a step is usually a timer or an event wait. The [runs docs](https://mcpd.sh/docs/runs) cover how a durable run records its steps.

4. Compare what that step received with what it returned. If the input is already wrong, move up the tree to the step that produced it.

5. Keep the run as a dataset case, and run the fixed version against it ([regression testing docs](https://mcpd.sh/docs/testing)).

## Is the run stuck, waiting or retrying?

| State | What it means | What to check | What to do |
| --- | --- | --- | --- |
| Waiting | Parked on `sleep`, `sleep_until` or `wait_event` | Wake time on a timer; whether the event was ever sent | Nothing for a timer; send the missing event or cancel the run |
| Worker died | A worker claimed the step, then stopped | Lease on the step, and which worker held it | Let another worker reclaim it; check one is running |
| Retrying | The step failed and runs again | Retry count, read twice; the error on each attempt | Fix the cause; check for repeated side effects |

Waiting is the state people misread. A run parked on `sleep`, `sleep_until` or `wait_event` is healthy: the daemon holds it while no worker is busy. A `wait_event` step has no lease to expire, so check whether the event arrived. The [workflows docs](https://mcpd.sh/docs/workflows) define these constructs.

A worker that dies mid-step leaves its claim behind, and the run looks stuck until the lease expires and another worker picks the step up.

For a retrying step, read the retry count twice, a minute apart. If it moves, the run is working through failures. If it stays put on an expired lease, look for a dead worker.

Two runs that both look idle after an hour can need opposite actions. One is parked on `wait_event` for an approval, with no lease and no retries: send the approval if it never came. The other has a step whose worker was restarted: watch it until another worker claims it.

Conductor tells you to identify the failed or timed-out task and record its `reasonForIncompletion`, input, output, worker ID and retry count. [Microsoft's troubleshooting guide](https://learn.microsoft.com/en-us/azure/durable-task/durable-functions/durable-functions-troubleshooting-guide) says "Find your symptom in the following list and follow the linked steps to diagnose and resolve the issue." Both work well for a run that has already failed. For a quiet run, you need the state of the step.

## Why does a retried step repeat work?

Because the engine re-runs it without knowing whether the first attempt reached the outside world. A worker calls a payment API, the refund succeeds, and the worker crashes before it reports back. Its lease runs out, another worker claims the step, and the refund is issued a second time.

To confirm a double run, compare the step's attempts in the trace:

- Is there more than one attempt?
- Does the second start right after a failure (a retry) or after a long gap (an expired lease)?
- Are the inputs identical, with the first attempt ending in an error or no output? Then the outside system may already have acted.

Make every side effect idempotent. Send the payment API a key built from the run ID and the step name, so a second call returns the first result instead of a second refund. Microsoft's diagnostics page likewise lists how to "write replay-safe code" next to logging and tracing. Retry settings live in the [workflow definition](https://mcpd.sh/docs/workflows).

A key can't undo a repeated model call. It shows up as two sets of tokens and two costs in the same trace.

## How do you debug an agent step inside a durable run?

1. Find the agent step in the step tree. If the model span floats outside the run, the worker didn't pass the trace context.

2. Read the model span. The [OpenTelemetry GenAI conventions](https://opentelemetry.io/docs/specs/semconv/gen-ai/gen-ai-spans/) name it `{gen_ai.operation.name} {gen_ai.request.model}`, with `gen_ai.usage.input_tokens` and `gen_ai.usage.output_tokens`.

3. Open the prompt and completion, `gen_ai.input.messages` and `gen_ai.output.messages`. If the run woke from a wait, compare the prompt with the event payload that ended it. A week-old value baked into the prompt is a common cause of a wrong answer.

4. Check the cost. mcpd prices each step once at ingest from a [price book](https://mcpd.sh/docs/cost). An empty cost means the model is missing from the book.

## Can you keep step payloads without storing secrets?

In the trace, yes. A byte count can tell you a step returned 2,048 bytes, but not that it returned the wrong customer's address, so keep the payload and redact the fields that need it.

1. List the fields that carry secrets or personal data: tool results (access tokens, card numbers), request headers and prompts. Users paste secrets into prompts, and people forget that one most often.

2. Pick one of the four modes for each field:

```text
drop     the value is removed
mask     the value is replaced by a fixed placeholder
partial  a small part of the value is kept
hash     the value is replaced by a keyed hash
```

 Use drop for tokens you never need to read. Use hash for an email address: equal values give equal hashes, so you can find every run for one customer without storing the address. [mcpd's privacy docs](https://mcpd.sh/docs/privacy) give the configuration.

3. Set the rules before the first run. Redaction runs before the write, and a rule added later doesn't clean what is already stored.

4. Set the retention period.

5. Open a finished run and read a step's input and output. If a raw secret is still visible, add a rule for that field.

The run store is an exception. mcpd keeps each durable run's own input, state and step outputs exactly as they were sent, because a later step reads them back. Pass references to secrets through a workflow, and keep the credentials themselves in the workers.

## How do you catch a bad run without watching?

[mcpd monitors](https://mcpd.sh/docs/alerting) check a metric every 60 s and call your webhook. They are set in the daemon's config file. For durable runs, three are useful:

- `step_count_divergence` flags a run that takes far more steps than other runs of the same definition, such as a loop that never meets its exit condition.
- `run_repetition` counts how often a run goes round the same step, which also catches retry storms.
- `cost` rises when agent steps retry, because every retry is another model call.

A monitor fires once and resolves only on a real reading back under the threshold. If a worker dies, no new data arrives, and the monitor stays fired. The docs say it in four words: "Silence is not recovery."

## Frequently asked questions

### How do I debug a stuck durable run?

Open its trace and read the last step's state. A timer or `wait_event` step means the run is waiting by design, a step with an expired lease means a worker died, and a rising retry count means the step is retrying.

### How do I find a workflow run without its ID?

Filter by status or time window, or search the step payloads for a phrase the user saw or a value a step returned.

### How can I tell whether a step ran twice?

Look for two attempts of the same step in the trace. A retry, or a pickup after a lease expired, leaves a second attempt with its own timing, input and output. If the step sent an email or a refund, check that system too.

### Does durable workflow debugging need a specific framework?

No, it needs OpenTelemetry traces. Point an exporter at mcpd and pass the trace context to each worker.

## Sources

[Trace Context, W3C Recommendation](https://www.w3.org/TR/trace-context/) · [Diagnose and troubleshoot issues in Durable Functions](https://learn.microsoft.com/en-us/azure/durable-task/durable-functions/durable-functions-diagnostics) · [Debugging Workflows - Durable execution for workflows and…](https://conductor-oss.github.io/conductor/devguide/how-tos/Workflows/debugging-workflows.html) · [mcpd · The unopinionated agent observatory.](https://mcpd.sh) · [Durable Functions Troubleshooting Guide | Microsoft Learn](https://learn.microsoft.com/en-us/azure/durable-task/durable-functions/durable-functions-troubleshooting-guide) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [Privacy · mcpd](https://mcpd.sh/docs/privacy) · [Alerting · mcpd](https://mcpd.sh/docs/alerting)
