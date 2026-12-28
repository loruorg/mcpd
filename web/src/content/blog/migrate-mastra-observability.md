---
description: "Migrate from Mastra observability: move telemetry to observability, add one OTLP exporter, compare one run in both places, then drop the old exporter."
faq:
  - answer: "Start with http/json, as the mcpd docs for Mastra users do. mcpd also accepts protobuf over HTTP, and gRPC."
    question: "Which OTLP protocol should I use to send Mastra traces to mcpd?"
  - answer: "Yes, because the ingest key comes from a project. A daemon you run yourself needs no account."
    question: "Do I need an account to get the first trace into the hosted version?"
  - answer: "Yes. Search covers the text of prompts and completions, for as long as your retention keeps the runs."
    question: "Can mcpd search what the model said across old runs?"
image: /blog/migrate-mastra-observability/featured-615683d9e3e6.webp
image_alt: Illustration for How to migrate from mastra observability to OTLP
publishDate: "2026-12-21"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/migrate-mastra-observability#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]}],\"datePublished\":\"2026-12-21\",\"description\":\"Migrate from Mastra observability: move telemetry to observability, add one OTLP exporter, compare one run in both places, then drop the old exporter.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Start with http/json, as the mcpd docs for Mastra users do. mcpd also accepts protobuf over HTTP, and gRPC.\"},\"name\":\"Which OTLP protocol should I use to send Mastra traces to mcpd?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes, because the ingest key comes from a project. A daemon you run yourself needs no account.\"},\"name\":\"Do I need an account to get the first trace into the hosted version?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes. Search covers the text of prompts and completions, for as long as your retention keeps the runs.\"},\"name\":\"Can mcpd search what the model said across old runs?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q627335\",\"@type\":\"Thing\",\"description\":\"defined sequence of activities of an organizational entity, enabled by the systematic organization of resources into processes that transform materials, provide services, or process information\",\"name\":\"Workflow\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Workflow\",\"https://www.wikidata.org/wiki/Q627335\",\"https://www.google.com/search?kgmid=/m/0k5rb\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]}],\"name\":\"How to migrate from Mastra observability to OTLP\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/5ZIHAbVBXl7iLPLCHIMV-khIAswmPtK7.webp\"},\"url\":\"https://mcpd.sh/blog/migrate-mastra-observability\"},{\"@id\":\"https://mcpd.sh/blog/migrate-mastra-observability#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Tracing | v1 Migration Guide | Mastra Docs\",\"url\":\"https://mastra.ai/reference/migrations/upgrade-to-v1/tracing\"},{\"@type\":\"CreativeWork\",\"name\":\"Overview | v1 Migration Guide | Mastra Docs\",\"url\":\"https://mastra.ai/reference/migrations/upgrade-to-v1/overview\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/blog/find-one-bad-agent-run\"},{\"@type\":\"CreativeWork\",\"name\":\"loruorg/mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"Semantic conventions for generative AI systems | OpenTelemetry\",\"url\":\"https://opentelemetry.io/docs/specs/semconv/gen-ai/\"},{\"@type\":\"CreativeWork\",\"name\":\"Coming from Mastra · mcpd\",\"url\":\"https://mcpd.sh/docs/from-mastra\"}],\"dateModified\":\"2026-12-21\",\"datePublished\":\"2026-12-21\",\"description\":\"Migrate from Mastra observability: move telemetry to observability, add one OTLP exporter, compare one run in both places, then drop the old exporter.\",\"headline\":\"How to migrate from Mastra observability to OTLP\",\"image\":\"https://api.birchseek.com/m/5ZIHAbVBXl7iLPLCHIMV-khIAswmPtK7.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/migrate-mastra-observability#webpage\"},\"keywords\":[\"migrate from mastra observability\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/migrate-mastra-observability#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q627335\"},{\"@id\":\"https://www.wikidata.org/wiki/Q364\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":817},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - mastra
  - observability
  - opentelemetry
  - otlp
  - llm tracing
  - migration
title: "How to migrate from Mastra observability to OTLP"
---

To migrate from Mastra observability, leave the agent code alone. Move `telemetry:` into `observability:`, add one `OtelExporter` that sends OTLP to mcpd, compare a known run in both places, then remove the old exporter. Do the first step even if you stay on Mastra: [v1](https://mastra.ai/reference/migrations/upgrade-to-v1/tracing) ignores the old `telemetry:` config without an error, so no traces arrive.

If you upgraded Mastra to v1, watched the service start cleanly and then found the trace view empty, that is why. The mcpd docs page [Coming from Mastra](https://mcpd.sh/docs/from-mastra) maps each Mastra concept to its equivalent.

## Which tracing setup are you on?

![Illustration for Which Mastra tracing path are you on: 0.x, AI tracing or v1?](/blog/migrate-mastra-observability/image-1-4db02bad6d67.webp)

Look at the config key. A `telemetry:` block is the old setup, and an `observability:` block means you have already moved. The v1 system lives in a separate `@mastra/observability` package. Mastra asks you to [update to the latest 0.x release first](https://mastra.ai/reference/migrations/upgrade-to-v1/overview), before any v1 changes.

To check whether traces arrive, send one agent request with a distinctive prompt, such as a made-up order number, and search your destination for that string. Do it before the upgrade and again after.

## How do you add mcpd as a destination?

1. Install the two packages: `npm install @mastra/observability @mastra/otel-exporter`.
2. Put the config under `observability:` in your `Mastra` instance, and delete any leftover `telemetry:` block.

```typescript
import { Mastra } from "@mastra/core";
import { Observability, SamplingStrategyType } from "@mastra/observability";
import { OtelExporter } from "@mastra/otel-exporter";

export const mastra = new Mastra({
  // agents, tools and workflows stay exactly as they are
  observability: new Observability({
    configs: {
      mcpd: {
        serviceName: "my-agent",
        sampling: { type: SamplingStrategyType.ALWAYS },
        exporters: [
          new OtelExporter({
            provider: {
              custom: {
                endpoint: "https://api.mcpd.sh/v1/traces",
                protocol: "http/json",
                headers: {
                  Authorization: `Bearer ${process.env.MCPD_API_KEY}`,
                },
              },
            },
          }),
        ],
      },
    },
  }),
});
```

3. Create a project at [mcpd.sh/app](https://mcpd.sh/app) and copy its key into `MCPD_API_KEY`. For [your own daemon](https://github.com/loruorg/mcpd), run `ghcr.io/loruorg/mcpd` and use its address, such as `http://localhost:4317/v1/traces`. The [OpenTelemetry docs](https://mcpd.sh/docs/opentelemetry) cover the key header.
4. Run the agent once. The run should show each model call with its prompt and completion. If the list stays empty, check that `telemetry:` is gone and the key is set.

## What replaces Studio and SensitiveDataFilter?

| Old Mastra piece | What it did | What replaces it |
| --- | --- | --- |
| `MastraStorageExporter`, `MastraPlatformExporter` | Sent traces to Mastra's own destinations | One OTLP exporter pointed at mcpd |
| `SensitiveDataFilter`, `spanOutputProcessors` | Changed span data inside Mastra | Redaction before storage: drop, mask, partial, keyed hash |
| Studio's trace view | Showed traces in Mastra | A run view: prompt, completion, tokens and cost per model call |

mcpd's redaction [runs before the write](https://mcpd.sh/docs/privacy), "because a secret deleted afterwards was still written down." Cost comes from its [price book](https://mcpd.sh/docs/cost). A model that isn't in the book has no cost, and you can supply your own. To find a run again, search for a phrase the model said, as in [finding one bad agent run](https://mcpd.sh/blog/find-one-bad-agent-run).

If Studio alone answers your questions, stay on it.

## How do you verify the move and roll back?

A broken setup starts without an error, so check the destination and not the service logs.

1. Put the `OtelExporter` in the same exporters list as the old one.
2. Run a fixed question you can recognise later.
3. Find that run in both places. Compare the span tree, prompt, completion, token counts and cost. The prompt and completion text should be identical.
4. Remove the old exporter when they match. To roll back, put it back in the list.

## Does this lock you in?

No. mcpd [isn't a gateway or a proxy](https://github.com/loruorg/mcpd), so it can't slow the agent, and a daemon you run forwards what it stores as OTLP to any endpoint you name. The `gen_ai.*` attributes it reads are the [OpenTelemetry GenAI semantic conventions](https://opentelemetry.io/docs/specs/semconv/gen-ai/). For the wider design, read the guide to an [open source agent observability platform](https://mcpd.sh/blog/agent-observability-platform).

## Frequently asked questions

### Which OTLP protocol should I use to send Mastra traces to mcpd?

Start with `http/json`, as the [mcpd docs for Mastra users](https://mcpd.sh/docs/from-mastra) do. mcpd also accepts protobuf over HTTP, and gRPC.

### Do I need an account to get the first trace into the hosted version?

Yes, because the ingest key comes from a project. A daemon you run yourself needs no account.

### Can mcpd search what the model said across old runs?

Yes. Search covers the text of prompts and completions, for as long as your retention keeps the runs.

## After the first run

Once one run matches, move your evaluations too: [build an LLM evaluation dataset from real runs](https://mcpd.sh/blog/llm-evaluation-dataset).

## Sources

[Tracing | v1 Migration Guide | Mastra Docs](https://mastra.ai/reference/migrations/upgrade-to-v1/tracing) · [Overview | v1 Migration Guide | Mastra Docs](https://mastra.ai/reference/migrations/upgrade-to-v1/overview) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [Privacy · mcpd](https://mcpd.sh/docs/privacy) · [mcpd](https://mcpd.sh/blog/find-one-bad-agent-run) · [loruorg/mcpd README](https://github.com/loruorg/mcpd) · [Semantic conventions for generative AI systems |…](https://opentelemetry.io/docs/specs/semconv/gen-ai/) · [Coming from Mastra · mcpd](https://mcpd.sh/docs/from-mastra)

Facts checked on 18 December 2026 against 8 sources.
