---
description: "An OpenTelemetry Collector config for LLM traces: an otlp receiver, memory_limiter, redaction and batch into an otlp_http exporter, plus tail sampling."
faq:
  - answer: "Not if your backend accepts OTLP, as mcpd does over HTTP and gRPC. Run one to redact before export, sample whole traces, buffer through an outage or fan out to several destinations."
    question: "Do I need a Collector for LLM traces?"
  - answer: "No. The receiving side works it out from the token counts and a per-model rate."
    question: "Does the Collector add cost to spans?"
  - answer: "You can write a transform for it, but mcpd reads both conventions, so you don't need to."
    question: "Can it convert llm.* to gen_ai.*?"
  - answer: "Either works. The defaults are port 4317 for gRPC and 4318 for HTTP. otlp_http suits proxies and JSON."
    question: "Should I export over gRPC or HTTP?"
image: /blog/opentelemetry-collector-llm-traces/featured-8e0bbc805bca.webp
image_alt: An isometric illustration shows a person at a desk coding, connected to abstract flows of data and network diagrams.
publishDate: "2026-12-27"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/opentelemetry-collector-llm-traces#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q8777\",\"@type\":\"Thing\",\"description\":\"application-layer protocol for transferring web resources\",\"name\":\"HTTP\",\"sameAs\":[\"https://en.wikipedia.org/wiki/HTTP\",\"https://www.wikidata.org/wiki/Q8777\",\"https://www.google.com/search?kgmid=/m/03hgt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q26356541\",\"@type\":\"Thing\",\"description\":\"cross-platform binary RPC protocol\",\"name\":\"GRPC\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GRPC\",\"https://www.wikidata.org/wiki/Q26356541\",\"https://www.google.com/search?kgmid=/g/11cp5mklv8\"]}],\"datePublished\":\"2026-12-27\",\"description\":\"An OpenTelemetry Collector config for LLM traces: an otlp receiver, memory_limiter, redaction and batch into an otlp_http exporter, plus tail sampling.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Not if your backend accepts OTLP, as mcpd does over HTTP and gRPC. Run one to redact before export, sample whole traces, buffer through an outage or fan out to several destinations.\"},\"name\":\"Do I need a Collector for LLM traces?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. The receiving side works it out from the token counts and a per-model rate.\"},\"name\":\"Does the Collector add cost to spans?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can write a transform for it, but mcpd reads both conventions, so you don't need to.\"},\"name\":\"Can it convert llm.* to gen_ai.*?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Either works. The defaults are port 4317 for gRPC and 4318 for HTTP. otlp_http suits proxies and JSON.\"},\"name\":\"Should I export over gRPC or HTTP?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q209867\",\"@type\":\"Thing\",\"description\":\"data and measurements transferred from a remote location to receiving equipment for monitoring\",\"name\":\"Telemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Telemetry\",\"https://www.wikidata.org/wiki/Q209867\",\"https://www.google.com/search?kgmid=/g/121m7wmb\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q1645574\",\"@type\":\"Thing\",\"description\":\"data serialization format\",\"name\":\"Protocol Buffers\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Protocol_Buffers\",\"https://www.wikidata.org/wiki/Q1645574\",\"https://www.google.com/search?kgmid=/m/04dzxdz\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q22661306\",\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]}],\"name\":\"Set up an OpenTelemetry Collector for LLM traces\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/L9WEc-9JXpSB_rLxJww1C7rw3T2QlZ4o.webp\"},\"url\":\"https://mcpd.sh/blog/opentelemetry-collector-llm-traces\"},{\"@id\":\"https://mcpd.sh/blog/opentelemetry-collector-llm-traces#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q8777\"},{\"@id\":\"https://www.wikidata.org/wiki/Q26356541\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"Tail Sampling Processor | opentelemetry-collector-contrib\",\"url\":\"https://github.com/open-telemetry/opentelemetry-collector-contrib/blob/main/processor/tailsamplingprocessor/README.md\"},{\"@type\":\"CreativeWork\",\"name\":\"OTLP gRPC Exporter | opentelemetry-collector\",\"url\":\"https://github.com/open-telemetry/opentelemetry-collector/blob/main/exporter/otlpexporter/README.md\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"OTLP Specification\",\"url\":\"https://opentelemetry.io/docs/specs/otlp/\"},{\"@type\":\"CreativeWork\",\"name\":\"Configuration | OpenTelemetry\",\"url\":\"https://opentelemetry.io/docs/collector/configuration/\"},{\"@type\":\"CreativeWork\",\"name\":\"OTLP/HTTP Exporter README\",\"url\":\"https://github.com/open-telemetry/opentelemetry-collector/blob/main/exporter/otlphttpexporter/README.md\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/blog/llm-trace-gdpr\"},{\"@type\":\"CreativeWork\",\"name\":\"Filter processor README\",\"url\":\"https://github.com/open-telemetry/opentelemetry-collector-contrib/tree/main/processor/filterprocessor\"},{\"@type\":\"CreativeWork\",\"name\":\"Redaction processor README\",\"url\":\"https://github.com/open-telemetry/opentelemetry-collector-contrib/tree/main/processor/redactionprocessor\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"Collector - OpenTelemetry\",\"url\":\"https://opentelemetry.io/docs/collector/\"}],\"dateModified\":\"2026-12-27\",\"datePublished\":\"2026-12-27\",\"description\":\"An OpenTelemetry Collector config for LLM traces: an otlp receiver, memory_limiter, redaction and batch into an otlp_http exporter, plus tail sampling.\",\"headline\":\"Set up an OpenTelemetry Collector for LLM traces\",\"image\":\"https://api.birchseek.com/m/L9WEc-9JXpSB_rLxJww1C7rw3T2QlZ4o.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/opentelemetry-collector-llm-traces#webpage\"},\"keywords\":[\"opentelemetry collector for llm traces\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/opentelemetry-collector-llm-traces#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q209867\"},{\"@id\":\"https://www.wikidata.org/wiki/Q364\"},{\"@id\":\"https://www.wikidata.org/wiki/Q1645574\"},{\"@id\":\"https://www.wikidata.org/wiki/Q22661306\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":931},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"large language model company\",\"name\":\"LlamaIndex\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LlamaIndex\",\"https://www.wikidata.org/wiki/Q125446413\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - opentelemetry
  - otel collector
  - llm observability
  - tail sampling
  - redaction
  - otlp
title: "Set up an OpenTelemetry Collector for LLM traces"
---

An OpenTelemetry Collector for LLM traces is one pipeline: an `otlp` receiver, then `memory_limiter`, a redaction step and `batch`, then an `otlp_http` exporter, all wired under `service`. You may not need one. A backend such as mcpd [ingests OTLP directly](https://mcpd.sh/docs/opentelemetry), so a plain SDK exporter can reach it.

Use a Collector to strip prompts before they leave your network, to sample whole traces, to buffer through an outage, or to send to several backends.

## The config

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

1. Save it as `config.yaml`. Bind `0.0.0.0` only when agents run in other containers or pods, and `localhost` on a single host. The [OTLP defaults](https://opentelemetry.io/docs/specs/otlp/) are port 4318 for HTTP and 4317 for gRPC.
2. Keep the processor order. `memory_limiter` goes first so it can refuse data before anything allocates for it. `batch` goes last so it groups spans that are already masked.
3. This redaction step masks emails and secret-looking keys and keeps prompts. The next section strips them.
4. Leave `/v1/traces` off the endpoint, because [the exporter adds it](https://github.com/open-telemetry/opentelemetry-collector/blob/main/exporter/otlphttpexporter/README.md). Take the project key from [mcpd.sh/app](https://mcpd.sh/app).
5. Use the names `otlp_grpc` and `otlp_http`. `otlp` and `otlphttp` are [deprecated aliases](https://github.com/open-telemetry/opentelemetry-collector/blob/main/exporter/otlpexporter/README.md) for exporters.
6. List every component under `service`. [One that is configured but missing there](https://opentelemetry.io/docs/collector/configuration/) does nothing.
7. Run `otelcol-contrib validate --config=config.yaml`, which prints nothing when the file is valid. You need the contrib build for the redaction processor.
8. Start the Collector and send one request from your agent.

## How do you strip prompts and completions?

Give the redaction processor an allow-list of metadata keys:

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

Anything you don't list disappears, including attributes your backend groups by.

The [filter processor](https://github.com/open-telemetry/opentelemetry-collector-contrib/tree/main/processor/filterprocessor) can drop whole spans, but its README warns "Dropping a span may lead to orphaned spans if the dropped span is a parent."

mcpd also redacts on receipt, [before storage](https://mcpd.sh/docs/privacy). For the personal-data side, see [LLM traces and GDPR](https://mcpd.sh/blog/llm-trace-gdpr).

## Where should the Collector run?

In two tiers, if you sample. One Collector beside each app takes OTLP over `localhost` and batches it. A gateway tier behind them holds the sampling policies and the backend credentials. [LLM tracing on Kubernetes](https://mcpd.sh/blog/llm-tracing-kubernetes) covers the cluster side.

When the backend is down, spans wait in the exporter's `sending_queue` and are retried under `retry_on_failure`. A long outage still drops spans once the queue fills. `memory_limiter` protects the Collector by refusing data, which saves the spans only if the sender retries.

Tail sampling needs the gateway because ["all spans for a given trace MUST be received by the same collector instance for effective sampling decisions"](https://github.com/open-telemetry/opentelemetry-collector-contrib/blob/main/processor/tailsamplingprocessor/README.md). The first tier reaches it through the `loadbalancing` exporter, keyed on trace ID:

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

Tune these thresholds to your own traffic. If a refund agent normally produces about 12 spans per run, the `span_count` policy keeps a run that loops past 50, and ordinary runs fall through to the 5% ratio. The guides to [LLM trace sampling](https://mcpd.sh/blog/llm-trace-sampling) and [tail sampling](https://mcpd.sh/blog/tail-sampling-llm-traces) go further.

## Can you skip the Collector?

Yes, with mcpd. Set two environment variables and a project key:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

It also accepts protobuf over HTTP and gRPC, and reads both `gen_ai.*` and OpenInference `llm.*`, so you don't need a processor to normalise attribute names. A daemon you run also redacts, samples and [forwards to several destinations](https://github.com/loruorg/mcpd) as OTLP. Keep a Collector when prompts must be removed before they leave your network.

## How do you get from a bad run to its prompt and cost?

A Collector [receives, processes and exports](https://opentelemetry.io/docs/collector/) telemetry. It doesn't price spans. mcpd [prices each step at ingest](https://mcpd.sh/docs/cost), and a model it doesn't know has no cost.

1. Sort runs by cost and open the top one.
2. Read the child spans in order. A looping agent shows the same tool span with identical arguments.
3. Open the model step just before the first repeat and read its prompt and completion.

[Why an LLM bill is high](https://mcpd.sh/blog/llm-bill-high) and [LLM cost per project](https://mcpd.sh/blog/llm-cost-per-project) go further, and the [concepts page](https://mcpd.sh/docs/concepts) defines run, trace and step.

## Frequently asked questions

### Do I need a Collector for LLM traces?

Not if your backend accepts OTLP, as [mcpd does](https://mcpd.sh/docs/opentelemetry) over HTTP and gRPC. Run one to redact before export, sample whole traces, buffer through an outage or fan out to several destinations.

### Does the Collector add cost to spans?

No. The receiving side works it out from the token counts and a per-model rate.

### Can it convert `llm.*` to `gen_ai.*`?

You can write a transform for it, but mcpd reads both conventions, so you don't need to.

### Should I export over gRPC or HTTP?

Either works. The [defaults](https://opentelemetry.io/docs/specs/otlp/) are port 4317 for gRPC and 4318 for HTTP. `otlp_http` suits proxies and JSON.

## Sources

[OpenTelemetry · mcpd](https://mcpd.sh/docs/opentelemetry) · [Tail Sampling Processor | opentelemetry-collector-contrib](https://github.com/open-telemetry/opentelemetry-collector-contrib/blob/main/processor/tailsamplingprocessor/README.md) · [OTLP gRPC Exporter | opentelemetry-collector](https://github.com/open-telemetry/opentelemetry-collector/blob/main/exporter/otlpexporter/README.md) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [OTLP Specification](https://opentelemetry.io/docs/specs/otlp/) · [OTLP/HTTP Exporter README](https://github.com/open-telemetry/opentelemetry-collector/blob/main/exporter/otlphttpexporter/README.md) · [Redaction processor README](https://github.com/open-telemetry/opentelemetry-collector-contrib/tree/main/processor/redactionprocessor) · [mcpd README](https://github.com/loruorg/mcpd).

Facts checked on 24 December 2026 against 13 sources.
