---
description: "Set up LLM tracing on Kubernetes: OpenTelemetry env vars in the agent Deployment, the key in a Secret, and a first trace in five steps."
faq:
  - answer: "No. The exporter in your agent pod can send OTLP straight to mcpd, over HTTP or gRPC. A collector or mcpd's relay mode helps when you want one egress point, extra processing, or a copy sent to another backend."
    question: "Do I need an OpenTelemetry Collector for LLM tracing?"
  - answer: "Yes. A daemon you run forwards what it stores as OTLP to any endpoint you name, with presets for Langfuse, LangSmith, Datadog, Honeycomb and Grafana, among others."
    question: "Can I keep Datadog, Grafana or another backend?"
  - answer: "It keeps running. The agent's calls to the model never pass through mcpd, and the SDKs never block or throw when it's unreachable."
    question: "What happens to my agent if mcpd is down?"
  - answer: "No. You can keep a fixed share, or use tail sampling to keep the failed, slow and costly runs and a share of the rest. See LLM trace sampling."
    question: "Do I have to keep every run?"
  - answer: "Give each deployment its own version, then compare runs on cost, latency and quality."
    question: "How do I compare two versions of the agent?"
image: /blog/llm-tracing-kubernetes/featured-0d5413f3ed45.webp
image_alt: Illustration for How to set up LLM tracing on Kubernetes in 5 steps
publishDate: "2026-12-17"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/llm-tracing-kubernetes#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q22661306\",\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]}],\"dateModified\":\"2027-01-02\",\"datePublished\":\"2026-12-17\",\"description\":\"Set up LLM tracing on Kubernetes: OpenTelemetry env vars in the agent Deployment, the key in a Secret, and a first trace in five steps.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. The exporter in your agent pod can send OTLP straight to mcpd, over HTTP or gRPC. A collector or mcpd's relay mode helps when you want one egress point, extra processing, or a copy sent to another backend.\"},\"name\":\"Do I need an OpenTelemetry Collector for LLM tracing?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes. A daemon you run forwards what it stores as OTLP to any endpoint you name, with presets for Langfuse, LangSmith, Datadog, Honeycomb and Grafana, among others.\"},\"name\":\"Can I keep Datadog, Grafana or another backend?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"It keeps running. The agent's calls to the model never pass through mcpd, and the SDKs never block or throw when it's unreachable.\"},\"name\":\"What happens to my agent if mcpd is down?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. You can keep a fixed share, or use tail sampling to keep the failed, slow and costly runs and a share of the rest. See LLM trace sampling.\"},\"name\":\"Do I have to keep every run?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Give each deployment its own version, then compare runs on cost, latency and quality.\"},\"name\":\"How do I compare two versions of the agent?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q43399271\",\"@type\":\"Thing\",\"description\":\"platform for data analytics and monitoring\",\"name\":\"Grafana\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Grafana\",\"https://www.wikidata.org/wiki/Q43399271\",\"https://www.google.com/search?kgmid=/g/11fy132gmf\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q137793309\",\"@type\":\"Thing\",\"description\":\"open-source software for large language model inference\",\"name\":\"VLLM\",\"sameAs\":[\"https://en.wikipedia.org/wiki/VLLM\",\"https://www.wikidata.org/wiki/Q137793309\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q21708200\",\"@type\":\"Organization\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\",\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q16248637\",\"@type\":\"Organization\",\"description\":\"US IT company\",\"name\":\"Datadog\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Datadog\",\"https://www.wikidata.org/wiki/Q16248637\",\"https://www.google.com/search?kgmid=/m/0wfvvyq\"]}],\"name\":\"How to set up LLM tracing on Kubernetes in 5 steps\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/Da_HZLurv7TdmSXW3zrhTlteb6N2A-RP.webp\"},\"url\":\"https://mcpd.sh/blog/llm-tracing-kubernetes\"},{\"@id\":\"https://mcpd.sh/blog/llm-tracing-kubernetes#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q22661306\"},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: privacy\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd: the unopinionated agent observatory\",\"url\":\"https://mcpd.sh/\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: cost\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: alerting\",\"url\":\"https://mcpd.sh/docs/alerting\"},{\"@type\":\"CreativeWork\",\"name\":\"Secrets | Kubernetes\",\"url\":\"https://kubernetes.io/docs/concepts/configuration/secret/\"},{\"@type\":\"CreativeWork\",\"name\":\"OTLP/HTTP Exporter, OpenTelemetry Collector\",\"url\":\"https://github.com/open-telemetry/opentelemetry-collector/blob/main/exporter/otlphttpexporter/README.md\"},{\"@type\":\"CreativeWork\",\"name\":\"Downward API | Kubernetes\",\"url\":\"https://kubernetes.io/docs/concepts/workloads/pods/downward-api/\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: Operations\",\"url\":\"https://mcpd.sh/docs/operations\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: Configuration\",\"url\":\"https://mcpd.sh/docs/configuration\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: OpenTelemetry\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"Trace Context, W3C Recommendation\",\"url\":\"https://www.w3.org/TR/trace-context/\"},{\"@type\":\"CreativeWork\",\"name\":\"vLLM Production Metrics\",\"url\":\"https://docs.vllm.ai/en/latest/usage/metrics.html\"},{\"@type\":\"CreativeWork\",\"name\":\"LLM traces and GDPR\",\"url\":\"https://mcpd.sh/blog/llm-trace-gdpr\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd accounts documentation\",\"url\":\"https://mcpd.sh/docs/accounts\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd security documentation\",\"url\":\"https://mcpd.sh/docs/security\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: forwarding\",\"url\":\"https://mcpd.sh/docs/forwarding\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: sampling\",\"url\":\"https://mcpd.sh/blog/llm-trace-sampling\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: integrating\",\"url\":\"https://mcpd.sh/docs/integrating\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: relay\",\"url\":\"https://mcpd.sh/docs/relay\"}],\"dateModified\":\"2027-01-02\",\"datePublished\":\"2026-12-17\",\"description\":\"Set up LLM tracing on Kubernetes: OpenTelemetry env vars in the agent Deployment, the key in a Secret, and a first trace in five steps.\",\"headline\":\"How to set up LLM tracing on Kubernetes in 5 steps\",\"image\":\"https://api.birchseek.com/m/Da_HZLurv7TdmSXW3zrhTlteb6N2A-RP.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/llm-tracing-kubernetes#webpage\"},\"keywords\":[\"llm tracing on kubernetes\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/llm-tracing-kubernetes#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q43399271\"},{\"@id\":\"https://www.wikidata.org/wiki/Q137793309\"},{\"@id\":\"https://www.wikidata.org/wiki/Q21708200\"},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\"},{\"@id\":\"https://www.wikidata.org/wiki/Q16248637\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1102},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@type\":\"Thing\",\"description\":\"data and measurements transferred from a remote location to receiving equipment for monitoring\",\"name\":\"Telemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Telemetry\",\"https://www.wikidata.org/wiki/Q209867\",\"https://www.google.com/search?kgmid=/g/121m7wmb\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - llm tracing
  - kubernetes
  - opentelemetry
  - ai agents
  - vllm
  - observability
title: "How to set up LLM tracing on Kubernetes in 5 steps"
updatedDate: "2027-01-02"
---

LLM tracing on Kubernetes is an OpenTelemetry exporter in the agent pod, pointed at a tracing daemon. The agent needs a few environment variables and a Secret, and its code stays untouched.

Without it, the pod log shows a 200 from the model API and nothing about what the model said. This guide uses mcpd as the daemon, [hosted](https://mcpd.sh/app) or in your own cluster.

## How do you set it up?

![Illustration for How do you set up LLM tracing on Kubernetes?](/blog/llm-tracing-kubernetes/image-1-9671e6cd00e3.webp)

1. Pick the target. For the hosted version, use `https://api.mcpd.sh`. For your own cluster, install the chart. It refuses to install without an ingest key and a read key: `helm install mcpd oci://ghcr.io/loruorg/charts/mcpd -n mcpd --create-namespace --set keys.ingest=$INGEST_KEY --set keys.read=$READ_KEY`.
2. Put the agent's key in a Secret: `kubectl create secret generic mcpd-key --from-literal=key=YOUR_KEY`. The Deployment [reads it](https://kubernetes.io/docs/concepts/configuration/secret/) through `env[].valueFrom.secretKeyRef`, so the key never appears in the manifest.
3. Add the env block below to the agent Deployment. Then add `OTEL_EXPORTER_OTLP_HEADERS` with the value `Authorization=Bearer $(MCPD_PROJECT_KEY)`, after the variable it uses. For your own cluster, replace the endpoint with the Service's DNS name.
4. Add pod identity. [The Downward API](https://kubernetes.io/docs/concepts/workloads/pods/downward-api/) exposes pod fields as environment variables, so a run names the pod that produced it. Define `POD_NAME` before the variable that uses it.
5. Roll the Deployment, call the agent once and open the project. You should see one trace with a span per model call, its prompt and completion, and `k8s.pod.name` on the resource.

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

If no data arrives, check the header first. The [OpenTelemetry docs page](https://mcpd.sh/docs/opentelemetry) has its exact form.

[In-cluster mcpd](https://mcpd.sh/docs/operations) exposes `/readyz` for the readinessProbe and `/healthz` for the livenessProbe, and shuts down gracefully on SIGTERM. It stores in [one SQLite file by default](https://mcpd.sh/docs/configuration), or in Postgres or ClickHouse for a team.

If you already run an OpenTelemetry Collector, its [`otlphttp` exporter](https://github.com/open-telemetry/opentelemetry-collector/blob/main/exporter/otlphttpexporter/README.md) can send mcpd a copy and keep your existing backend in place. For the same setup outside Kubernetes, see the [five-minute walkthrough](https://mcpd.sh/blog/start-tracing-ai-agents-free).

## What does the trace contain?

```text
run (root span)
├── model call      gen_ai.* attributes, prompt, completion
├── tool call       arguments, result
├── retrieval       query, documents
└── model call      gen_ai.* attributes, prompt, completion
```

Each step's record looks like this, with placeholders where your values go:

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

mcpd also reads OpenInference's `openinference.span.kind` and `llm.*` attributes.

[It prices each step once](https://mcpd.sh/docs/cost), at ingest, from a price book that handles cached tokens, long-prompt tiers and service tiers. A model missing from the book has an empty cost. Self-hosted models usually need this: add their rates to your own price book.

## How do you get from a complaint to one run?

A tool call loops: filter to the failing runs and open one. The same tool span repeats under the root with near-identical inputs. If a lookup tool started returning an empty list, each repeat has the same order ID and the same empty result.

Cost spikes: sort by cost, open the top run, and see which model call resent context. [Why an LLM bill is high](https://mcpd.sh/blog/llm-bill-high) goes deeper.

One pod gives wrong answers: [search](https://mcpd.sh/) for what the model said, and compare `k8s.pod.name` across the matching runs.

To hear about it first, add [monitors](https://mcpd.sh/docs/alerting) on `error_rate`, `latency_p95`, `cost`, `score_mean` or `trace_count`. They go in the daemon's config file, which mounts as a ConfigMap. Each is evaluated every 60 s and fires once, so a loop that lasts an hour sends one webhook call. It resolves only on a real reading, so an agent that stops sending runs doesn't clear it.

## How do you correlate a trace with vLLM?

vLLM serves an OpenAI-compatible API, so the model-call span looks the same as for a hosted provider. When that span is long, you need the server's side to know why.

Send the trace id along with the request in the [W3C `traceparent` header](https://www.w3.org/TR/trace-context/). If the server exports spans, they join the same trace. vLLM's metrics are [on the `/metrics` endpoint](https://docs.vllm.ai/en/latest/usage/metrics.html). They are aggregates across all requests, so match them to the span by time:

| Model-call span | Server queue and load | What it points to |
| --- | --- | --- |
| Long | Deep queue | A saturated server |
| Long | Idle server | The request itself, so check the prompt tokens |

## How do you keep prompts safe?

Every prompt is text a person wrote, and every completion can repeat it.

- Redact before the write. [mcpd has four modes](https://mcpd.sh/docs/privacy): drop, mask, partial and keyed hash. The hash keeps equal values equal, so you can count runs per customer without reading the address.
- Set retention in days. The guide to [LLM traces and GDPR](https://mcpd.sh/blog/llm-trace-gdpr) covers erasure requests.
- Give the agent pods an ingest-only key, so a compromised pod can write traces but can't read them.
- For a team, start the daemon with [`--accounts`](https://mcpd.sh/docs/accounts). That adds organisations with roles, single sign-on with any OpenID Connect provider, SCIM, quotas and [an audit log](https://mcpd.sh/blog/llm-audit-log). The guide to [SSO for LLM observability](https://mcpd.sh/blog/sso-llm-observability) lists what to check.

## Frequently asked questions

### Do I need an OpenTelemetry Collector for LLM tracing?

No. The exporter in your agent pod can send OTLP straight to mcpd, over HTTP or gRPC. A collector or [mcpd's relay mode](https://mcpd.sh/docs/relay) helps when you want one egress point, extra processing, or a copy sent to another backend.

### Can I keep Datadog, Grafana or another backend?

Yes. A daemon you run [forwards what it stores](https://github.com/loruorg/mcpd) as OTLP to any endpoint you name, [with presets](https://mcpd.sh/docs/forwarding) for Langfuse, LangSmith, Datadog, Honeycomb and Grafana, among others.

### What happens to my agent if mcpd is down?

It keeps running. The agent's calls to the model never pass through mcpd, and [the SDKs](https://mcpd.sh/docs/integrating) never block or throw when it's unreachable.

### Do I have to keep every run?

No. You can keep a fixed share, or use [tail sampling](https://mcpd.sh/blog/tail-sampling-llm-traces) to keep the failed, slow and costly runs and a share of the rest. See [LLM trace sampling](https://mcpd.sh/blog/llm-trace-sampling).

### How do I compare two versions of the agent?

Give each deployment its own version, then [compare runs on cost, latency and quality](https://mcpd.sh/blog/llm-run-comparison).

## Sources

[Secrets | Kubernetes](https://kubernetes.io/docs/concepts/configuration/secret/) · [mcpd docs: OpenTelemetry](https://mcpd.sh/docs/opentelemetry) · [mcpd: the unopinionated agent observatory](https://mcpd.sh/) · [mcpd docs: cost](https://mcpd.sh/docs/cost) · [mcpd docs: alerting](https://mcpd.sh/docs/alerting) · [mcpd docs: privacy](https://mcpd.sh/docs/privacy) · [mcpd security documentation](https://mcpd.sh/docs/security) · [mcpd README](https://github.com/loruorg/mcpd).
