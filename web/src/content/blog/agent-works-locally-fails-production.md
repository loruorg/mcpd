---
description: Agent works locally but fails in production? Identical code can diverge through a tool loop, context growth or retrieval drift. Learn to find the bad run.
faq:
  - answer: Sometimes, but rerunning the same input may not reproduce it, because the model may answer differently. Turn the failed production run into a test case, then compare its step sequence against a good run to see where the two diverge. The regression testing guide shows how to compare agent versions.
    question: Can I reproduce a production agent failure locally?
  - answer: "Lowering the temperature does not make production runs reliably match. It changes how the model samples, but you should not count on two runs matching. Record each run's prompt and completion, then compare what the model returned at each step to see where they differ."
    question: Does lowering the temperature make production runs deterministic?
  - answer: "You don't need a gateway or proxy to trace production agents. Nothing travels through mcpd to reach a model, so your agent's model calls do not pass through it and tracing adds no new failure mode. You point an OpenTelemetry exporter at https://api.mcpd.sh instead."
    question: Do I need a gateway or proxy to trace production agents?
  - answer: "Any framework that emits OpenTelemetry can send traces to mcpd, including LangChain, LangGraph, LlamaIndex, CrewAI, Vercel AI SDK, OpenAI Agents SDK, Pydantic AI and your own loop. The model provider doesn't matter, so an agent can use any provider and still send traces."
    question: Which frameworks and providers can send traces?
image: /blog/agent-works-locally-fails-production/featured-d63c58dcb6a8.webp
image_alt: Illustration for Why an agent works locally but fails in production
publishDate: "2026-12-01"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/agent-works-locally-fails-production#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q3055454\",\"@type\":\"Thing\",\"description\":\"computer system in which a computer program or software component is deployed and executed\",\"name\":\"Deployment environment\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Deployment_environment\",\"https://www.wikidata.org/wiki/Q3055454\",\"https://www.google.com/search?kgmid=/g/1233fxx_\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q153799\",\"@type\":\"Thing\",\"description\":\"standard hostname for a networked device's loopback interface\",\"name\":\"Localhost\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Localhost\",\"https://www.wikidata.org/wiki/Q153799\",\"https://www.google.com/search?kgmid=/m/02r2db\"]}],\"datePublished\":\"2026-12-01\",\"description\":\"Agent works locally but fails in production? Identical code can diverge through a tool loop, context growth or retrieval drift. Learn to find the bad run.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Sometimes, but rerunning the same input may not reproduce it, because the model may answer differently. Turn the failed production run into a test case, then compare its step sequence against a good run to see where the two diverge. The regression testing guide shows how to compare agent versions.\"},\"name\":\"Can I reproduce a production agent failure locally?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Lowering the temperature does not make production runs reliably match. It changes how the model samples, but you should not count on two runs matching. Record each run's prompt and completion, then compare what the model returned at each step to see where they differ.\"},\"name\":\"Does lowering the temperature make production runs deterministic?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You don't need a gateway or proxy to trace production agents. Nothing travels through mcpd to reach a model, so your agent's model calls do not pass through it and tracing adds no new failure mode. You point an OpenTelemetry exporter at https://api.mcpd.sh instead.\"},\"name\":\"Do I need a gateway or proxy to trace production agents?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Any framework that emits OpenTelemetry can send traces to mcpd, including LangChain, LangGraph, LlamaIndex, CrewAI, Vercel AI SDK, OpenAI Agents SDK, Pydantic AI and your own loop. The model provider doesn't matter, so an agent can use any provider and still send traces.\"},\"name\":\"Which frameworks and providers can send traces?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q165194\",\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q400857\",\"@type\":\"Thing\",\"description\":\"dynamic value that affects the behavior of processes on a computer\",\"name\":\"Environment variable\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Environment_variable\",\"https://www.wikidata.org/wiki/Q400857\",\"https://www.google.com/search?kgmid=/m/01z2nq\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q44484\",\"@type\":\"Thing\",\"description\":\"HTTP over Transport Layer Security (TLS)\",\"name\":\"HTTPS\",\"sameAs\":[\"https://en.wikipedia.org/wiki/HTTPS\",\"https://www.wikidata.org/wiki/Q44484\",\"https://www.google.com/search?kgmid=/m/03jkw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q756100\",\"@type\":\"Thing\",\"description\":\"JavaScript runtime environment\",\"name\":\"Node.js\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Node.js\",\"https://www.wikidata.org/wiki/Q756100\",\"https://www.google.com/search?kgmid=/m/0bbxf89\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q189210\",\"@type\":\"Thing\",\"description\":\"application that uses a web browser as a client\",\"name\":\"Web application\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Web_application\",\"https://www.wikidata.org/wiki/Q189210\",\"https://www.google.com/search?kgmid=/m/01qb67\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\",\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]}],\"name\":\"Why an agent works locally but fails in production\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/g2KDSDjM_ONcYKN7KtIrJzKB6IXWINbQ.webp\"},\"url\":\"https://mcpd.sh/blog/agent-works-locally-fails-production\"},{\"@id\":\"https://mcpd.sh/blog/agent-works-locally-fails-production#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q3055454\"},{\"@id\":\"https://www.wikidata.org/wiki/Q153799\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory\",\"url\":\"https://mcpd.sh/\"},{\"@type\":\"CreativeWork\",\"name\":\"Why an Application Works Locally but Fails in Production\",\"url\":\"https://ones.com/blog/why-an-application-works-locally-but-fails-in-production/\"},{\"@type\":\"CreativeWork\",\"name\":\"Environment variables\",\"url\":\"https://vercel.com/docs/environment-variables\"},{\"@type\":\"CreativeWork\",\"name\":\"Environment Variables and Secrets\",\"url\":\"https://render.com/docs/configure-environment-variables\"},{\"@type\":\"CreativeWork\",\"name\":\"Retrieve model\",\"url\":\"https://platform.openai.com/docs/api-reference/models/retrieve\"},{\"@type\":\"CreativeWork\",\"name\":\"Tools - Model Context Protocol\",\"url\":\"https://modelcontextprotocol.io/specification/2025-06-18/server/tools\"},{\"@type\":\"CreativeWork\",\"name\":\"GenAI attributes registry | OpenTelemetry\",\"url\":\"https://opentelemetry.io/docs/specs/semconv/registry/attributes/gen-ai/\"},{\"@type\":\"CreativeWork\",\"name\":\"Rate limits | OpenAI API\",\"url\":\"https://platform.openai.com/docs/guides/rate-limits\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenTelemetry Protocol Exporter\",\"url\":\"https://mcpd.sh/docs/opentelemetry\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh/docs/searching\"},{\"@type\":\"CreativeWork\",\"name\":\"How to handle rate limits | OpenAI Cookbook\",\"url\":\"https://cookbook.openai.com/examples/how_to_handle_rate_limits\"},{\"@type\":\"CreativeWork\",\"name\":\"Cost · mcpd\",\"url\":\"https://mcpd.sh/docs/cost\"},{\"@type\":\"CreativeWork\",\"name\":\"Alerting · mcpd\",\"url\":\"https://mcpd.sh/docs/alerting\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"Security · mcpd\",\"url\":\"https://mcpd.sh/docs/security\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory\",\"url\":\"https://mcpd.sh\"},{\"@type\":\"CreativeWork\",\"name\":\"Regression testing · mcpd\",\"url\":\"https://mcpd.sh/docs/testing\"}],\"dateModified\":\"2026-12-01\",\"datePublished\":\"2026-12-01\",\"description\":\"Agent works locally but fails in production? Identical code can diverge through a tool loop, context growth or retrieval drift. Learn to find the bad run.\",\"headline\":\"Why an agent works locally but fails in production\",\"image\":\"https://api.birchseek.com/m/g2KDSDjM_ONcYKN7KtIrJzKB6IXWINbQ.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/agent-works-locally-fails-production#webpage\"},\"keywords\":[\"agent works locally but fails in production\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/agent-works-locally-fails-production#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q165194\"},{\"@id\":\"https://www.wikidata.org/wiki/Q400857\"},{\"@id\":\"https://www.wikidata.org/wiki/Q44484\"},{\"@id\":\"https://www.wikidata.org/wiki/Q756100\"},{\"@id\":\"https://www.wikidata.org/wiki/Q189210\"},{\"@id\":\"https://www.wikidata.org/wiki/Q28865\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":2954},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - ai agents
  - debugging
  - observability
  - opentelemetry
  - tool loops
  - production
title: Why an agent works locally but fails in production
---

**An agent that works locally but fails in production can run identical code and config and still diverge: the model answered differently, or the agent hit a tool loop, context growth, retrieval drift or a rate limit. Rule out environment differences first, then trace both environments the same way and read each step's prompt and answer in the failing run.**

Your agent answered correctly on your laptop all week. Then the agent works locally but fails in production: it loops, times out, or gives a wrong answer for some users.

You'll be able to sort a failure into an environment cause or an agent behaviour cause, find the single bad run, compare it with a good one, and stop a retry loop costing money.

> **Key Takeaways**
> - An environment diff catches missing keys and runtime drift, but never a tool loop, context growth or retrieval drift.
> - Send both environments to one endpoint and one project, so any difference between two traces comes from the run.
> - The first step where two runs diverge is the cause; every later step is a consequence.
> - Cap steps and retries in your own loop, because each looped step re-sends the growing conversation.

## Why does an agent work locally but fail in production?

An agent works locally but fails in production because the run differs as well as the code: a missing provider key, another runtime, a different retrieval result or a model that answered differently can each change the step sequence. Identical code and config can still diverge, because model output is not deterministic.

![Illustration for Why does an agent work locally but fail in production?](/blog/agent-works-locally-fails-production/image-1-200d65f831ef.webp)

A web app that fails after deploy has a deterministic cause. A [ONES article on local versus production failures](https://ones.com/blog/why-an-application-works-locally-but-fails-in-production/) notes that the two "often differ in environment variables, runtime versions, network rules, permissions, dependencies, and service behavior", and a diff of the two finds the fault. For an agent, that diff is necessary but not sufficient.

Environment causes are shared with any deployed app: a missing model provider key, hardcoded localhost, runtime or lockfile drift, timeouts and ephemeral storage.

Agent behaviour adds tool-call loops, context growth, retrieval returning different documents, tool schema errors, and provider rate limits or timeouts. The same prompt can yield a different tool call, retrieval query or stopping decision.

The unit of investigation is the run, a tree of model calls, tool calls and retrievals. Each call is a span, the spans form a trace, and each step is one move in the sequence, as mcpd's [concepts page](https://mcpd.sh/docs/concepts) defines them.

A diff of the two environments rules out environment causes; behaviour causes show only in the steps of one run.

## Which environment differences break an agent after deployment?

When an agent works locally but fails in production and the code hasn't changed, one of five environment differences is the usual cause. Work through them from the quickest to rule out to the slowest, running the check and applying the fix for each.

1. Provider key missing or scoped wrongly. Check that the deployed process sees the variable under the exact name your code reads, in the environment the deployment targets (production, not only preview). Fix it in the host's settings, then redeploy, because hosts apply variable changes at deploy time.
2. Hardcoded localhost. Search the code and config for `localhost` and `127.0.0.1` in tool URLs, MCP servers and retrieval endpoints. Move each one into an environment variable that points at a reachable service.
3. Runtime and lockfile drift. Compare the Node or Python version and the resolved package versions in the deployed build against your machine. Pin the runtime version and install from the lockfile, so an SDK upgrade can't change a tool schema silently.
4. Timeouts shorter than a multi-step run. Time a full local run, with every model call and tool call, and compare it with the host's request limit. Raise the limit, or move the run to a background worker and let the client poll.
5. Ephemeral storage. Check where the vector index and scratch files are written. If it's the container's local disk, a restart or redeploy can discard them, so move them to a volume or a managed store.

[Vercel's environment variable documentation](https://vercel.com/docs/environment-variables) says changes apply to "new deployments", so a provider key you set after the last build does nothing until you deploy again.

[Render's environment variable docs](https://render.com/docs/configure-environment-variables) describe how Render's dashboard offers a "Save only" option that stores a variable without triggering a deploy. If you rotate a key that way, the running service keeps the old value until the next deploy.

If the agent works locally but fails in production after all five fixes, the cause is agent behaviour, which no environment diff shows. Those need the run itself.

Without a startup check, an agent works locally but fails in production in the worst way. It boots and reports healthy. It then fails on the first user request, in the middle of a run, after it has already spent tokens.

A startup script can check the key, the model name and each tool endpoint, and exit non-zero before the process takes traffic. Its model check calls [OpenAI's documented "Retrieve model" endpoint](https://platform.openai.com/docs/api-reference/models/retrieve), `GET /v1/models/{model}`. For another provider, swap in its model-retrieval or model-list call, or send a one-token request.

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

## Which agent-specific failures never appear in a web app?

Five failures exist only in agents: tool-call loops, context growth, retrieval drift, tool schema errors and provider limits. Each leaves evidence in a single run, so open the failing run as [the runs guide](https://mcpd.sh/docs/runs) describes and read its steps in order.

1. Tool-call loop. Symptom: the run times out or the bill spikes. Mechanism: the model repeats a call because the tool result never satisfies it. Confirm: look for identical tool arguments on consecutive steps. Fix: return a result that states the outcome and cap steps per run.

2. Context growth. Symptom: later steps get slower and costlier, then answers change. Mechanism: each step appends to the history until truncation or a context limit alters behaviour. Confirm: chart `gen_ai.usage.input_tokens` and `gen_ai.usage.output_tokens` per step, both defined in OpenTelemetry's [GenAI attributes registry](https://opentelemetry.io/docs/specs/semconv/registry/attributes/gen-ai/). Fix: trim or summarise tool output before it re-enters the history.

3. Retrieval returning different documents. Symptom: the same question gets a right answer locally and a wrong one in production. Mechanism: the production index, embedding model or filters differ. Confirm: compare retrieved document ids between the good and bad run. Fix: pin the embedding model, rebuild the index from the same corpus and record the filters.

4. Tool schema errors. Symptom: the model retries a tool with the same malformed arguments. Mechanism: the [Model Context Protocol specification](https://modelcontextprotocol.io/specification/2025-06-18/server/tools) names two channels: protocol errors (JSON-RPC errors for issues like unknown tools or invalid arguments) and tool execution errors, which are reported in the tool result. Confirm: read the arguments and error text at the failing step, and note which channel carried it. Fix: put the field name and expected type in the error text.

5. Provider rate limits and timeouts. Symptom: bursts of failures under load that never happen locally. Mechanism: production concurrency exceeds the provider's limits, and naive retries multiply the calls. Confirm: read the error text and latency per step. Fix: back off between retries, set a client timeout and cap the retry count.

[OpenAI's rate limits guide](https://platform.openai.com/docs/guides/rate-limits) defines rate limits as "restrictions that our API imposes on the number of times a user or client can access our services within a specified period of time", and it includes a section on retrying with exponential backoff.

## How do you debug an agent that works locally but fails in production?

To debug an agent that works locally but fails in production, start from the user's complaint, narrow it to one run, and read what the model received and returned at each step.

1. Point the same instrumentation at one endpoint in both places. Set these two variables on your laptop and in production:

   ```shell
   export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
   export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
   ```

 The [OpenTelemetry exporter specification](https://mcpd.sh/docs/opentelemetry) accepts three protocol values: `grpc`, `http/protobuf` and `http/json`. Supply your project key as that page describes, or build a daemon from github.com/loruorg/mcpd and use its address instead. No package is needed. Don't give each environment its own endpoint, or the good run and the bad run end up in two places.

2. Search for what the model said. Paste a sentence from the complaint into [search](https://mcpd.sh/docs/searching). Full-text search over the payload finds one run among thousands. A looping agent often returns a normal status code, so filtering by status or label misses it.

3. Open the run's waterfall. Read the prompt and the answer of each step in order, and compare them with the same input run locally.

4. Find the tool call that went wrong. Look for the first step where the answer stops following from the prompt, then check the tool call just before it.

### One failure, from complaint to cause

Take the complaint that a support agent kept replying "I'm still processing your refund". Searching that sentence returns one run.

The `gen_ai.usage.input_tokens` value rises at each `chat` span, because every round appends the tool result to the prompt.

The last `execute_tool` span has `gen_ai.tool.name` set to the refund tool, and its result payload is an error the model never accepted. The cause is that payload, so you fix the tool's error format or add a step limit.

mcpd reads both `gen_ai.*` and the OpenInference `llm.*` attributes, so existing instrumentation works unchanged.

To try this on your own agent, [start free on the hosted version](https://mcpd.sh/app) and send one run from each environment.

## How do you compare a good run with a bad one side by side?

You compare a good run with a bad one by opening both as traces in one interface and reading them row by row, starting at the first step where they differ.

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

When an agent works locally but fails in production, read the step sequence first. The first step that diverges is where to start, because every step after it is a consequence.

If both runs call the same tool but one passes different arguments, the cause sits in the model's previous answer, not in the tool.

A prompt change is easy to miss in a diff of two log files.

Send both runs to one project and give each a different environment name. The instrumentation is identical, so a difference between the traces comes from the run, not from how it was recorded.

## How does a retry loop turn into a production bill?

A retry loop becomes a production bill because every step re-sends the conversation so far, so a loop of N steps costs far more than N times the first step.

Suppose the first call sends C tokens and each step adds d tokens of tool output. Step n sends C + n·d input tokens, so N steps send N·C + d·N(N+1)/2 in total. The second term grows with the square of N.

Retries stack on top. The [OpenAI rate-limit cookbook](https://cookbook.openai.com/examples/how_to_handle_rate_limits) warns that "Unsuccessful requests contribute to your per-minute limit, so continuously resubmitting a request won't work." An SDK retry inside an agent retry inside a queue retry multiplies the attempts, and none of them waits.

[mcpd prices each step](https://mcpd.sh/docs/cost) once, at ingest, from a price book of per-million-token rates. Cached tokens, long-prompt tiers and service tiers carry their own rates, and you can supply your own book.

A model missing from the book gets no cost rather than a cost of zero, so an unpriced call shows up as a gap and never reads as free.

[Monitors](https://mcpd.sh/docs/alerting) catch the loop while it runs. mcpd evaluates them every 60 seconds, on cost or step-count divergence among other signals.

A monitor latches: it fires once, resolves only on a real reading, and calls your webhook. An alert that pages every minute teaches you to mute it.

The first line of defence sits in your own loop: cap the steps, cap the retries and back off between attempts.

```python
for step in range(MAX_STEPS):
    reply = call_model_with_backoff(messages, retries=MAX_RETRIES)
    if reply.done:
        break
else:
    raise RuntimeError("max steps reached")
```

## What should you capture in production without leaking data?

Capturing a production agent run safely means recording the prompt, the completion and the tool payloads as evidence while redacting personal data and keys before anything is written. Both the prompt and the completion contain them.

1. Capture the shape of each step. Record the prompt, the completion, tool arguments, retrieved document ids, token counts and latency. Store ids for retrieval rather than document text. Sampling is the related control that decides how many runs you keep.
2. Pick a redaction mode per field. [mcpd's privacy docs](https://mcpd.sh/docs/privacy) list four: drop removes the value, mask replaces it, partial keeps a few characters, and keyed hash replaces it with a hash that still matches when the same value appears twice.
3. Redact before storage. mcpd's docs state it plainly: "Redaction runs before the write, because a secret deleted afterwards was still written down." The rule applies to every signal, not only spans.
4. Set retention in days. A payload that expires after a fixed number of days can't leak in year two.
5. Plan for erasure about a person. When someone asks you to delete their data, you need a way to remove the runs that mention them, so test that path before the first request arrives.
6. Compare production and local runs on structure. Check step order, ids and hashed values. Two runs for the same user carry the same keyed hash, so you can confirm it's the same input without reading it. Share the redacted payload, never the raw one.
7. Scope who can read. API keys carry one of six scopes: ingest, read, write, execute, worker and admin. Give the production agent an ingest key and give people a read key, as the [security docs on API key scopes](https://mcpd.sh/docs/security) describe.

## Frequently asked questions

### Can I reproduce a production agent failure locally?

Sometimes, but not by rerunning the same input, because the model may answer differently. Turn the failed production run into a test case, then compare its step sequence against a good run to see where the two diverge. The [regression testing guide](https://mcpd.sh/docs/testing) shows how to compare agent versions.

### Does lowering the temperature make production runs deterministic?

Lowering the temperature changes how the model samples, but don't count on it to make two runs match. Record each run's prompt and completion, then compare what the model returned at each step.

### Do I need a gateway or proxy to trace production agents?

You don't need a gateway or proxy. As the [mcpd README](https://github.com/loruorg/mcpd) puts it, nothing travels through mcpd to reach a model, so tracing adds no new failure mode. You point an OpenTelemetry exporter at `https://api.mcpd.sh` instead.

### Which frameworks and providers can send traces?

[Any framework that emits OpenTelemetry](https://mcpd.sh) can, including LangChain, LangGraph, LlamaIndex, CrewAI, Vercel AI SDK, OpenAI Agents SDK, Pydantic AI and your own loop. The model provider doesn't matter.

## Send runs from an agent that works locally but fails in production to one place

Set `OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh` in your local shell and in the production environment, along with the project key your exporter needs. Run the agent once in each, then open both runs and read them from the first step where they differ.

Next, add one monitor on cost or step count, so a runaway loop alerts you once instead of appearing on an invoice.

Two start routes work today: the hosted version at [mcpd.sh/app](https://mcpd.sh/app), or a build from source at [github.com/loruorg/mcpd](https://github.com/loruorg/mcpd). When a production run fails, keep it as a regression case with the [regression testing docs](https://mcpd.sh/docs/testing).

[Start free](https://mcpd.sh/app) and send your first two runs.

## Sources

[Why an Application Works Locally but Fails in Production](https://ones.com/blog/why-an-application-works-locally-but-fails-in-production/) · [Environment variables](https://vercel.com/docs/environment-variables) · [Environment Variables and Secrets](https://render.com/docs/configure-environment-variables) · [OpenTelemetry Protocol Exporter](https://mcpd.sh/docs/opentelemetry) · [mcpd · The unopinionated agent observatory](https://mcpd.sh/) · [Cost · mcpd](https://mcpd.sh/docs/cost) · [Privacy · mcpd](https://mcpd.sh/docs/privacy) · [mcpd README](https://github.com/loruorg/mcpd). Every other source is linked where the article cites it.
