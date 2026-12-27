---
description: Need an OpenTelemetry Collector for LLM traces? Wire an otlp receiver, memory_limiter, redaction and batch to an otlp_http exporter. Get the full YAML config.
faq:
  - answer: "You don't need a Collector, because an application can export OTLP straight to a backend that accepts it. A Collector becomes worthwhile when you want to redact prompts, sample whole traces, buffer through an outage or fan out to several destinations. mcpd also receives OTLP directly over HTTP and gRPC."
    question: Do I need a Collector for LLM traces?
  - answer: The Collector does not add cost to spans. Cost comes from token usage attributes and a per-model rate that the receiving side applies. The cost figure is therefore produced on the receiving side, using the token usage attributes that the spans carry.
    question: Does the Collector add cost to spans?
  - answer: Converting llm.* attributes to gen_ai.* is unnecessary when you send traces to mcpd, which reads both the GenAI and OpenInference conventions. Spans using either naming scheme can arrive as they are, so no attribute renaming step is needed in the pipeline.
    question: Can it convert `llm.*` to `gen_ai.*`?
  - answer: Both gRPC and HTTP work for exporting OTLP, so the choice depends on your setup. The OTLP defaults are port 4317 for gRPC and port 4318 for HTTP. The otlp_http option suits proxies and JSON, and mcpd receives OTLP over both HTTP and gRPC.
    question: Should I export over gRPC or HTTP?
image: /blog/opentelemetry-collector-llm-traces/featured-8e0bbc805bca.webp
image_alt: An isometric illustration shows a person at a desk coding, connected to abstract flows of data and network diagrams.
publishDate: "2026-12-27"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/opentelemetry-collector-llm-traces#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q8777\",\"@type\":\"Thing\",\"description\":\"application-layer protocol for transferring web resources\",\"name\":\"HTTP\",\"sameAs\":[\"https://en.wikipedia.org/wiki/HTTP\",\"https://www.wikidata.org/wiki/Q8777\",\"https://www.google.com/search?kgmid=/m/03hgt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q26356541\",\"@type\":\"Thing\",\"description\":\"cross-platform binary RPC protocol\",\"name\":\"GRPC\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GRPC\",\"https://www.wikidata.org/wiki/Q26356541\",\"https://www.google.com/search?kgmid=/g/11cp5mklv8\"]}],\"datePublished\":\"2026-12-27\",\"description\":\"Need an OpenTelemetry Collector for LLM traces? Wire an otlp receiver, memory_limiter, redaction and batch to an otlp_http exporter. Get the full YAML config.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You don't need a Collector, because an application can export OTLP straight to a backend that accepts it. A Collector becomes worthwhile when you want to redact prompts, sample whole traces, buffer through an outage or fan out to several destinations. mcpd also receives OTLP directly over HTTP and gRPC.\"},\"name\":\"Do I need a Collector for LLM traces?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The Collector does not add cost to spans. Cost comes from token usage attributes and a per-model rate that the receiving side applies. The cost figure is therefore produced on the receiving side, using the token usage attributes that the spans carry.\"},\"name\":\"Does the Collector add cost to spans?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Converting llm.* attributes to gen_ai.* is unnecessary when you send traces to mcpd, which reads both the GenAI and OpenInference conventions. Spans using either naming scheme can arrive as they are, so no attribute renaming step is needed in the pipeline.\"},\"name\":\"Can it convert `llm.*` to `gen_ai.*`?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Both gRPC and HTTP work for exporting OTLP, so the choice depends on your setup. The OTLP defaults are port 4317 for gRPC and port 4318 for HTTP. The otlp_http option suits proxies and JSON, and mcpd receives OTLP over both HTTP and gRPC.\"},\"name\":\"Should I export over gRPC or HTTP?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q209867\",\"@type\":\"Thing\",\"description\":\"data and measurements transferred from a remote location to receiving equipment for monitoring\",\"name\":\"Telemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Telemetry\",\"https://www.wikidata.org/wiki/Q209867\",\"https://www.google.com/search?kgmid=/g/121m7wmb\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q1645574\",\"@type\":\"Thing\",\"description\":\"data serialization format\",\"name\":\"Protocol Buffers\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Protocol_Buffers\",\"https://www.wikidata.org/wiki/Q1645574\",\"https://www.google.com/search?kgmid=/m/04dzxdz\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q22661306\",\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]}],\"name\":\"Set up an OpenTelemetry collector for LLM traces\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/L9WEc-9JXpSB_rLxJww1C7rw3T2QlZ4o.webp\"},\"url\":\"https://mcpd.sh/blog/opentelemetry-collector-llm-traces\"},{\"@id\":\"https://mcpd.sh/blog/opentelemetry-collector-llm-traces#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q8777\"},{\"@id\":\"https://www.wikidata.org/wiki/Q26356541\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"Tail Sampling Processor | opentelemetry-collector-contrib\",\"url\":\"https://github.com/open-telemetry/opentelemetry-collector-contrib/blob/main/processor/tailsamplingprocessor/README.md\"},{\"@type\":\"CreativeWork\",\"name\":\"OTLP gRPC Exporter | opentelemetry-collector\",\"url\":\"https://github.com/open-telemetry/opentelemetry-collector/blob/main/exporter/otlpexporter/README.md\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"OTLP Specification\",\"url\":\"https://opentelemetry.io/docs/specs/otlp/\"},{\"@type\":\"CreativeWork\",\"name\":\"Configuration | OpenTelemetry\",\"url\":\"https://opentelemetry.io/docs/collector/configuration/\"},{\"@type\":\"CreativeWork\",\"name\":\"OTLP/HTTP Exporter README\",\"url\":\"https://github.com/open-telemetry/opentelemetry-collector/blob/main/exporter/otlphttpexporter/README.md\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/blog/llm-trace-gdpr\"},{\"@type\":\"CreativeWork\",\"name\":\"Filter processor README\",\"url\":\"https://github.com/open-telemetry/opentelemetry-collector-contrib/tree/main/processor/filterprocessor\"},{\"@type\":\"CreativeWork\",\"name\":\"Redaction processor README\",\"url\":\"https://github.com/open-telemetry/opentelemetry-collector-contrib/tree/main/processor/redactionprocessor\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"Collector - OpenTelemetry\",\"url\":\"https://opentelemetry.io/docs/collector/\"}],\"dateModified\":\"2026-12-27\",\"datePublished\":\"2026-12-27\",\"description\":\"Need an OpenTelemetry Collector for LLM traces? Wire an otlp receiver, memory_limiter, redaction and batch to an otlp_http exporter. Get the full YAML config.\",\"headline\":\"Set up an OpenTelemetry collector for LLM traces\",\"image\":\"https://api.birchseek.com/m/L9WEc-9JXpSB_rLxJww1C7rw3T2QlZ4o.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/opentelemetry-collector-llm-traces#webpage\"},\"keywords\":[\"opentelemetry collector for llm traces\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/opentelemetry-collector-llm-traces#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q209867\"},{\"@id\":\"https://www.wikidata.org/wiki/Q364\"},{\"@id\":\"https://www.wikidata.org/wiki/Q1645574\"},{\"@id\":\"https://www.wikidata.org/wiki/Q22661306\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1590},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"large language model company\",\"name\":\"LlamaIndex\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LlamaIndex\",\"https://www.wikidata.org/wiki/Q125446413\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - opentelemetry
  - otel collector
  - llm observability
  - tail sampling
  - redaction
  - otlp
title: Set up an OpenTelemetry collector for LLM traces
---

**An OpenTelemetry Collector for LLM traces is one pipeline: an `otlp` receiver, then `memory_limiter`, a redaction step and `batch`, then an `otlp_http` exporter, all wired under `service`. The Collector is optional, because mcpd [ingests OTLP directly](https://mcpd.sh/docs/opentelemetry), so a plain SDK exporter can reach it with no Collector in between.**

This is for the engineer whose agent works on a laptop but loops overnight in production, with no error in the logs and a provider bill that spikes.

With an OpenTelemetry collector for LLM traces configured as shown here, prompts are stripped before export, tail sampling keeps the bad runs, and the `gen_ai.*` spans of each step lead from that bill to the one run that explains it.

> **Key Takeaways**
> - Strip prompts and completions in the Collector before export.
> - [Tail sampling](https://github.com/open-telemetry/opentelemetry-collector-contrib/blob/main/processor/tailsamplingprocessor/README.md) only works if every span of a trace reaches the same Collector.
> - Use `otlp_grpc` and `otlp_http`; `otlp` and `otlphttp` are [deprecated aliases](https://github.com/open-telemetry/opentelemetry-collector/blob/main/exporter/otlpexporter/README.md).
> - An unknown model has [no cost, not a cost of zero](https://mcpd.sh/docs/cost).

## How do you set up an OpenTelemetry Collector for LLM traces?

You set up an OpenTelemetry Collector for LLM traces by saving one YAML file that holds a receiver, three processors in a fixed order, an exporter and a pipeline listing them all.

![Illustration for How do you set up an OpenTelemetry Collector for LLM traces?](/blog/opentelemetry-collector-llm-traces/image-1-163674ed6779.webp)

```yaml
receivers:
  otlp:
    protocols:
      grpc:
        endpoint: 0.0.0.0:4317
      http:
        endpoint: 0.0.0.0:4318

processors:
  memory_limiter:
    check_interval: 1s
    limit_mib: 400
    spike_limit_mib: 100
  redaction:
    allow_all_keys: true
    blocked_key_patterns:
      - ".*(token|secret|password).*"
    blocked_values:
      - "[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\\.[a-z]{2,}"
  batch: {}

exporters:
  otlp_http:
    endpoint: https://api.mcpd.sh
    encoding: json
    headers:
      Authorization: "Bearer paste-your-project-key"

service:
  pipelines:
    traces:
      receivers: [otlp]
      processors: [memory_limiter, redaction, batch]
      exporters: [otlp_http]
```

1. **Save the file as `config.yaml`.** Bind `0.0.0.0` only when agents run in other containers or pods; on a single host, use `localhost`. The OTLP specification sets [port 4318 for HTTP](https://opentelemetry.io/docs/specs/otlp/), and 4317 is the gRPC port.
2. **Keep the processor order.** `memory_limiter` goes first so it can refuse data before anything allocates for it. `batch` goes last so it groups spans that are already masked.
3. **Decide what redaction keeps.** This redaction step masks emails and secret-looking keys but keeps prompts. To strip prompt content, set `allow_all_keys: false` and list the keys you want to keep.
4. **Leave `/v1/traces` off the endpoint.** The exporter's base `endpoint` gets [`/v1/traces` for traces](https://github.com/open-telemetry/opentelemetry-collector/blob/main/exporter/otlphttpexporter/README.md) added to it. Take the project key from the [mcpd OpenTelemetry docs](https://mcpd.sh/docs/opentelemetry).
5. **Wire everything under `service`.** The Collector configuration docs say that [a component configured but not defined in the service section is not enabled](https://opentelemetry.io/docs/collector/configuration/). A processor that's missing from `pipelines` does nothing.
6. **Validate the file with `otelcol-contrib validate --config=config.yaml`.** It prints nothing when the file's valid. Use the contrib build, because it includes the redaction processor.
7. **Run the Collector and send one request from your agent.** The first span appears in your project in mcpd.

## How does an OpenTelemetry Collector for LLM traces strip prompts and completions?

Prompts and completions stay out of exported spans when you strip them in the Collector.

If your instrumentation records them, you'll want a filter in place before data leaves your network.

The redaction processor takes an allow-list, so list the metadata keys and nothing else:

```yaml
processors:
  redaction:
    allow_all_keys: false
    allowed_keys:
      - gen_ai.operation.name
      - gen_ai.request.model
      - gen_ai.response.model
      - gen_ai.usage.input_tokens
      - gen_ai.usage.output_tokens
```

An attribute you don't list disappears, even one your backend groups by. Add `blocked_key_patterns` and `blocked_values` when you want matches masked instead.

The [filter processor](https://github.com/open-telemetry/opentelemetry-collector-contrib/tree/main/processor/filterprocessor) can drop spans, but its README warns "Dropping a span may lead to orphaned spans if the dropped span is a parent." Remove attributes with the transform processor or redaction instead.

mcpd applies the same idea on receipt: redaction (drop, mask, partial, keyed hash) runs before storage. Its [guide to LLM traces and GDPR](https://mcpd.sh/blog/llm-trace-gdpr), which also covers the personal-data side, says "Redaction runs before the write, because a secret deleted afterwards was still written down."

## Where should the OpenTelemetry Collector for LLM traces run, and what should it keep?

The Collector runs best in two tiers: one beside each app as an agent, and a gateway tier behind it that does tail sampling, because only the gateway sees whole traces.

The agent takes OTLP from the app over `localhost` and batches it. The gateway holds the sampling policies and the backend credentials. The [walkthrough of LLM tracing on Kubernetes](https://mcpd.sh/blog/llm-tracing-kubernetes) shows where each tier sits in a cluster.

When the backend is slow or down, spans wait in the exporter's `sending_queue` and are retried under `retry_on_failure`. The queue isn't endless, so a long outage still drops spans once it fills.

`memory_limiter` refuses incoming data when memory is high. That protects the Collector, but it doesn't save the spans unless the sender retries.

The [tail_sampling processor README](https://github.com/open-telemetry/opentelemetry-collector-contrib/blob/main/processor/tailsamplingprocessor/README.md) says that "all spans for a given trace MUST be received by the same collector instance for effective sampling decisions". Agents therefore reach the gateway tier through the `loadbalancing` exporter, keyed on trace ID:

```yaml
exporters:
  loadbalancing:
    routing_key: traceID
    protocol:
      otlp:
        tls:
          insecure: true
    resolver:
      dns:
        hostname: gateway-collector

processors:
  tail_sampling:
    decision_wait: 30s
    policies:
      - name: errors
        type: status_code
        status_code: { status_codes: [ERROR] }
      - name: slow
        type: latency
        latency: { threshold_ms: 20000 }
      - name: expensive
        type: numeric_attribute
        numeric_attribute: { key: gen_ai.usage.output_tokens, min_value: 8000 }
      - name: loops
        type: span_count
        span_count: { min_spans: 50 }
      - name: rest
        type: probabilistic
        probabilistic: { sampling_percentage: 5 }
```

Don't copy these thresholds as they are; tune them to your own traffic. If a refund agent normally produces about 12 spans per run, the `span_count` policy keeps a run that loops past 50 in full, while ordinary runs fall through to the 5% ratio.

A head-sampling ratio decides before the run finishes, so it'd discard that loop as readily as any other run. The guide to [LLM trace sampling](https://mcpd.sh/blog/llm-trace-sampling) covers the same rules in more detail.

## Can you send LLM traces straight to mcpd without a Collector?

You can send LLM traces straight to mcpd, because mcpd is itself an OTLP receiver and an app can export to it with no Collector.

The [OpenTelemetry page in the mcpd docs](https://mcpd.sh/docs/opentelemetry) covers OTLP ingestion with support for GenAI and OpenInference conventions, so spans carrying `gen_ai.*` or `llm.*` attributes both arrive readable. You don't need an attribute-normalising processor.

Set two environment variables, using a key from your project (create one at [mcpd.sh/app](https://mcpd.sh/app)):

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

The daemon also accepts protobuf over HTTP and gRPC. You don't install a vendor SDK or any package; key scopes and headers are on the same docs page.

Keep a Collector when you must redact before data leaves your network, or fan out to several backends. Otherwise redaction, sampling and retention also run at the receiving end, as the [mcpd privacy docs](https://mcpd.sh/docs/privacy) describe.

The data can always leave: the [mcpd README](https://github.com/loruorg/mcpd) says mcpd forwards what it stores as OTLP to any endpoint you name. Nothing travels through it to reach a model, so it can't slow or break the agent.

## How do you get from a bad run to its prompt, answer and cost?

You get from a bad run to its prompt, answer and cost by opening the most expensive run and reading its spans in order.

Each model span carries `gen_ai.operation.name`, `gen_ai.request.model`, `gen_ai.usage.input_tokens` and `gen_ai.usage.output_tokens`. Spans that belong to one chat also share a `gen_ai.conversation.id`.

1. Sort runs by cost per run in the mcpd interface and open the top one.
2. Open the root span and read the child spans in order. A looping agent shows the same tool span repeated with identical arguments until the loop ends.
3. Open the model step just before the first repeat and read its exact prompt and completion. Don't stop at the final answer, because the cause usually sits in an earlier step.

The guide to [finding why an LLM bill is high](https://mcpd.sh/blog/llm-bill-high) goes further, and the [mcpd concepts page](https://mcpd.sh/docs/concepts) defines run, trace and step. To split spend by team, see [LLM cost per project](https://mcpd.sh/blog/llm-cost-per-project).

A Collector only [receives, processes and exports telemetry](https://opentelemetry.io/docs/collector/), so it doesn't price spans. The receiving side does: [mcpd prices each step once at ingest](https://mcpd.sh/docs/cost) from a price book of per-million-token rates, and an unknown model has no cost, not a cost of zero.

Full-text search finds a run by what the model said. Monitors on error rate, latency and cost latch and fire once.

## Frequently asked questions

### Do I need an OpenTelemetry collector for LLM traces?

An application can export OTLP straight to a backend that accepts it. Run a Collector to redact prompts, sample whole traces, buffer through an outage or fan out to several destinations. mcpd also [receives OTLP directly](https://mcpd.sh/docs/opentelemetry) over HTTP and gRPC.

### Does the Collector add cost to spans?

No. Cost comes from token usage attributes and a per-model rate that's applied by the receiving side.

### Can it convert `llm.*` to `gen_ai.*`?

You don't need to with mcpd, which reads both the GenAI and OpenInference conventions.

### Should I export over gRPC or HTTP?

Either works. The [OTLP defaults](https://opentelemetry.io/docs/specs/otlp/) are port 4317 for gRPC and 4318 for HTTP, and `otlp_http` suits proxies and JSON.

## Send your first LLM trace to mcpd

Set `OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh` and `OTEL_EXPORTER_OTLP_PROTOCOL=http/json`, or point the `otlp_http` exporter in your Collector at the same address with a project key. Then open the first run once it's arrived in the interface.

Next, run `otelcol-contrib validate --config=config.yaml`, switch the redaction processor to an allow-list of `gen_ai.*` metadata keys, and move tail sampling to a gateway tier behind the `loadbalancing` exporter.

## Sources

[OpenTelemetry · mcpd](https://mcpd.sh/docs/opentelemetry) · [Tail Sampling Processor | opentelemetry-collector-contrib](https://github.com/open-telemetry/opentelemetry-collector-contrib/blob/main/processor/tailsamplingprocessor/README.md) · [OTLP gRPC Exporter | opentelemetry-collector](https://github.com/open-telemetry/opentelemetry-collector/blob/main/exporter/otlpexporter/README.md) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [OTLP Specification](https://opentelemetry.io/docs/specs/otlp/) · [OTLP/HTTP Exporter README](https://github.com/open-telemetry/opentelemetry-collector/blob/main/exporter/otlphttpexporter/README.md) · [Redaction processor README](https://github.com/open-telemetry/opentelemetry-collector-contrib/tree/main/processor/redactionprocessor) · [mcpd README](https://github.com/loruorg/mcpd). Every other source is linked where the article cites it.

Facts checked on 24 December 2026 against 13 sources.
