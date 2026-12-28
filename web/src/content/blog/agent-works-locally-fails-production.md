---
description: "An agent can run identical code in production and still fail, through a tool loop, context growth or retrieval drift. How to find the bad run and read it."
faq:
  - answer: "Sometimes, but rerunning the same input may not do it, because the model may answer differently. Turn the failed production run into a test case, then compare its step sequence against a good run. The regression testing guide shows how to compare agent versions."
    question: "Can I reproduce a production agent failure locally?"
  - answer: "Don't count on it. Temperature changes how the model samples, and two runs can still differ. Record each run's prompt and completion and compare what the model returned at each step."
    question: "Does lowering the temperature make production runs deterministic?"
  - answer: "No. You point an OpenTelemetry exporter at an endpoint. Nothing travels through mcpd to reach a model, so tracing adds no new failure mode."
    question: "Do I need a gateway or proxy to trace production agents?"
  - answer: "Any framework that emits OpenTelemetry, including LangChain, LangGraph, LlamaIndex, CrewAI, Vercel AI SDK, OpenAI Agents SDK, Pydantic AI and your own loop. The model provider doesn't matter."
    question: "Which frameworks and providers can send traces?"
image: /blog/agent-works-locally-fails-production/featured-d63c58dcb6a8.webp
image_alt: Illustration for Why an agent works locally but fails in production
publishDate: "2026-12-01"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/agent-works-locally-fails-production#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q3055454\",\"@type\":\"Thing\",\"description\":\"computer system in which a computer program or software component is deployed and executed\",\"name\":\"Deployment environment\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Deployment_environment\",\"https://www.wikidata.org/wiki/Q3055454\",\"https://www.google.com/search?kgmid=/g/1233fxx_\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q153799\",\"@type\":\"Thing\",\"description\":\"standard hostname for a networked device's loopback interface\",\"name\":\"Localhost\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Localhost\",\"https://www.wikidata.org/wiki/Q153799\",\"https://www.google.com/search?kgmid=/m/02r2db\"]}],\"datePublished\":\"2026-12-01\",\"description\":\"An agent can run identical code in production and still fail, through a tool loop, context growth or retrieval drift. How to find the bad run and read it.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Sometimes, but rerunning the same input may not do it, because the model may answer differently. Turn the failed production run into a test case, then compare its step sequence against a good run. The regression testing guide shows how to compare agent versions.\"},\"name\":\"Can I reproduce a production agent failure locally?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Don't count on it. Temperature changes how the model samples, and two runs can still differ. Record each run's prompt and completion and compare what the model returned at each step.\"},\"name\":\"Does lowering the temperature make production runs deterministic?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. You point an OpenTelemetry exporter at an endpoint. Nothing travels through mcpd to reach a model, so tracing adds no new failure mode.\"},\"name\":\"Do I need a gateway or proxy to trace production agents?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Any framework that emits OpenTelemetry, including LangChain, LangGraph, LlamaIndex, CrewAI, Vercel AI SDK, OpenAI Agents SDK, Pydantic AI and your own loop. The model provider doesn't matter.\"},\"name\":\"Which frameworks and providers can send traces?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q165194\",\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q400857\",\"@type\":\"Thing\",\"description\":\"dynamic value that affects the behavior of processes on a computer\",\"name\":\"Environment variable\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Environment_variable\",\"https://www.wikidata.org/wiki/Q400857\",\"https://www.google.com/search?kgmid=/m/01z2nq\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q44484\",\"@type\":\"Thing\",\"description\":\"HTTP over Transport Layer Security (TLS)\",\"name\":\"HTTPS\",\"sameAs\":[\"https://en.wikipedia.org/wiki/HTTPS\",\"https://www.wikidata.org/wiki/Q44484\",\"https://www.google.com/search?kgmid=/m/03jkw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q756100\",\"@type\":\"Thing\",\"description\":\"JavaScript runtime environment\",\"name\":\"Node.js\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Node.js\",\"https://www.wikidata.org/wiki/Q756100\",\"https://www.google.com/search?kgmid=/m/0bbxf89\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q189210\",\"@type\":\"Thing\",\"description\":\"application that uses a web browser as a client\",\"name\":\"Web application\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Web_application\",\"https://www.wikidata.org/wiki/Q189210\",\"https://www.google.com/search?kgmid=/m/01qb67\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\",\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]}],\"name\":\"Why an agent works locally but fails in production\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/g2KDSDjM_ONcYKN7KtIrJzKB6IXWINbQ.webp\"},\"url\":\"https://mcpd.sh/blog/agent-works-locally-fails-production\"},{\"@id\":\"https://mcpd.sh/blog/agent-works-locally-fails-production#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q3055454\"},{\"@id\":\"https://www.wikidata.org/wiki/Q153799\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory\",\"url\":\"https://mcpd.sh/\"},{\"@type\":\"CreativeWork\",\"name\":\"Why an Application Works Locally but Fails in Production\",\"url\":\"https://ones.com/blog/why-an-application-works-locally-but-fails-in-production/\"},{\"@type\":\"CreativeWork\",\"name\":\"Environment variables\",\"url\":\"https://vercel.com/docs/environment-variables\"},{\"@type\":\"CreativeWork\",\"name\":\"Environment Variables and Secrets\",\"url\":\"https://render.com/docs/configure-environment-variables\"},{\"@type\":\"CreativeWork\",\"name\":\"Retrieve model\",\"url\":\"https://platform.openai.com/docs/api-reference/models/retrieve\"},{\"@type\":\"CreativeWork\",\"name\":\"Tools - Model Context Protocol\",\"url\":\"https://modelcontextprotocol.io/specification/2025-06-18/server/tools\"},{\"@type\":\"CreativeWork\",\"name\":\"GenAI attributes registry | OpenTelemetry\",\"url\":\"https://opentelemetry.io/docs/specs/semconv/registry/attributes/gen-ai/\"},{\"@type\":\"CreativeWork\",\"name\":\"Rate limits | OpenAI API\",\"url\":\"https://platform.openai.com/docs/guides/rate-limits\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry Protocol Exporter\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh/docs/searching\"},{\"@type\":\"CreativeWork\",\"name\":\"How to handle rate limits | OpenAI Cookbook\",\"url\":\"https://cookbook.openai.com/examples/how_to_handle_rate_limits\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"Alerting · mcpd\",\"url\":\"https://mcpd.sh/docs/alerting\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"Security · mcpd\",\"url\":\"https://mcpd.sh/docs/security\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory\",\"url\":\"https://mcpd.sh\"},{\"@type\":\"CreativeWork\",\"name\":\"Regression testing · mcpd\",\"url\":\"https://mcpd.sh/docs/testing\"}],\"dateModified\":\"2026-12-01\",\"datePublished\":\"2026-12-01\",\"description\":\"An agent can run identical code in production and still fail, through a tool loop, context growth or retrieval drift. How to find the bad run and read it.\",\"headline\":\"Why an agent works locally but fails in production\",\"image\":\"https://api.birchseek.com/m/g2KDSDjM_ONcYKN7KtIrJzKB6IXWINbQ.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/agent-works-locally-fails-production#webpage\"},\"keywords\":[\"agent works locally but fails in production\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/agent-works-locally-fails-production#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q165194\"},{\"@id\":\"https://www.wikidata.org/wiki/Q400857\"},{\"@id\":\"https://www.wikidata.org/wiki/Q44484\"},{\"@id\":\"https://www.wikidata.org/wiki/Q756100\"},{\"@id\":\"https://www.wikidata.org/wiki/Q189210\"},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":2015},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - ai agents
  - debugging
  - observability
  - opentelemetry
  - tool loops
  - production
title: "Why an agent works locally but fails in production"
---

An agent that works locally can run identical code and config in production and still fail, because the model answered differently or the agent hit a tool loop, context growth, retrieval drift or a rate limit. Rule out environment differences first. Then trace both environments the same way and read each step's prompt and answer in the failing run.

Your agent answered correctly on your laptop all week. In production it loops, times out, or gives a wrong answer for some users.

## Why does the same agent behave differently?

![Illustration for Why does an agent work locally but fail in production?](/blog/agent-works-locally-fails-production/image-1-200d65f831ef.webp)

A web app that fails after deploy has a deterministic cause. A [ONES article on local versus production failures](https://ones.com/blog/why-an-application-works-locally-but-fails-in-production/) notes that the two "often differ in environment variables, runtime versions, network rules, permissions, dependencies, and service behavior", and a diff of the two finds the fault.

An agent has all of those causes plus its own. The same prompt can yield a different tool call, retrieval query or stopping decision, and no environment diff will show that. You have to read the run: a tree of model calls, tool calls and retrievals, each recorded as a span ([concepts](https://mcpd.sh/docs/concepts)).

## Which environment differences break an agent after deployment?

From the quickest to rule out to the slowest:

1. A provider key is missing or scoped wrongly. Check that the deployed process sees the variable under the exact name your code reads, in the environment the deployment targets (production, not only preview). Fix it in the host's settings, then redeploy.
2. Localhost is hardcoded. Search the code and config for `localhost` and `127.0.0.1` in tool URLs, MCP servers and retrieval endpoints, and move each one into an environment variable.
3. The runtime or lockfile drifted. Compare the Node or Python version and the resolved package versions in the deployed build against your machine. Pin the runtime and install from the lockfile, so an SDK upgrade can't change a tool schema silently.
4. The host's timeout is shorter than a multi-step run. Time a full local run and compare it with the request limit. Raise the limit, or move the run to a background worker and let the client poll.
5. Storage is ephemeral. If the vector index or scratch files sit on the container's local disk, a restart can discard them. Move them to a volume or a managed store.

Changing a variable is often not enough on its own. [Vercel's documentation](https://vercel.com/docs/environment-variables) says changes apply to "new deployments", and [Render's dashboard](https://render.com/docs/configure-environment-variables) has a "Save only" option that stores a variable without triggering a deploy. Either way, the running service keeps the old value until the next deploy.

A missing key is worst when nothing checks it at start-up: the agent boots, reports healthy, then fails on the first user request after it has already spent tokens. This script checks the key, the model name and each tool endpoint, and exits non-zero before the process takes traffic. Its model check calls [OpenAI's "Retrieve model" endpoint](https://platform.openai.com/docs/api-reference/models/retrieve), `GET /v1/models/{model}`. For another provider, swap in its model-list call or send a one-token request.

```typescript
const key = process.env.OPENAI_API_KEY;
const model = process.env.MODEL_NAME;
const tools = (process.env.TOOL_HEALTH_URLS ?? "").split(",").filter(Boolean);
const errors: string[] = [];

async function check(label: string, url: string, headers: Record<string, string> = {}) {
  try {
    const res = await fetch(url, { headers, signal: AbortSignal.timeout(5000) });
    if (!res.ok) errors.push(`${label}: HTTP ${res.status}`);
  } catch (e) {
    errors.push(`${label}: ${(e as Error).message}`);
  }
}

if (!key) errors.push("OPENAI_API_KEY is not set");
if (!model) errors.push("MODEL_NAME is not set");
if (key && model) {
  await check("model", `https://api.openai.com/v1/models/${model}`, {
    Authorization: `Bearer ${key}`,
  });
}
for (const url of tools) await check(`tool ${url}`, url);

if (errors.length > 0) {
  console.error(errors.join("\n"));
  process.exit(1);
}
```

Run it as the first step of the start command, so the host marks a bad deploy as failed instead of routing users to it.

## Which failures are specific to agents?

Each of these leaves evidence in a single run, so open the failing run as [the runs guide](https://mcpd.sh/docs/runs) describes.

1. Tool-call loop. The run times out or the bill spikes, because the tool result never satisfies the model and it asks again. Look for identical tool arguments on consecutive steps. Return a result that states the outcome, and cap steps per run.

2. Context growth. Later steps get slower and costlier, then answers change, because each step appends to the history until truncation or a context limit alters behaviour. Chart `gen_ai.usage.input_tokens` and `gen_ai.usage.output_tokens` per step (both are in OpenTelemetry's [GenAI attributes registry](https://opentelemetry.io/docs/specs/semconv/registry/attributes/gen-ai/)). Trim or summarise tool output before it re-enters the history.

3. Retrieval drift. The same question gets a right answer locally and a wrong one in production, because the production index, embedding model or filters differ. Compare retrieved document ids between the good and bad run. Pin the embedding model, rebuild the index from the same corpus and record the filters.

4. Tool schema errors. The model retries a tool with the same malformed arguments. The [Model Context Protocol specification](https://modelcontextprotocol.io/specification/2025-06-18/server/tools) names two channels: protocol errors (JSON-RPC errors for issues like unknown tools or invalid arguments) and tool execution errors, which are reported in the tool result. Read the arguments and error text at the failing step, and note which channel carried it. Put the field name and expected type in the error text.

5. Provider limits. Bursts of failures appear under load and never locally, because production concurrency exceeds the provider's limits and naive retries multiply the calls. Back off between retries, set a client timeout and cap the retry count. [OpenAI's rate limits guide](https://platform.openai.com/docs/guides/rate-limits) has a section on retrying with exponential backoff.

## How do you get from a complaint to the cause?

1. Point the same instrumentation at one endpoint, on your laptop and in production:

   ```shell
   export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
   export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
   ```

 Supply your project key as the [OpenTelemetry page](https://mcpd.sh/docs/opentelemetry) describes, or use the address of a daemon you run yourself. If each environment has its own endpoint, the good run and the bad run end up in two places.

2. [Search](https://mcpd.sh/docs/searching) for what the model said. Paste a sentence from the complaint. A looping agent often returns a normal status code, so filtering by status or label misses it.

3. Open the run's waterfall and read the prompt and the answer of each step in order. Compare them with the same input run locally.

4. Look for the first step where the answer stops following from the prompt, then check the tool call just before it.

For example, a support agent kept replying "I'm still processing your refund". Searching that sentence returns one run. Its `gen_ai.usage.input_tokens` value rises at each `chat` span, because every round appends the tool result to the prompt. The last `execute_tool` span has `gen_ai.tool.name` set to the refund tool, and its result is an error the model never accepted. So you fix the tool's error format, and add a step limit.

mcpd reads both `gen_ai.*` and the OpenInference `llm.*` attributes, so existing instrumentation works unchanged.

## How do you compare a good run with a bad one?

Send both to one project, with a different environment name on each. Then open them in the same interface and read row by row.

| What to compare | Good local run | Bad production run | A mismatch usually means |
| --- | --- | --- | --- |
| Step sequence | Model, tool, model, answer | Repeated calls or an extra step | Tool loop, or the model chose a different tool |
| Prompt text and version | The version you edited | A different version | Production resolves another label |
| Tool arguments and results | Valid arguments, real result | Malformed arguments or an error result | Schema mismatch or unreachable endpoint |
| Retrieved documents | The expected passages | Other passages, or none | Index or data differs |
| Token counts per step | Modest growth | Input tokens climb every step | Context growth |
| Latency per step | Short and even | One step far longer | Timeout, rate limit or retry |
| Cost per step | Priced, small | Rising, or missing | Loop burning tokens, or a model with no price |
| Final answer | Correct | Wrong or empty | Read upstream rows first |

Start with the step sequence. The first step that diverges is where to look, since every later step is a consequence of it. If both runs call the same tool but one passes different arguments, the cause sits in the model's previous answer.

## How does a retry loop turn into a production bill?

Every step re-sends the conversation so far. Suppose the first call sends C tokens and each step adds d tokens of tool output. Step n sends C + n·d input tokens, so N steps send N·C + d·N(N+1)/2 in total, and the second term grows with the square of N.

Retries stack on top. The [OpenAI rate-limit cookbook](https://cookbook.openai.com/examples/how_to_handle_rate_limits) warns that "Unsuccessful requests contribute to your per-minute limit, so continuously resubmitting a request won't work." An SDK retry inside an agent retry inside a queue retry multiplies the attempts.

So cap the steps, cap the retries and back off between attempts, in your own loop:

```python
for step in range(MAX_STEPS):
    reply = call_model_with_backoff(messages, retries=MAX_RETRIES)
    if reply.done:
        break
else:
    raise RuntimeError("max steps reached")
```

[mcpd prices each step](https://mcpd.sh/docs/cost) once, at ingest, with separate rates for cached tokens, long-prompt tiers and service tiers. A model missing from the price book gets no cost, so it shows up as a gap and never reads as free. A [monitor](https://mcpd.sh/docs/alerting) on cost, evaluated every 60 seconds, catches the loop while it runs. It fires once, calls your webhook and resolves only on a real reading.

## What should you capture in production without leaking data?

1. Record the prompt, the completion, tool arguments, retrieved document ids, token counts and latency. Store ids for retrieval, and leave the document text out.
2. Pick a redaction mode per field. [mcpd has four](https://mcpd.sh/docs/privacy): drop removes the value, mask replaces it, partial keeps a few characters, and keyed hash still matches when the same value appears twice.
3. Redact before storage, on every signal. A secret deleted afterwards was still written down.
4. Set retention in days.
5. Test how you would delete one person's runs before the first request arrives.
6. Compare production and local runs on structure: step order, ids and hashed values. Two runs for the same user carry the same keyed hash, so you can confirm it's the same person without reading who.
7. Give the production agent an ingest key and give people a read key. The other scopes are write, execute, worker and admin ([security docs](https://mcpd.sh/docs/security)).

## Frequently asked questions

### Can I reproduce a production agent failure locally?

Sometimes, but rerunning the same input may not do it, because the model may answer differently. Turn the failed production run into a test case, then compare its step sequence against a good run. The [regression testing guide](https://mcpd.sh/docs/testing) shows how to compare agent versions.

### Does lowering the temperature make production runs deterministic?

Don't count on it. Temperature changes how the model samples, and two runs can still differ. Record each run's prompt and completion and compare what the model returned at each step.

### Do I need a gateway or proxy to trace production agents?

No. You point an OpenTelemetry exporter at an endpoint. Nothing travels through [mcpd](https://github.com/loruorg/mcpd) to reach a model, so tracing adds no new failure mode.

### Which frameworks and providers can send traces?

[Any framework that emits OpenTelemetry](https://mcpd.sh), including LangChain, LangGraph, LlamaIndex, CrewAI, Vercel AI SDK, OpenAI Agents SDK, Pydantic AI and your own loop. The model provider doesn't matter.

## Next step

Run the agent once locally and once in production with the same exporter settings, then open both runs side by side. The hosted version is at [mcpd.sh/app](https://mcpd.sh/app), and `curl -fsSL https://mcpd.sh/install.sh | sh` installs the binary if you'd rather run it yourself.

## Sources

[Why an Application Works Locally but Fails in Production](https://ones.com/blog/why-an-application-works-locally-but-fails-in-production/) · [Environment variables](https://vercel.com/docs/environment-variables) · [Environment Variables and Secrets](https://render.com/docs/configure-environment-variables) · [OpenTelemetry Protocol Exporter](https://mcpd.sh/docs/opentelemetry) · [mcpd · The unopinionated agent observatory](https://mcpd.sh/) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [Privacy · mcpd](https://mcpd.sh/docs/privacy) · [mcpd README](https://github.com/loruorg/mcpd).
