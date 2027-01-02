---
description: "Undo a bad prompt edit without a deploy: a prompt version rollback moves your agent's label to an earlier version. How to decide, do it and confirm it."
faq:
  - answer: "Move the label your agent fetches to the earlier version. The next fetch returns the older text. Then watch score, error rate and cost on runs linked to that version."
    question: "How do I roll back a prompt without redeploying?"
  - answer: "A version is one saved text of a prompt and never changes. A label is the name your agent fetches, and you point it at a version."
    question: "What is the difference between a prompt version and a label?"
  - answer: "Group runs by prompt version, then by model name, and see which grouping splits the scores."
    question: "How do I know if a quality drop is the prompt or the model?"
  - answer: "Yes. Fetch the prompt over mcpd's HTTP API and send traces with any OpenTelemetry exporter. An mcpd SDK adds caching, rendering and a fallback for when the daemon is down."
    question: "Can I try prompt rollback without installing a package?"
  - answer: "New runs show the older prompt version, and score_mean, error_rate and cost recover on real traffic. If no runs have arrived, you don't know yet."
    question: "How do I know the rollback worked?"
image: /blog/prompt-version-rollback/featured-131ebdc42dc6.webp
image_alt: "Illustration for Prompt version rollback: Revert with no redeploy"
publishDate: "2026-11-08"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/prompt-version-rollback#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q128751\",\"@type\":\"Thing\",\"description\":\"collection of computer instructions written using some human-readable computer language\",\"name\":\"Source code\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Source_code\",\"https://www.wikidata.org/wiki/Q128751\",\"https://www.google.com/search?kgmid=/m/06wpv\"]}],\"dateModified\":\"2027-01-02\",\"datePublished\":\"2026-11-08\",\"description\":\"Undo a bad prompt edit without a deploy: a prompt version rollback moves your agent's label to an earlier version. How to decide, do it and confirm it.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Move the label your agent fetches to the earlier version. The next fetch returns the older text. Then watch score, error rate and cost on runs linked to that version.\"},\"name\":\"How do I roll back a prompt without redeploying?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"A version is one saved text of a prompt and never changes. A label is the name your agent fetches, and you point it at a version.\"},\"name\":\"What is the difference between a prompt version and a label?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Group runs by prompt version, then by model name, and see which grouping splits the scores.\"},\"name\":\"How do I know if a quality drop is the prompt or the model?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes. Fetch the prompt over mcpd's HTTP API and send traces with any OpenTelemetry exporter. An mcpd SDK adds caching, rendering and a fallback for when the daemon is down.\"},\"name\":\"Can I try prompt rollback without installing a package?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"New runs show the older prompt version, and score_mean, error_rate and cost recover on real traffic. If no runs have arrived, you don't know yet.\"},\"name\":\"How do I know the rollback worked?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q68712963\",\"@type\":\"Thing\",\"description\":\"request to merge a code branch into another; feature available at source code repository hosts such as GitHub or Gitlab\",\"name\":\"pull request\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q68712963\",\"https://www.google.com/search?kgmid=/g/11fmtd8q5x\"]}],\"name\":\"Prompt version rollback: Revert with no redeploy\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/-jtCskdEbais9BANKgD-Ur2N906WCU6v.webp\"},\"url\":\"https://mcpd.sh/blog/prompt-version-rollback\"},{\"@id\":\"https://mcpd.sh/blog/prompt-version-rollback#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q128751\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Prompts · mcpd\",\"url\":\"https://mcpd.sh/docs/prompts\"},{\"@type\":\"CreativeWork\",\"name\":\"Prompts Are Artifacts, Not Dashboard Config\",\"url\":\"https://usqrd.com/insights/versioning-testing-rolling-back-prompts-production\"},{\"@type\":\"CreativeWork\",\"name\":\"Alerting · mcpd\",\"url\":\"https://mcpd.sh/docs/alerting\"},{\"@type\":\"CreativeWork\",\"name\":\"Testing · mcpd\",\"url\":\"https://mcpd.sh/docs/testing\"}],\"dateModified\":\"2027-01-02\",\"datePublished\":\"2026-11-08\",\"description\":\"Undo a bad prompt edit without a deploy: a prompt version rollback moves your agent's label to an earlier version. How to decide, do it and confirm it.\",\"headline\":\"Prompt version rollback: Revert with no redeploy\",\"image\":\"https://api.birchseek.com/m/-jtCskdEbais9BANKgD-Ur2N906WCU6v.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/prompt-version-rollback#webpage\"},\"keywords\":[\"prompt version rollback\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/prompt-version-rollback#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q68712963\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1352},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology company, a subsidiary of Alphabet Inc.\",\"name\":\"Google\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Google\",\"https://www.wikidata.org/wiki/Q95\",\"https://www.google.com/search?kgmid=/m/045c7b\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"French AI company\",\"name\":\"Mistral AI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Mistral_AI\",\"https://www.wikidata.org/wiki/Q119718658\",\"https://www.google.com/search?kgmid=/g/11kqf7g_rz\"]},{\"@type\":\"Thing\",\"description\":\"Chinese artificial intelligence company\",\"name\":\"DeepSeek\",\"sameAs\":[\"https://en.wikipedia.org/wiki/DeepSeek\",\"https://www.wikidata.org/wiki/Q131577453\",\"https://www.google.com/search?kgmid=/g/11wvrb0s91\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"defined sequence of activities of an organizational entity, enabled by the systematic organization of resources into processes that transform materials, provide services, or process information\",\"name\":\"Workflow\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Workflow\",\"https://www.wikidata.org/wiki/Q627335\",\"https://www.google.com/search?kgmid=/m/0k5rb\"]},{\"@type\":\"Thing\",\"description\":\"maximum number of tokens that a large language model can process at one time\",\"name\":\"Context window\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Context_window\",\"https://www.wikidata.org/wiki/Q125619872\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"chatbot developed by SpaceXAI\",\"name\":\"Grok\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Grok_(chatbot)\",\"https://www.wikidata.org/wiki/Q123361035\",\"https://www.google.com/search?kgmid=/g/11l6lp1dv3\"]},{\"@type\":\"Thing\",\"description\":\"collection of data, publication type\",\"name\":\"Data set\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Data_set\",\"https://www.wikidata.org/wiki/Q1172284\",\"https://www.google.com/search?kgmid=/m/02cck\"]},{\"@type\":\"Thing\",\"description\":\"software for running large language models (LLMs) on a local computer or in the cloud\",\"name\":\"Ollama\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Ollama\",\"https://www.wikidata.org/wiki/Q124636097\"]},{\"@type\":\"Thing\",\"description\":\"Chinese multinational technology company\",\"name\":\"Alibaba Group\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Alibaba_Group\",\"https://www.wikidata.org/wiki/Q1359568\",\"https://www.google.com/search?kgmid=/m/07s6ctl\"]},{\"@type\":\"Thing\",\"description\":\"data and measurements transferred from a remote location to receiving equipment for monitoring\",\"name\":\"Telemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Telemetry\",\"https://www.wikidata.org/wiki/Q209867\",\"https://www.google.com/search?kgmid=/g/121m7wmb\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - prompt versioning
  - rollback
  - llm observability
  - ai agents
  - monitoring
  - opentelemetry
title: "Prompt version rollback: Revert with no redeploy"
updatedDate: "2027-01-02"
---

A prompt version rollback moves the label your agent fetches back to an earlier prompt version. The next fetch returns the older text, with no deploy. Find the bad version from the runs it produced, move the label, then confirm recovery on runs linked to the restored version.

You need this because a bad prompt edit doesn't fail. The model still returns a 200 and valid text, and answers get a little worse for days before anyone says so.

## Why does it need no redeploy?

![Illustration for What is prompt version rollback and why does it need no redeploy?](/blog/prompt-version-rollback/image-1-706079eee4f8.webp)

Your code holds a name and a label, never the prompt text. A version is one saved text of a prompt. A label, such as `production`, is a movable name that points at one version, much like a git branch. The [mcpd prompts docs](https://mcpd.sh/docs/prompts) cover the calls:

1. Your agent asks for a prompt by name and label, for example `refund-reply` and `production`.
2. The daemon returns the version the label points to.
3. The SDK fills in the variables and your agent sends the text to the model.
4. The model step is linked to the version that wrote it.

Say `production` points at version 7. It fixed an edge case, but replies have stopped asking for the order number, so you move the label back to version 6. The code still asks for `refund-reply` and `production`, and gets the older wording. The mcpd SDKs cache a fetched prompt for 60 seconds by default, so allow a minute. Runs recorded before the move link to version 7, and runs after it to version 6.

## Prompts in the repo or fetched at runtime?

| Criterion | Repo-held | Runtime-fetched | Hybrid |
| --- | --- | --- | --- |
| Where the text lives | Git | Prompt store | Git |
| How you roll back | Revert commit, deploy | Move a label | Revert commit, deploy |
| Who can do it | Anyone who can deploy | Anyone with prompt write access | Anyone who can deploy |
| What the history shows | Commits and pull requests | Versions and label moves | Commits, plus versions on calls |
| What proves which text served a run | Deployed commit | Version recorded on the run | Version recorded on the run |

In the repo, a prompt gets pull requests and git history, and a bad one stays live until a revert has gone through your pipeline. Fetched at runtime, it changes within a minute, but the text lives outside git, so each run has to record which version wrote it.

If every prompt change should pass the same review as code, keep prompts in the repo. If you want to revert without a deploy, fetch them. The hybrid keeps review in git and still tells you which text served a run.

## How do you decide a rollback is needed?

From specific runs, not an average. [usqrd's guide](https://usqrd.com/insights/versioning-testing-rolling-back-prompts-production) starts from the same observation: "The worst production incidents we get called into rarely start with an exception."

1. Write down what changed (thinner answers, higher latency, rising cost) and when you moved the label.
2. Search for what the model said: a phrase it should have used, or an apology it now uses. Filter to runs after the edit.
3. Open one [run](https://mcpd.sh/docs/runs) from before the edit and one from after. Look for a missing tool call or a skipped step.
4. Group the runs by version and read the prompt and completion of several per version. This is what separates the edit from a model change or odd inputs.
5. Next time, let a [monitor](https://mcpd.sh/docs/alerting) on `score_mean`, `error_rate` or cost tell you. Monitors go in the config file of a daemon you run, are evaluated every 60 s and call your webhook once.

For example, version 4 of a refund agent's prompt tells it to stop refunding orders outside the return window, and adds a line telling it to answer from the conversation when it can. A search for "I can't verify your order" returns the affected runs. They have no `lookup_order` span, and the model answers from the customer's message alone. Runs on version 3 call the tool in the same case. That's enough to move the label back to version 3.

## How do you tie each run to its prompt version?

1. [Send traces to mcpd](https://mcpd.sh/blog/mcpd-github) from any OpenTelemetry exporter, with a key from your project ([OpenTelemetry page](https://mcpd.sh/docs/opentelemetry)):

   ```shell
   export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
   export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
   ```

2. Put the prompt's name and version on the model span. The SDKs do this in one call. From plain OpenTelemetry, set the attributes `mcpd.prompt.name` and `mcpd.prompt.version`. The [integrating guide](https://mcpd.sh/docs/integrating) covers the routes.

3. Record the model on every call too, including `gen_ai.response.model`. An alias in your code can reach a different model next month with no edit on your side.

4. List the runs on the version you suspect and on the one before it. Match the periods and the kind of request.

5. Group by version, then by model. If the drop follows the version, the prompt caused it. If it follows the model name, or a new kind of request, moving the label back won't help.

## How do you verify that it worked?

1. Open a run that started after the label moved. Its linked version should be the older one. If it isn't, don't read scores yet.
2. Filter to runs on the restored version and read `score_mean`, `error_rate` and cost. The project-wide average still contains the bad runs. Keep human feedback beside the scores and don't merge them.
3. If a monitor fired, wait for it to resolve. It does so only on a real reading, so if traffic stops after the move, it stays open.
4. Before you move the label forward again, build a dataset from production runs and compare the two versions in an experiment ([testing docs](https://mcpd.sh/docs/testing)).

## What complicates a rollback?

The bad version may be several edits back. Find the first version where the numbers moved, and go to the last good one before it, which may not be the previous one.

Several prompts may have changed at once. Move one label at a time and watch the runs linked to each version, or you won't know which edit caused the drop.

The model may have changed instead. Compare model names before and after the drop, and check whether an alias now points at a newer snapshot. Where your provider offers pinned versions, pin one in production.

The bad version's runs stay in the record, linked to it. Add the ones that show the failure to a dataset. Check your redaction and retention rules before you copy prompts and completions there.

## Frequently asked questions

### How do I roll back a prompt without redeploying?

Move the label your agent fetches to the earlier version. The next fetch returns the older text. Then watch score, error rate and cost on runs linked to that version.

### What is the difference between a prompt version and a label?

A version is one saved text of a prompt and never changes. A label is the name your agent fetches, and you point it at a version.

### How do I know if a quality drop is the prompt or the model?

Group runs by prompt version, then by model name, and see which grouping splits the scores.

### Can I try prompt rollback without installing a package?

Yes. Fetch the prompt over mcpd's HTTP API and send traces with any OpenTelemetry exporter. An mcpd SDK adds caching, rendering and a fallback for when the daemon is down.

### How do I know the rollback worked?

New runs show the older prompt version, and `score_mean`, `error_rate` and cost recover on real traffic. If no runs have arrived, you don't know yet.

## Set it up before the next bad edit

Get one trace in with the [quickstart](https://mcpd.sh/docs/quickstart), on the [hosted version](https://mcpd.sh/app) or your own daemon. Then serve one prompt by name and label, so your next rollback is a label move.

## Sources

[Prompts · mcpd](https://mcpd.sh/docs/prompts) · [Prompts Are Artifacts, Not Dashboard Config](https://usqrd.com/insights/versioning-testing-rolling-back-prompts-production) · [Alerting · mcpd](https://mcpd.sh/docs/alerting) · [Testing · mcpd](https://mcpd.sh/docs/testing)
