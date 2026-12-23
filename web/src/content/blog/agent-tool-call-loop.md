---
description: "Agent stuck in a tool call loop? Add 3 guards: tool results that say whether retrying helps, a repeat check on name plus arguments, and a step cap. Learn how."
faq:
  - answer: It should return a graceful final answer that states what it did and what is still missing. A bare error discards finished work. List the completed steps, the unfinished ones and the last tool result, so a person or a retry can continue.
    question: What should an agent return when it hits the step cap?
  - answer: "A high count alone doesn't prove a loop, because a legitimate pass over a list of items makes many calls with different arguments. Check the arguments and results of each call. A loop repeats the same call and gets the same result."
    question: Is a high step count always a loop?
  - answer: "You can watch for loops in any agent through its OpenTelemetry gen_ai.* spans, whatever the framework or language it was built with. mcpd records those runs but can't stop one, so the guard that ends a looping run stays in your agent code."
    question: "Can I watch for loops if I didn't write the agent's framework?"
publishDate: "2026-12-23"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/agent-tool-call-loop#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q179550\",\"@type\":\"Thing\",\"description\":\"error, flaw, failure or fault in a computer program/system that produces an incorrect or unexpected result or causes it to behave in unintended ways\",\"name\":\"Software bug\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_bug\",\"https://www.wikidata.org/wiki/Q179550\",\"https://www.google.com/search?kgmid=/m/0274l59\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2063\",\"@type\":\"Thing\",\"description\":\"text-based open standard designed for human-readable data interchange\",\"name\":\"JSON\",\"sameAs\":[\"https://en.wikipedia.org/wiki/JSON\",\"https://www.wikidata.org/wiki/Q2063\",\"https://www.google.com/search?kgmid=/m/05cntt\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q862372\",\"@type\":\"Thing\",\"description\":\"programming idiom\",\"name\":\"Infinite loop\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Infinite_loop\",\"https://www.wikidata.org/wiki/Q862372\",\"https://www.google.com/search?kgmid=/m/0c9qt\"]}],\"datePublished\":\"2026-12-23\",\"description\":\"Agent stuck in a tool call loop? Add 3 guards: tool results that say whether retrying helps, a repeat check on name plus arguments, and a step cap. Learn how.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"It should return a graceful final answer that states what it did and what is still missing. A bare error discards finished work. List the completed steps, the unfinished ones and the last tool result, so a person or a retry can continue.\"},\"name\":\"What should an agent return when it hits the step cap?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"A high count alone doesn't prove a loop, because a legitimate pass over a list of items makes many calls with different arguments. Check the arguments and results of each call. A loop repeats the same call and gets the same result.\"},\"name\":\"Is a high step count always a loop?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"You can watch for loops in any agent through its OpenTelemetry gen_ai.* spans, whatever the framework or language it was built with. mcpd records those runs but can't stop one, so the guard that ends a looping run stays in your agent code.\"},\"name\":\"Can I watch for loops if I didn't write the agent's framework?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q364\",\"@type\":\"Organization\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q131577453\",\"@type\":\"Organization\",\"description\":\"Chinese artificial intelligence company\",\"name\":\"DeepSeek\",\"sameAs\":[\"https://en.wikipedia.org/wiki/DeepSeek\",\"https://www.wikidata.org/wiki/Q131577453\",\"https://www.google.com/search?kgmid=/g/11wvrb0s91\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q2143407\",\"@type\":\"Thing\",\"description\":\"in lexical analysis, atomic string with an assigned and thus identified meaning; can be either word, bi-gram or sentence\",\"name\":\"Lexical token\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Lexical_token\",\"https://www.wikidata.org/wiki/Q2143407\",\"https://www.google.com/search?kgmid=/g/12353dkw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q140795851\",\"@type\":\"Organization\",\"description\":\"artificial intelligence model routing platform\",\"name\":\"OpenRouter\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenRouter\",\"https://www.wikidata.org/wiki/Q140795851\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q978185\",\"@type\":\"Thing\",\"description\":\"programming language, superset of JavaScript that compiles to JavaScript\",\"name\":\"TypeScript\",\"sameAs\":[\"https://en.wikipedia.org/wiki/TypeScript\",\"https://www.wikidata.org/wiki/Q978185\",\"https://www.google.com/search?kgmid=/m/0n50hxv\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\",\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]}],\"name\":\"How to fix an agent stuck in a tool call loop\",\"url\":\"https://mcpd.sh/blog/agent-tool-call-loop\"},{\"@id\":\"https://mcpd.sh/blog/agent-tool-call-loop#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q179550\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2063\"},{\"@id\":\"https://www.wikidata.org/wiki/Q862372\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"AI Agent Stuck in a Loop? The 2 Checks That Stop It (Code)\",\"url\":\"https://www.steerplane.com/guides/stop-ai-agent-infinite-loop\"},{\"@type\":\"CreativeWork\",\"name\":\"Stuck in an AI Agent Loop? How to Break Repeated Tool Calls\",\"url\":\"https://www.abhishekpatoliya.com/blog/ai-agent-tool-call-loop\"},{\"@type\":\"CreativeWork\",\"name\":\"Agent gets stuck in a tool-call loop, repeating the same action and wasting tokens · Issue #43800\",\"url\":\"https://github.com/anomalyco/opencode/issues/43800\"},{\"@type\":\"CreativeWork\",\"name\":\"How to Stop an AI Agent Stuck in an Infinite Loop\",\"url\":\"https://openrouter.ai/blog/tutorials/ai-agent-infinite-loop/\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd README\",\"url\":\"https://github.com/loruorg/mcpd\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd · The unopinionated agent observatory.\",\"url\":\"https://mcpd.sh/blog/find-one-bad-agent-run\"},{\"@type\":\"CreativeWork\",\"name\":\"mcpd docs: cost\",\"url\":\"https://mcpd.sh/docs/cost\"}],\"dateModified\":\"2026-12-23\",\"datePublished\":\"2026-12-23\",\"description\":\"Agent stuck in a tool call loop? Add 3 guards: tool results that say whether retrying helps, a repeat check on name plus arguments, and a step cap. Learn how.\",\"headline\":\"How to fix an agent stuck in a tool call loop\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/agent-tool-call-loop#webpage\"},\"keywords\":[\"agent stuck in tool call loop\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/agent-tool-call-loop#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q364\"},{\"@id\":\"https://www.wikidata.org/wiki/Q131577453\"},{\"@id\":\"https://www.wikidata.org/wiki/Q2143407\"},{\"@id\":\"https://www.wikidata.org/wiki/Q140795851\"},{\"@id\":\"https://www.wikidata.org/wiki/Q978185\"},{\"@id\":\"https://www.wikidata.org/wiki/Q467707\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":2147},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"Type of information retrieval using LLMs\",\"name\":\"Retrieval-augmented generation\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Retrieval-augmented_generation\",\"https://www.wikidata.org/wiki/Q121362277\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"set of software development tools\",\"name\":\"Software development kit\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Software_development_kit\",\"https://www.wikidata.org/wiki/Q467707\",\"https://www.google.com/search?kgmid=/m/0164kt\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"large language model company\",\"name\":\"LlamaIndex\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LlamaIndex\",\"https://www.wikidata.org/wiki/Q125446413\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - ai agents
  - tool calls
  - infinite loop
  - opentelemetry
  - agent observability
  - step limit
title: How to fix an agent stuck in a tool call loop
---

**An agent stuck in a tool call loop has nothing telling it to stop. Fix it in three layers: tool results that say whether retrying helps, a repeat check on tool name plus arguments, and a hard step cap with a graceful final answer. The loop shows in the trace as repeated tool spans.**

An agent stuck in tool call loop after loop looks fine in testing. Your test cases pass, the traces look tidy, and nothing in the logs says anything's wrong. In production it keeps calling the same tool, the token bill climbs with every call, and no answer arrives.

By the end you can tell which of four loop shapes you have, add the guard to your agent code, and find the one looping run that ran up the bill. That works in any framework or language, from the agent's OpenTelemetry `gen_ai.*` spans, without adopting a library.

> **Key Takeaways**
> - Match on tool name plus arguments, as [SteerPlane's loop guide](https://www.steerplane.com/guides/stop-ai-agent-infinite-loop) advises: a name-only check flags a legitimate loop over a list.
> - As [Abhishek Patoliya's loop write-up](https://www.abhishekpatoliya.com/blog/ai-agent-tool-call-loop) shows, near-identical calls, such as a reworded query, pass identical-input detectors, so read the repeated spans in the trace.
> - The `no_tool_loop` scorer flags the looping run, so you can filter for it instead of reading every trace.

## Why does an agent get stuck in a tool call loop?

An agent gets stuck in a tool call loop when nothing in the run tells it to stop, and a trace shows the loop as one of four shapes. [GitHub issue #43800 in opencode](https://github.com/anomalyco/opencode/issues/43800) documents the first.

The reporter ran the opencode CLI with the model `deepseek-v4-flash` and describes an agent that "re-emits the same tool call over and over instead of completing it once and moving on". They add that "each repetition produced no new progress" and that they had to interrupt it manually each time.

1. Identical calls. Consecutive tool spans carry the same tool name and the same arguments. Group the run's tool spans by name plus arguments and count them. Keep the arguments in the key, or a pass over a list looks like a loop.
2. Ping-pong between two tools. The tool names alternate A, B, A, B, and each call undoes or re-requests the other. Read the tool names in order: a period-two pattern that repeats three or more times is this shape.
3. No-op or ambiguous results. The result is empty, or just `ok`, and the model's state doesn't change, so it asks again. Compare the outputs of the repeated spans. If they're empty or identical, it's the tool result that's keeping the model asking.
4. Reworded or drifting arguments. The arguments differ by a word each turn, so an identical-input detector never fires. Put the arguments of the repeated spans side by side. If the meaning holds while the wording changes, you have a loop.

Some loops appear only under production inputs. A test case whose first tool result answers the question never meets the empty or ambiguous result that starts shapes 3 and 4. The write-up on [why an agent works locally but fails in production](https://mcpd.sh/blog/agent-works-locally-fails-production) covers that gap.

## How do you break a loop with tool results, a repeat check and a cap?

Three layers in your agent code break the loop, ordered from cheapest to bluntest: tool results that say whether retrying helps, a repeat check on tool name plus arguments, and a hard step cap. All three run in the agent process that makes the calls.

1. Return results that say whether to retry. Send back a status, a `retryable` flag and a message instead of an empty list or a bare error string. The model reads an empty result as "try again", so say plainly when retrying can't help.

   ```json
   {"status": "failure", "retryable": false, "message": "No invoice for order 4471. Ask the user to check the number."}
   ```

 When this works, the model stops after the first `retryable: false` and either changes approach or answers.

2. Fingerprint each call and count repeats. Hash the tool name, the normalised arguments and the result, and count a repeat only when the result is unchanged too.

 A name-only check would stop a legitimate loop that calls `get_invoice` once per order in a list of 30, because the name repeats while the arguments and results differ.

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

 When this works, the third identical call with an identical result returns a stop message to the model instead of running again.

3. Cap the steps and finish gracefully. Loop `for (let step = 0; step < MAX_STEPS; step++)`. When the cap hits, make one last model call with tools disabled, asking for what was done and what is missing. A silent exit leaves the user with nothing.

The fingerprint check misses near-identical calls. [Abhishek Patoliya describes an agent](https://www.abhishekpatoliya.com/blog/ai-agent-tool-call-loop) that "calls search_invoices again with almost the same query, then again, then again". Each reworded query produces a new hash.

In the trace you see the same tool span repeating with drifting inputs and an output that never changes. The [guide to infinite loop detection](https://mcpd.sh/blog/ai-agent-infinite-loop-detection) covers the fingerprint-plus-result approach in full.

## What do LangGraph, the OpenAI Agents SDK and CrewAI already stop?

Agent runtimes that ship loop guards run them inside the agent, where a guard stops a looping run in that one process. [OpenRouter's tutorial on its Agent SDK](https://openrouter.ai/blog/tutorials/ai-agent-infinite-loop/) describes three guards that run in the agent: "doom-loop detection, a rule for which calls count as repeats, and caps on steps and cost".

[SteerPlane's guide](https://www.steerplane.com/guides/stop-ai-agent-infinite-loop) gives the same pair as advice for any agent. It says to run "a step limit for the whole run, and a repeat check that stops the run when the same tool is called with the same arguments more than about 3 times" before every tool call.

A cap ends the run in the process that hit it. After that, three things are still missing:

- A record of the run: which tool repeated, and the arguments and results each call carried.
- A cost per run: what the loop spent before the cap fired.
- An alert: who found out that it happened, and when.

A trace of the run supplies the record and the cost, as the [loop detection guide](https://mcpd.sh/blog/ai-agent-infinite-loop-detection) walks through. A [cost monitor](https://mcpd.sh/blog/ai-agent-cost-budget-alert) covers the alert.

[The mcpd README](https://github.com/loruorg/mcpd) states that mcpd is not a gateway and not a proxy: nothing travels through it to reach a model. 

## How do you find the run where an agent got stuck in a tool call loop?

You find the looping run by sending the agent's OpenTelemetry `gen_ai.*` spans to mcpd, searching for what the model said, and reading the repeated tool span in the waterfall.

1. Point your exporter at mcpd. Create a project at [mcpd.sh/app](https://mcpd.sh/app), copy its key, and set two variables. No package install is needed. The [OpenTelemetry setup docs](https://mcpd.sh/docs/opentelemetry) show where the key goes. 

 To self-host, build from source at github.com/loruorg/mcpd.

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

2. Search for the phrase the model repeated. Search matches the payload, so you don't need a trace id. The guide to [finding one bad run without a trace id](https://mcpd.sh/blog/find-one-bad-agent-run) covers that search and the filters for errors, cost and step count.
3. Open the run in the waterfall. Each repeated tool span sits under the same agent span, so you can read the loop from top to bottom.
4. Read the arguments down the repeated spans. Look for small rewordings of the same query, which an identical-input check passes. Then compare the results: if they never change, retrying was never going to help.
5. Read the cost of each step. mcpd prices each step from its price book. A model missing from the [mcpd price book](https://mcpd.sh/docs/cost) shows no cost rather than 0, so a blank cell means unpriced.

A support agent with a `lookup_refund` tool shows how the steps fit together. A search for "I still can't find that refund" opens the run, and the waterfall shows `lookup_refund` 14 times under one agent span.

The arguments read `order 4471`, then `order #4471`, then `refund for order 4471`. Every result is `no match`. The cost column grows with each turn because each call resends the longer conversation, and the tool result never said retrying was pointless.

[Start free](https://mcpd.sh/app) and send one run to see its tool spans.

## How do you catch loops in production and test the fix?

A rule-based score on every run, monitors on run-level numbers and one looping run saved as a regression test catch loops in production and prove the fix. That way, the next agent stuck in tool call loop after loop shows up as a failing score rather than as a surprise on the bill.

1. Score every run with a rule. Attach the `no_tool_loop` and `tool_efficiency` scorers to production runs and to experiments, and take their exact definitions and options from the [evaluation docs](https://mcpd.sh/docs/evaluation).

 A loop is a pattern in the tool spans, so a rule finds it without a judge model. A looping run then carries a failing score you can filter on.

2. Create monitors on run-level numbers. Follow the [alerting docs](https://mcpd.sh/docs/alerting) and add monitors on step-count divergence, cost and `score_mean`. Add `error_rate` if the loop retries a failing tool.

 A hook inside the agent sees only its own process, while a monitor sees every run in every framework. Point the webhook at your pager. The [cost budget alert guide](https://mcpd.sh/blog/ai-agent-cost-budget-alert) covers the cost monitor and webhook setup.

3. Close the incident on evidence, not on quiet. Treat the incident as closed only when the monitor reports a real reading. Silence isn't recovery: a monitor with no data hasn't confirmed anything.

4. Turn the looping run into a dataset item. Open the run you found in the waterfall, with its repeated tool spans, and add it to a dataset. The item keeps the exact input that sent the agent round in circles. Without that input, you can't show that the fix holds for the case that broke it.

5. Compare two versions in an experiment. Run the dataset against the agent before the fix and after it, whether the fix is the guard or the reworded tool result. Score both with `no_tool_loop` and `tool_efficiency`.

 Success looks like the old version failing the loop score and the new one passing it, with fewer steps.

Keep the dataset item and run it again before each release. If a prompt change, a new tool or a model upgrade brings the loop back, the experiment fails before the change reaches your users.

## Frequently asked questions

### What should an agent return when it hits the step cap?

It should return a graceful final answer that states what it did and what is still missing. A bare error discards finished work. List the completed steps, the unfinished ones and the last tool result, so a person or a retry can continue.

### Is a high step count always a loop?

A high count alone doesn't prove a loop, because a legitimate pass over a list of items makes many calls with different arguments. Check the arguments and results of each call. A loop repeats the same call and gets the same result. If the arguments change but the results don't, treat it as a loop too, because the model's rewording the same request.

### Can I watch for loops if I didn't write the agent's framework?

You can watch any agent through its OpenTelemetry `gen_ai.*` spans, whatever the framework or language. mcpd records those runs and can't stop one, so the guard stays in your agent code.

## Add the guard to your agent, then trace the next run

Start in the agent, because only your code can stop an agent stuck in tool call loop after loop. A trace can show you the loop and what it cost, but it can't end a run that's already going round in circles. Fix the tool results first, then add the repeat check on tool name plus arguments, then set the step cap with a graceful final answer.

Next, make the next loop visible. Set `OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh` and `OTEL_EXPORTER_OTLP_PROTOCOL=http/json` with a key from your project. Attach the `no_tool_loop` and `tool_efficiency` scorers, and add a monitor on step count, cost and `score_mean`.

[Start free at mcpd.sh/app](https://mcpd.sh/app), send one run and read its repeated tool span.

## Sources

[AI Agent Stuck in a Loop? The 2 Checks That Stop It (Code)](https://www.steerplane.com/guides/stop-ai-agent-infinite-loop) · [Stuck in an AI Agent Loop? How to Break Repeated Tool Calls](https://www.abhishekpatoliya.com/blog/ai-agent-tool-call-loop) · [Agent gets stuck in a tool-call loop, repeating the same…](https://github.com/anomalyco/opencode/issues/43800) · [How to Stop an AI Agent Stuck in an Infinite Loop](https://openrouter.ai/blog/tutorials/ai-agent-infinite-loop/) · [mcpd README](https://github.com/loruorg/mcpd) · [mcpd · The unopinionated agent observatory.](https://mcpd.sh/blog/find-one-bad-agent-run) · [mcpd docs: cost](https://mcpd.sh/docs/cost)

Facts checked on 20 December 2026 against 7 sources.
