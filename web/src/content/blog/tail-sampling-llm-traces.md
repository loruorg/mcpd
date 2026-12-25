---
description: How do you set up tail sampling for LLM traces? Buffer each trace in a Collector and keep it by policy after the run ends. Get the config and 5 keep rules.
faq:
  - answer: "Tail sampling does not reduce your model bill, because it runs after the model calls have finished and only cuts what you store. The tokens were already billed. To lower the bill you change the agent: cap loops, shorten context or pick a cheaper model. Sampling only decides which finished runs you can still read afterwards."
    question: Does tail sampling reduce my model bill?
  - answer: You can combine them, but the head decision limits what the tail policies ever see. A ratio decided at the root drops a run that loops on a tool and still returns a success status as readily as any routine run. Keep the head rate at 100% if tail rules must judge every run.
    question: Can I combine head and tail sampling?
  - answer: Buffered traces that are still waiting for a decision should be treated as lost after a restart, because the tail_sampling processor is stateful and holds spans in memory until decision_wait ends. Restart one instance at a time, and compute volume, cost and error rate before sampling so the counts stay right.
    question: What happens to buffered traces if the Collector restarts?
  - answer: You do not need a Collector to use mcpd, since a Collector tier is optional. mcpd forwards what it stores as OTLP to any endpoint you name, so it is one hop in a pipeline you already have. Add a Collector when whole-trace decisions must span several agent processes.
    question: Do I still need a Collector if I use mcpd?
publishDate: "2026-12-25"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/tail-sampling-llm-traces#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]}],\"datePublished\":\"2026-12-25\",\"description\":\"How do you set up tail sampling for LLM traces? Buffer each trace in a Collector and keep it by policy after the run ends. Get the config and 5 keep rules.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Tail sampling does not reduce your model bill, because it runs after the model calls have finished and only cuts what you store. The tokens were already billed. To lower the bill you change the agent: cap loops, shorten context or pick a cheaper model. Sampling only decides which finished runs you can still read afterwards.\"},\"name\":\"Does tail sampling reduce my model bill?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can combine them, but the head decision limits what the tail policies ever see. A ratio decided at the root drops a run that loops on a tool and still returns a success status as readily as any routine run. Keep the head rate at 100% if tail rules must judge every run.\"},\"name\":\"Can I combine head and tail sampling?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Buffered traces that are still waiting for a decision should be treated as lost after a restart, because the tail_sampling processor is stateful and holds spans in memory until decision_wait ends. Restart one instance at a time, and compute volume, cost and error rate before sampling so the counts stay right.\"},\"name\":\"What happens to buffered traces if the Collector restarts?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You do not need a Collector to use mcpd, since a Collector tier is optional. mcpd forwards what it stores as OTLP to any endpoint you name, so it is one hop in a pipeline you already have. Add a Collector when whole-trace decisions must span several agent processes.\"},\"name\":\"Do I still need a Collector if I use mcpd?\"}],\"name\":\"How to configure tail sampling for LLM traces\",\"url\":\"https://mcpd.sh/blog/tail-sampling-llm-traces\"},{\"@id\":\"https://mcpd.sh/blog/tail-sampling-llm-traces#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry Sampling\",\"url\":\"https://opentelemetry.io/docs/concepts/sampling/\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry Trace API\",\"url\":\"https://opentelemetry.io/docs/specs/otel/trace/api/\"},{\"@type\":\"CreativeWork\",\"name\":\"How to Keep Failed AI Traces With Tail Sampling - sinc-LLM\",\"url\":\"https://sincllm.com/blog/retain-failed-ai-traces-with-tail-sampling\"},{\"@type\":\"CreativeWork\",\"name\":\"Load-balancing exporter, opentelemetry-collector-contrib\",\"url\":\"https://github.com/open-telemetry/opentelemetry-collector-contrib/tree/main/exporter/loadbalancingexporter\"},{\"@type\":\"CreativeWork\",\"name\":\"LLM trace sampling\",\"url\":\"https://mcpd.sh/blog/llm-trace-sampling\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: privacy\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: evaluation\",\"url\":\"https://mcpd.sh/docs/evaluation\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd sampling docs\",\"url\":\"https://mcpd.sh/docs/sampling\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd relay docs\",\"url\":\"https://mcpd.sh/docs/relay\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd privacy docs\",\"url\":\"https://mcpd.sh/blog/llm-trace-gdpr\"}],\"dateModified\":\"2026-12-25\",\"datePublished\":\"2026-12-25\",\"description\":\"How do you set up tail sampling for LLM traces? Buffer each trace in a Collector and keep it by policy after the run ends. Get the config and 5 keep rules.\",\"headline\":\"How to configure tail sampling for LLM traces\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/tail-sampling-llm-traces#webpage\"},\"keywords\":[\"tail sampling for llm traces\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/tail-sampling-llm-traces#webpage\"},\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":2923},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"large language model company\",\"name\":\"LlamaIndex\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LlamaIndex\",\"https://www.wikidata.org/wiki/Q125446413\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - tail sampling
  - llm traces
  - opentelemetry
  - otel collector
  - agent observability
  - trace sampling
title: How to configure tail sampling for LLM traces
---

**Tail sampling for LLM traces buffers a whole trace in a Collector and decides after the run ends, using policies on status, latency, token attributes and a probabilistic remainder. An OK-status loop needs its own rule, and every span of a trace must reach one sampler instance.**

Your agent looped on a lookup tool, finished with an OK status, and a head sample dropped the trace before anyone knew it mattered. The bill shows the cost, and no trace is left to read.

Tail sampling for LLM traces decides after the run ends, so that run can still be kept. After reading, you will have a working `tail_sampling` config, a `decision_wait` sized to your longest run, trace-ID routing, keep rules for OK runs and a path for late feedback.

> **Key Takeaways**
> - Buffer memory grows with traffic times `decision_wait`. A run paused for an event outlasts any wait and splits.
> - A cost rule needs a price book, and an unpriced call must count as missing, never as zero.
> - Late feedback and scores need a buffer-then-promote path or a separate short-lived store.
> - Compute volume, cost and error rate before the sampler, because a dropped trace leaves no spans.

## What is tail sampling for LLM traces, and why does an OK status hide a bad run?

Tail sampling for LLM traces decides whether to keep a trace after its spans arrive, and an OK status hides a bad run because a loop that ends cleanly matches no error policy. The tail rule can read the outcome: errors, latency, token usage or a score. Head sampling decides at the start of the trace, before any outcome exists.

[OpenTelemetry's sampling documentation](https://opentelemetry.io/docs/concepts/sampling/) says "Head sampling is a sampling technique used to make a sampling decision as early as possible." It describes tail sampling as a decision taken "by considering all or most of the spans within the trace."

If your refund agent calls an order-lookup tool 14 times and then answers politely, nothing raises an exception. A head sampler rolled its dice at the root span, so a 10% ratio has already dropped that run nine times in ten.

A `status_code` policy won't keep it either. [The OpenTelemetry trace API specification](https://opentelemetry.io/docs/specs/otel/trace/api/) says instrumentation libraries "SHOULD NOT set the status code to Ok, unless explicitly configured to do so", so a clean loop ends Unset or Ok, and an Error policy never matches it.

OK-status runs need rules that read other signals:

- a tool loop, read as the count of spans calling the same tool within one trace;
- over-budget cost, read from the `gen_ai.usage.*` token attributes summed across the trace;
- low quality, read from a score attached to the run once an evaluator has judged it.

For the broader keep-and-sample policy, read the guide to [LLM trace sampling](https://mcpd.sh/blog/llm-trace-sampling).

## How do you set up tail sampling for LLM traces in the Collector?

You set up tail sampling in the Collector by adding the `tail_sampling` processor to your traces pipeline with one policy per keep reason, and the processor keeps a trace when any policy matches. Each threshold is a starting point: replace it with a number from your own runs.

```yaml
processors:
  tail_sampling:
    decision_wait: 30s
    num_traces: 50000
    expected_new_traces_per_sec: 100
    policies:
      - name: keep-errors
        type: status_code
        status_code:
          status_codes: [ERROR]
      - name: keep-slow
        type: latency
        latency:
          threshold_ms: 20000
      - name: keep-large-input
        type: numeric_attribute
        numeric_attribute:
          key: gen_ai.usage.input_tokens
          min_value: 50000
          max_value: 10000000
      - name: keep-large-output
        type: numeric_attribute
        numeric_attribute:
          key: gen_ai.usage.output_tokens
          min_value: 8000
          max_value: 1000000
      - name: keep-candidate-model
        type: string_attribute
        string_attribute:
          key: gen_ai.request.model
          values: [my-candidate-model]
      - name: sample-the-rest
        type: probabilistic
        probabilistic:
          sampling_percentage: 5
```

1. Set the buffer keys. `decision_wait` is how long the Collector holds a trace before it decides, so make it longer than your slowest normal run. `num_traces` and `expected_new_traces_per_sec` size the buffer.

2. Add the outcome policies. `status_code` with `status_codes` keeps errored runs, and `latency` with `threshold_ms` keeps runs slower than that many milliseconds. Neither matches a run that loops and finishes with an OK status.

3. Add the token policies. `numeric_attribute` takes a `key`, a `min_value` and a `max_value`. The keys are `gen_ai.usage.input_tokens` and `gen_ai.usage.output_tokens`, which the OpenTelemetry GenAI conventions put on the model-call span. These thresholds apply to one call, so a loop of many small calls needs the latency rule.

4. Add the label policy and the remainder. `string_attribute` takes a `key` and a list of `values`, here a model you're testing. `probabilistic` with `sampling_percentage` samples a share of everything no other policy kept.

5. Wire the processor into the pipeline and send a test run. Put `tail_sampling` after any batching you rely on only if you've checked that it doesn't split traces. The test passes when the kept trace arrives at the back end, with its prompt and completion, once `decision_wait` has passed.

If a token policy never matches, check two things. The key must match the attribute name exactly, including `usage` and the `_` character. The attribute must also sit on a span that reaches this Collector.

Open a kept trace in the back end and read the model-call span's attributes. If the tokens appear only on a span dropped upstream, or under a different key such as an OpenInference `llm.*` name, the policy has nothing to read.

The Collector reads token counts but can't price them. A threshold in money needs a price book that maps each model to per-million-token rates.

## How long should tail sampling for LLM traces wait for an agent run?

Tail sampling for LLM traces should wait longer than the slowest agent run you expect to finish normally, so set `decision_wait` past that run's duration. If a run takes 90 seconds and the wait is 30, the processor decides while the agent is still working, before the spans that carry the outcome exist.

Memory follows from the same number. Every trace sits in the buffer for the full wait, so traces held is roughly new traces per second multiplied by `decision_wait`.

If your agents start 5 new traces per second, a 10-second wait holds about 50 traces and a 300-second wait holds about 1,500, each carrying prompts and completions. Size `num_traces` and `expected_new_traces_per_sec` from that product, with headroom for bursts.

A late span can't change a decision already made. The processor's README sets out how late spans are handled, including its decision cache, so read that part for your Collector version.

Then test it on purpose: [a write-up on retaining failed AI traces](https://sincllm.com/blog/retain-failed-ai-traces-with-tail-sampling) advises you to test "an error span that arrives after the expected decision."

### What a run paused for an event does to the buffer

No wait covers a run that stops for an external event. In mcpd's [durable workflows](https://mcpd.sh/docs/workflows), a step can call `wait_event`, and the daemon holds the run between steps while a person approves a refund or a webhook arrives. That pause can last hours or days, far past any sensible `decision_wait`.

The tail sampler then decides on the first spans long before the last ones exist, and the trace splits. In the back end you see two fragments with one trace ID:

- a first half with no outcome: no final status, no score, nothing that says how the run ended;
- a second half with no root: spans whose parent was decided and gone.

For these runs, decide per segment. Give each stretch of work between pauses its own decision, and keep it by a rule on that segment's own signals: an error status, a tool-call count, a cost over threshold or a low score.

Don't rely on the final status of the whole run, because the segment you are deciding on can't see it. You can open a kept segment on the [run page](https://mcpd.sh/docs/runs) to read its prompt and completion, with the other segments of the same run beside it under the same trace ID.

## How do you keep every span of a trace on one Collector?

A trace stays on one Collector when a first tier routes every span by trace ID, so the same sampler instance receives the whole run. The `tail_sampling` processor holds spans in memory and decides from what it has seen, and an instance can't judge spans that went to its neighbour.

The load-balancing exporter in opentelemetry-collector-contrib documents the fix. Its `routing_key` setting accepts `traceID`, which [the load-balancing exporter README](https://github.com/open-telemetry/opentelemetry-collector-contrib/tree/main/exporter/loadbalancingexporter) describes as one that "Routes spans based on their traceID".

The first tier receives OTLP from the agents and forwards each trace to one sampler:

```yaml
# tier 1: load-balancing Collectors
receivers:
  otlp:
    protocols:
      grpc:
exporters:
  loadbalancing:
    routing_key: traceID
    protocol:
      otlp:
        tls:
          insecure: true
    resolver:
      dns:
        hostname: tail-sampler.observability.svc.cluster.local
        port: 4317
service:
  pipelines:
    traces:
      receivers: [otlp]
      exporters: [loadbalancing]
```

The second tier is the tail-sampling pipeline from the setup section: an `otlp` receiver, the `tail_sampling` processor, then your exporter.

Without the routing, two samplers each hold half of a run. One sees the model calls, the other sees the tool calls, and each applies its policies to half the evidence. A cost or tool-loop rule may never fire, and the back end holds a trace with missing tool calls or no completion span.

Late delivery looks different. The trace is complete up to a point, and only the trailing spans are missing, because they arrived after `decision_wait` had passed.

## Which runs that finish OK should you still keep?

With tail sampling for LLM traces, keep a run that finishes Ok when its spans show a problem the status code can't carry: a looping tool, spend over budget, a low score, an odd step count or negative feedback. mcpd's guide to [LLM trace sampling](https://mcpd.sh/blog/llm-trace-sampling) gives the same list. Its rule reads: "Keep every trace that errored, ran slow, went over its cost budget, looped on a tool, scored low or drew negative feedback".

The refund agent calls `order-lookup` again and again, ends with an Ok status, and its spans wait in the buffer until `decision_wait` expires. A `status_code` policy that matches only `ERROR` finds nothing, so the trace falls to the probabilistic remainder. A rule that counts repeated spans of one tool inside the trace matches, and the trace is kept.

Each keep rule reads one signal and misses a specific case:

1. Tool loop: reads the number of spans for one tool name within a single trace. It misses a loop spread across several tools that each stay under the count.
2. Over-budget cost: reads cost per run against a budget you set, and misses runs whose model has no price. Price each call once at ingest from a price book of per-million-token rates, and treat a call with no price as missing, never as zero, so an unpriced call can't look free.
3. Low score: reads a machine score against the scale it was measured on, and misses any run scored after the decision. A deterministic check reads span data and never calls a model, so it's cheap enough to run on every trace. The [guide to deterministic scorers](https://mcpd.sh/blog/deterministic-scorers-llm-output) covers which checks catch real failures.
4. Step-count divergence: reads the number of steps in a run against what that kind of run normally takes. It misses a run that is wrong in the right number of steps.
5. Negative feedback: reads a person's verdict. It arrives hours or days after the buffer has decided, so it needs its own retention path.

If the loop is the cost problem, the same run explains the bill. [Why an LLM bill is high](https://mcpd.sh/blog/llm-bill-high) walks through finding the step that spent the tokens.

Once the loop run is kept, open it in the interface. Check the prompt of the second `order-lookup` call, then the completion that followed the first result.

If the lookup returned an empty body and the prompt carried it forward unchanged, the model had no new information and asked again. 

## How do you keep a trace when feedback or a score arrives late?

You keep a trace when feedback or a score arrives late by holding the full trace somewhere cheap until the signal lands, or by writing every trace to a second short-lived store before sampling. A Collector `decision_wait` can't carry this. It is sized for the run, so it closes minutes after the agent finishes, while a reviewer may open the queue the next day.

As with late spans, a signal that lands after the decision doesn't reopen it.

[mcpd's evaluation docs](https://mcpd.sh/docs/evaluation) say: "A score is what a machine thought. Feedback is what a person thought. mcpd keeps them as two signals and never averages one into the other." A rule can read either, but a deterministic scorer finishes within moments of the run, and feedback arrives when a person reaches the item.

The first path is to buffer, then promote. Hold the full trace in a cheap buffer for a window, and when a low score or negative feedback arrives, promote the trace to the long-lived store.

The clock for this window is retention, which [mcpd's privacy docs](https://mcpd.sh/docs/privacy) set in days. The cost is buffer time and memory. This path fits when late signals are rare and the window covers your slowest reviewer.

The second path is a separate store. One store keeps everything briefly, and the sampled store keeps only the long-lived subset. A late signal selects a run from the short-lived store and copies it across.

The cost is extra storage and a second retention clock to run. This path fits when most runs get reviewed, or when reviewers take longer than a memory buffer can afford.

## Where does mcpd make the decision, and what does a dropped trace leave behind?

mcpd makes its sampling decision inside the daemon once spans reach it, a Collector tier in front can decide first on whole traces, and a dropped trace leaves no spans behind. [mcpd's README](https://github.com/loruorg/mcpd) says it plainly: "It is not a gateway and not a proxy. Nothing travels through mcpd to reach a model." A sampling choice therefore never sits in the path of a model call.

The [sampling docs](https://mcpd.sh/docs/sampling) list five modes: always, never, ratio, deterministic and tail. Tail is configured on that page. Your agent needs no mcpd package to feed it, because the OpenTelemetry route is two environment variables and a key from your project:

```shell
OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

The Collector's `tail_sampling` processor keeps or drops whole traces. The [relay docs](https://mcpd.sh/docs/relay) describe a relay mode for a collector beside your agents, and mcpd records whatever reaches it.

Leave mcpd's own mode on always while the Collector samples. A ratio at both layers would multiply, so a 10% ratio in each keeps 1% of runs.

Because a dropped trace leaves no spans, volume, cost and error rate must be computed before the sampler, or the denominator shrinks with the sample. mcpd's [guide to LLM trace sampling](https://mcpd.sh/blog/llm-trace-sampling) says to "leave counters and metrics unsampled, so volume, cost and error rate stay correct." On a Collector tier, count in the first stage, ahead of the sampling processor.

A kept trace is still handled before it is written. [mcpd's privacy and GDPR guide](https://mcpd.sh/blog/llm-trace-gdpr) says "Redaction runs before the write, because a secret deleted afterwards was still written down." The redaction modes are drop, mask, partial and hash.

## Frequently asked questions

### Does tail sampling reduce my model bill?

No. Tail sampling for LLM traces runs after the model calls have finished, so the tokens were already billed and only storage shrinks. To lower the bill, change the agent: cap loops, shorten context or pick a cheaper model.

### Can I combine head and tail sampling?

You can, but the head decision limits what the tail policies ever see. A ratio decided at the root drops a run that loops on a tool and still returns a success status as readily as any routine run. Keep the head rate at 100% if tail rules must judge every run, and see the [guide to LLM trace sampling](https://mcpd.sh/blog/llm-trace-sampling) for the wider policy.

### What happens to buffered traces if the Collector restarts?

The `tail_sampling` processor is stateful: it holds spans in memory until `decision_wait` ends, so plan as if a restart loses the traces still waiting for a decision. Restart one instance at a time, and compute volume, cost and error rate before sampling so the counts stay right.

### Do I still need a Collector if I use mcpd?

A Collector tier is optional. According to [mcpd's README](https://github.com/loruorg/mcpd), mcpd forwards what it stores as OTLP to any endpoint you name, so it is one hop in a pipeline you already have. Add a Collector when whole-trace decisions must span several agent processes.

## Send your first agent traces and add one keep rule

Send one run to mcpd over OpenTelemetry, find a run that repeats a tool call, and write a single tail rule for that failure. Point an OpenTelemetry exporter at mcpd with a key from your project:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

Send a run from your agent, then open it and find one that calls the same tool again and again. Read the prompt and the completion of each step to see whether the loop came from a bad tool result or a bad instruction.

Write the first tail rule for that failure and nothing else. A repeated lookup gets a tool-call rule, and spend past budget gets a cost rule. Add the next rule when the next failure shows up, and use the guide to [LLM trace sampling](https://mcpd.sh/blog/llm-trace-sampling) for the wider keep policy.

## Sources

[OpenTelemetry Sampling](https://opentelemetry.io/docs/concepts/sampling/) · [OpenTelemetry Trace API](https://opentelemetry.io/docs/specs/otel/trace/api/) · [How to Keep Failed AI Traces With Tail Sampling - sinc-LLM](https://sincllm.com/blog/retain-failed-ai-traces-with-tail-sampling) · [Load-balancing exporter, opentelemetry-collector-contrib](https://github.com/open-telemetry/opentelemetry-collector-contrib/tree/main/exporter/loadbalancingexporter) · [LLM trace sampling](https://mcpd.sh/blog/llm-trace-sampling) · [mcpd docs: evaluation](https://mcpd.sh/docs/evaluation) · [mcpd docs: privacy](https://mcpd.sh/docs/privacy) · [mcpd README](https://github.com/loruorg/mcpd). Every other source is linked where the article cites it.

Facts checked on 22 December 2026 against 11 sources.
