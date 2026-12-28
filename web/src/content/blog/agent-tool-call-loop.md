---
description: "Agent stuck in a tool call loop? Three guards fix it: tool results that say whether retrying helps, a repeat check on name plus arguments, and a step cap."
faq:
  - answer: "A final answer that states what it did and what is still missing. A bare error discards finished work. List the completed steps, the unfinished ones and the last tool result, so a person or a retry can continue."
    question: "What should an agent return when it hits the step cap?"
  - answer: "No. A pass over a list of items makes many calls with different arguments. A loop repeats the same call and gets the same result. If the arguments change but the results don't, treat it as a loop too, because the model is rewording the same request."
    question: "Is a high step count always a loop?"
  - answer: "Yes, through its OpenTelemetry gen_ai.* spans, whatever the framework or language. mcpd records those runs and can't stop one, so the guard stays in your agent code."
    question: "Can I watch for loops if I didn't write the agent's framework?"
publishDate: "2026-12-23"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/agent-tool-call-loop#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q179550\",\"@type\":\"Thing\",\"description\":\"error, flaw, failure or fault in a computer program/system that produces an incorrect or unexpected result or causes it to behave in unintended ways\",\"name\":\"Software bug\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_bug\",\"https://www.wikidata.org/wiki/Q179550\",\"https://www.google.com/search?kgmid=/m/0274l59\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2063\",\"@type\":\"Thing\",\"description\":\"text-based open standard designed for human-readable data interchange\",\"name\":\"JSON\",\"sameAs\":[\"https://en.wikipedia.org/wiki/JSON\",\"https://www.wikidata.org/wiki/Q2063\",\"https://www.google.com/search?kgmid=/m/05cntt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q862372\",\"@type\":\"Thing\",\"description\":\"programming idiom\",\"name\":\"Infinite loop\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Infinite_loop\",\"https://www.wikidata.org/wiki/Q862372\",\"https://www.google.com/search?kgmid=/m/0c9qt\"]}],\"datePublished\":\"2026-12-23\",\"description\":\"Agent stuck in a tool call loop? Three guards fix it: tool results that say whether retrying helps, a repeat check on name plus arguments, and a step cap.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"A final answer that states what it did and what is still missing. A bare error discards finished work. List the completed steps, the unfinished ones and the last tool result, so a person or a retry can continue.\"},\"name\":\"What should an agent return when it hits the step cap?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. A pass over a list of items makes many calls with different arguments. A loop repeats the same call and gets the same result. If the arguments change but the results don't, treat it as a loop too, because the model is rewording the same request.\"},\"name\":\"Is a high step count always a loop?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes, through its OpenTelemetry gen_ai.* spans, whatever the framework or language. mcpd records those runs and can't stop one, so the guard stays in your agent code.\"},\"name\":\"Can I watch for loops if I didn't write the agent's framework?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q131577453\",\"@type\":\"Organization\",\"description\":\"Chinese artificial intelligence company\",\"name\":\"DeepSeek\",\"sameAs\":[\"https://en.wikipedia.org/wiki/DeepSeek\",\"https://www.wikidata.org/wiki/Q131577453\",\"https://www.google.com/search?kgmid=/g/11wvrb0s91\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2143407\",\"@type\":\"Thing\",\"description\":\"in lexical analysis, atomic string with an assigned and thus identified meaning; can be either word, bi-gram or sentence\",\"name\":\"Lexical token\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Lexical_token\",\"https://www.wikidata.org/wiki/Q2143407\",\"https://www.google.com/search?kgmid=/g/12353dkw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q140795851\",\"@type\":\"Organization\",\"description\":\"artificial intelligence model routing platform\",\"name\":\"OpenRouter\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenRouter\",\"https://www.wikidata.org/wiki/Q140795851\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q978185\",\"@type\":\"Thing\",\"description\":\"programming language, superset of JavaScript that compiles to JavaScript\",\"name\":\"TypeScript\",\"sameAs\":[\"https://en.wikipedia.org/wiki/TypeScript\",\"https://www.wikidata.org/wiki/Q978185\",\"https://www.google.com/search?kgmid=/m/0n50hxv\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\",\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]}],\"name\":\"How to fix an agent stuck in a tool call loop\",\"url\":\"https://mcpd.sh/blog/agent-tool-call-loop\"},{\"@id\":\"https://mcpd.sh/blog/agent-tool-call-loop#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q179550\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2063\"},{\"@id\":\"https://www.wikidata.org/wiki/Q862372\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"AI Agent Stuck in a Loop? The 2 Checks That Stop It (Code)\",\"url\":\"https://www.steerplane.com/guides/stop-ai-agent-infinite-loop\"},{\"@type\":\"CreativeWork\",\"name\":\"Stuck in an AI Agent Loop? How to Break Repeated Tool Calls\",\"url\":\"https://www.abhishekpatoliya.com/blog/ai-agent-tool-call-loop\"},{\"@type\":\"CreativeWork\",\"name\":\"Agent gets stuck in a tool-call loop, repeating the same action and wasting tokens · Issue #43800\",\"url\":\"https://github.com/anomalyco/opencode/issues/43800\"},{\"@type\":\"CreativeWork\",\"name\":\"How to Stop an AI Agent Stuck in an Infinite Loop\",\"url\":\"https://openrouter.ai/blog/tutorials/ai-agent-infinite-loop/\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh/blog/find-one-bad-agent-run\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: cost\",\"url\":\"https://mcpd.sh/docs/cost\"}],\"dateModified\":\"2026-12-23\",\"datePublished\":\"2026-12-23\",\"description\":\"Agent stuck in a tool call loop? Three guards fix it: tool results that say whether retrying helps, a repeat check on name plus arguments, and a step cap.\",\"headline\":\"How to fix an agent stuck in a tool call loop\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/agent-tool-call-loop#webpage\"},\"keywords\":[\"agent stuck in tool call loop\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/agent-tool-call-loop#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q364\"},{\"@id\":\"https://www.wikidata.org/wiki/Q131577453\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2143407\"},{\"@id\":\"https://www.wikidata.org/wiki/Q140795851\"},{\"@id\":\"https://www.wikidata.org/wiki/Q978185\"},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1387},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"large language model company\",\"name\":\"LlamaIndex\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LlamaIndex\",\"https://www.wikidata.org/wiki/Q125446413\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - ai agents
  - tool calls
  - infinite loop
  - opentelemetry
  - agent observability
  - step limit
title: "How to fix an agent stuck in a tool call loop"
---

An agent stuck in a tool call loop has nothing telling it to stop. Fix it in three layers: tool results that say whether retrying helps, a repeat check on tool name plus arguments, and a hard step cap with a graceful final answer. In a trace, the loop shows up as repeated tool spans.

These loops tend to pass testing. In production the agent keeps calling the same tool, the token bill climbs with every call, and no answer arrives. The guards go in your agent code. The trace, which you can get from any framework's OpenTelemetry `gen_ai.*` spans, tells you which kind of loop you have and what it cost.

## What does the loop look like?

There are four shapes. [GitHub issue #43800 in opencode](https://github.com/anomalyco/opencode/issues/43800) documents the first: with the model `deepseek-v4-flash`, the agent "re-emits the same tool call over and over instead of completing it once and moving on", and the reporter had to interrupt it manually each time.

1. Identical calls. Consecutive tool spans carry the same tool name and the same arguments. Group the run's tool spans by both and count them. Keep the arguments in the key, or a pass over a list looks like a loop.
2. Ping-pong between two tools. The tool names alternate A, B, A, B, and each call undoes or re-requests the other. Look for a period-two pattern that repeats three or more times.
3. Empty or ambiguous results. The tool returns nothing, or just `ok`, so the model asks again. Compare the outputs of the repeated spans.
4. Drifting arguments. The arguments differ by a word each turn, so an identical-input detector never fires. Put them side by side and see whether the meaning changed.

A test case whose first tool result answers the question never meets the empty result that starts shapes 3 and 4, which is one reason [an agent works locally but fails in production](https://mcpd.sh/blog/agent-works-locally-fails-production).

## How do you break it?

All three layers run in the agent process that makes the calls.

1. Return results that say whether to retry. A model reads an empty list as "try again", so send a status, a `retryable` flag and a message.

   ```json
   {"status": "failure", "retryable": false, "message": "No invoice for order 4471. Ask the user to check the number."}
   ```

 The model should stop after the first `retryable: false` and either change approach or answer.

2. Fingerprint each call and count repeats. Hash the tool name, the normalised arguments and the result, and count a repeat only when the result is unchanged too. [SteerPlane's loop guide](https://www.steerplane.com/guides/stop-ai-agent-infinite-loop) also advises matching on name plus arguments: a name-only check would stop a legitimate loop that calls `get_invoice` once per order in a list of 30.

   ```typescript
   function norm(v: unknown): unknown {
     if (typeof v === "string") return v.trim().toLowerCase();
     if (Array.isArray(v)) return v.map(norm);
     if (v && typeof v === "object")
       return Object.fromEntries(Object.entries(v).sort().map(([k, x]) => [k, norm(x)]));
     return v;
   }

   const seen = new Map<string, number>();

   function isRepeat(name: string, args: object, result: string): boolean {
     const key = JSON.stringify([name, norm(args), result]);
     const n = (seen.get(key) ?? 0) + 1;
     seen.set(key, n);
     return n >= 3;
   }
   ```

 On the third identical call with an identical result, return a stop message to the model instead of running the tool.

3. Cap the steps and finish gracefully. Loop `for (let step = 0; step < MAX_STEPS; step++)`. When the cap hits, make one last model call with tools disabled, asking for what was done and what is missing.

The fingerprint misses near-identical calls. [Abhishek Patoliya describes an agent](https://www.abhishekpatoliya.com/blog/ai-agent-tool-call-loop) that "calls search_invoices again with almost the same query, then again, then again". Each reworded query produces a new hash. In the trace you see the same tool span repeating with drifting inputs and an output that never changes. The [guide to infinite loop detection](https://mcpd.sh/blog/ai-agent-infinite-loop-detection) goes further into fingerprinting.

## What do agent runtimes already stop?

Some ship guards. [OpenRouter's tutorial on its Agent SDK](https://openrouter.ai/blog/tutorials/ai-agent-infinite-loop/) describes "doom-loop detection, a rule for which calls count as repeats, and caps on steps and cost". SteerPlane's guide recommends "a step limit for the whole run, and a repeat check that stops the run when the same tool is called with the same arguments more than about 3 times".

These end the run in the process that hit them. They don't leave a record of which tool repeated and with what results, they don't say what the loop spent before the cap fired, and they don't tell anyone. A trace supplies the first two, and a [cost monitor](https://mcpd.sh/blog/ai-agent-cost-budget-alert) the third.

## How do you find the looping run?

1. Send the agent's spans to mcpd. Create a project at [mcpd.sh/app](https://mcpd.sh/app), copy its key and set two variables. The [OpenTelemetry docs](https://mcpd.sh/docs/opentelemetry) show where the key goes. To self-host, run `ghcr.io/loruorg/mcpd` and use its address.

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

2. Search for the phrase the model repeated. Search matches the payload, so you don't need a trace id. See [finding one bad run without a trace id](https://mcpd.sh/blog/find-one-bad-agent-run) for the filters on errors, cost and step count.
3. Open the run in the waterfall and read the arguments down the repeated spans. Look for small rewordings of the same query. Then compare the results: if they never change, retrying was never going to help.
4. Read the cost of each step. A model missing from the [price book](https://mcpd.sh/docs/cost) shows no cost, so a blank cell means unpriced.

For example, a support agent has a `lookup_refund` tool. A search for "I still can't find that refund" opens the run, and the waterfall shows `lookup_refund` 14 times under one agent span. The arguments read `order 4471`, then `order #4471`, then `refund for order 4471`. Every result is `no match`. Cost grows with each turn because each call resends the longer conversation. The tool result never said that retrying was pointless.

## How do you catch the next one and test the fix?

1. Score runs with `no_tool_loop` and `tool_efficiency` ([evaluation docs](https://mcpd.sh/docs/evaluation)). A loop is a pattern in the tool spans, so a rule finds it without a judge model, and you can filter on the failing score.

2. Add monitors on cost and on the `score_mean` of `no_tool_loop`, plus `error_rate` if the loop retries a failing tool. They go in the [config file of a daemon you run](https://mcpd.sh/docs/alerting), with a webhook. If your workflow runs as an mcpd durable run, `run_repetition` counts how often it goes round the same step.

3. Don't close the incident because it went quiet. A monitor with no data hasn't confirmed anything, so mcpd's stay open until a real reading comes in.

4. Add the looping run to a dataset. It keeps the exact input that sent the agent round in circles.

5. Run that dataset against the agent before and after the fix, and score both with `no_tool_loop` and `tool_efficiency`. The old version should fail the loop score and the new one pass it, with fewer steps. Run it again before each release, because a prompt change, a new tool or a model upgrade can bring the loop back.

## Frequently asked questions

### What should an agent return when it hits the step cap?

A final answer that states what it did and what is still missing. A bare error discards finished work. List the completed steps, the unfinished ones and the last tool result, so a person or a retry can continue.

### Is a high step count always a loop?

No. A pass over a list of items makes many calls with different arguments. A loop repeats the same call and gets the same result. If the arguments change but the results don't, treat it as a loop too, because the model is rewording the same request.

### Can I watch for loops if I didn't write the agent's framework?

Yes, through its OpenTelemetry `gen_ai.*` spans, whatever the framework or language. mcpd records those runs and can't stop one, so the guard stays in your agent code.

## Sources

[AI Agent Stuck in a Loop? The 2 Checks That Stop It (Code)](https://www.steerplane.com/guides/stop-ai-agent-infinite-loop) · [Stuck in an AI Agent Loop? How to Break Repeated Tool Calls](https://www.abhishekpatoliya.com/blog/ai-agent-tool-call-loop) · [Agent gets stuck in a tool-call loop, repeating the same…](https://github.com/anomalyco/opencode/issues/43800) · [How to Stop an AI Agent Stuck in an Infinite Loop](https://openrouter.ai/blog/tutorials/ai-agent-infinite-loop/) · [mcpd README](https://github.com/loruorg/mcpd) · [mcpd · The unopinionated agent observatory.](https://mcpd.sh/blog/find-one-bad-agent-run) · [mcpd docs: cost](https://mcpd.sh/docs/cost)

Facts checked on 20 December 2026 against 7 sources.
