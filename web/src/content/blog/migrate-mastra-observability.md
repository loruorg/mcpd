---
description: How do you migrate from Mastra observability? Move telemetry to observability, add one OTLP exporter, compare one run, then drop the old exporter. Get started.
faq:
  - answer: "Use http/json, which the hosted route in the mcpd docs for Mastra users uses. mcpd ingests OTLP over HTTP (JSON and protobuf) and gRPC, so the choice follows what Mastra's OtelExporter supports. Change the protocol value in provider.custom only if your network requires another one."
    question: Which OTLP protocol should I use to send Mastra traces to mcpd?
  - answer: You need an account to get the first trace into the hosted version, because the ingest key comes from a project. Public sign-up is open at mcpd.sh/app. Every feature is included, so a new account has access to the full feature set from the first trace onward.
    question: Do I need an account to get the first trace into the hosted version?
  - answer: "mcpd can search what the model said, because search is full-text over the payload. You can find a run by the wording of the model's output as well as by its labels. This applies to old runs too, so a past run can be located from a phrase the model produced."
    question: Can mcpd search what the model said across old runs?
image: /blog/migrate-mastra-observability/featured-615683d9e3e6.webp
image_alt: Illustration for How to migrate from mastra observability to OTLP
publishDate: "2026-12-21"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/migrate-mastra-observability#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]}],\"datePublished\":\"2026-12-21\",\"description\":\"How do you migrate from Mastra observability? Move telemetry to observability, add one OTLP exporter, compare one run, then drop the old exporter. Get started.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Use http/json, which the hosted route in the mcpd docs for Mastra users uses. mcpd ingests OTLP over HTTP (JSON and protobuf) and gRPC, so the choice follows what Mastra's OtelExporter supports. Change the protocol value in provider.custom only if your network requires another one.\"},\"name\":\"Which OTLP protocol should I use to send Mastra traces to mcpd?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You need an account to get the first trace into the hosted version, because the ingest key comes from a project. Public sign-up is open at mcpd.sh/app. Every feature is included, so a new account has access to the full feature set from the first trace onward.\"},\"name\":\"Do I need an account to get the first trace into the hosted version?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"mcpd can search what the model said, because search is full-text over the payload. You can find a run by the wording of the model's output as well as by its labels. This applies to old runs too, so a past run can be located from a phrase the model produced.\"},\"name\":\"Can mcpd search what the model said across old runs?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q627335\",\"@type\":\"Thing\",\"description\":\"defined sequence of activities of an organizational entity, enabled by the systematic organization of resources into processes that transform materials, provide services, or process information\",\"name\":\"Workflow\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Workflow\",\"https://www.wikidata.org/wiki/Q627335\",\"https://www.google.com/search?kgmid=/m/0k5rb\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]}],\"name\":\"How to migrate from mastra observability to OTLP\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/5ZIHAbVBXl7iLPLCHIMV-khIAswmPtK7.webp\"},\"url\":\"https://mcpd.sh/blog/migrate-mastra-observability\"},{\"@id\":\"https://mcpd.sh/blog/migrate-mastra-observability#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Tracing | v1 Migration Guide | Mastra Docs\",\"url\":\"https://mastra.ai/reference/migrations/upgrade-to-v1/tracing\"},{\"@type\":\"CreativeWork\",\"name\":\"Overview | v1 Migration Guide | Mastra Docs\",\"url\":\"https://mastra.ai/reference/migrations/upgrade-to-v1/overview\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/blog/find-one-bad-agent-run\"},{\"@type\":\"CreativeWork\",\"name\":\"loruorg/mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"Semantic conventions for generative AI systems | OpenTelemetry\",\"url\":\"https://opentelemetry.io/docs/specs/semconv/gen-ai/\"},{\"@type\":\"CreativeWork\",\"name\":\"Coming from Mastra · mcpd\",\"url\":\"https://mcpd.sh/docs/from-mastra\"}],\"dateModified\":\"2026-12-21\",\"datePublished\":\"2026-12-21\",\"description\":\"How do you migrate from Mastra observability? Move telemetry to observability, add one OTLP exporter, compare one run, then drop the old exporter. Get started.\",\"headline\":\"How to migrate from mastra observability to OTLP\",\"image\":\"https://api.birchseek.com/m/5ZIHAbVBXl7iLPLCHIMV-khIAswmPtK7.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/migrate-mastra-observability#webpage\"},\"keywords\":[\"migrate from mastra observability\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/migrate-mastra-observability#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q627335\"},{\"@id\":\"https://www.wikidata.org/wiki/Q364\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1340},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - mastra
  - observability
  - opentelemetry
  - otlp
  - llm tracing
  - migration
title: How to migrate from mastra observability to OTLP
---

**To migrate from Mastra observability, leave the agent code alone: move `telemetry:` into `observability:`, add one `OtelExporter` that sends OTLP to mcpd, compare a known run beside the old exporter, then remove the old one. [Mastra v1](https://mastra.ai/reference/migrations/upgrade-to-v1/tracing) ignores the old `telemetry:` config without an error, so no traces arrive until you start there.**

This is for anyone who upgraded Mastra to v1, watched the service start cleanly and then found the trace view empty. The mcpd docs page [Coming from Mastra](https://mcpd.sh/docs/from-mastra) holds the full reference.

You finish with Mastra spans arriving at an OTLP endpoint, each model call's prompt, completion, tokens and cost visible, and the old exporter removed.

> **Key Takeaways**
> - Update to the latest 0.x release first; [Mastra's v1 guide](https://mastra.ai/reference/migrations/upgrade-to-v1/overview) asks for that before any v1 changes.
> - mcpd prices each step from a [price book](https://mcpd.sh/docs/cost), so an unknown model has no cost, not a cost of zero.
> - Keep the old exporter until one known run matches in both places.
> - Rolling back means putting the old exporter back in the list, because the agent code never changed.

## Which Mastra tracing path are you on: 0.x, AI tracing or v1?

Before you migrate from Mastra observability, check your tracing path. It depends on the version you are upgrading from, and the config key tells you which one you have. A `telemetry:` block is the old setup. An `observability:` block means you have already moved.

![Illustration for Which Mastra tracing path are you on: 0.x, AI tracing or v1?](/blog/migrate-mastra-observability/image-1-4db02bad6d67.webp)

Picking the wrong path fails quietly. [Mastra's tracing migration guide](https://mastra.ai/reference/migrations/upgrade-to-v1/tracing) says that if you upgrade to v1 without moving your `telemetry:` config to `observability:`, the old config is ignored at runtime. The service starts cleanly with no error, and no traces, logs or metrics are sent anywhere.

The guide covers two migration paths, chosen by the version you're coming from. Its v1 observability system lives in a dedicated `@mastra/observability` package.

You can confirm traces arrive with a two-step check. Before the upgrade, send one agent request with a distinctive prompt, such as a made-up order number.

After deploying v1, send the same request and search your destination for that string. If nothing shows up, check whether the old `telemetry:` key is still in place.

The [Coming from Mastra page](https://mcpd.sh/docs/from-mastra) maps the old pieces to their replacements side by side.

## How do you migrate from Mastra observability to mcpd?

You migrate from Mastra observability to mcpd by adding one `OtelExporter` to Mastra's `Observability` config and pointing it at mcpd. Agent, tool and workflow code does not change.

1. **Install the two packages.** Run `npm install @mastra/observability @mastra/otel-exporter`. Both show up in `package.json` and the project still type-checks.
2. **Write the config.** Put it under `observability:` in your `Mastra` instance, and delete any leftover `telemetry:` block.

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

3. **Point it at mcpd.** Create a project at [mcpd.sh/app](https://mcpd.sh/app) and copy its key into `MCPD_API_KEY`. The [mcpd OpenTelemetry docs](https://mcpd.sh/docs/opentelemetry) give the exact header for that key. To run your own daemon, build it from [github.com/loruorg/mcpd](https://github.com/loruorg/mcpd) and use its address as the endpoint.
4. **Run the agent once.** A new run appears in the interface, with each model call's prompt and completion beside it. If the list stays empty, check that `telemetry:` is gone and the key is set.

The [from-mastra reference](https://mcpd.sh/docs/from-mastra) lists how each Mastra concept maps to mcpd. To try it on a real run, [start free on the hosted version](https://mcpd.sh/app).

## When you migrate from Mastra observability, what replaces Studio and SensitiveDataFilter?

One OTLP exporter replaces Mastra's storage and platform exporters, redaction at ingest replaces `SensitiveDataFilter`, and the mcpd run view replaces Studio's trace view.

| Old Mastra piece | What it did | What replaces it |
| --- | --- | --- |
| `MastraStorageExporter`, `MastraPlatformExporter` | Sent traces to Mastra's own destinations | One OTLP exporter pointed at mcpd |
| `SensitiveDataFilter`, `spanOutputProcessors` | Changed span data inside Mastra | Redaction before storage: drop, mask, partial, keyed hash |
| Studio's trace view | Showed traces in Mastra | A run view: prompt, completion, tokens and cost per model call |

Redaction moves to the point of ingest. [mcpd's privacy docs](https://mcpd.sh/docs/privacy) put it this way: "Redaction runs before the write, because a secret deleted afterwards was still written down."

Each model call in a Mastra run shows the exact prompt, the exact completion, the tokens and the cost of that step. Cost comes from mcpd's price book, and you can supply your own.

To find a run again, search for a phrase the model said. Full-text search covers the payload, as in [finding one bad agent run](https://mcpd.sh/blog/find-one-bad-agent-run).

Stay on the Mastra pieces if Studio alone answers your questions. Move to the OTLP route when you need the payload, per-step cost and redaction outside Mastra.

## How do you verify and roll back when you migrate from Mastra observability?

You verify a Mastra observability migration by running the old and new exporters side by side on one known input, comparing that run in both places, and removing the old exporter only when they match. A broken setup starts without an error, so check the destination rather than the service logs.

1. **Add the exporter.** Put the `OtelExporter` in the same exporters list as the old exporter. Leave the agent code alone.
2. **Run one known input.** Use a fixed question you can recognise later.
3. **Confirm spans arrive.** Open your project in mcpd. If it's empty, check that the `observability:` block is being read and that the key and endpoint are right.
4. **Compare the run.** Find the same run in both places. Check the span tree, span count, prompt, completion, token counts and cost. The prompt and completion text should be identical.
5. **Remove the old exporter.** Do this only after step 4 matches.

To roll back, put the old exporter back in the list. That is a one-line change. The [mcpd migration reference](https://mcpd.sh/docs/from-mastra) has the side-by-side configuration.

## Will mcpd slow the agent or lock you in?

mcpd cannot slow or break your agent, and it adds no new lock-in. [The project's README](https://github.com/loruorg/mcpd) says: "It is not a gateway and not a proxy. Nothing travels through mcpd to reach a model, so mcpd being slow or down cannot slow your agent or break it."

Leaving is as short as arriving. The README adds: "What it stores it also forwards, as OTLP, to any endpoint you name."

The `gen_ai.*` attributes mcpd reads are defined in the [OpenTelemetry GenAI semantic conventions](https://opentelemetry.io/docs/specs/semconv/gen-ai/). For the wider design, read the guide to an [open source agent observability platform](https://mcpd.sh/blog/agent-observability-platform).

## Frequently asked questions

### Which OTLP protocol should I use to send Mastra traces to mcpd?

The hosted route in the [mcpd docs for Mastra users](https://mcpd.sh/docs/from-mastra) uses http/json, so start there.

### Do I need an account to get the first trace into the hosted version?

You need an account, because the ingest key comes from a project.

### Can mcpd search what the model said across old runs?

Search is full-text over the payload, so you can find a run by what the model said, not only by its labels.

## Send your first Mastra trace to mcpd

Create a project at [mcpd.sh/app](https://mcpd.sh/app), set `MCPD_API_KEY`, and point the exporter at `https://api.mcpd.sh`. If you would rather keep the daemon on your own machines, build from source at [github.com/loruorg/mcpd](https://github.com/loruorg/mcpd).

Once the first run matches, open the [Mastra page in the mcpd docs](https://mcpd.sh/docs/from-mastra) for the remaining concept mappings. Then read how to [build an LLM evaluation dataset from real runs](https://mcpd.sh/blog/llm-evaluation-dataset). [Start free](https://mcpd.sh/app) and send your first trace.

## Sources

[Tracing | v1 Migration Guide | Mastra Docs](https://mastra.ai/reference/migrations/upgrade-to-v1/tracing) · [Overview | v1 Migration Guide | Mastra Docs](https://mastra.ai/reference/migrations/upgrade-to-v1/overview) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [Privacy · mcpd](https://mcpd.sh/docs/privacy) · [mcpd](https://mcpd.sh/blog/find-one-bad-agent-run) · [loruorg/mcpd README](https://github.com/loruorg/mcpd) · [Semantic conventions for generative AI systems |…](https://opentelemetry.io/docs/specs/semconv/gen-ai/) · [Coming from Mastra · mcpd](https://mcpd.sh/docs/from-mastra)

Facts checked on 18 December 2026 against 8 sources.
