---
description: "Set up tail sampling for LLM traces: buffer each trace in a Collector and keep it by policy after the run ends. The config, the wait and the keep rules."
faq:
  - answer: "No. It runs after the model calls have finished, so only storage shrinks. To lower the bill, cap loops, shorten context or pick a cheaper model."
    question: "Does tail sampling reduce my model bill?"
  - answer: "Yes, but the tail rules only see what the head decision kept. If they must judge every run, keep the head rate at 100%."
    question: "Can I combine head and tail sampling?"
  - answer: "The processor holds spans in memory until decision_wait ends, so plan to lose the traces still waiting. Restart one instance at a time."
    question: "What happens to buffered traces if the Collector restarts?"
  - answer: "No. mcpd receives OTLP directly and has its own tail sampling. Use a Collector if you want traces dropped before they reach your store. A relay covers agents that run far from the daemon."
    question: "Do I still need a Collector if I use mcpd?"
publishDate: "2026-12-25"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/tail-sampling-llm-traces#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]}],\"datePublished\":\"2026-12-25\",\"description\":\"Set up tail sampling for LLM traces: buffer each trace in a Collector and keep it by policy after the run ends. The config, the wait and the keep rules.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. It runs after the model calls have finished, so only storage shrinks. To lower the bill, cap loops, shorten context or pick a cheaper model.\"},\"name\":\"Does tail sampling reduce my model bill?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes, but the tail rules only see what the head decision kept. If they must judge every run, keep the head rate at 100%.\"},\"name\":\"Can I combine head and tail sampling?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The processor holds spans in memory until decision_wait ends, so plan to lose the traces still waiting. Restart one instance at a time.\"},\"name\":\"What happens to buffered traces if the Collector restarts?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. mcpd receives OTLP directly and has its own tail sampling. Use a Collector if you want traces dropped before they reach your store. A relay covers agents that run far from the daemon.\"},\"name\":\"Do I still need a Collector if I use mcpd?\"}],\"name\":\"How to configure tail sampling for LLM traces\",\"url\":\"https://mcpd.sh/blog/tail-sampling-llm-traces\"},{\"@id\":\"https://mcpd.sh/blog/tail-sampling-llm-traces#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry Sampling\",\"url\":\"https://opentelemetry.io/docs/concepts/sampling/\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry Trace API\",\"url\":\"https://opentelemetry.io/docs/specs/otel/trace/api/\"},{\"@type\":\"CreativeWork\",\"name\":\"How to Keep Failed AI Traces With Tail Sampling - sinc-LLM\",\"url\":\"https://sincllm.com/blog/retain-failed-ai-traces-with-tail-sampling\"},{\"@type\":\"CreativeWork\",\"name\":\"Load-balancing exporter, opentelemetry-collector-contrib\",\"url\":\"https://github.com/open-telemetry/opentelemetry-collector-contrib/tree/main/exporter/loadbalancingexporter\"},{\"@type\":\"CreativeWork\",\"name\":\"LLM trace sampling\",\"url\":\"https://mcpd.sh/blog/llm-trace-sampling\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: privacy\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: evaluation\",\"url\":\"https://mcpd.sh/docs/evaluation\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd sampling docs\",\"url\":\"https://mcpd.sh/docs/sampling\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd relay docs\",\"url\":\"https://mcpd.sh/docs/relay\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd privacy docs\",\"url\":\"https://mcpd.sh/blog/llm-trace-gdpr\"}],\"dateModified\":\"2026-12-25\",\"datePublished\":\"2026-12-25\",\"description\":\"Set up tail sampling for LLM traces: buffer each trace in a Collector and keep it by policy after the run ends. The config, the wait and the keep rules.\",\"headline\":\"How to configure tail sampling for LLM traces\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/tail-sampling-llm-traces#webpage\"},\"keywords\":[\"tail sampling for llm traces\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/tail-sampling-llm-traces#webpage\"},\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1360},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"large language model company\",\"name\":\"LlamaIndex\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LlamaIndex\",\"https://www.wikidata.org/wiki/Q125446413\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - tail sampling
  - llm traces
  - opentelemetry
  - otel collector
  - agent observability
  - trace sampling
title: How to configure tail sampling for LLM traces
updatedDate: "2026-12-31"
---

Tail sampling holds a whole trace in a Collector and decides after the run ends, with policies on status, latency, tokens and a random share of the rest. For LLM traces, add a rule for loops that finish with an OK status, make the wait longer than your slowest run, and send every span of a trace to the same Collector.

The run you lose without it looks like this: your agent looped on a lookup tool, finished with an OK status, and a head sample dropped the trace before anyone knew it mattered.

## Why does an OK status hide a bad run?

[OpenTelemetry's documentation](https://opentelemetry.io/docs/concepts/sampling/) says "Head sampling is a sampling technique used to make a sampling decision as early as possible." Tail sampling decides "by considering all or most of the spans within the trace."

If a refund agent calls an order-lookup tool 14 times and then answers politely, a 10% head ratio has already dropped that run nine times in ten. A tail rule on errors doesn't keep it either. Instrumentation libraries ["SHOULD NOT set the status code to Ok, unless explicitly configured to do so"](https://opentelemetry.io/docs/specs/otel/trace/api/), so a clean loop ends Unset or Ok.

You need rules that read other signals: the number of spans, the tokens spent, the duration, or a score. The guide to [LLM trace sampling](https://mcpd.sh/blog/llm-trace-sampling) covers which runs to keep.

## How do you set it up in the Collector?

Add the `tail_sampling` processor to your traces pipeline, with one policy per reason to keep a trace. It keeps a trace when any policy matches. Replace these thresholds with numbers from your own runs.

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

1. `decision_wait` is how long the Collector holds a trace. Make it longer than your slowest normal run. `num_traces` and `expected_new_traces_per_sec` size the buffer.
2. `status_code` keeps errored runs, and `latency` keeps slow ones.
3. The `numeric_attribute` policies read the token counts on one model-call span, so they catch a huge prompt or a long completion. A loop of many small calls needs the latency rule, or a `span_count` policy.
4. `string_attribute` keeps a model you're testing, and `probabilistic` keeps a share of everything else.
5. Check that no batching before this processor splits traces. Then send a test run and see that it arrives once `decision_wait` has passed.

If a token policy never matches, open a kept trace and look at the attribute name. It may be an OpenInference `llm.*` key.

The Collector reads token counts but can't price them. A threshold in money needs a price book, and a call with no price has to count as missing, not as zero.

## How long should it wait?

Longer than the slowest run you expect to finish normally. If a run takes 90 seconds and the wait is 30, the processor decides while the agent is still working.

The wait sets the memory. Traces held is roughly new traces per second multiplied by `decision_wait`. At 5 new traces per second, a 10-second wait holds about 50 traces and a 300-second wait about 1,500, each with its prompts and completions.

A late span can't change a decision already made. [One write-up](https://sincllm.com/blog/retain-failed-ai-traces-with-tail-sampling) advises you to test "an error span that arrives after the expected decision."

No wait covers a run that stops for a person or a webhook, for example at a `wait_event` step in mcpd's [durable workflows](https://mcpd.sh/docs/workflows). The pause can last days. The sampler decides on the first half, which has no outcome, and later on the second half, which has no root. For those runs, write rules that work on each stretch by itself: an error, a tool-call count or a token threshold.

## How do you keep every span on one Collector?

Put a first tier in front that routes by trace ID. The [load-balancing exporter](https://github.com/open-telemetry/opentelemetry-collector-contrib/tree/main/exporter/loadbalancingexporter) does it with `routing_key: traceID`:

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

The second tier is the pipeline above: an `otlp` receiver, the `tail_sampling` processor, then your exporter.

Without the routing, one sampler sees the model calls and another the tool calls, and each applies its rules to half the evidence.

## Which runs that finish OK should you still keep?

1. Tool loops, by the number of spans for one tool in a trace. This misses a loop spread across several tools.
2. Runs over a cost budget. This misses runs whose model has no price.
3. Low scores. [Deterministic scorers](https://mcpd.sh/blog/deterministic-scorers-llm-output) read span data and never call a model, so you can run them on everything.
4. Runs with far more steps than that kind of run normally takes.
5. Runs with negative feedback, which arrives hours or days later.

The Collector can approximate the first, second and fourth from span counts and tokens. It can't see scores or feedback, because they arrive after `decision_wait` has passed. Keep every trace in a short-lived store for as long as your slowest reviewer needs, and copy the flagged ones to the long-lived one.

When you have a kept loop, read the prompt of the second `order-lookup` call and the completion after the first result ([run page](https://mcpd.sh/docs/runs)). If the lookup returned an empty body, the model had no new information and asked again. [Why an LLM bill is high](https://mcpd.sh/blog/llm-bill-high) covers the cost side.

## How does mcpd do it?

It decides after storage, so scores and feedback can count. mcpd stores the run first. Once it has been finished for a time you set, a background pass keeps it if a step failed, it was slow, it cost too much, a [scorer marked it low or a person gave feedback](https://mcpd.sh/docs/evaluation) on it. It keeps the rest at a fixed rate and deletes what it drops. Nothing waits in memory, and the metrics it derives at ingest still count every run. You turn this on per project in the config file of a daemon you run ([sampling docs](https://mcpd.sh/docs/sampling)).

To send it traces, set two variables and a key:

```shell
OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

If you sample in a Collector, leave mcpd on its default, which keeps everything. Two 10% ratios in a row keep 1% of runs. And count volume, cost and error rate before the sampler, because a dropped trace leaves no spans.

Redact before you store, whichever one decides. The guide to [LLM traces and GDPR](https://mcpd.sh/blog/llm-trace-gdpr) covers that and [retention](https://mcpd.sh/docs/privacy).

## Frequently asked questions

### Does tail sampling reduce my model bill?

No. It runs after the model calls have finished, so only storage shrinks. To lower the bill, cap loops, shorten context or pick a cheaper model.

### Can I combine head and tail sampling?

Yes, but the tail rules only see what the head decision kept. If they must judge every run, keep the head rate at 100%.

### What happens to buffered traces if the Collector restarts?

The processor holds spans in memory until `decision_wait` ends, so plan to lose the traces still waiting. Restart one instance at a time.

### Do I still need a Collector if I use mcpd?

No. [mcpd](https://github.com/loruorg/mcpd) receives OTLP directly and has its own tail sampling. Use a Collector if you want traces dropped before they reach your store. A [relay](https://mcpd.sh/docs/relay) covers agents that run far from the daemon.

## Start with one rule

Send your agent's traces to mcpd or your own backend and [find a run that repeats a tool call](https://mcpd.sh/blog/single-binary-agent-monitoring). Write one rule for that failure, and add the next when the next failure shows up.

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

## Sources

[OpenTelemetry Sampling](https://opentelemetry.io/docs/concepts/sampling/) · [OpenTelemetry Trace API](https://opentelemetry.io/docs/specs/otel/trace/api/) · [How to Keep Failed AI Traces With Tail Sampling - sinc-LLM](https://sincllm.com/blog/retain-failed-ai-traces-with-tail-sampling) · [Load-balancing exporter, opentelemetry-collector-contrib](https://github.com/open-telemetry/opentelemetry-collector-contrib/tree/main/exporter/loadbalancingexporter) · [LLM trace sampling](https://mcpd.sh/blog/llm-trace-sampling) · [mcpd docs: evaluation](https://mcpd.sh/docs/evaluation) · [mcpd docs: privacy](https://mcpd.sh/docs/privacy) · [mcpd README](https://github.com/loruorg/mcpd).

Facts checked on 22 December 2026 against 11 sources.
