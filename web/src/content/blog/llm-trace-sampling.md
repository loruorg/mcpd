---
description: "LLM trace sampling: keep every errored, slow, costly or looping run, sample the rest by trace ID, and count volume and cost outside the sample."
faq:
  - answer: "Keep every run that errored, ran slow, cost too much, looped, scored low or drew negative feedback, and sample the remainder at a ratio computed from the trace ID. Count volume, cost and errors outside sampling."
    question: "How should I sample LLM traces?"
  - answer: "No. It controls volume, but it decides before the outcome is known, so it can't keep a run because it later looped or scored low."
    question: "Is head sampling enough for an LLM app?"
  - answer: "Yes, if you compute them from stored traces. Compute them from counters and metrics, which see every run."
    question: "Does sampling change my cost and error-rate numbers?"
  - answer: "In OpenTelemetry it does: the tail_sampling processor lives in the Collector contrib. mcpd has its own tail sampling, which runs after a run is stored."
    question: "Does tail sampling need a Collector?"
  - answer: "It's gone, so you can't search for it later. Only the counts and cost totals in your metrics remain."
    question: "What happens to the prompt of a dropped trace?"
image: /blog/llm-trace-sampling/featured-e0d5d97aef9a.webp
image_alt: "Illustration for LLM trace sampling: Keep the runs that matter"
publishDate: "2026-11-12"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/llm-trace-sampling#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q115305900\",\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]}],\"dateModified\":\"2027-01-02\",\"datePublished\":\"2026-11-12\",\"description\":\"LLM trace sampling: keep every errored, slow, costly or looping run, sample the rest by trace ID, and count volume and cost outside the sample.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Keep every run that errored, ran slow, cost too much, looped, scored low or drew negative feedback, and sample the remainder at a ratio computed from the trace ID. Count volume, cost and errors outside sampling.\"},\"name\":\"How should I sample LLM traces?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. It controls volume, but it decides before the outcome is known, so it can't keep a run because it later looped or scored low.\"},\"name\":\"Is head sampling enough for an LLM app?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes, if you compute them from stored traces. Compute them from counters and metrics, which see every run.\"},\"name\":\"Does sampling change my cost and error-rate numbers?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"In OpenTelemetry it does: the tail_sampling processor lives in the Collector contrib. mcpd has its own tail sampling, which runs after a run is stored.\"},\"name\":\"Does tail sampling need a Collector?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"It's gone, so you can't search for it later. Only the counts and cost totals in your metrics remain.\"},\"name\":\"What happens to the prompt of a dropped trace?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q8777\",\"@type\":\"Thing\",\"description\":\"application-layer protocol for transferring web resources\",\"name\":\"HTTP\",\"sameAs\":[\"https://en.wikipedia.org/wiki/HTTP\",\"https://www.wikidata.org/wiki/Q8777\",\"https://www.google.com/search?kgmid=/m/03hgt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]}],\"name\":\"LLM trace sampling: Keep the runs that matter\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/bjUQDDH_ORs-SWXQtczBZfCXleqqHlJE.webp\"},\"url\":\"https://mcpd.sh/blog/llm-trace-sampling\"},{\"@id\":\"https://mcpd.sh/blog/llm-trace-sampling#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q115305900\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Sampling | OpenTelemetry\",\"url\":\"https://opentelemetry.io/docs/concepts/sampling/\"},{\"@type\":\"CreativeWork\",\"name\":\"Evaluation · mcpd\",\"url\":\"https://mcpd.sh/docs/evaluation\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"Tail Sampling Processor README, OpenTelemetry Collector contrib\",\"url\":\"https://github.com/open-telemetry/opentelemetry-collector-contrib/blob/main/processor/tailsamplingprocessor/README.md\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"Semantic conventions for generative AI client spans, OpenTelemetry\",\"url\":\"https://dev.to/nainikmehta/llm-observability-trace-cost-sampling-privacy-7gp\"},{\"@type\":\"CreativeWork\",\"name\":\"Trace Sampling - Confident AI Docs\",\"url\":\"https://www.confident-ai.com/docs/llm-tracing/features/sampling\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry Trace SDK specification\",\"url\":\"https://opentelemetry.io/docs/specs/otel/trace/sdk/\"},{\"@type\":\"CreativeWork\",\"name\":\"Sampling · mcpd\",\"url\":\"https://mcpd.sh/docs/sampling\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"Tail Sampling Processor, opentelemetry-collector-contrib\",\"url\":\"https://github.com/open-telemetry/opentelemetry-collector-contrib/tree/main/processor/tailsamplingprocessor\"}],\"dateModified\":\"2027-01-02\",\"datePublished\":\"2026-11-12\",\"description\":\"LLM trace sampling: keep every errored, slow, costly or looping run, sample the rest by trace ID, and count volume and cost outside the sample.\",\"headline\":\"LLM trace sampling: Keep the runs that matter\",\"image\":\"https://api.birchseek.com/m/bjUQDDH_ORs-SWXQtczBZfCXleqqHlJE.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/llm-trace-sampling#webpage\"},\"keywords\":[\"llm trace sampling\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/llm-trace-sampling#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"},{\"@id\":\"https://www.wikidata.org/wiki/Q8777\"},{\"@id\":\"https://www.wikidata.org/wiki/Q364\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1570},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology company, a subsidiary of Alphabet Inc.\",\"name\":\"Google\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Google\",\"https://www.wikidata.org/wiki/Q95\",\"https://www.google.com/search?kgmid=/m/045c7b\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"Chinese artificial intelligence company\",\"name\":\"DeepSeek\",\"sameAs\":[\"https://en.wikipedia.org/wiki/DeepSeek\",\"https://www.wikidata.org/wiki/Q131577453\",\"https://www.google.com/search?kgmid=/g/11wvrb0s91\"]},{\"@type\":\"Thing\",\"description\":\"French AI company\",\"name\":\"Mistral AI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Mistral_AI\",\"https://www.wikidata.org/wiki/Q119718658\",\"https://www.google.com/search?kgmid=/g/11kqf7g_rz\"]},{\"@type\":\"Thing\",\"description\":\"artificial intelligence tool for code autocompletion\",\"name\":\"GitHub Copilot\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub_Copilot\",\"https://www.wikidata.org/wiki/Q107435063\",\"https://www.google.com/search?kgmid=/g/11q83qbj3d\"]},{\"@type\":\"Thing\",\"description\":\"defined sequence of activities of an organizational entity, enabled by the systematic organization of resources into processes that transform materials, provide services, or process information\",\"name\":\"Workflow\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Workflow\",\"https://www.wikidata.org/wiki/Q627335\",\"https://www.google.com/search?kgmid=/m/0k5rb\"]},{\"@type\":\"Thing\",\"description\":\"maximum number of tokens that a large language model can process at one time\",\"name\":\"Context window\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Context_window\",\"https://www.wikidata.org/wiki/Q125619872\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"process in which information about the past or the present influences the same phenomenon in the present or future; it occurs when outputs of a system are routed back as inputs as part of a chain of cause-and-effect that forms a circuit or loop\",\"name\":\"Feedback\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Feedback\",\"https://www.wikidata.org/wiki/Q183635\",\"https://www.google.com/search?kgmid=/m/03232\"]},{\"@type\":\"Thing\",\"description\":\"chatbot developed by SpaceXAI\",\"name\":\"Grok\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Grok_(chatbot)\",\"https://www.wikidata.org/wiki/Q123361035\",\"https://www.google.com/search?kgmid=/g/11l6lp1dv3\"]},{\"@type\":\"Thing\",\"description\":\"data and measurements transferred from a remote location to receiving equipment for monitoring\",\"name\":\"Telemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Telemetry\",\"https://www.wikidata.org/wiki/Q209867\",\"https://www.google.com/search?kgmid=/g/121m7wmb\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - llm observability
  - trace sampling
  - opentelemetry
  - tail sampling
  - ai agents
  - cost tracking
title: "LLM trace sampling: Keep the runs that matter"
updatedDate: "2027-01-02"
---

When you sample LLM traces, keep by evidence and sample only the remainder. Keep every trace that errored, ran slow, went over its cost budget, looped on a tool, scored low or drew negative feedback. Sample the rest at a fixed ratio decided by trace ID. Leave counters and metrics unsampled, so volume, cost and error rate stay correct.

If your traces have outgrown their storage budget, the obvious move is one global ratio. It drops a run that loops on a tool and still returns a success status as readily as any routine run.

## Why does a global ratio fail?

![Illustration for What is LLM trace sampling, and why does a global ratio fail?](/blog/llm-trace-sampling/image-1-60d2f48e8348.webp)

It decides too early. The [OpenTelemetry sampling documentation](https://opentelemetry.io/docs/concepts/sampling/) says "Head sampling is a sampling technique used to make a sampling decision as early as possible", and that "you cannot ensure that all traces with an error within them are sampled with head sampling alone." In tail sampling, "the decision to sample a trace takes place by considering all or most of the spans within the trace."

A refund agent that calls the same lookup tool again and again burns tokens, replies politely and finishes with an OK status. A head sampler decides before that loop exists, and a rule on status code sees nothing wrong with it. The [mcpd concepts page](https://mcpd.sh/docs/concepts) defines run, trace and span.

## Which traces should you always keep?

| Keep rule | What it catches | Signal it reads |
|---|---|---|
| Error | A model call or tool call that failed | Span status: any span in the run with status error keeps the whole trace |
| Latency over a budget | A run that finished but made the user wait, such as a retry storm or a slow tool | The run's duration, read from the root span |
| Cost over a budget | The run behind a spend spike: a huge prompt, a long completion or too many steps | The cost recorded on the run's steps |
| Tool loop | An agent that calls the same tool again and again in one run and still ends with an OK status | Repeated tool calls inside a single run |
| Low score | A wrong or empty answer that no status code reveals | A score, with the scale it was measured against |
| Negative feedback | What a customer or reviewer judged wrong when no machine check did | Feedback from a person |

Every rule after the first catches runs that finish with a success status. Scores and feedback are [separate signals](https://mcpd.sh/docs/evaluation), so give each its own rule.

Set the budgets from your own traffic, above what a normal run costs and how long it takes. If a model has no known price, leave its cost unset. Code that defaults the cost to `0.0` means the cost rule silently never fires for that model.

The looping refund agent passes the error rule, and the tool-loop or latency rule keeps it. The [runs guide](https://mcpd.sh/docs/runs) shows how to read it from the first repeated call.

## How do you write the policy in an OpenTelemetry Collector?

As keep rules in the `tail_sampling` processor, with a `probabilistic` rule last. The processor keeps a trace when any policy says so. Its [README](https://github.com/open-telemetry/opentelemetry-collector-contrib/blob/main/processor/tailsamplingprocessor/README.md) documents each key.

```yaml
processors:
  tail_sampling:
    decision_wait: 10s        # longer than your longest run
    num_traces: 50000         # size to your traffic and memory
    policies:
      - name: keep-errors
        type: status_code
        status_code:
          status_codes: [ERROR]
      - name: keep-slow
        type: latency
        latency:
          threshold_ms: ${env:LLM_LATENCY_BUDGET_MS}
      - name: keep-heavy-input
        type: numeric_attribute
        numeric_attribute:
          key: gen_ai.usage.input_tokens
          min_value: ${env:LLM_INPUT_TOKEN_BUDGET}
      - name: keep-heavy-output
        type: numeric_attribute
        numeric_attribute:
          key: gen_ai.usage.output_tokens
          min_value: ${env:LLM_OUTPUT_TOKEN_BUDGET}
      - name: keep-costly
        type: numeric_attribute
        numeric_attribute:
          key: app.llm.cost_usd   # custom attribute, not gen_ai.*
          min_value: ${env:LLM_COST_BUDGET_USD}
      - name: keep-new-model
        type: string_attribute
        string_attribute:
          key: gen_ai.request.model
          values:
            - ${env:LLM_ROLLOUT_MODEL}
      - name: fallback-ratio
        type: probabilistic
        probabilistic:
          sampling_percentage: ${env:LLM_FALLBACK_PERCENT}
```

1. Size `decision_wait` and `num_traces` from your own run length and traffic. A wait shorter than your longest run splits that run.
2. The `status_code` policy keeps failed runs, and `latency` keeps slow ones.
3. The two token rules catch loops, because a looping run piles up tokens.
4. The cost rule reads `app.llm.cost_usd`, a custom attribute your code must set.
5. The `string_attribute` rule keeps every trace that touched a model you're rolling out.
6. The `probabilistic` policy keeps a share of the rest.

Check one real span before you rely on this. The `gen_ai.request.model` and `gen_ai.usage.*` names from the [GenAI span conventions](https://dev.to/nainikmehta/llm-observability-trace-cost-sampling-privacy-7gp) only exist if your instrumentation sets them. If it uses OpenInference `llm.*` names, the keys must match those.

## How do you keep a sampled trace whole?

Make one decision per trace and have every span follow it. If the agent service keeps a share of its spans and the tool service rolls its own dice, you get tool spans with no agent above them. [Confident AI's documentation](https://www.confident-ai.com/docs/llm-tracing/features/sampling) describes the goal: "a trace is either fully exported or not at all."

For head sampling, compute the ratio from the trace ID, so every process gets the same answer. OpenTelemetry's [Trace SDK](https://opentelemetry.io/docs/specs/otel/trace/sdk/) has `TraceIdRatioBased` for that, and `ParentBased` to follow the root's decision, which travels in the W3C sampled flag. [mcpd hashes the trace ID](https://mcpd.sh/docs/sampling) for the same reason.

For [tail sampling in a Collector](https://mcpd.sh/blog/tail-sampling-llm-traces), the README says "all spans for a given trace MUST be received by the same collector instance for effective sampling decisions." In a load-balanced fleet, route by trace ID in front of the tail samplers. Spans also wait in memory until `decision_wait` expires, so long waits and busy traffic cost memory.

## Why do sampled traces give the wrong totals?

A dashboard built from stored traces can only count what was stored. Keep 1 in N traces and a sum of tokens or dollars is about 1/N of the truth. Error rate goes the other way: if you keep every error and a fraction of the successes, the stored set has too many failures.

Take volume, cost and error rate from signals that sampling never touches:

- counters of runs, errors, tokens and cost, incremented for every run
- latency histograms, so a p95 reflects every run
- exemplars, which attach a trace ID to a data point, so a spike on a chart links to one run you can open

If you want more than counters for the dropped runs, keep a small record of each: model, token counts, cost, status and duration, with no prompt or completion. Leave the cost unknown when [the model has no price](https://mcpd.sh/docs/cost).

## How do redaction and retention fit in?

Sampling doesn't replace redaction. A kept trace holds the full prompt and completion, so a card number in a customer's message is a leak the moment that trace is stored. Redact [before the write](https://mcpd.sh/docs/privacy), on every signal. mcpd's modes are drop, mask, partial and keyed hash.

Set retention in days, from how long an investigation of a flagged run takes you. mcpd also supports erasure requests about a person. The [security guide](https://mcpd.sh/docs/security) covers what is stored and where.

## How do you sample with mcpd?

mcpd can do both kinds without a Collector.

1. Point your exporter at it, on the [hosted version](https://mcpd.sh/app) or a daemon you run. mcpd [isn't in your agent's call path](https://github.com/loruorg/mcpd).

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

2. Leave it on the default, which keeps everything, until storage or bandwidth makes you sample.

3. For a flat rate on your own daemon, use `--sample 0.1`. It hashes the trace ID, so several instances agree. The SDKs read the same rate from `MCPD_SAMPLE`, which also saves the bandwidth.

4. For tail sampling, add a `tail_sampling` block to the project in the config file. It works on stored runs. Once a run has been finished for a set time, a background pass keeps it if a step failed, it was slow, it cost too much, a scorer marked it low or a person gave feedback on it. It keeps the rest at `rate` and deletes what it drops. Nothing waits in memory, and the metrics mcpd derives at ingest still count every run.

5. Write the rate down where your team can see it, so a missing trace has an explanation.

To find a kept run later, search for a sentence the model wrote, such as its repeated apology.

## Frequently asked questions

### How should I sample LLM traces?

Keep every run that errored, ran slow, cost too much, looped, scored low or drew negative feedback, and sample the remainder at a ratio computed from the trace ID. Count volume, cost and errors outside sampling.

### Is head sampling enough for an LLM app?

No. It controls volume, but it decides before the outcome is known, so it can't keep a run because it later looped or scored low.

### Does sampling change my cost and error-rate numbers?

Yes, if you compute them from stored traces. Compute them from counters and metrics, which see every run.

### Does tail sampling need a Collector?

In OpenTelemetry it does: the [`tail_sampling` processor](https://github.com/open-telemetry/opentelemetry-collector-contrib/tree/main/processor/tailsamplingprocessor) lives in the Collector contrib. mcpd has its own [tail sampling](https://mcpd.sh/docs/sampling), which runs after a run is stored.

### What happens to the prompt of a dropped trace?

It's gone, so you can't search for it later. Only the counts and cost totals in your metrics remain.

## Sources

[Sampling | OpenTelemetry](https://opentelemetry.io/docs/concepts/sampling/) · [Evaluation · mcpd](https://mcpd.sh/docs/evaluation) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [Tail Sampling Processor README, OpenTelemetry Collector…](https://github.com/open-telemetry/opentelemetry-collector-contrib/blob/main/processor/tailsamplingprocessor/README.md) · [Semantic conventions for generative AI client spans…](https://dev.to/nainikmehta/llm-observability-trace-cost-sampling-privacy-7gp) · [OpenTelemetry Trace SDK specification](https://opentelemetry.io/docs/specs/otel/trace/sdk/) · [Sampling · mcpd](https://mcpd.sh/docs/sampling) · [Privacy · mcpd](https://mcpd.sh/docs/privacy).
