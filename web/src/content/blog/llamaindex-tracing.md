---
description: How do you trace LlamaIndex? Enable OpenInference once, set two OTLP variables, and each query becomes a tree of steps. Find the bad run and start tracing.
faq:
  - answer: mcpd does not sit between LlamaIndex and the model provider, because it is not a gateway or a proxy. Your LlamaIndex app calls the model provider directly and exports spans over OTLP on the side. If mcpd is slow or unreachable, the app does not slow down or fail, since nothing travels through mcpd to reach a model.
    question: Does mcpd sit between LlamaIndex and the model provider?
  - answer: You can run mcpd without the hosted version by building it from source. The repository is at github.com/loruorg/mcpd. Run make build there, then start the demo with ./target/release/mcpd demo. The demo command points at the mcpd executable under target/release, so make build has to finish first.
    question: Can I run this without the hosted version?
  - answer: Values that redaction covers are not stored, because redaction runs before storage and a redacted value is never written. Redaction can drop a value, mask it, or apply a partial or keyed hash. The retention period for stored data is set in days.
    question: Are secrets and personal data in prompts stored?
publishDate: "2026-12-22"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/llamaindex-tracing#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q125446413\",\"@type\":\"Organization\",\"description\":\"large language model company\",\"name\":\"LlamaIndex\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LlamaIndex\",\"https://www.wikidata.org/wiki/Q125446413\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q121362277\",\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]}],\"datePublished\":\"2026-12-22\",\"description\":\"How do you trace LlamaIndex? Enable OpenInference once, set two OTLP variables, and each query becomes a tree of steps. Find the bad run and start tracing.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"mcpd does not sit between LlamaIndex and the model provider, because it is not a gateway or a proxy. Your LlamaIndex app calls the model provider directly and exports spans over OTLP on the side. If mcpd is slow or unreachable, the app does not slow down or fail, since nothing travels through mcpd to reach a model.\"},\"name\":\"Does mcpd sit between LlamaIndex and the model provider?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can run mcpd without the hosted version by building it from source. The repository is at github.com/loruorg/mcpd. Run make build there, then start the demo with ./target/release/mcpd demo. The demo command points at the mcpd executable under target/release, so make build has to finish first.\"},\"name\":\"Can I run this without the hosted version?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Values that redaction covers are not stored, because redaction runs before storage and a redacted value is never written. Redaction can drop a value, mask it, or apply a partial or keyed hash. The retention period for stored data is set in days.\"},\"name\":\"Are secrets and personal data in prompts stored?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q28865\",\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2063\",\"@type\":\"Thing\",\"description\":\"text-based open standard designed for human-readable data interchange\",\"name\":\"JSON\",\"sameAs\":[\"https://en.wikipedia.org/wiki/JSON\",\"https://www.wikidata.org/wiki/Q2063\",\"https://www.google.com/search?kgmid=/m/05cntt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]}],\"name\":\"How to trace a LlamaIndex app with OpenTelemetry\",\"url\":\"https://mcpd.sh/blog/llamaindex-tracing\"},{\"@id\":\"https://mcpd.sh/blog/llamaindex-tracing#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q125446413\"},{\"@id\":\"https://www.wikidata.org/wiki/Q121362277\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"LlamaIndex Python Framework Documentation\",\"url\":\"https://developers.llamaindex.ai/python/framework/\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry Protocol Exporter\",\"url\":\"https://opentelemetry.io/docs/specs/otel/protocol/exporter/\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"}],\"dateModified\":\"2026-12-22\",\"datePublished\":\"2026-12-22\",\"description\":\"How do you trace LlamaIndex? Enable OpenInference once, set two OTLP variables, and each query becomes a tree of steps. Find the bad run and start tracing.\",\"headline\":\"How to trace a LlamaIndex app with OpenTelemetry\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/llamaindex-tracing#webpage\"},\"keywords\":[\"llamaindex\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/llamaindex-tracing#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q28865\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2063\"},{\"@id\":\"https://www.wikidata.org/wiki/Q364\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1077},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"JavaScript runtime environment\",\"name\":\"Node.js\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Node.js\",\"https://www.wikidata.org/wiki/Q756100\",\"https://www.google.com/search?kgmid=/m/0bbxf89\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - llamaindex
  - opentelemetry
  - tracing
  - rag
  - openinference
  - observability
title: How to trace a LlamaIndex app with OpenTelemetry
---

**[The LlamaIndex framework](https://developers.llamaindex.ai/python/framework/) is an open-source Python toolkit for building RAG and agents over your data, and LlamaParse is a separate document-parsing platform for AI agents from the same company. With OpenTelemetry, each LlamaIndex run appears as a tree of steps, and the framework's code stays unchanged.**

Your LlamaIndex app works on your laptop, then answers from the wrong document in production. The printed answer gives you nothing to debug.

Once the app is traced, you can name each piece of a query, read the prompt, retrieved nodes and tokens at every step, and open the one run that went wrong.

> **Key Takeaways**
> - Wrong-document answers start at retrieval, where the span carries the retrieved nodes.
> - [mcpd's search](https://mcpd.sh) finds the run by what the model said.
> - Setup is two OTLP environment variables and one OpenInference call; [mcpd's OpenTelemetry ingest](https://mcpd.sh/docs/opentelemetry) reads both `gen_ai.*` and `llm.*` attributes.
> - An empty cost on a step means the model is missing from [the price book](https://mcpd.sh/docs/cost), not that it ran for free.

## What is LlamaIndex, and how does it differ from LlamaParse?

The [LlamaIndex framework documentation](https://developers.llamaindex.ai/python/framework/) calls the framework the company's "original open-source toolkit for RAG and agents" and names LlamaParse, which is not part of the framework, as "the document parsing platform for AI agents."

The same docs say your data is "behind APIs, in databases, or trapped in PDFs and slide decks", and RAG makes it available to the model at the moment it answers.

A starter run loads files, builds an index and queries it:

```python
from llama_index.core import SimpleDirectoryReader, VectorStoreIndex

documents = SimpleDirectoryReader("data").load_data()
index = VectorStoreIndex.from_documents(documents)
print(index.as_query_engine().query("What do these documents say?"))
```

The call needs an LLM and an embedding model configured, and it prints one answer.

That answer hides the steps behind it: chunking, embedding, retrieval and the model call. A trace records each one as a span, as the [mcpd concepts reference](https://mcpd.sh/docs/concepts) describes.

## What happens inside a query, and where does it go wrong?

A wrong-document answer in a LlamaIndex query traces back to one branch of a tree of steps, usually the retrieval step that picked the nodes (the chunks your documents were split into).

Read from the root, a run has these steps:

- Ingestion and embedding: at index build, each document is split into nodes and each node is embedded. At query time the question is embedded too.
- Retrieval: the retriever compares the query vector with the node vectors and returns the closest nodes.
- Synthesis: one LLM call whose prompt holds those nodes and the question.
- Tool calls: when an agent or Workflow is involved, each tool call is a child step with its own input and output.

Four production failures each show up at a different step:

- Wrong chunks retrieved: the retriever step lists nodes from the wrong document, and synthesis faithfully answers from them.
- An agent looping on a tool: the same tool span repeats with near-identical input. The guide to [detecting an AI agent infinite loop](https://mcpd.sh/blog/ai-agent-infinite-loop-detection) covers the pattern.
- Cost growth: tokens per step climb, often because retrieval returns more nodes or the prompt grows on every turn.
- A stalled Workflow step: a step starts and never finishes, so it has no end time.

To find the bad run, paste a sentence from the wrong answer into search and open the run that contains it.

Then open the retrieval step before the synthesis step. If the nodes are wrong, the prompt was wrong before the model saw it. If the nodes are right and the answer is still wrong, the fault is in synthesis.

The [runs documentation](https://mcpd.sh/docs/runs) shows how to read a run step by step.

## How do you trace a LlamaIndex app with OpenTelemetry?

You trace a LlamaIndex app with OpenTelemetry by enabling the OpenInference instrumentation once at startup and pointing an OTLP exporter at mcpd. Your query code stays the same, and the app still calls the model directly.

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

```python
from openinference.instrumentation.llama_index import LlamaIndexInstrumentor

LlamaIndexInstrumentor().instrument()
```

1. Install and enable the instrumentation. The OpenInference package is [openinference-instrumentation-llama-index on PyPI](https://pypi.org/project/openinference-instrumentation-llama-index/), so run `pip install openinference-instrumentation-llama-index`. Make the `instrument()` call above once, before the first query: runs that start before it stay untraced. The app does not behave any differently.

2. Set the two OTLP variables, which need no mcpd package. `OTEL_EXPORTER_OTLP_ENDPOINT` and `OTEL_EXPORTER_OTLP_PROTOCOL` come from the [OpenTelemetry exporter specification](https://opentelemetry.io/docs/specs/otel/protocol/exporter/), and `http/json` is one of its protocol values. Get a key from a project at [mcpd.sh/app](https://mcpd.sh/app) (Start free), or point the endpoint at an mcpd you built from [github.com/loruorg/mcpd](https://github.com/loruorg/mcpd). The [mcpd OpenTelemetry page](https://mcpd.sh/docs/opentelemetry) covers the key. 

3. Run one query and open the run. You will see a tree of retriever, embedding, LLM and tool spans.

4. Open the bad run's retrieval span. Search for a phrase the model said, open the run, then select the retrieval span to see which nodes it returned. The guide to [finding one bad agent run](https://mcpd.sh/blog/find-one-bad-agent-run) walks through that search.

Each step shows a cost, priced once at ingest from a [price book](https://mcpd.sh/docs/cost). A model missing from the book shows no cost, not a cost of zero.

The same setup works for other frameworks, as in the [DSPy tracing](https://mcpd.sh/blog/dspy-tracing) walk-through.

## Frequently asked questions

### Does mcpd sit between LlamaIndex and the model provider?

The [mcpd README](https://github.com/loruorg/mcpd) states that mcpd is not a gateway or a proxy, and nothing travels through mcpd to reach a model. Your LlamaIndex app calls the model provider directly and exports spans over OTLP on the side, so if mcpd is slow or unreachable the app doesn't slow down or fail.

### Can I run this without the hosted version?

Yes. You can build mcpd from source at [github.com/loruorg/mcpd](https://github.com/loruorg/mcpd) with `make build`, then run `./target/release/mcpd demo`.

### Are secrets and personal data in prompts stored?

[mcpd's redaction](https://mcpd.sh/docs/privacy) (drop, mask, partial or keyed hash) runs before storage, so a redacted value is never written. Retention is set in days.

## Send your first LlamaIndex trace to mcpd

Create a project at mcpd.sh/app and copy its key. In your LlamaIndex app, set `OTEL_EXPORTER_OTLP_ENDPOINT` to `https://api.mcpd.sh` and `OTEL_EXPORTER_OTLP_PROTOCOL` to `http/json`, then enable the OpenInference instrumentation once at startup.

Run one query, open that run and select the retrieval step to read the nodes your LlamaIndex app retrieved. If you'd rather run the daemon yourself, build it from [github.com/loruorg/mcpd](https://github.com/loruorg/mcpd). [Start free](https://mcpd.sh/app).

## Sources

[LlamaIndex Python Framework Documentation](https://developers.llamaindex.ai/python/framework/) · [mcpd · The unopinionated agent observatory.](https://mcpd.sh) · [OpenTelemetry Protocol Exporter](https://opentelemetry.io/docs/specs/otel/protocol/exporter/) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [mcpd README](https://github.com/loruorg/mcpd) · [Privacy · mcpd](https://mcpd.sh/docs/privacy)

Facts checked on 19 December 2026 against 6 sources.
