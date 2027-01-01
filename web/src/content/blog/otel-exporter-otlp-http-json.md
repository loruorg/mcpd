---
description: Which OpenTelemetry SDKs accept OTEL_EXPORTER_OTLP_PROTOCOL=http/json, what an unsupported value does, and how to test the endpoint with curl.
faq:
  - answer: OTLP JSON over HTTP and the OTLP JSON file exporter share the same JSON encoding but deliver it differently. With http/json, the exporter posts each batch to an endpoint such as /v1/traces. The file exporter writes one JSON object per line to a file or stdout, so nothing reaches a backend until another process reads and sends it.
    question: Is OTLP JSON over HTTP the same as the OTLP JSON file exporter?
  - answer: "Configure the Collector's otlp_http exporter with encoding: json, because that exporter uses proto encoding by default. Set its endpoint to your backend's base URL, then add otlp_http to the exporters list of your traces pipeline. OTEL_EXPORTER_OTLP_PROTOCOL in the agent's environment only controls the agent's SDK, so it doesn't change what the Collector sends."
    question: How do I make the OpenTelemetry Collector export JSON over HTTP?
  - answer: "You can request compression by setting OTEL_EXPORTER_OTLP_COMPRESSION to gzip, the compression type the exporter specification lists as supported. It's a separate setting from the protocol, so you can set it beside http/json. Check your SDK's exporter documentation for support first, and confirm that your endpoint accepts gzip request bodies."
    question: Can I compress http/json requests with OTEL_EXPORTER_OTLP_COMPRESSION?
image: /blog/otel-exporter-otlp-http-json/featured-2c5de801771c.webp
image_alt: Illustration for How to set OTELEXPORTEROTLPPROTOCOL to http/json
publishDate: "2027-01-01"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/otel-exporter-otlp-http-json#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q2063\",\"@type\":\"Thing\",\"description\":\"text-based open standard designed for human-readable data interchange\",\"name\":\"JSON\",\"sameAs\":[\"https://en.wikipedia.org/wiki/JSON\",\"https://www.wikidata.org/wiki/Q2063\",\"https://www.google.com/search?kgmid=/m/05cntt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q132364\",\"@type\":\"Thing\",\"description\":\"system for exchanging messages between computing systems\",\"name\":\"Communication protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Communication_protocol\",\"https://www.wikidata.org/wiki/Q132364\",\"https://www.google.com/search?kgmid=/g/11_ym4_t2\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q8777\",\"@type\":\"Thing\",\"description\":\"application-layer protocol for transferring web resources\",\"name\":\"HTTP\",\"sameAs\":[\"https://en.wikipedia.org/wiki/HTTP\",\"https://www.wikidata.org/wiki/Q8777\",\"https://www.google.com/search?kgmid=/m/03hgt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q26356541\",\"@type\":\"Thing\",\"description\":\"cross-platform binary RPC protocol\",\"name\":\"GRPC\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GRPC\",\"https://www.wikidata.org/wiki/Q26356541\",\"https://www.google.com/search?kgmid=/g/11cp5mklv8\"]}],\"datePublished\":\"2027-01-01\",\"description\":\"Which OpenTelemetry SDKs accept OTEL_EXPORTER_OTLP_PROTOCOL=http/json, what an unsupported value does, and how to test the endpoint with curl.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"OTLP JSON over HTTP and the OTLP JSON file exporter share the same JSON encoding but deliver it differently. With http/json, the exporter posts each batch to an endpoint such as /v1/traces.\\nThe file exporter writes one JSON object per line to a file or stdout, so nothing reaches a backend until another process reads and sends it.\"},\"name\":\"Is OTLP JSON over HTTP the same as the OTLP JSON file exporter?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Configure the Collector's otlp_http exporter with encoding: json, because that exporter uses proto encoding by default. Set its endpoint to your backend's base URL, then add otlp_http to the exporters list of your traces pipeline.\\nOTEL_EXPORTER_OTLP_PROTOCOL in the agent's environment only controls the agent's SDK, so it doesn't change what the Collector sends.\"},\"name\":\"How do I make the OpenTelemetry Collector export JSON over HTTP?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can request compression by setting OTEL_EXPORTER_OTLP_COMPRESSION to gzip, the compression type the exporter specification lists as supported. It's a separate setting from the protocol, so you can set it beside http/json.\\nCheck your SDK's exporter documentation for support first, and confirm that your endpoint accepts gzip request bodies.\"},\"name\":\"Can I compress http/json requests with OTEL_EXPORTER_OTLP_COMPRESSION?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q209867\",\"@type\":\"Thing\",\"description\":\"data and measurements transferred from a remote location to receiving equipment for monitoring\",\"name\":\"Telemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Telemetry\",\"https://www.wikidata.org/wiki/Q209867\",\"https://www.google.com/search?kgmid=/g/121m7wmb\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q1645574\",\"@type\":\"Thing\",\"description\":\"data serialization format\",\"name\":\"Protocol Buffers\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Protocol_Buffers\",\"https://www.wikidata.org/wiki/Q1645574\",\"https://www.google.com/search?kgmid=/m/04dzxdz\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q400857\",\"@type\":\"Thing\",\"description\":\"dynamic value that affects the behavior of processes on a computer\",\"name\":\"Environment variable\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Environment_variable\",\"https://www.wikidata.org/wiki/Q400857\",\"https://www.google.com/search?kgmid=/m/01z2nq\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\",\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q153799\",\"@type\":\"Thing\",\"description\":\"standard hostname for a networked device's loopback interface\",\"name\":\"Localhost\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Localhost\",\"https://www.wikidata.org/wiki/Q153799\",\"https://www.google.com/search?kgmid=/m/02r2db\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q180160\",\"@type\":\"Thing\",\"description\":\"data about data\",\"name\":\"Metadata\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Metadata\",\"https://www.wikidata.org/wiki/Q180160\",\"https://www.google.com/search?kgmid=/m/05451\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q42253\",\"@type\":\"Thing\",\"description\":\"web address to a particular file or page\",\"name\":\"URL\",\"sameAs\":[\"https://en.wikipedia.org/wiki/URL\",\"https://www.wikidata.org/wiki/Q42253\",\"https://www.google.com/search?kgmid=/m/07xy0\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2493\",\"@type\":\"Thing\",\"description\":\"process of encoding information using fewer bits than the original representation\",\"name\":\"Data compression\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Data_compression\",\"https://www.wikidata.org/wiki/Q2493\",\"https://www.google.com/search?kgmid=/m/0279m\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q858321\",\"@type\":\"Thing\",\"description\":\"communications endpoint in a computer's host operating system\",\"name\":\"Port\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Port_(computer_networking)\",\"https://www.wikidata.org/wiki/Q858321\",\"https://www.google.com/search?kgmid=/m/0cxth1\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q44484\",\"@type\":\"Thing\",\"description\":\"HTTP over Transport Layer Security (TLS)\",\"name\":\"HTTPS\",\"sameAs\":[\"https://en.wikipedia.org/wiki/HTTPS\",\"https://www.wikidata.org/wiki/Q44484\",\"https://www.google.com/search?kgmid=/m/03jkw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q37033\",\"@type\":\"Thing\",\"description\":\"main international standards organization for the World Wide Web\",\"name\":\"World Wide Web Consortium\",\"sameAs\":[\"https://en.wikipedia.org/wiki/World_Wide_Web_Consortium\",\"https://www.wikidata.org/wiki/Q37033\",\"https://www.google.com/search?kgmid=/m/082bb\"]}],\"name\":\"Which SDKs support OTEL_EXPORTER_OTLP_PROTOCOL=http/json?\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/AYAve0oLP6jiRVQkVhiu1OGTA_MxlIqj.webp\"},\"url\":\"https://mcpd.sh/blog/otel-exporter-otlp-http-json\"},{\"@id\":\"https://mcpd.sh/blog/otel-exporter-otlp-http-json#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q2063\"},{\"@id\":\"https://www.wikidata.org/wiki/Q132364\"},{\"@id\":\"https://www.wikidata.org/wiki/Q8777\"},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"},{\"@id\":\"https://www.wikidata.org/wiki/Q26356541\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry Protocol Exporter\",\"url\":\"https://opentelemetry.io/docs/specs/otel/protocol/exporter/\"},{\"@type\":\"CreativeWork\",\"name\":\"OTLP Exporter Configuration - OpenTelemetry\",\"url\":\"https://opentelemetry.io/docs/languages/sdk-configuration/otlp-exporter/\"},{\"@type\":\"CreativeWork\",\"name\":\"OTLP Specification - OpenTelemetry\",\"url\":\"https://opentelemetry.io/docs/specs/otlp/\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry JavaScript: exporter-trace-otlp-grpc\",\"url\":\"https://github.com/open-telemetry/opentelemetry-js/tree/main/experimental/packages/exporter-trace-otlp-grpc\"},{\"@type\":\"CreativeWork\",\"name\":\"Protocol in opentelemetry_otlp - Rust\",\"url\":\"https://docs.rs/opentelemetry-otlp/latest/opentelemetry_otlp/enum.Protocol.html\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry JavaScript: exporter-trace-otlp-proto\",\"url\":\"https://github.com/open-telemetry/opentelemetry-js/tree/main/experimental/packages/exporter-trace-otlp-proto\"},{\"@type\":\"CreativeWork\",\"name\":\"OTLP Exporter for OpenTelemetry .NET\",\"url\":\"https://github.com/open-telemetry/opentelemetry-dotnet/blob/main/src/OpenTelemetry.Exporter.OpenTelemetryProtocol/README.md\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry OTLP Exporters — OpenTelemetry Python documentation\",\"url\":\"https://opentelemetry-python.readthedocs.io/en/latest/exporter/otlp/otlp.html\"},{\"@type\":\"CreativeWork\",\"name\":\"Configure the SDK - OpenTelemetry Java\",\"url\":\"https://opentelemetry.io/docs/languages/java/configuration/\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry JavaScript: exporter-trace-otlp-http\",\"url\":\"https://github.com/open-telemetry/opentelemetry-js/tree/main/experimental/packages/exporter-trace-otlp-http\"},{\"@type\":\"CreativeWork\",\"name\":\"autoexport package - Go Packages\",\"url\":\"https://pkg.go.dev/go.opentelemetry.io/contrib/exporters/autoexport\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry Tracing API\",\"url\":\"https://opentelemetry.io/docs/specs/otel/trace/api/\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry GenAI attribute registry\",\"url\":\"https://opentelemetry.io/docs/specs/semconv/registry/attributes/gen-ai/\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry trace.proto\",\"url\":\"https://github.com/open-telemetry/opentelemetry-proto/blob/main/opentelemetry/proto/trace/v1/trace.proto\"},{\"@type\":\"CreativeWork\",\"name\":\"Collector configuration | OpenTelemetry\",\"url\":\"https://opentelemetry.io/docs/collector/configuration/\"},{\"@type\":\"CreativeWork\",\"name\":\"Encoding | Protocol Buffers Documentation\",\"url\":\"https://protobuf.dev/programming-guides/encoding/\"},{\"@type\":\"CreativeWork\",\"name\":\"Propagation format for distributed context: Baggage\",\"url\":\"https://www.w3.org/TR/baggage/\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry Protocol File Exporter\",\"url\":\"https://opentelemetry.io/docs/specs/otel/protocol/file-exporter/\"},{\"@type\":\"CreativeWork\",\"name\":\"OTLP/HTTP Exporter README, opentelemetry-collector\",\"url\":\"https://github.com/open-telemetry/opentelemetry-collector/blob/main/exporter/otlphttpexporter/README.md\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd OpenTelemetry documentation\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"}],\"dateModified\":\"2027-01-01\",\"datePublished\":\"2027-01-01\",\"description\":\"Which OpenTelemetry SDKs accept OTEL_EXPORTER_OTLP_PROTOCOL=http/json, what an unsupported value does, and how to test the endpoint with curl.\",\"headline\":\"Which SDKs support OTEL_EXPORTER_OTLP_PROTOCOL=http/json?\",\"image\":\"https://api.birchseek.com/m/AYAve0oLP6jiRVQkVhiu1OGTA_MxlIqj.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/otel-exporter-otlp-http-json#webpage\"},\"keywords\":[\"otel_exporter_otlp_protocol http/json\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/otel-exporter-otlp-http-json#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q209867\"},{\"@id\":\"https://www.wikidata.org/wiki/Q1645574\"},{\"@id\":\"https://www.wikidata.org/wiki/Q400857\"},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\"},{\"@id\":\"https://www.wikidata.org/wiki/Q153799\"},{\"@id\":\"https://www.wikidata.org/wiki/Q180160\"},{\"@id\":\"https://www.wikidata.org/wiki/Q42253\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2493\"},{\"@id\":\"https://www.wikidata.org/wiki/Q858321\"},{\"@id\":\"https://www.wikidata.org/wiki/Q44484\"},{\"@id\":\"https://www.wikidata.org/wiki/Q37033\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":2487},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"large language model company\",\"name\":\"LlamaIndex\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LlamaIndex\",\"https://www.wikidata.org/wiki/Q125446413\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - opentelemetry
  - otlp
  - http/json
  - llm tracing
  - ai agents
  - sdk configuration
title: Which SDKs support OTEL_EXPORTER_OTLP_PROTOCOL=http/json?
---

**`OTEL_EXPORTER_OTLP_PROTOCOL=http/json` tells an OpenTelemetry SDK to [send OTLP as JSON-encoded Protobuf over HTTP](https://opentelemetry.io/docs/languages/sdk-configuration/otlp-exporter/). The [OpenTelemetry Protocol Exporter specification](https://opentelemetry.io/docs/specs/otel/protocol/exporter/) says SDKs "MAY" support `http/json`, which makes it optional, so check your SDK's documentation before you rely on it. If JSON is missing, set `http/protobuf`.**

You add the `OTEL_EXPORTER_OTLP_PROTOCOL http/json` setting for an AI agent, the agent answers normally, and no trace reaches your backend. Your SDK may not support the value, or the endpoint may not match the protocol.

This guide shows you how to apply the `OTEL_EXPORTER_OTLP_PROTOCOL http/json` setting, confirm that your SDK accepts it, and send a test payload. The test helps you see which part failed.

> **Key Takeaways**
> - The specification recommends `http/protobuf` as the [default transport](https://opentelemetry.io/docs/specs/otel/protocol/exporter/), unless an SDK has good reason to choose `grpc`.
> - With HTTP, SDKs [append the signal path](https://opentelemetry.io/docs/languages/sdk-configuration/otlp-exporter/), such as `/v1/traces`, to a base endpoint. They use a per-signal endpoint as written.
> - OTLP JSON writes [trace and span ids as hex strings](https://opentelemetry.io/docs/specs/otlp/) and 64-bit integers as decimal strings.
> - If a `curl` request to `/v1/traces` succeeds with the same endpoint and key, check the SDK; if it fails, check those first.

## How do you set OTEL_EXPORTER_OTLP_PROTOCOL to http/json?

To set `OTEL_EXPORTER_OTLP_PROTOCOL` to `http/json`, check that your SDK accepts the value, export it with the endpoint and headers, then restart the agent. You need an OpenTelemetry exporter and no mcpd package.

![Illustration for How do you set OTELEXPORTEROTLPPROTOCOL to http/json?](/blog/otel-exporter-otlp-http-json/image-1-72bbd7262900.webp)

1. Check your SDK and its installed exporter for `http/json` support. OpenTelemetry's exporter documentation warns that [environment-variable support varies across languages](https://opentelemetry.io/docs/languages/sdk-configuration/otlp-exporter/), so look up your language in the compliance matrix it links to.

 Have the endpoint and a project key ready. For a hosted project, [start free on mcpd](https://mcpd.sh/app) and create the key there.

 This step is done when you can name the exporter package that accepts `http/json`. If none does, use `http/protobuf` in step 2 with the same endpoint.

2. Export the protocol, endpoint and headers together, in the shell that starts the agent. Replace `key-header-name` with the key header given in the [mcpd OpenTelemetry docs](https://mcpd.sh/docs/opentelemetry), and `your-mcpd-key` with your key.

   ```shell
   export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
   export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
   export OTEL_EXPORTER_OTLP_HEADERS="key-header-name=your-mcpd-key"
   ```

 The OpenTelemetry Protocol Exporter specification writes headers as [`key1=value1,key2=value2`](https://opentelemetry.io/docs/specs/otel/protocol/exporter/). Use an equals sign between name and value, because a colon copied from an HTTP example breaks that format.

 To change the protocol for traces only, open a fresh shell and use the per-signal variable:

   ```shell
   export OTEL_EXPORTER_OTLP_TRACES_PROTOCOL=http/json
   export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
   export OTEL_EXPORTER_OTLP_HEADERS="key-header-name=your-mcpd-key"
   ```

 For a self-hosted mcpd daemon, set the endpoint to `http://localhost:4317`. Use port 4317 there for HTTP as well as gRPC, although the OTLP specification gives [4318 as the default OTLP/HTTP port](https://opentelemetry.io/docs/specs/otlp/).

 Run `env | grep OTEL_EXPORTER_OTLP` in the same shell. You should see three lines with your values. The output includes your key, so keep it out of shared logs.

3. Restart the agent from that shell and send it one short request. A process that was already running keeps its old environment, and a container or service manager needs the variables in its own configuration.

 Let the agent exit cleanly so that a batching exporter can flush its spans. Then open your project in the interface and look for a new trace at the time of your request. Open it to see the agent's spans.

## Which SDKs support OTEL_EXPORTER_OTLP_PROTOCOL=http/json?

JavaScript and Rust document an `http/json` exporter, Go, Java and. NET list only `grpc` and `http/protobuf`, and Python depends on whether a separate JSON module is installed.

| Language | `http/json` support | How you select it | Official page |
| --- | --- | --- | --- |
| Python | Separate module, check your install | JSON exporter in code | [Python OTLP exporters](https://opentelemetry-python.readthedocs.io/en/latest/exporter/otlp/otlp.html) |
| JavaScript/TypeScript | Yes | JSON package in code | [JS trace exporter](https://github.com/open-telemetry/opentelemetry-js/tree/main/experimental/packages/exporter-trace-otlp-http) |
| Go | Not listed | Use `http/protobuf` | [Go autoexport](https://pkg.go.dev/go.opentelemetry.io/contrib/exporters/autoexport) |
| Java/Kotlin | Not listed | Use `http/protobuf` | [Java configuration](https://opentelemetry.io/docs/languages/java/configuration/) |
| .NET | Not listed | Use `http/protobuf` | [.NET OTLP exporter](https://github.com/open-telemetry/opentelemetry-dotnet/blob/main/src/OpenTelemetry.Exporter.OpenTelemetryProtocol/README.md) |
| Rust | Yes | `Protocol::HttpJson` in code | [Rust Protocol enum](https://docs.rs/opentelemetry-otlp/latest/opentelemetry_otlp/enum.Protocol.html) |

Before you rely on the `OTEL_EXPORTER_OTLP_PROTOCOL http/json` setting, check the entry for your language against the SDK version you have installed.

### Python and JavaScript

The Python documentation lists `OTEL_EXPORTER_OTLP_PROTOCOL` among the variables for `opentelemetry.exporter.otlp.proto.http`, the protobuf module. The JSON module has a different name, so test for it separately:

```shell
python -c "import opentelemetry.exporter.otlp.json.http"
```

A clean import shows that the exporter exists in that environment. The variable may still not select it, so construct the JSON exporter in code if you need certainty.

In JavaScript, the package you construct fixes the encoding:

- `@opentelemetry/exporter-trace-otlp-http` is for `http/json` receivers.
- `@opentelemetry/exporter-trace-otlp-proto` is for [`http/protobuf` receivers](https://github.com/open-telemetry/opentelemetry-js/tree/main/experimental/packages/exporter-trace-otlp-proto).
- `@opentelemetry/exporter-trace-otlp-grpc` is for [`grpc` receivers](https://github.com/open-telemetry/opentelemetry-js/tree/main/experimental/packages/exporter-trace-otlp-grpc).

### What happens with an unsupported value

Go's `autoexport` package returns an error for an unhandled environment value. Handle that error at startup, or the agent may run without an exporter.

Java's configuration reference gives `grpc` and `http/protobuf` as the protocol options. The `.NET` README lists `OtlpExportProtocol.Grpc` and `OtlpExportProtocol.HttpProtobuf`. Neither option list specifies a fallback for other values, including the `OTEL_EXPORTER_OTLP_PROTOCOL http/json` setting.

For `.NET` agents, the guide to [Semantic Kernel observability with OTLP](https://mcpd.sh/blog/semantic-kernel-observability) covers the framework's own switches.

Where JSON is missing, set protobuf explicitly and restart the agent:

```shell
export OTEL_EXPORTER_OTLP_PROTOCOL=http/protobuf
```

## What does an OTLP JSON trace payload look like?

An OTLP JSON trace payload is an object with a `resourceSpans` array, where each entry holds a `resource` and a `scopeSpans` array, and each scope holds its `spans`. Every attribute value sits in a typed wrapper such as `stringValue`.

This payload describes one model call. All its values are sample data.

```json
{
  "resourceSpans": [{
    "resource": {
      "attributes": [
        {"key": "service.name", "value": {"stringValue": "support-agent"}}
      ]
    },
    "scopeSpans": [{
      "scope": {"name": "sample-instrumentation"},
      "spans": [{
        "traceId": "5b8efff798038103d269b633813fc60c",
        "spanId": "eee19b7ec3c1b174",
        "name": "chat sample-model",
        "kind": 3,
        "startTimeUnixNano": "1767225600000000000",
        "endTimeUnixNano": "1767225601200000000",
        "attributes": [
          {"key": "gen_ai.operation.name", "value": {"stringValue": "chat"}},
          {"key": "gen_ai.usage.input_tokens", "value": {"intValue": "412"}},
          {"key": "gen_ai.input.messages", "value": {"stringValue": "[{\"role\":\"user\",\"parts\":[{\"type\":\"text\",\"content\":\"Where is my order?\"}]}]"}}
        ]
      }]
    }]
  }]
}
```

OpenTelemetry's [trace Protobuf definition](https://github.com/open-telemetry/opentelemetry-proto/blob/main/opentelemetry/proto/trace/v1/trace.proto) sets the nesting. The outer level, `resourceSpans`, groups spans by the service that sent them, and `service.name` identifies that service. Inside it, `scopeSpans` groups spans by the library that created them.

A span is one timed operation. Spans in the same run share a `traceId`, while each has its own `spanId`. Subtract the start time from the end time and this call took 1.2 seconds.

### Encoding rules for handwritten payloads

The [OTLP specification](https://opentelemetry.io/docs/specs/otlp/) sets JSON rules that are easy to miss:

- The [tracing API specification](https://opentelemetry.io/docs/specs/otel/trace/api/) gives a trace id 32 hex characters and a span id 16.
- Field names use lowerCamelCase, so write `traceId` instead of `trace_id`. Attribute keys such as `gen_ai.operation.name` are data and keep their own spelling.
- The trace Protobuf definition assigns 3 to `SPAN_KIND_CLIENT`.
- 64-bit integers are encoded as decimal strings, which is why both timestamps have quotes. They count nanoseconds.

The token count follows the same integer rule, which is why the sample puts its value in quotes.

### Checking what the model received

OpenTelemetry's [GenAI attribute registry](https://opentelemetry.io/docs/specs/semconv/registry/attributes/gen-ai/) defines `gen_ai.input.messages` as the chat history provided to the model. When your instrumentation captures prompts in that attribute, you can read them in the request body without a Protobuf decoder. In the sample, the model received one user message: "Where is my order?"

If an agent ignores a retrieved document, search the body for its text. Its absence from the captured messages points you to the prompt-building step.

## How do you test an OTLP endpoint with curl?

To test an OTLP endpoint with curl, post one small JSON trace to its `/v1/traces` path and read the HTTP status.

1. Store your complete key header line, name and value, in the shell variable `OTLP_AUTH_HEADER`. For mcpd, copy the format from the [OpenTelemetry ingestion docs](https://mcpd.sh/docs/opentelemetry).
2. Replace both sample timestamps with recent ones so the trace is easy to find. Run `date +%s`, append nine zeros, and keep the quotes.
3. Send the request. For another backend, change the host and port.

   ```shell
   curl -i https://api.mcpd.sh/v1/traces \
     -H "Content-Type: application/json" \
     -H "$OTLP_AUTH_HEADER" \
     -d '{"resourceSpans":[{
       "resource":{"attributes":[{"key":"service.name",
         "value":{"stringValue":"curl-test"}}]},
       "scopeSpans":[{"scope":{"name":"manual"},"spans":[{
         "traceId":"5b8efff798038103d269b633813fc60c",
         "spanId":"eee19b7ec3c1b174",
         "name":"curl-test-span","kind":1,
         "startTimeUnixNano":"1767225600000000000",
         "endTimeUnixNano":"1767225601000000000"}]}]}]}'
   ```

4. Read the status line and body. The OTLP specification requires [HTTP 200 on success](https://opentelemetry.io/docs/specs/otlp/), and it also requires 200 when the server accepts only part of the data. Look for `partialSuccess` with a non-zero `rejectedSpans` count.
5. Search your backend for `curl-test`.

If you get a 200 and can see the trace, the endpoint, path and key work. Next, check that your SDK accepts the `OTEL_EXPORTER_OTLP_PROTOCOL http/json` setting and that the agent uses the right exporter.

A 4xx response points to the request or the key. Check the path, `Content-Type` and header value against the [mcpd HTTP API reference](https://mcpd.sh/docs/reference/api). If curl reports a refused connection, check the address and port.

## JSON, protobuf or gRPC: which transport fits agent traces?

For agent traces, `http/protobuf` is the general choice, `http/json` suits debugging where you need to read request bodies, and `grpc` fits a Collector or backend that already receives gRPC.

| Protocol value | Encoding and transport | Specification level | Default port | Choose it when |
| --- | --- | --- | --- | --- |
| `http/json` | JSON over HTTP | MAY | 4318 | You read request bodies |
| `http/protobuf` | Protobuf over HTTP | SHOULD, recommended default | 4318 | You need a general choice or fallback |
| `grpc` | Protobuf over HTTP/2 | SHOULD | 4317 | Your receiver already takes gRPC |

The [OpenTelemetry Protocol Exporter specification](https://opentelemetry.io/docs/specs/otel/protocol/exporter/) says SDKs should support both `grpc` and `http/protobuf`, and must support at least one of them. An SDK with only one should choose `http/protobuf`.

The [OTLP specification](https://opentelemetry.io/docs/specs/otlp/) sets the default port at 4317 for gRPC. For OTLP over HTTP, the default port is 4318.

Agent spans may carry whole prompts and completions. When an answer looks wrong, you can open a captured JSON request and read the prompt your instrumentation recorded.

That readability costs bytes. JSON repeats field names as text in every span, while protobuf's binary format [uses the field's number as the key](https://protobuf.dev/programming-guides/encoding/). As conversations grow, so does the text you encode and send on each export.

Your application and your backend don't have to share a protocol. In the [Collector](https://opentelemetry.io/docs/collector/configuration/), receivers and exporters are configured separately, so an agent can send protobuf in while the Collector exports in another supported format.

You can also route LLM traces through a Collector before they reach mcpd. The [mcpd OpenTelemetry documentation](https://mcpd.sh/docs/opentelemetry) covers OTLP ingestion.

## Why does the agent run normally while no trace arrives?

An agent keeps running while no trace arrives because the OTLP exporter sends spans separately from the agent's own work, so a wrong port, path, protocol or header stops the export without stopping the agent.

Read the SDK's own logs first, at debug level if it has one, because export errors may appear there and nowhere in the agent's output. Then match what you see to a symptom.

1. The log shows a connection reset or a malformed response. Check whether an HTTP exporter points at a gRPC-only port, such as 4317, the [default port for gRPC](https://opentelemetry.io/docs/specs/otlp/) in the OTLP specification. Change the port or the protocol.

 A self-hosted mcpd daemon is the exception: use 4317 for both, and see [mcpd's OpenTelemetry page](https://mcpd.sh/docs/opentelemetry) for ingestion details.

2. The server returns 404 and its access log shows a request to `/`. Check `OTEL_EXPORTER_OTLP_TRACES_ENDPOINT` for a missing path. The exporter specification says a per-signal URL [must be used as-is](https://opentelemetry.io/docs/specs/otel/protocol/exporter/), with the root path when the URL has none. Add `/v1/traces` yourself:

   ```shell
   # Posts to https://api.mcpd.sh/
   export OTEL_EXPORTER_OTLP_TRACES_ENDPOINT=https://api.mcpd.sh

   # Posts to https://api.mcpd.sh/v1/traces
   export OTEL_EXPORTER_OTLP_TRACES_ENDPOINT=https://api.mcpd.sh/v1/traces
   ```

3. The server returns 404 and the request path is `/v1/traces/v1/traces`. Check `OTEL_EXPORTER_OTLP_ENDPOINT` for a signal path. The same specification treats this variable as a base URL to which signal paths are relative, so an HTTP exporter adds `v1/traces` to whatever you wrote. Set it to `https://api.mcpd.sh` and remove the path.

4. The log reports an unknown protocol, or the requests carry a content type other than `application/json`. Check the value against your SDK's documentation. If JSON isn't supported, set `http/protobuf` and restart the agent.

5. The server returns 401 or 403, or the log reports a header it can't parse. Check `OTEL_EXPORTER_OTLP_HEADERS`, which the exporter specification says takes `key1=value1,key2=value2` pairs in W3C Baggage format, without semicolon metadata.

 Baggage requires [percent-encoding for characters outside its permitted range](https://www.w3.org/TR/baggage/), so write a space as `%20`, as in `Authorization=Bearer%20abc123`.

After each fix, restart the agent so that it reads the new environment, then trigger one short run. If the log is still empty, print the `OTEL_` variables from inside the agent's process or container. Look for the `OTEL_EXPORTER_OTLP_PROTOCOL http/json` setting there, since a value exported in your terminal doesn't reach a service started elsewhere.

## Frequently asked questions

### Is OTLP JSON over HTTP the same as the OTLP JSON file exporter?

OTLP JSON over HTTP and the OTLP JSON file exporter share the same JSON encoding but deliver it differently. With `http/json`, the exporter [posts each batch to an endpoint](https://opentelemetry.io/docs/specs/otlp/) such as `/v1/traces`.

The [file exporter](https://opentelemetry.io/docs/specs/otel/protocol/file-exporter/) writes one JSON object per line to a file or stdout, so nothing reaches a backend until another process reads and sends it.

### How do I make the OpenTelemetry Collector export JSON over HTTP?

Configure the Collector's [`otlp_http` exporter](https://github.com/open-telemetry/opentelemetry-collector/blob/main/exporter/otlphttpexporter/README.md) with `encoding: json`, because that exporter uses `proto` encoding by default. Set its endpoint to your backend's base URL, then add `otlp_http` to the exporters list of your traces pipeline.

`OTEL_EXPORTER_OTLP_PROTOCOL` in the agent's environment only controls the agent's SDK, so it doesn't change what the Collector sends.

### Can I compress http/json requests with OTEL_EXPORTER_OTLP_COMPRESSION?

You can request compression by setting `OTEL_EXPORTER_OTLP_COMPRESSION` to `gzip`, the compression type the [exporter specification](https://opentelemetry.io/docs/specs/otel/protocol/exporter/) lists as supported. It's a separate setting from the protocol, so you can set it beside `http/json`.

Check your SDK's exporter documentation for support first, and confirm that your endpoint accepts gzip request bodies.

## Send one agent run and read its trace

Sending one agent run to mcpd takes a project, a key and the three `OTEL_EXPORTER_OTLP_` variables in the shell that starts your agent. The endpoint stays the same whether you choose `http/json` or `http/protobuf`. The [mcpd OpenTelemetry page](https://mcpd.sh/docs/opentelemetry) covers OTLP over HTTP in JSON and protobuf, as well as gRPC.

Run the agent once with a prompt you'll recognise, then open its trace. Select a model call and read the prompt it received, the completion it returned and the cost.

[Start free](https://mcpd.sh/app) on the hosted version's free plan and send that first run. If prompts and completions must stay on your network, self-host the daemon and point the endpoint variable at its address.

## Sources

[OTLP Exporter Configuration - OpenTelemetry](https://opentelemetry.io/docs/languages/sdk-configuration/otlp-exporter/) · [OpenTelemetry Protocol Exporter](https://opentelemetry.io/docs/specs/otel/protocol/exporter/) · [OTLP Specification - OpenTelemetry](https://opentelemetry.io/docs/specs/otlp/) · [Protocol in opentelemetry_otlp - Rust](https://docs.rs/opentelemetry-otlp/latest/opentelemetry_otlp/enum.Protocol.html) · [OpenTelemetry OTLP Exporters — OpenTelemetry Python…](https://opentelemetry-python.readthedocs.io/en/latest/exporter/otlp/otlp.html) · [OpenTelemetry JavaScript: exporter-trace-otlp-http](https://github.com/open-telemetry/opentelemetry-js/tree/main/experimental/packages/exporter-trace-otlp-http) · [OpenTelemetry trace.proto](https://github.com/open-telemetry/opentelemetry-proto/blob/main/opentelemetry/proto/trace/v1/trace.proto) · [OpenTelemetry Protocol File Exporter](https://opentelemetry.io/docs/specs/otel/protocol/file-exporter/). Every other source is linked where the article cites it.

Facts checked on 29 December 2026 against 20 sources.
