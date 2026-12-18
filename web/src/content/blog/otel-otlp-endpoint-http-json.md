---
description: "Set up an OTel exporter OTLP endpoint for HTTP JSON: use OTEL_EXPORTER_OTLP_PROTOCOL=http/json and a base URL. Learn the 7 steps, then fix 404 and 415 errors."
faq:
  - answer: "The OTLP JSON exporter works from a browser, and the OpenTelemetry JavaScript docs describe browser use of the OTLP exporter over HTTP/JSON or HTTP/protobuf. The browser enforces CORS and any Content Security Policy, so the receiver must allow your page's origin and the policy's connect-src must include the endpoint, or the request is blocked before it leaves the page."
    question: Does the OTLP JSON exporter work from a browser?
  - answer: The default timeout for the OTLP exporter is 10 seconds, set with OTEL_EXPORTER_OTLP_TIMEOUT. Per-signal variants such as OTEL_EXPORTER_OTLP_TRACES_TIMEOUT override it for that one signal. If spans go missing, run curl -i against the exact URL first, before you change the timeout.
    question: What is the default timeout for the OTLP exporter?
  - answer: "The exporter code stays the same when the destination changes, because the endpoint is an environment variable, so moving from localhost to https://api.mcpd.sh only changes configuration. For a second backend, mcpd forwards what it stores as OTLP to any endpoint you name. A Collector in front of the application is the other fan-out route."
    question: Does the exporter change when the destination changes?
image: /blog/otel-otlp-endpoint-http-json/featured-7084880afb40.webp
image_alt: Illustration for Set the OTel exporter OTLP endpoint for HTTP JSON
publishDate: "2026-12-08"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/otel-otlp-endpoint-http-json#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q8777\",\"@type\":\"Thing\",\"description\":\"application-layer protocol for transferring web resources\",\"name\":\"HTTP\",\"sameAs\":[\"https://en.wikipedia.org/wiki/HTTP\",\"https://www.wikidata.org/wiki/Q8777\",\"https://www.google.com/search?kgmid=/m/03hgt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2063\",\"@type\":\"Thing\",\"description\":\"text-based open standard designed for human-readable data interchange\",\"name\":\"JSON\",\"sameAs\":[\"https://en.wikipedia.org/wiki/JSON\",\"https://www.wikidata.org/wiki/Q2063\",\"https://www.google.com/search?kgmid=/m/05cntt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q209867\",\"@type\":\"Thing\",\"description\":\"data and measurements transferred from a remote location to receiving equipment for monitoring\",\"name\":\"Telemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Telemetry\",\"https://www.wikidata.org/wiki/Q209867\",\"https://www.google.com/search?kgmid=/g/121m7wmb\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q26356541\",\"@type\":\"Thing\",\"description\":\"cross-platform binary RPC protocol\",\"name\":\"GRPC\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GRPC\",\"https://www.wikidata.org/wiki/Q26356541\",\"https://www.google.com/search?kgmid=/g/11cp5mklv8\"]}],\"datePublished\":\"2026-12-08\",\"description\":\"Set up an OTel exporter OTLP endpoint for HTTP JSON: use OTEL_EXPORTER_OTLP_PROTOCOL=http/json and a base URL. Learn the 7 steps, then fix 404 and 415 errors.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The OTLP JSON exporter works from a browser, and the OpenTelemetry JavaScript docs describe browser use of the OTLP exporter over HTTP/JSON or HTTP/protobuf. The browser enforces CORS and any Content Security Policy, so the receiver must allow your page's origin and the policy's connect-src must include the endpoint, or the request is blocked before it leaves the page.\"},\"name\":\"Does the OTLP JSON exporter work from a browser?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The default timeout for the OTLP exporter is 10 seconds, set with OTEL_EXPORTER_OTLP_TIMEOUT. Per-signal variants such as OTEL_EXPORTER_OTLP_TRACES_TIMEOUT override it for that one signal. If spans go missing, run curl -i against the exact URL first, before you change the timeout.\"},\"name\":\"What is the default timeout for the OTLP exporter?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"The exporter code stays the same when the destination changes, because the endpoint is an environment variable, so moving from localhost to https://api.mcpd.sh only changes configuration. For a second backend, mcpd forwards what it stores as OTLP to any endpoint you name. A Collector in front of the application is the other fan-out route.\"},\"name\":\"Does the exporter change when the destination changes?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1645574\",\"@type\":\"Thing\",\"description\":\"data serialization format\",\"name\":\"Protocol Buffers\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Protocol_Buffers\",\"https://www.wikidata.org/wiki/Q1645574\",\"https://www.google.com/search?kgmid=/m/04dzxdz\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q42253\",\"@type\":\"Thing\",\"description\":\"web address to a particular file or page\",\"name\":\"URL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/URL\",\"https://www.wikidata.org/wiki/Q42253\",\"https://www.google.com/search?kgmid=/m/07xy0\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\",\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q153799\",\"@type\":\"Thing\",\"description\":\"standard hostname for a networked device's loopback interface\",\"name\":\"Localhost\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Localhost\",\"https://www.wikidata.org/wiki/Q153799\",\"https://www.google.com/search?kgmid=/m/02r2db\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q400857\",\"@type\":\"Thing\",\"description\":\"dynamic value that affects the behavior of processes on a computer\",\"name\":\"Environment variable\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Environment_variable\",\"https://www.wikidata.org/wiki/Q400857\",\"https://www.google.com/search?kgmid=/m/01z2nq\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q281876\",\"@type\":\"Thing\",\"description\":\"human-readable data serialization format\",\"name\":\"YAML\",\"sameAs\":[\"https://en.wikipedia.org/wiki/YAML\",\"https://www.wikidata.org/wiki/Q281876\",\"https://www.google.com/search?kgmid=/m/01w6k2\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q165194\",\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q11189\",\"@type\":\"Thing\",\"description\":\"computer server that makes and receives requests on behalf of a user\",\"name\":\"Proxy server\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Proxy_server\",\"https://www.wikidata.org/wiki/Q11189\",\"https://www.google.com/search?kgmid=/m/0kjbp\"]}],\"name\":\"Set the OTel exporter OTLP endpoint for HTTP JSON\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/uky2_gVake1J4tHr0kx8rEuoo3VxWP8T.webp\"},\"url\":\"https://mcpd.sh/blog/otel-otlp-endpoint-http-json\"},{\"@id\":\"https://mcpd.sh/blog/otel-otlp-endpoint-http-json#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q8777\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2063\"},{\"@id\":\"https://www.wikidata.org/wiki/Q209867\"},{\"@id\":\"https://www.wikidata.org/wiki/Q26356541\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry OTLP Exporters — OpenTelemetry Python documentation\",\"url\":\"https://opentelemetry-python.readthedocs.io/en/latest/exporter/otlp/otlp.html\"},{\"@type\":\"CreativeWork\",\"name\":\"OTLP Exporter Configuration - OpenTelemetry\",\"url\":\"https://opentelemetry.io/docs/languages/sdk-configuration/otlp-exporter/\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry Protocol Exporter specification\",\"url\":\"https://opentelemetry.io/docs/specs/otel/protocol/exporter/\"},{\"@type\":\"CreativeWork\",\"name\":\"OTLP Specification: OTLP/HTTP\",\"url\":\"https://opentelemetry.io/docs/specs/otlp/\"},{\"@type\":\"CreativeWork\",\"name\":\"Exporters - OpenTelemetry\",\"url\":\"https://opentelemetry.io/docs/languages/js/exporters/\"},{\"@type\":\"CreativeWork\",\"name\":\"opentelemetry-collector/exporter/otlphttpexporter/README.md\",\"url\":\"https://github.com/open-telemetry/opentelemetry-collector/blob/main/exporter/otlphttpexporter/README.md\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/reference/api\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh/docs/searching\"},{\"@type\":\"CreativeWork\",\"name\":\"Forwarding · mcpd\",\"url\":\"https://mcpd.sh/docs/forwarding\"},{\"@type\":\"CreativeWork\",\"name\":\"Mastering the OpenTelemetry OTLP HTTP Exporter · Dash0\",\"url\":\"https://www.dash0.com/guides/opentelemetry-otlp-http-exporter\"}],\"dateModified\":\"2026-12-08\",\"datePublished\":\"2026-12-08\",\"description\":\"Set up an OTel exporter OTLP endpoint for HTTP JSON: use OTEL_EXPORTER_OTLP_PROTOCOL=http/json and a base URL. Learn the 7 steps, then fix 404 and 415 errors.\",\"headline\":\"Set the OTel exporter OTLP endpoint for HTTP JSON\",\"image\":\"https://api.birchseek.com/m/uky2_gVake1J4tHr0kx8rEuoo3VxWP8T.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/otel-otlp-endpoint-http-json#webpage\"},\"keywords\":[\"otel exporter otlp endpoint http json\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/otel-otlp-endpoint-http-json#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1645574\"},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"},{\"@id\":\"https://www.wikidata.org/wiki/Q42253\"},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\"},{\"@id\":\"https://www.wikidata.org/wiki/Q153799\"},{\"@id\":\"https://www.wikidata.org/wiki/Q400857\"},{\"@id\":\"https://www.wikidata.org/wiki/Q364\"},{\"@id\":\"https://www.wikidata.org/wiki/Q281876\"},{\"@id\":\"https://www.wikidata.org/wiki/Q165194\"},{\"@id\":\"https://www.wikidata.org/wiki/Q11189\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":2223},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - opentelemetry
  - otlp
  - http json
  - tracing
  - llm agents
  - troubleshooting
title: Set the OTel exporter OTLP endpoint for HTTP JSON
---

**For an otel exporter otlp endpoint http json setup, set [`OTEL_EXPORTER_OTLP_PROTOCOL=http/json`](https://opentelemetry-python.readthedocs.io/en/latest/exporter/otlp/otlp.html) and point `OTEL_EXPORTER_OTLP_ENDPOINT` at a receiver that accepts OTLP/HTTP JSON. [OpenTelemetry's exporter configuration page](https://opentelemetry.io/docs/languages/sdk-configuration/otlp-exporter/) treats that variable as a base endpoint for any signal type, while `OTEL_EXPORTER_OTLP_TRACES_ENDPOINT` targets traces alone. For agent traces, use `https://api.mcpd.sh` as the endpoint. It needs no Collector, no SDK package and no mcpd install.**

The agent runs, the exporter reports no error, and the backend shows no spans. The backend is rarely the culprit. The usual causes are a doubled or missing `/v1/traces` path, or a protocol the receiver was never told about.

After reading, you can pick the right variable, switch on JSON, read the request on the wire and fix a failure from its symptom. Each check starts from the request the receiver saw.

> **Key Takeaways**
> - The [OTLP exporter specification](https://opentelemetry.io/docs/specs/otel/protocol/exporter/) uses a per-signal endpoint such as `OTEL_EXPORTER_OTLP_TRACES_ENDPOINT` as given, so you must include `/v1/traces` yourself.
> - In OTLP/HTTP JSON bodies, the [OTLP specification](https://opentelemetry.io/docs/specs/otlp/) makes trace and span IDs hex strings and enum values integers.
> - A 415 points to a Content-Type mismatch, and a 404 usually means a wrong path.
> - The [default protocol depends on the SDK](https://opentelemetry.io/docs/languages/sdk-configuration/otlp-exporter/), so set `OTEL_EXPORTER_OTLP_PROTOCOL` explicitly.

## Which URL does an OTel exporter OTLP endpoint HTTP JSON setup post to?

`OTEL_EXPORTER_OTLP_ENDPOINT` is a base URL that the SDK extends with a signal path, while the per-signal variables and SDK constructor options are posted to exactly as written.

| Setting | You set | Request goes to |
| --- | --- | --- |
| `OTEL_EXPORTER_OTLP_ENDPOINT` | `http://localhost:4318` | `http://localhost:4318/v1/traces`, `/v1/metrics`, `/v1/logs` |
| `OTEL_EXPORTER_OTLP_TRACES_ENDPOINT` | `http://localhost:4318/v1/traces` | As given |
| `OTEL_EXPORTER_OTLP_METRICS_ENDPOINT` | `http://localhost:4318/v1/metrics` | As given |
| `OTEL_EXPORTER_OTLP_LOGS_ENDPOINT` | `http://localhost:4318/v1/logs` | As given |
| JS exporter `url` | `<your-otlp-endpoint>/v1/traces` | As given |

The [OpenTelemetry OTLP exporter page](https://opentelemetry.io/docs/languages/sdk-configuration/otlp-exporter/) defines `OTEL_EXPORTER_OTLP_ENDPOINT` as "A base endpoint URL for any signal type, with an optionally-specified port number." Because it is a base, the SDK adds `/v1/traces`, `/v1/metrics` or `/v1/logs` itself.

The [OpenTelemetry JavaScript exporters page](https://opentelemetry.io/docs/languages/js/exporters/) writes the path into the value instead. Its example sets the exporter's `url` option to `<your-otlp-endpoint>/v1/traces`, so the path is part of the value.

### What a doubled path looks like

If you copy a traces URL into the base variable, the SDK appends the path a second time:

```shell
OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4318/v1/traces
# trace requests go to http://localhost:4318/v1/traces/v1/traces
```

There's no route there, so the receiver answers 404 while the agent keeps running and no spans arrive. Set `OTEL_EXPORTER_OTLP_TRACES_ENDPOINT` to the same value and the SDK posts to `/v1/traces` once.

To fix it, drop the path from the base variable, or move the full URL into the per-signal one.

### Profiles, the fourth signal

The [Collector's OTLP HTTP exporter README](https://github.com/open-telemetry/opentelemetry-collector/blob/main/exporter/otlphttpexporter/README.md) gives the profiles path as `/v1development/profiles`. Its status table reads "alpha: profiles stable: traces, metrics, logs", so profiles is still alpha and the other three are stable.

Choose the base variable when one receiver takes every signal and the SDK should add the paths. Per-signal variables suit traces, metrics or logs sent to different hosts, or a path you must control exactly. The JS `url` is for exporters configured in code, where you write the full path yourself.

## How do you configure an OTel exporter OTLP endpoint HTTP JSON setup?

You set the exporter to OTLP HTTP JSON by changing the protocol variable to `http/json` and pointing the endpoint at a receiver that accepts that encoding. The exporter then sends request bodies you can read as plain text.

1. Set the protocol and the base endpoint. The example uses mcpd's hosted endpoint; swap in your own receiver.

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

2. Override one signal if needed. The [Python exporter docs](https://opentelemetry-python.readthedocs.io/en/latest/exporter/otlp/otlp.html) list `OTEL_EXPORTER_OTLP_TRACES_PROTOCOL` next to the shared variable. Metrics and logs have matching `OTEL_EXPORTER_OTLP_METRICS_PROTOCOL` and `OTEL_EXPORTER_OTLP_LOGS_PROTOCOL` variables, so traces can go as JSON while metrics stay protobuf.

3. Check that your SDK honours the variable. The [OpenTelemetry docs](https://opentelemetry.io/docs/languages/sdk-configuration/otlp-exporter/) warn that "Support for environment-variable configuration varies across languages." Look up your language in the environment variable compliance matrix, and set the protocol explicitly instead of relying on an SDK default.

4. If the variable is ignored, configure the JavaScript HTTP exporter in code. The constructor `url` is posted to as written, so include the path:

```typescript
import { OTLPTraceExporter } from '@opentelemetry/exporter-trace-otlp-http';

const exporter = new OTLPTraceExporter({ url: 'https://api.mcpd.sh/v1/traces' });
```

5. Pick the Python package deliberately. Python ships separate OTLP exporter modules per encoding, so install the JSON/HTTP one listed in the Python exporter docs, not only `proto.http`. mcpd's guide to [integrating your agent](https://mcpd.sh/docs/integrating) shows the same environment variables with an existing instrumented app.

6. On a Collector, add the setting below under the OTLP/HTTP exporter. Use the component ID the [exporter README](https://github.com/open-telemetry/opentelemetry-collector/blob/main/exporter/otlphttpexporter/README.md) lists.

```yaml
endpoint: https://api.mcpd.sh
encoding: json
```

7. Send one span and read it. Run the agent once, or capture the request with a log or `curl`. The body is plain JSON, so you can confirm that `gen_ai.*` attributes and prompt content are on the span before you blame the backend.

JSON fits debugging, browsers and constrained runtimes where a protobuf library is awkward. Keep protobuf as your default when nobody needs to read the body.

## What does a JSON trace request look like on the wire?

The [OTLP specification](https://opentelemetry.io/docs/specs/otlp/) defines a JSON trace export as an HTTP `POST` to `/v1/traces` with `Content-Type: application/json` and an `ExportTraceServiceRequest` as the body. Save this as `trace.json`:

```json
{
  "resourceSpans": [{
    "resource": { "attributes": [
      { "key": "service.name", "value": { "stringValue": "refund-agent" } }
    ]},
    "scopeSpans": [{
      "spans": [{
        "traceId": "5b8efff798038103d269b633813fc60c",
        "spanId": "eee19b7ec3c1b174",
        "name": "chat gpt-4o",
        "kind": 3,
        "startTimeUnixNano": "1700000000000000000",
        "endTimeUnixNano": "1700000001500000000",
        "attributes": [
          { "key": "gen_ai.operation.name", "value": { "stringValue": "chat" } },
          { "key": "gen_ai.request.model", "value": { "stringValue": "gpt-4o" } },
          { "key": "gen_ai.usage.input_tokens", "value": { "intValue": "412" } },
          { "key": "gen_ai.usage.output_tokens", "value": { "intValue": "37" } },
          { "key": "gen_ai.input.messages", "value": { "stringValue": "[{\"role\":\"user\",\"parts\":[{\"type\":\"text\",\"content\":\"Where is my refund?\"}]}]" } },
          { "key": "gen_ai.output.messages", "value": { "stringValue": "[{\"role\":\"assistant\",\"parts\":[{\"type\":\"text\",\"content\":\"It was issued on Monday.\"}]}]" } }
        ]
      }]
    }]
  }]
}
```

```shell
curl -i -X POST "$OTEL_EXPORTER_OTLP_ENDPOINT/v1/traces" \
  -H "Content-Type: application/json" \
  -d @trace.json
```

Three encoding rules trip people up. The OTLP specification says trace and span IDs are "case-insensitive hex-encoded strings", not the base64 that plain Protobuf JSON uses. Field names are lowerCamelCase, such as `traceId` and `startTimeUnixNano`. Enums are integers, so `"kind": 3` is a client span.

If the `gen_ai.*` attributes and the message content are missing from your own request, the exporter never sent them. To write spans without OTLP, use mcpd's [HTTP API reference](https://mcpd.sh/docs/reference/api).

## How do you pass an API key without putting it in code?

Pass the API key through `OTEL_EXPORTER_OTLP_HEADERS`, read from the environment or a secret store, so the constructor never sees it.

1. Export the header list as comma-separated `name=value` pairs, like `a=1,b=2`, with no semicolon metadata on any pair. Use the header name that the [mcpd OpenTelemetry docs](https://mcpd.sh/docs/opentelemetry) list for the project key, and have your secret store inject the whole string at deploy time.

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
export OTEL_EXPORTER_OTLP_HEADERS="$OTLP_HEADERS_FROM_SECRET_STORE"
```

2. Leave the constructor's headers option empty. A key passed there is committed with the code, which you don't want.

3. Split by signal only when you must. Use `OTEL_EXPORTER_OTLP_TRACES_HEADERS`, `OTEL_EXPORTER_OTLP_METRICS_HEADERS` or `OTEL_EXPORTER_OTLP_LOGS_HEADERS` when one signal goes to a different receiver or needs a different key. The [Python exporter docs](https://opentelemetry-python.readthedocs.io/en/latest/exporter/otlp/otlp.html) list the traces variant beside the shared one; check the compliance matrix before relying on it in another language.

4. Run the agent and read the status. A wrong or missing key makes the receiver answer 401 or 403. A 404 isn't about the key; it points at the URL path.

## How do you send agent traces to mcpd over OTLP/HTTP JSON?

You send agent traces to mcpd over OTLP/HTTP JSON by pointing your existing exporter at `https://api.mcpd.sh`, setting the protocol to `http/json` and adding a project key. The application keeps its exporter.

[mcpd's OpenTelemetry receiver](https://mcpd.sh/docs/opentelemetry) takes OTLP over HTTP (JSON and protobuf) and gRPC for traces, logs and metrics. It reads both `gen_ai.*` and OpenInference `llm.*` attributes, so existing instrumentation works unchanged.

1. Create a project key. Sign up at the [hosted version](https://mcpd.sh/app) and copy the key from your project.
2. Set the endpoint and protocol, using the base URL only. The SDK appends `/v1/traces` itself, so adding the path here produces a doubled one.

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

3. Add the key to `OTEL_EXPORTER_OTLP_HEADERS` as a `name=value` pair, using the header name from mcpd's OpenTelemetry docs, and keep it in the environment, not in code.
4. Run the agent and open the interface. The run should appear with its model calls, prompts and completions. If it doesn't, log the JSON body and check that the `gen_ai.*` attributes are on the span before suspecting the receiver.

## Self-hosted, same variables

A self-hosted mcpd takes the same exporter variables as the hosted version; only the endpoint changes. Build from [github.com/loruorg/mcpd](https://github.com/loruorg/mcpd) with `make build`, then run `./target/release/mcpd demo`.

The demo interface is at `http://localhost:4317`, and that's the interface, not an ingest address, so don't copy it into the exporter. Take the local ingest address from the [quickstart](https://mcpd.sh/docs/quickstart), set it as `OTEL_EXPORTER_OTLP_ENDPOINT`, and leave the protocol as `http/json`. The Collector's usual 4318 is not a safe assumption.

## One hop in a pipeline

mcpd sits beside your agent as one hop in an OTLP pipeline. [mcpd's README](https://github.com/loruorg/mcpd) says: "It is not a gateway and not a proxy. Nothing travels through mcpd to reach a model."

It also forwards what it stores as OTLP to any endpoint you name, with presets for vendors such as Langfuse, Datadog, Honeycomb and Grafana. The JSON setup stays one hop, so you can leave later.

## Why does the agent run but no spans arrive?

When no spans arrive, check these causes in order of likelihood, starting with the cheapest check.

1. A 404 from the path. The receiver has no route at the URL you hit, so run `curl -i` against the exact URL the exporter uses. A base `OTEL_EXPORTER_OTLP_ENDPOINT` that already ends in `/v1/traces` becomes `/v1/traces/v1/traces`, while a per-signal `OTEL_EXPORTER_OTLP_TRACES_ENDPOINT` with no path posts to the root.

2. A 415 from the Content-Type. The header doesn't match the body encoding, such as a JSON body labelled `application/x-protobuf`, or the reverse. Print the request with `curl -v`, check that `application/json` goes with a JSON body, and set `OTEL_EXPORTER_OTLP_PROTOCOL=http/json` so the exporter and the header agree.

3. A protocol against the wrong port. The [OTLP specification](https://opentelemetry.io/docs/specs/otlp/) gives the default port as 4317 for gRPC and 4318 for HTTP. A gRPC exporter pointed at an HTTP port, or an HTTP exporter at a gRPC port, fails at the connection or the first frame. Match the protocol to the port the receiver listens on.

4. A default protocol you never chose. If `OTEL_EXPORTER_OTLP_PROTOCOL` isn't set, the SDK picks its own default. Check the compliance matrix for your language, then set the variable explicitly.

5. A timeout instead of an error. If the exporter hangs and then gives up, the receiver is probably unreachable or filtered.

6. An auth failure. A 401 or 403 means the key is missing or wrong. Confirm `OTEL_EXPORTER_OTLP_HEADERS` is set in the process that runs the agent, written as comma-separated `name=value` pairs.

Once a `curl` returns 200, run the agent again and open the interface. If you don't know which run it was, paste a sentence the model wrote into the search box. The [searching guide](https://mcpd.sh/docs/searching) covers the query syntax, and search finds a run by what the model said, not only by labels.

## Frequently asked questions

### Does the OTLP JSON exporter work from a browser?

Yes, the [OpenTelemetry JavaScript docs](https://opentelemetry.io/docs/languages/js/exporters/) describe browser use of the OTLP exporter over HTTP/JSON or HTTP/protobuf. The browser enforces CORS and any Content Security Policy, so the receiver must allow your page's origin and the policy's `connect-src` must include the endpoint, or the request is blocked before it leaves the page.

### What is the default timeout for the OTLP exporter?

The [default is 10 seconds](https://opentelemetry.io/docs/languages/sdk-configuration/otlp-exporter/), set with `OTEL_EXPORTER_OTLP_TIMEOUT`. Per-signal variants such as [`OTEL_EXPORTER_OTLP_TRACES_TIMEOUT`](https://opentelemetry-python.readthedocs.io/en/latest/exporter/otlp/otlp.html) override it for one signal. If spans go missing, run `curl -i` against the exact URL before you change the timeout.

### Does the exporter change when the destination changes?

No, because the endpoint is an environment variable, so moving from `localhost` to `https://api.mcpd.sh` changes configuration and not code. For a second backend, [mcpd forwards what it stores](https://mcpd.sh/docs/forwarding) as OTLP to any endpoint you name. A [Collector in front of the application](https://www.dash0.com/guides/opentelemetry-otlp-http-exporter) is the other fan-out route.

## Send your first JSON trace to mcpd

Create a project at the hosted version, export the endpoint, protocol and header variables in the agent's environment, and run the agent once.

Then open the run in the interface and read the span. The prompt and the completion sit on it, next to the `gen_ai.*` attributes you checked in the JSON body.

To run it on your own machine instead, the self-hosted build from github.com/loruorg/mcpd is the same product and takes the same variables. When a second team or region needs the data, set up a [relay](https://mcpd.sh/docs/relay) or forwarding rather than changing the exporter.

## Sources

[OpenTelemetry OTLP Exporters — OpenTelemetry Python…](https://opentelemetry-python.readthedocs.io/en/latest/exporter/otlp/otlp.html) · [OpenTelemetry Protocol Exporter specification](https://opentelemetry.io/docs/specs/otel/protocol/exporter/) · [OTLP Specification: OTLP/HTTP](https://opentelemetry.io/docs/specs/otlp/) · [OTLP Exporter Configuration - OpenTelemetry](https://opentelemetry.io/docs/languages/sdk-configuration/otlp-exporter/) · [Exporters - OpenTelemetry](https://opentelemetry.io/docs/languages/js/exporters/) · [opentelemetry-collector/exporter/otlphttpexporter/README.md](https://github.com/open-telemetry/opentelemetry-collector/blob/main/exporter/otlphttpexporter/README.md) · [OpenTelemetry · mcpd](https://mcpd.sh/docs/reference/api) · [mcpd README](https://github.com/loruorg/mcpd). Every other source is linked where the article cites it.
