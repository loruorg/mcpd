---
description: Need LLM tracing on Kubernetes? Set two OpenTelemetry env vars in the agent Deployment and keep the key in a Secret. Start with a first trace in five steps.
faq:
  - answer: "You don't need an OpenTelemetry Collector for LLM tracing. The OpenTelemetry exporter in your agent pod can send OTLP straight to mcpd, over HTTP or gRPC. A collector or mcpd's relay mode is optional, useful for one egress point, extra processing, or a copy sent to a backend you already run."
    question: Do I need an OpenTelemetry Collector for LLM tracing?
  - answer: You can keep Datadog, Grafana, or whichever backend you already use. mcpd forwards what it stores as OTLP to any endpoint you name. It has presets for Langfuse, LangSmith, Datadog, Honeycomb and Grafana, among others, so your existing tooling can stay in place.
    question: Can I keep Datadog, Grafana or another backend?
  - answer: "The agent keeps running if mcpd is down. mcpd is not a proxy, so the agent's calls to the model never pass through it. The native SDKs never block or throw when mcpd is unreachable, so your agent code carries on without errors from the tracing layer."
    question: What happens to my agent if mcpd is down?
  - answer: "You don't have to keep every run, since sampling lets you decide which runs are stored and which are dropped. Sampling has five modes, which are always, never, ratio, deterministic and tail. Our guide to LLM trace sampling covers which runs to keep."
    question: Do I have to keep every run?
image: /blog/llm-tracing-kubernetes/featured-0d5413f3ed45.webp
image_alt: Illustration for How to set up LLM tracing on Kubernetes in 5 steps
publishDate: "2026-12-17"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/llm-tracing-kubernetes#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q22661306\",\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]}],\"datePublished\":\"2026-12-17\",\"description\":\"Need LLM tracing on Kubernetes? Set two OpenTelemetry env vars in the agent Deployment and keep the key in a Secret. Start with a first trace in five steps.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You don't need an OpenTelemetry Collector for LLM tracing. The OpenTelemetry exporter in your agent pod can send OTLP straight to mcpd, over HTTP or gRPC. A collector or mcpd's relay mode is optional, useful for one egress point, extra processing, or a copy sent to a backend you already run.\"},\"name\":\"Do I need an OpenTelemetry Collector for LLM tracing?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can keep Datadog, Grafana, or whichever backend you already use. mcpd forwards what it stores as OTLP to any endpoint you name. It has presets for Langfuse, LangSmith, Datadog, Honeycomb and Grafana, among others, so your existing tooling can stay in place.\"},\"name\":\"Can I keep Datadog, Grafana or another backend?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The agent keeps running if mcpd is down. mcpd is not a proxy, so the agent's calls to the model never pass through it. The native SDKs never block or throw when mcpd is unreachable, so your agent code carries on without errors from the tracing layer.\"},\"name\":\"What happens to my agent if mcpd is down?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You don't have to keep every run, since sampling lets you decide which runs are stored and which are dropped. Sampling has five modes, which are always, never, ratio, deterministic and tail. Our guide to LLM trace sampling covers which runs to keep.\"},\"name\":\"Do I have to keep every run?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q43399271\",\"@type\":\"Thing\",\"description\":\"platform for data analytics and monitoring\",\"name\":\"Grafana\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Grafana\",\"https://www.wikidata.org/wiki/Q43399271\",\"https://www.google.com/search?kgmid=/g/11fy132gmf\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q137793309\",\"@type\":\"Thing\",\"description\":\"open-source software for large language model inference\",\"name\":\"VLLM\",\"sameAs\":[\"https://en.wikipedia.org/wiki/VLLM\",\"https://www.wikidata.org/wiki/Q137793309\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q21708200\",\"@type\":\"Organization\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\",\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q16248637\",\"@type\":\"Organization\",\"description\":\"US IT company\",\"name\":\"Datadog\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Datadog\",\"https://www.wikidata.org/wiki/Q16248637\",\"https://www.google.com/search?kgmid=/m/0wfvvyq\"]}],\"name\":\"How to set up LLM tracing on Kubernetes in 5 steps\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/Da_HZLurv7TdmSXW3zrhTlteb6N2A-RP.webp\"},\"url\":\"https://mcpd.sh/blog/llm-tracing-kubernetes\"},{\"@id\":\"https://mcpd.sh/blog/llm-tracing-kubernetes#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q22661306\"},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: privacy\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd: the unopinionated agent observatory\",\"url\":\"https://mcpd.sh/\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: cost\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: alerting\",\"url\":\"https://mcpd.sh/docs/alerting\"},{\"@type\":\"CreativeWork\",\"name\":\"Secrets | Kubernetes\",\"url\":\"https://kubernetes.io/docs/concepts/configuration/secret/\"},{\"@type\":\"CreativeWork\",\"name\":\"OTLP/HTTP Exporter, OpenTelemetry Collector\",\"url\":\"https://github.com/open-telemetry/opentelemetry-collector/blob/main/exporter/otlphttpexporter/README.md\"},{\"@type\":\"CreativeWork\",\"name\":\"Downward API | Kubernetes\",\"url\":\"https://kubernetes.io/docs/concepts/workloads/pods/downward-api/\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: Operations\",\"url\":\"https://mcpd.sh/docs/operations\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: Configuration\",\"url\":\"https://mcpd.sh/docs/configuration\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: OpenTelemetry\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"Trace Context, W3C Recommendation\",\"url\":\"https://www.w3.org/TR/trace-context/\"},{\"@type\":\"CreativeWork\",\"name\":\"vLLM Production Metrics\",\"url\":\"https://docs.vllm.ai/en/latest/usage/metrics.html\"},{\"@type\":\"CreativeWork\",\"name\":\"LLM traces and GDPR\",\"url\":\"https://mcpd.sh/blog/llm-trace-gdpr\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd accounts documentation\",\"url\":\"https://mcpd.sh/docs/accounts\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd security documentation\",\"url\":\"https://mcpd.sh/docs/security\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: forwarding\",\"url\":\"https://mcpd.sh/docs/forwarding\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: sampling\",\"url\":\"https://mcpd.sh/blog/llm-trace-sampling\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: integrating\",\"url\":\"https://mcpd.sh/docs/integrating\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: relay\",\"url\":\"https://mcpd.sh/docs/relay\"}],\"dateModified\":\"2026-12-17\",\"datePublished\":\"2026-12-17\",\"description\":\"Need LLM tracing on Kubernetes? Set two OpenTelemetry env vars in the agent Deployment and keep the key in a Secret. Start with a first trace in five steps.\",\"headline\":\"How to set up LLM tracing on Kubernetes in 5 steps\",\"image\":\"https://api.birchseek.com/m/Da_HZLurv7TdmSXW3zrhTlteb6N2A-RP.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/llm-tracing-kubernetes#webpage\"},\"keywords\":[\"llm tracing on kubernetes\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/llm-tracing-kubernetes#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q43399271\"},{\"@id\":\"https://www.wikidata.org/wiki/Q137793309\"},{\"@id\":\"https://www.wikidata.org/wiki/Q21708200\"},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\"},{\"@id\":\"https://www.wikidata.org/wiki/Q16248637\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1944},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - llm tracing
  - kubernetes
  - opentelemetry
  - ai agents
  - vllm
  - observability
title: How to set up LLM tracing on Kubernetes in 5 steps
---

LLM tracing on Kubernetes is an OpenTelemetry exporter in the agent pod pointed at a tracing daemon.

Your agent passed on your laptop. In the cluster it runs as several pods, and the Pod log shows a 200 from the model API and nothing about what the model said. mcpd closes that gap as a process beside the agent, [hosted](https://mcpd.sh/app) or built from source, in any language and framework, with no library to adopt.

Once it's running, you can reach a first trace, find the one bad run among thousands, join it to a vLLM server and keep prompt data under control.

> **Key Takeaways**
> - Agent pods need only environment variables and a Secret, so the agent's code stays untouched.
> - Add new or self-hosted models to your own price book, since a missing price leaves a step's cost empty.
> - A `traceparent` header plus the server's queue for the same minute separates a saturated vLLM server from a heavy request.
> - Give agent pods an ingest-only key and set redaction before production prompts reach the store.

## How do you set up LLM tracing on Kubernetes?

Setting up LLM tracing on Kubernetes takes five steps across one Deployment and one Secret, with no package added to the agent. The route is OpenTelemetry's OTLP, so any language and framework works.

![Illustration for How do you set up LLM tracing on Kubernetes?](/blog/llm-tracing-kubernetes/image-1-9671e6cd00e3.webp)

1. Pick the target. For the hosted version, [sign up free](https://mcpd.sh/app) and use `https://api.mcpd.sh`. For your own cluster, build mcpd from source (`make build`, repository at github.com/loruorg/mcpd) and put it behind a ClusterIP Service. You've succeeded when the Service has endpoints.
2. Put the project key in a Secret. Run `kubectl create secret generic mcpd-key --from-literal=key=YOUR_KEY` with the key copied from your project. [Kubernetes documents reading a Secret](https://kubernetes.io/docs/concepts/configuration/secret/) into a container through `env[].valueFrom.secretKeyRef`, so the key never appears in the manifest.
3. Add the env block to the agent Deployment. [The hosted endpoint](https://mcpd.sh/docs/opentelemetry) takes `http/json` as its protocol.
4. Add pod identity. [The Downward API](https://kubernetes.io/docs/concepts/workloads/pods/downward-api/) exposes pod fields as environment variables, and `OTEL_RESOURCE_ATTRIBUTES` can build on them, so a run names the pod that produced it. Define `POD_NAME` before the variable that uses it.
5. Send one request and open the run. Restart the Deployment, call the agent once and open the project. You should see one trace with a span per model call, its prompt and completion, and `k8s.pod.name` on the resource.

```yaml
env:
  - name: OTEL_EXPORTER_OTLP_ENDPOINT
    value: "https://api.mcpd.sh"
  - name: OTEL_EXPORTER_OTLP_PROTOCOL
    value: "http/json"
  - name: MCPD_PROJECT_KEY
    valueFrom:
      secretKeyRef:
        name: mcpd-key
        key: key
  - name: POD_NAME
    valueFrom:
      fieldRef:
        fieldPath: metadata.name
  - name: OTEL_RESOURCE_ATTRIBUTES
    value: "k8s.pod.name=$(POD_NAME)"
```

For self-hosted, replace the endpoint with the Service's DNS name. The same OpenTelemetry docs page gives the header that carries the project key. Check it before you send traffic, because a wrong header means no data arrives.

[In-cluster mcpd](https://mcpd.sh/docs/operations) exposes `/readyz` for the readinessProbe and `/healthz` for the livenessProbe, and it shuts down gracefully on SIGTERM.

[A solo operator can run one binary](https://mcpd.sh/docs/configuration) on a SQLite file, which is the default. A platform team points the same artefact at Postgres or ClickHouse. The [five-minute walkthrough to a first trace](https://mcpd.sh/blog/start-tracing-ai-agents-free) shows the same setup outside Kubernetes.

If you already run an OpenTelemetry Collector, its [`otlphttp` exporter](https://github.com/open-telemetry/opentelemetry-collector/blob/main/exporter/otlphttpexporter/README.md), or forwarding from mcpd, keeps your existing backend in place. The agent's code and instrumentation stay unchanged.

## What does a trace of an agent run contain?

A trace of an agent run is a tree of spans: a root span for the run, with one child span for each model call, tool call and retrieval. Each model-call span carries `gen_ai.*` attributes for the operation, model and token usage, plus the prompt and completion, so you can read what every step received and returned.

```text
run (root span)
├── model call      gen_ai.* attributes, prompt, completion
├── tool call       arguments, result
├── retrieval       query, documents
└── model call      gen_ai.* attributes, prompt, completion
```

Here's the shape of each step's record, with placeholders where your values go.

```json
{
  "model_call": {
    "gen_ai.operation.name": "chat",
    "gen_ai.request.model": "<model>",
    "gen_ai.usage.input_tokens": "<n>",
    "gen_ai.usage.output_tokens": "<n>",
    "prompt": "<what the model received>",
    "completion": "<what the model returned>"
  },
  "tool_call": { "gen_ai.operation.name": "execute_tool", "arguments": "<json>", "result": "<json>" },
  "retrieval": { "gen_ai.operation.name": "retrieval", "query": "<text>", "documents": "<list>" }
}
```

The OpenInference spec describes the same tree with `openinference.span.kind` and `llm.*` attributes. mcpd reads both conventions, so [existing OpenTelemetry instrumentation](https://mcpd.sh/docs/opentelemetry) works unchanged.

### How is each step priced?

[mcpd prices each step once](https://mcpd.sh/docs/cost), at ingest, from a price book of per-million-token rates, and it handles cached tokens, long-prompt tiers and service tiers. It multiplies the step's token counts by the rates for its model.

A model missing from the price book has no cost, not a cost of zero. A zero would hide the spend on a dashboard, while an empty cost shows you which model to add. You can supply your own price book for self-hosted or newly released models.

## How do you get from a failing agent to the one run that explains it?

You get from a failing agent to the one run that explains it by taking the signal that complained, filtering to a single run, and reading that run's spans. Three complaints show the route.

1. A tool call loops. Filter to the failing runs and open one. In the waterfall, the same tool span repeats under the root span with near-identical inputs; compare the first two inputs and the result the model got back to see why it never accepted the answer.
2. Cost spikes. The cost monitor fires. Per-run and per-model cost narrows the spike to one run, and the per-step cost shows which model call resent context. The walk through [why an LLM bill is high](https://mcpd.sh/blog/llm-bill-high) goes deeper on this case.
3. One pod gives wrong answers. Run a [full-text search](https://mcpd.sh/) on what the model said, then filter the matches by `k8s.pod.name`. If the matching runs share one pod name, open one and read its prompt and completion.

When a lookup tool starts returning an empty list, the first route shows the lookup span repeated under one root span, each with the same order ID. That locates the loop at its cause.

[Monitors evaluate every 60 s](https://mcpd.sh/docs/alerting) on `error_rate`, `latency_p95`, `cost`, `score_mean`, `trace_count` and step-count divergence. Each one latches and fires once, so a loop that lasts an hour sends one webhook call, not 60. The monitor then calls your webhook.

A monitor resolves only on a real reading. If the agent stops sending runs, a quiet minute has no reading, so the monitor stays fired instead of reporting that the problem went away.

## How do you correlate LLM tracing on Kubernetes with vLLM?

You correlate an agent trace with vLLM by sending the trace id along with the model request, then reading the server's metrics for the same minute.

vLLM serves an OpenAI-compatible API, so the agent calls it the way it calls a hosted provider. The model-call span records the latency, the `gen_ai.*` token usage, the prompt and the completion, whichever server answers.

A slow answer shows up as a long span. The span alone doesn't say whether the agent or the server caused the wait.

The [W3C Trace Context Recommendation](https://www.w3.org/TR/trace-context/) defines the `traceparent` header with four fields: version, trace id, parent id and trace flags, separated by dashes.

If the server exports spans, they carry the same trace id and join the same trace under the model-call span.

The vLLM documentation says its metrics are [exposed through the `/metrics` endpoint](https://docs.vllm.ai/en/latest/usage/metrics.html) on the OpenAI-compatible API server. Those numbers are aggregates across all requests: they show the queue and the load around your span, and the span is the per-request record.

Read the two together:

1. Open the slow model-call span and note its start time and duration.
2. Look at the server's queue and load for that window.
3. A long span with a deep queue means the server was saturated.
4. A long span on an idle server points back at the request, so check the prompt tokens on the span.

| Model-call span | Server queue and load | What it points to |
| --- | --- | --- |
| Long | Deep queue | A saturated server |
| Long | Idle server | The request itself, so check the prompt tokens |

## How do you keep prompts safe with LLM tracing on Kubernetes?

You handle prompts and completions safely in a cluster by redacting before the write, keeping data for a set number of days and limiting who reads it. A trace store is a data store: every prompt is text a person wrote, and every completion can repeat it.

The [mcpd privacy documentation](https://mcpd.sh/docs/privacy) gives the reason for the order: "Redaction runs before the write, because a secret deleted afterwards was still written down." It runs on every signal, with four modes: drop, mask, partial and keyed hash.

A keyed hash keeps equal values equal, so you can count runs per customer without reading the address.

Retention is set in days, and erasure requests about a person are supported. The guide to [LLM traces and GDPR](https://mcpd.sh/blog/llm-trace-gdpr) covers that side.

Project keys are stored as SHA-256 hashes. Give the agent pods an ingest-only key, so a compromised pod can write traces but can't read them.

With no keys set, ingest and reads are open, which suits a laptop only. In a cluster, set the ingest-only key, the redaction modes and the retention period before production prompts reach the store.

On your own cluster, start the daemon with [`--accounts`](https://mcpd.sh/docs/accounts). That adds organisations, roles (viewer, member, admin, owner), single sign-on with any OpenID Connect provider, SCIM, quotas and an audit log.

The audit log answers "who saw what" with a record. The guide to [SSO for LLM observability](https://mcpd.sh/blog/sso-llm-observability) lists what to check.

## Frequently asked questions

### Do I need an OpenTelemetry Collector for LLM tracing?

No. The OpenTelemetry exporter in your agent pod can send OTLP straight to mcpd, over HTTP or gRPC. [A collector or mcpd's relay mode](https://mcpd.sh/docs/relay) is optional, useful for one egress point, extra processing, or a copy sent to a backend you already run.

### Can I keep Datadog, Grafana or another backend?

Yes. [mcpd forwards what it stores](https://github.com/loruorg/mcpd) as OTLP to any endpoint you name, [with presets for Langfuse](https://mcpd.sh/docs/forwarding), LangSmith, Datadog, Honeycomb and Grafana, among others.

### What happens to my agent if mcpd is down?

The agent keeps running. mcpd is not a proxy, so the agent's calls to the model never pass through it. [The native SDKs](https://mcpd.sh/docs/integrating) never block or throw when it's unreachable.

### Do I have to keep every run?

No. Sampling has five modes: always, never, ratio, deterministic and tail. The guide to [LLM trace sampling](https://mcpd.sh/blog/llm-trace-sampling) covers which runs to keep.

## Point one Deployment at mcpd and read the first run

Getting LLM tracing on Kubernetes running starts small: one Deployment, one change, one request and one run to open.

Start free at [mcpd.sh/app](https://mcpd.sh/app), create a project, and put its key in the Secret your pod already reads. Set `OTEL_EXPORTER_OTLP_ENDPOINT` to `https://api.mcpd.sh` and `OTEL_EXPORTER_OTLP_PROTOCOL` to `http/json`, then roll the pod. To run it yourself, build from source at github.com/loruorg/mcpd.

Open the run and check for a root span with nested spans for each model call, tool call and retrieval, token counts on each model step, and a cost. Then read the prompt on the first model call: it is the text the model received, which the pod log never showed.

When a second version of the agent ships, [compare runs on cost, latency and quality](https://mcpd.sh/blog/llm-run-comparison) to see what changed.

## Sources

[Secrets | Kubernetes](https://kubernetes.io/docs/concepts/configuration/secret/) · [mcpd docs: OpenTelemetry](https://mcpd.sh/docs/opentelemetry) · [mcpd: the unopinionated agent observatory](https://mcpd.sh/) · [mcpd docs: cost](https://mcpd.sh/docs/cost) · [mcpd docs: alerting](https://mcpd.sh/docs/alerting) · [mcpd docs: privacy](https://mcpd.sh/docs/privacy) · [mcpd security documentation](https://mcpd.sh/docs/security) · [mcpd README](https://github.com/loruorg/mcpd). Every other source is linked where the article cites it.
