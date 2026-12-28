---
description: "Set the OTel exporter OTLP endpoint for HTTP JSON: OTEL_EXPORTER_OTLP_PROTOCOL=http/json and a base URL. How to configure it and fix 404 and 415 errors."
faq:
  - answer: "Yes, over HTTP/JSON or HTTP/protobuf, per the JavaScript docs. The receiver must allow your page's origin (CORS), and the page's Content Security Policy must list the endpoint in connect-src."
    question: "Does the OTLP JSON exporter work from a browser?"
  - answer: "10 seconds, set with OTEL_EXPORTER_OTLP_TIMEOUT. Per-signal variants such as OTEL_EXPORTER_OTLP_TRACES_TIMEOUT override it."
    question: "What is the default timeout for the OTLP exporter?"
  - answer: "No. The endpoint is an environment variable, so you change configuration and not code. For a second backend, a daemon you run forwards what it stores, or you can put a Collector in front."
    question: "Does the exporter change when the destination changes?"
image: /blog/otel-otlp-endpoint-http-json/featured-7084880afb40.webp
image_alt: Illustration for Set the OTel exporter OTLP endpoint for HTTP JSON
publishDate: "2026-12-08"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/otel-otlp-endpoint-http-json#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q8777\",\"@type\":\"Thing\",\"description\":\"application-layer protocol for transferring web resources\",\"name\":\"HTTP\",\"sameAs\":[\"https://en.wikipedia.org/wiki/HTTP\",\"https://www.wikidata.org/wiki/Q8777\",\"https://www.google.com/search?kgmid=/m/03hgt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2063\",\"@type\":\"Thing\",\"description\":\"text-based open standard designed for human-readable data interchange\",\"name\":\"JSON\",\"sameAs\":[\"https://en.wikipedia.org/wiki/JSON\",\"https://www.wikidata.org/wiki/Q2063\",\"https://www.google.com/search?kgmid=/m/05cntt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q209867\",\"@type\":\"Thing\",\"description\":\"data and measurements transferred from a remote location to receiving equipment for monitoring\",\"name\":\"Telemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Telemetry\",\"https://www.wikidata.org/wiki/Q209867\",\"https://www.google.com/search?kgmid=/g/121m7wmb\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q26356541\",\"@type\":\"Thing\",\"description\":\"cross-platform binary RPC protocol\",\"name\":\"GRPC\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GRPC\",\"https://www.wikidata.org/wiki/Q26356541\",\"https://www.google.com/search?kgmid=/g/11cp5mklv8\"]}],\"datePublished\":\"2026-12-08\",\"description\":\"Set the OTel exporter OTLP endpoint for HTTP JSON: OTEL_EXPORTER_OTLP_PROTOCOL=http/json and a base URL. How to configure it and fix 404 and 415 errors.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes, over HTTP/JSON or HTTP/protobuf, per the JavaScript docs. The receiver must allow your page's origin (CORS), and the page's Content Security Policy must list the endpoint in connect-src.\"},\"name\":\"Does the OTLP JSON exporter work from a browser?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"10 seconds, set with OTEL_EXPORTER_OTLP_TIMEOUT. Per-signal variants such as OTEL_EXPORTER_OTLP_TRACES_TIMEOUT override it.\"},\"name\":\"What is the default timeout for the OTLP exporter?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. The endpoint is an environment variable, so you change configuration and not code. For a second backend, a daemon you run forwards what it stores, or you can put a Collector in front.\"},\"name\":\"Does the exporter change when the destination changes?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1645574\",\"@type\":\"Thing\",\"description\":\"data serialization format\",\"name\":\"Protocol Buffers\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Protocol_Buffers\",\"https://www.wikidata.org/wiki/Q1645574\",\"https://www.google.com/search?kgmid=/m/04dzxdz\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q42253\",\"@type\":\"Thing\",\"description\":\"web address to a particular file or page\",\"name\":\"URL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/URL\",\"https://www.wikidata.org/wiki/Q42253\",\"https://www.google.com/search?kgmid=/m/07xy0\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\",\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q153799\",\"@type\":\"Thing\",\"description\":\"standard hostname for a networked device's loopback interface\",\"name\":\"Localhost\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Localhost\",\"https://www.wikidata.org/wiki/Q153799\",\"https://www.google.com/search?kgmid=/m/02r2db\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q400857\",\"@type\":\"Thing\",\"description\":\"dynamic value that affects the behavior of processes on a computer\",\"name\":\"Environment variable\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Environment_variable\",\"https://www.wikidata.org/wiki/Q400857\",\"https://www.google.com/search?kgmid=/m/01z2nq\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q281876\",\"@type\":\"Thing\",\"description\":\"human-readable data serialization format\",\"name\":\"YAML\",\"sameAs\":[\"https://en.wikipedia.org/wiki/YAML\",\"https://www.wikidata.org/wiki/Q281876\",\"https://www.google.com/search?kgmid=/m/01w6k2\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q165194\",\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q11189\",\"@type\":\"Thing\",\"description\":\"computer server that makes and receives requests on behalf of a user\",\"name\":\"Proxy server\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Proxy_server\",\"https://www.wikidata.org/wiki/Q11189\",\"https://www.google.com/search?kgmid=/m/0kjbp\"]}],\"name\":\"Set the OTel exporter OTLP endpoint for HTTP JSON\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/uky2_gVake1J4tHr0kx8rEuoo3VxWP8T.webp\"},\"url\":\"https://mcpd.sh/blog/otel-otlp-endpoint-http-json\"},{\"@id\":\"https://mcpd.sh/blog/otel-otlp-endpoint-http-json#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q8777\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2063\"},{\"@id\":\"https://www.wikidata.org/wiki/Q209867\"},{\"@id\":\"https://www.wikidata.org/wiki/Q26356541\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry OTLP Exporters — OpenTelemetry Python documentation\",\"url\":\"https://opentelemetry-python.readthedocs.io/en/latest/exporter/otlp/otlp.html\"},{\"@type\":\"CreativeWork\",\"name\":\"OTLP Exporter Configuration - OpenTelemetry\",\"url\":\"https://opentelemetry.io/docs/languages/sdk-configuration/otlp-exporter/\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry Protocol Exporter specification\",\"url\":\"https://opentelemetry.io/docs/specs/otel/protocol/exporter/\"},{\"@type\":\"CreativeWork\",\"name\":\"OTLP Specification: OTLP/HTTP\",\"url\":\"https://opentelemetry.io/docs/specs/otlp/\"},{\"@type\":\"CreativeWork\",\"name\":\"Exporters - OpenTelemetry\",\"url\":\"https://opentelemetry.io/docs/languages/js/exporters/\"},{\"@type\":\"CreativeWork\",\"name\":\"opentelemetry-collector/exporter/otlphttpexporter/README.md\",\"url\":\"https://github.com/open-telemetry/opentelemetry-collector/blob/main/exporter/otlphttpexporter/README.md\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry · mcpd\",\"url\":\"https://mcpd.sh/docs/reference/api\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh/docs/searching\"},{\"@type\":\"CreativeWork\",\"name\":\"Forwarding · mcpd\",\"url\":\"https://mcpd.sh/docs/forwarding\"},{\"@type\":\"CreativeWork\",\"name\":\"Mastering the OpenTelemetry OTLP HTTP Exporter · Dash0\",\"url\":\"https://www.dash0.com/guides/opentelemetry-otlp-http-exporter\"}],\"dateModified\":\"2026-12-08\",\"datePublished\":\"2026-12-08\",\"description\":\"Set the OTel exporter OTLP endpoint for HTTP JSON: OTEL_EXPORTER_OTLP_PROTOCOL=http/json and a base URL. How to configure it and fix 404 and 415 errors.\",\"headline\":\"Set the OTel exporter OTLP endpoint for HTTP JSON\",\"image\":\"https://api.birchseek.com/m/uky2_gVake1J4tHr0kx8rEuoo3VxWP8T.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/otel-otlp-endpoint-http-json#webpage\"},\"keywords\":[\"otel exporter otlp endpoint http json\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/otel-otlp-endpoint-http-json#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q1645574\"},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"},{\"@id\":\"https://www.wikidata.org/wiki/Q42253\"},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\"},{\"@id\":\"https://www.wikidata.org/wiki/Q153799\"},{\"@id\":\"https://www.wikidata.org/wiki/Q400857\"},{\"@id\":\"https://www.wikidata.org/wiki/Q364\"},{\"@id\":\"https://www.wikidata.org/wiki/Q281876\"},{\"@id\":\"https://www.wikidata.org/wiki/Q165194\"},{\"@id\":\"https://www.wikidata.org/wiki/Q11189\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1183},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - opentelemetry
  - otlp
  - http json
  - tracing
  - llm agents
  - troubleshooting
title: "Set the OTel exporter OTLP endpoint for HTTP JSON"
---

To export OTLP as JSON over HTTP, set [`OTEL_EXPORTER_OTLP_PROTOCOL=http/json`](https://opentelemetry-python.readthedocs.io/en/latest/exporter/otlp/otlp.html) and point `OTEL_EXPORTER_OTLP_ENDPOINT` at a receiver that accepts it. That variable is a [base URL](https://opentelemetry.io/docs/languages/sdk-configuration/otlp-exporter/), and the SDK adds `/v1/traces` itself. `OTEL_EXPORTER_OTLP_TRACES_ENDPOINT` is for traces alone and is used exactly as written.

When the agent runs, the exporter reports no error and the backend shows no spans, the usual cause is a doubled or missing `/v1/traces` path, or a protocol the receiver doesn't expect.

## Which URL does the exporter post to?

| Setting | You set | Request goes to |
| --- | --- | --- |
| `OTEL_EXPORTER_OTLP_ENDPOINT` | `http://localhost:4318` | `http://localhost:4318/v1/traces`, `/v1/metrics`, `/v1/logs` |
| `OTEL_EXPORTER_OTLP_TRACES_ENDPOINT` | `http://localhost:4318/v1/traces` | As given |
| `OTEL_EXPORTER_OTLP_METRICS_ENDPOINT` | `http://localhost:4318/v1/metrics` | As given |
| `OTEL_EXPORTER_OTLP_LOGS_ENDPOINT` | `http://localhost:4318/v1/logs` | As given |
| JS exporter `url` | `<your-otlp-endpoint>/v1/traces` | As given |

The [exporter specification](https://opentelemetry.io/docs/specs/otel/protocol/exporter/) defines this split, and the [JavaScript exporters page](https://opentelemetry.io/docs/languages/js/exporters/) shows the `url` option.

If you copy a traces URL into the base variable, the path doubles:

```shell
OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4318/v1/traces
# trace requests go to http://localhost:4318/v1/traces/v1/traces
```

The receiver has no route there and answers 404. Drop the path from the base variable, or move the full URL into the per-signal one.

Use the base variable when one receiver takes every signal. Use the per-signal ones to send traces, metrics or logs to different hosts. Profiles, the fourth signal, is still alpha, at [`/v1development/profiles`](https://github.com/open-telemetry/opentelemetry-collector/blob/main/exporter/otlphttpexporter/README.md) in the Collector's exporter.

## How do you configure it?

1. Set the protocol and the base endpoint. This example uses mcpd's hosted endpoint. Swap in your own receiver.

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

2. Override one signal if you need to. The [Python exporter docs](https://opentelemetry-python.readthedocs.io/en/latest/exporter/otlp/otlp.html) list `OTEL_EXPORTER_OTLP_TRACES_PROTOCOL`, and metrics and logs have matching variables, so traces can go as JSON while metrics stay protobuf.

3. Check that your SDK honours the variable. OpenTelemetry warns that "Support for environment-variable configuration varies across languages", and the [default protocol depends on the SDK](https://opentelemetry.io/docs/languages/sdk-configuration/otlp-exporter/). Look your language up in the compliance matrix.

4. If the variable is ignored in JavaScript, configure the HTTP exporter in code, with the path:

```typescript
import { OTLPTraceExporter } from '@opentelemetry/exporter-trace-otlp-http';

const exporter = new OTLPTraceExporter({ url: 'https://api.mcpd.sh/v1/traces' });
```

5. In Python, install the right package. There are separate OTLP exporter modules per encoding, so you need the JSON/HTTP one from the exporter docs, not only `proto.http`. mcpd's [integration guide](https://mcpd.sh/docs/integrating) shows an instrumented app.

6. On a Collector, put this under the OTLP/HTTP exporter, with the component ID its README lists:

```yaml
endpoint: https://api.mcpd.sh
encoding: json
```

7. Send one span and read the body, with a log or `curl`. Check that the `gen_ai.*` attributes are there before you blame the backend.

JSON suits debugging, browsers and runtimes where a protobuf library is awkward. When nobody needs to read the body, use protobuf.

## What does the request look like?

The [OTLP specification](https://opentelemetry.io/docs/specs/otlp/) defines it as a `POST` to `/v1/traces` with `Content-Type: application/json` and an `ExportTraceServiceRequest` as the body. Save this as `trace.json`:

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

Three encoding rules trip people up. Trace and span IDs are "case-insensitive hex-encoded strings", not the base64 that plain Protobuf JSON uses. Field names are lowerCamelCase, such as `traceId`. Enums are integers, so `"kind": 3` is a client span.

To write spans without OTLP, mcpd has a plain [HTTP API](https://mcpd.sh/docs/reference/api).

## How do you pass an API key?

Through `OTEL_EXPORTER_OTLP_HEADERS`, so it stays out of the code. The value is a list of comma-separated `name=value` pairs, like `a=1,b=2`. Have your secret store inject the whole string at deploy time:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
export OTEL_EXPORTER_OTLP_HEADERS="$OTLP_HEADERS_FROM_SECRET_STORE"
```

`OTEL_EXPORTER_OTLP_TRACES_HEADERS` and its metrics and logs siblings override it for one signal. Check the compliance matrix before you rely on them.

A missing or wrong key gives a 401 or 403. A 404 is about the URL path.

## How do you send agent traces to mcpd this way?

[mcpd](https://mcpd.sh/docs/opentelemetry) takes OTLP over HTTP (JSON and protobuf) and gRPC, for traces, logs and metrics. It reads `gen_ai.*` and OpenInference `llm.*` attributes.

1. Create a project at [mcpd.sh/app](https://mcpd.sh/app) and copy its key.
2. Set the base URL and the protocol, without a path:

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

3. Add the key as `OTEL_EXPORTER_OTLP_HEADERS="Authorization=Bearer YOUR_KEY"`.
4. Run the agent. The run should appear with its model calls, prompts and completions.

For your own daemon, `docker run --rm -p 4317:4317 ghcr.io/loruorg/mcpd demo` starts one. Set `OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4317`. It serves the interface, HTTP and gRPC all on 4317, so name the port: an HTTP exporter left on its default sends to 4318. The [quickstart](https://mcpd.sh/docs/quickstart) covers the rest.

mcpd [isn't a gateway or a proxy](https://github.com/loruorg/mcpd). It can forward what it stores, as OTLP, to Langfuse, Datadog, Honeycomb, Grafana and others, and a [relay](https://mcpd.sh/docs/relay) can sit in front of it for agents in other regions.

## Why do no spans arrive?

From most to least likely:

1. A 404. Run `curl -i` against the exact URL the exporter uses. Either the base endpoint already ends in `/v1/traces` and the path doubled, or a per-signal endpoint has no path and posts to the root.

2. A 415. The `Content-Type` doesn't match the body encoding, such as JSON labelled `application/x-protobuf`. Print the request with `curl -v`.

3. The wrong port. The [OTLP defaults](https://opentelemetry.io/docs/specs/otlp/) are 4317 for gRPC and 4318 for HTTP, and on most receivers a mismatch fails at the connection.

4. A default you never chose. Set `OTEL_EXPORTER_OTLP_PROTOCOL` explicitly.

5. A timeout. The receiver is probably unreachable or filtered.

6. A 401 or 403. Check that the headers variable is set in the process that runs the agent.

Once `curl` returns 200, run the agent again. If you don't know which run it was, [search](https://mcpd.sh/docs/searching) for a sentence the model wrote.

## Frequently asked questions

### Does the OTLP JSON exporter work from a browser?

Yes, over HTTP/JSON or HTTP/protobuf, per the [JavaScript docs](https://opentelemetry.io/docs/languages/js/exporters/). The receiver must allow your page's origin (CORS), and the page's Content Security Policy must list the endpoint in `connect-src`.

### What is the default timeout for the OTLP exporter?

[10 seconds](https://opentelemetry.io/docs/languages/sdk-configuration/otlp-exporter/), set with `OTEL_EXPORTER_OTLP_TIMEOUT`. Per-signal variants such as `OTEL_EXPORTER_OTLP_TRACES_TIMEOUT` override it.

### Does the exporter change when the destination changes?

No. The endpoint is an environment variable, so you change configuration and not code. For a second backend, a daemon you run [forwards what it stores](https://mcpd.sh/docs/forwarding), or you can put a [Collector in front](https://www.dash0.com/guides/opentelemetry-otlp-http-exporter).

## Sources

[OpenTelemetry OTLP Exporters - OpenTelemetry Python…](https://opentelemetry-python.readthedocs.io/en/latest/exporter/otlp/otlp.html) · [OpenTelemetry Protocol Exporter specification](https://opentelemetry.io/docs/specs/otel/protocol/exporter/) · [OTLP Specification: OTLP/HTTP](https://opentelemetry.io/docs/specs/otlp/) · [OTLP Exporter Configuration - OpenTelemetry](https://opentelemetry.io/docs/languages/sdk-configuration/otlp-exporter/) · [Exporters - OpenTelemetry](https://opentelemetry.io/docs/languages/js/exporters/) · [opentelemetry-collector/exporter/otlphttpexporter/README.md](https://github.com/open-telemetry/opentelemetry-collector/blob/main/exporter/otlphttpexporter/README.md) · [OpenTelemetry · mcpd](https://mcpd.sh/docs/reference/api) · [mcpd README](https://github.com/loruorg/mcpd).
