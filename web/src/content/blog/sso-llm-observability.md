---
description: "SSO for LLM observability: people sign in through OpenID Connect with roles, SCIM removes leavers, and an audit log shows who read what. What to check."
faq:
  - answer: "Once more than a handful of people can open traces, yes. A shared API key can't tell you which person used it. Working alone, you can start without it."
    question: "Do I need SSO for LLM observability?"
  - answer: "No. People sign in with SSO, and agents and pipelines use API keys with one scope each."
    question: "Does SSO replace API keys?"
  - answer: "Not when you self-host: accounts, OIDC SSO, SCIM, quotas and the audit log are settings on the free Apache-2.0 binary. On the hosted version, SSO, SCIM and the audit log start with the Scale plan, at $399 a month."
    question: "Does mcpd charge for SSO?"
  - answer: "Yes, through an OAuth app. Google, Microsoft Entra ID, Okta and Auth0 connect as OpenID Connect providers."
    question: "Can I use GitHub as the identity provider?"
  - answer: "Your identity provider creates and deactivates accounts in the tool, so a leaver loses access without anyone editing the trace store."
    question: "What does SCIM add on top of SSO?"
image: /blog/sso-llm-observability/featured-9446b5ea41af.webp
image_alt: "Illustration for SSO for LLM observability: Roles, SCIM, audit log"
publishDate: "2026-11-22"
schema_json: "{\"@context\":\"https://schema.org\",\"@graph\":[{\"@id\":\"https://mcpd.sh/blog/sso-llm-observability#webpage\",\"@type\":[\"WebPage\",\"FAQPage\"],\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q115305900\",\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\",\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]}],\"datePublished\":\"2026-11-22\",\"description\":\"SSO for LLM observability: people sign in through OpenID Connect with roles, SCIM removes leavers, and an audit log shows who read what. What to check.\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/#website\"},\"mainEntity\":[{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Once more than a handful of people can open traces, yes. A shared API key can't tell you which person used it. Working alone, you can start without it.\"},\"name\":\"Do I need SSO for LLM observability?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"No. People sign in with SSO, and agents and pipelines use API keys with one scope each.\"},\"name\":\"Does SSO replace API keys?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Not when you self-host: accounts, OIDC SSO, SCIM, quotas and the audit log are settings on the free Apache-2.0 binary. On the hosted version, SSO, SCIM and the audit log start with the Scale plan, at $399 a month.\"},\"name\":\"Does mcpd charge for SSO?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Yes, through an OAuth app. Google, Microsoft Entra ID, Okta and Auth0 connect as OpenID Connect providers.\"},\"name\":\"Can I use GitHub as the identity provider?\"},{\"@type\":\"Question\",\"acceptedAnswer\":{\"@type\":\"Answer\",\"text\":\"Your identity provider creates and deactivates accounts in the tool, so a leaver loses access without anyone editing the trace store.\"},\"name\":\"What does SCIM add on top of SSO?\"}],\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q132393290\",\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q117246174\",\"@type\":\"Thing\",\"description\":\"artificial intelligence model capable of generating content in response to a prompt\",\"name\":\"Generative AI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Generative_AI\",\"https://www.wikidata.org/wiki/Q117246174\",\"https://www.google.com/search?kgmid=/g/11khkg2rwf\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\",\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q568494\",\"@type\":\"Thing\",\"description\":\"property of access control whereby a single login is used to gain access to any of several related systems\",\"name\":\"Single sign-on\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Single_sign-on\",\"https://www.wikidata.org/wiki/Q568494\",\"https://www.google.com/search?kgmid=/m/03qqn0\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q19599791\",\"@type\":\"Thing\",\"description\":\"Application Programming Interface for user provisioning\",\"name\":\"System for Cross-domain Identity Management\",\"sameAs\":[\"https://en.wikipedia.org/wiki/System_for_Cross-domain_Identity_Management\",\"https://www.wikidata.org/wiki/Q19599791\",\"https://www.google.com/search?kgmid=/m/012gbhvw\"]},{\"@id\":\"https://www.wikidata.org/wiki/Q1047174\",\"@type\":\"Thing\",\"description\":\"chronological record keeping track of a sequence of activities for security purposes\",\"name\":\"Audit trail\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Audit_trail\",\"https://www.wikidata.org/wiki/Q1047174\",\"https://www.google.com/search?kgmid=/m/0b4tm\"]}],\"name\":\"SSO for LLM observability: Roles, SCIM, audit log\",\"primaryImageOfPage\":{\"@type\":\"ImageObject\",\"url\":\"https://api.birchseek.com/m/tV4qTP23B-yGz09LRJkRi0nRzqHwE1n0.webp\"},\"url\":\"https://mcpd.sh/blog/sso-llm-observability\"},{\"@id\":\"https://mcpd.sh/blog/sso-llm-observability#article\",\"@type\":\"BlogPosting\",\"about\":[{\"@id\":\"https://www.wikidata.org/wiki/Q115305900\"},{\"@id\":\"https://www.wikidata.org/wiki/Q121746046\"}],\"author\":{\"@id\":\"https://mcpd.sh/#organization\"},\"citation\":[{\"@type\":\"CreativeWork\",\"name\":\"Accounts · mcpd\",\"url\":\"https://mcpd.sh/docs/accounts\"},{\"@type\":\"CreativeWork\",\"name\":\"Security · mcpd\",\"url\":\"https://mcpd.sh/docs/security\"},{\"@type\":\"CreativeWork\",\"name\":\"RFC 7644: System for Cross-domain Identity Management: Protocol\",\"url\":\"https://www.rfc-editor.org/rfc/rfc7644\"},{\"@type\":\"CreativeWork\",\"name\":\"RFC 7643: System for Cross-domain Identity Management: Core Schema\",\"url\":\"https://www.rfc-editor.org/rfc/rfc7643\"},{\"@type\":\"CreativeWork\",\"name\":\"Privacy · mcpd\",\"url\":\"https://mcpd.sh/docs/privacy\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenID Connect | Google Identity\",\"url\":\"https://developers.google.com/identity/openid-connect/openid-connect\"},{\"@type\":\"CreativeWork\",\"name\":\"OAuth 2.0 and OpenID Connect overview | Okta Developer\",\"url\":\"https://developer.okta.com/docs/concepts/oauth-openid/\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenID Connect Core 1.0\",\"url\":\"https://openid.net/specs/openid-connect-core-1_0.html\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenID Connect Discovery 1.0\",\"url\":\"https://openid.net/specs/openid-connect-discovery-1_0.html\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenID Connect (OIDC) on the Microsoft identity platform\",\"url\":\"https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc\"},{\"@type\":\"CreativeWork\",\"name\":\"OpenID Connect Protocol | Auth0 Docs\",\"url\":\"https://auth0.com/docs/authenticate/protocols/openid-connect-protocol\"},{\"@type\":\"CreativeWork\",\"name\":\"Authorizing OAuth apps | GitHub Docs\",\"url\":\"https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps\"},{\"@type\":\"CreativeWork\",\"name\":\"Integrating · mcpd\",\"url\":\"https://mcpd.sh/docs/integrating\"},{\"@type\":\"CreativeWork\",\"name\":\"Semantic conventions for generative client AI spans | OpenTelemetry\",\"url\":\"https://opentelemetry.io/docs/specs/semconv/gen-ai/gen-ai-spans/\"},{\"@type\":\"CreativeWork\",\"name\":\"10 Best LLM Observability Tools in 2026, Compared\",\"url\":\"https://langwatch.ai/blog/top-10-llm-observability-tools-complete-guide-for-2026\"},{\"@type\":\"CreativeWork\",\"name\":\"Forwarding · mcpd\",\"url\":\"https://mcpd.sh/docs/forwarding\"}],\"dateModified\":\"2026-11-22\",\"datePublished\":\"2026-11-22\",\"description\":\"SSO for LLM observability: people sign in through OpenID Connect with roles, SCIM removes leavers, and an audit log shows who read what. What to check.\",\"headline\":\"SSO for LLM observability: Roles, SCIM, audit log\",\"image\":\"https://api.birchseek.com/m/tV4qTP23B-yGz09LRJkRi0nRzqHwE1n0.webp\",\"inLanguage\":\"en\",\"isPartOf\":{\"@id\":\"https://mcpd.sh/blog/sso-llm-observability#webpage\"},\"keywords\":[\"sso for llm observability\"],\"mainEntityOfPage\":{\"@id\":\"https://mcpd.sh/blog/sso-llm-observability#webpage\"},\"mentions\":[{\"@id\":\"https://www.wikidata.org/wiki/Q132393290\"},{\"@id\":\"https://www.wikidata.org/wiki/Q117246174\"},{\"@id\":\"https://www.wikidata.org/wiki/Q27825826\"},{\"@id\":\"https://www.wikidata.org/wiki/Q568494\"},{\"@id\":\"https://www.wikidata.org/wiki/Q19599791\"},{\"@id\":\"https://www.wikidata.org/wiki/Q1047174\"}],\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"wordCount\":1211},{\"@id\":\"https://mcpd.sh/#website\",\"@type\":\"WebSite\",\"inLanguage\":\"en\",\"name\":\"mcpd\",\"publisher\":{\"@id\":\"https://mcpd.sh/#organization\"},\"url\":\"https://mcpd.sh/\"},{\"@id\":\"https://mcpd.sh/#organization\",\"@type\":\"Organization\",\"knowsAbout\":[{\"@type\":\"Thing\",\"description\":\"language model built with very large amounts of texts\",\"name\":\"Large language model\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Large_language_model\",\"https://www.wikidata.org/wiki/Q115305900\",\"https://www.google.com/search?kgmid=/g/11kc9956b3\"]},{\"@type\":\"Thing\",\"name\":\"OpenTelemetry\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenTelemetry\",\"https://www.wikidata.org/wiki/Q121746046\"]},{\"@type\":\"Thing\",\"description\":\"large language model family developed by Anthropic\",\"name\":\"Claude\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Claude_(AI)\",\"https://www.wikidata.org/wiki/Q118876059\",\"https://www.google.com/search?kgmid=/g/11kq5ghr35\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence research organization\",\"name\":\"OpenAI\",\"sameAs\":[\"https://en.wikipedia.org/wiki/OpenAI\",\"https://www.wikidata.org/wiki/Q21708200\",\"https://www.google.com/search?kgmid=/g/11bxc656v6\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence corporation\",\"name\":\"Anthropic\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Anthropic\",\"https://www.wikidata.org/wiki/Q116758847\",\"https://www.google.com/search?kgmid=/g/11csrrqr2z\"]},{\"@type\":\"Thing\",\"description\":\"language model application development framework\",\"name\":\"LangChain\",\"sameAs\":[\"https://en.wikipedia.org/wiki/LangChain\",\"https://www.wikidata.org/wiki/Q117340550\"]},{\"@type\":\"Thing\",\"description\":\"hosting service for software projects using Git\",\"name\":\"GitHub\",\"sameAs\":[\"https://en.wikipedia.org/wiki/GitHub\",\"https://www.wikidata.org/wiki/Q364\",\"https://www.google.com/search?kgmid=/m/04g0kcw\"]},{\"@type\":\"Thing\",\"description\":\"protocol for applications to provide context to LLMs\",\"name\":\"Model Context Protocol\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Model_Context_Protocol\",\"https://www.wikidata.org/wiki/Q133436854\",\"https://www.google.com/search?kgmid=/g/11x5hnm0vb\"]},{\"@type\":\"Thing\",\"description\":\"software interface between computers and/or programs\",\"name\":\"API\",\"sameAs\":[\"https://en.wikipedia.org/wiki/API\",\"https://www.wikidata.org/wiki/Q165194\",\"https://www.google.com/search?kgmid=/m/0z5n\"]},{\"@type\":\"Thing\",\"description\":\"permissive free software license\",\"name\":\"MIT License\",\"sameAs\":[\"https://en.wikipedia.org/wiki/MIT_License\",\"https://www.wikidata.org/wiki/Q334661\",\"https://www.google.com/search?kgmid=/m/04vpm\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology corporation\",\"name\":\"Microsoft\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Microsoft\",\"https://www.wikidata.org/wiki/Q2283\",\"https://www.google.com/search?kgmid=/m/04sv4\"]},{\"@type\":\"Thing\",\"description\":\"general-purpose programming language\",\"name\":\"Python\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Python_(programming_language)\",\"https://www.wikidata.org/wiki/Q28865\",\"https://www.google.com/search?kgmid=/m/05z1_\"]},{\"@type\":\"Thing\",\"description\":\"open-source Column-oriented DBMS (columnar database management system) for online analytical processing (OLAP)\",\"name\":\"ClickHouse\",\"sameAs\":[\"https://en.wikipedia.org/wiki/ClickHouse\",\"https://www.wikidata.org/wiki/Q27825826\",\"https://www.google.com/search?kgmid=/g/11c1x3wdfw\"]},{\"@type\":\"Thing\",\"description\":\"software that anyone is free to use and redistribute in its current state with a permissive licence giving a libre access to its original source code (but not necessarily to modify it)\",\"name\":\"Open-source software\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Open-source_software\",\"https://www.wikidata.org/wiki/Q1130645\",\"https://www.google.com/search?kgmid=/m/01pjyj\"]},{\"@type\":\"Thing\",\"description\":\"software to manage containers on a server-cluster\",\"name\":\"Kubernetes\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Kubernetes\",\"https://www.wikidata.org/wiki/Q22661306\",\"https://www.google.com/search?kgmid=/g/11b7lxp79d\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"langsmith\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q132393290\"]},{\"@type\":\"Thing\",\"description\":\"American multinational technology company, a subsidiary of Alphabet Inc.\",\"name\":\"Google\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Google\",\"https://www.wikidata.org/wiki/Q95\",\"https://www.google.com/search?kgmid=/m/045c7b\"]},{\"@type\":\"Thing\",\"description\":\"creation or optimization of a prompt to be given to an artificial intelligence model\",\"name\":\"Prompt engineering\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Prompt_engineering\",\"https://www.wikidata.org/wiki/Q108941486\",\"https://www.google.com/search?kgmid=/g/11p6kpgt_n\"]},{\"@type\":\"Thing\",\"description\":\"American artificial intelligence software company\",\"name\":\"Braintrust\",\"sameAs\":[\"https://en.wikipedia.org/wiki/Braintrust\",\"https://www.wikidata.org/wiki/Q141164091\"]},{\"@type\":\"Thing\",\"description\":\"Python library\",\"name\":\"mlflow\",\"sameAs\":[\"https://www.wikidata.org/wiki/Q107381745\"]}],\"name\":\"mcpd\",\"url\":\"https://mcpd.sh/\"}]}"
tags:
  - sso
  - llm observability
  - scim
  - openid connect
  - audit log
  - access control
title: "SSO for LLM observability: Roles, SCIM, audit log"
---

SSO for LLM observability means people sign in to the trace store through your identity provider, usually with OpenID Connect, and get a role that decides which prompts they can open. SCIM adds and removes them as they join and leave. An audit log records who read what.

You need it because traces hold customer prompts and completions. When an auditor asks who saw one, a shared API key can't answer. If you work alone, you can skip all of this on day one.

## How does the sign-in work?

![Illustration for What does SSO for LLM observability involve?](/blog/sso-llm-observability/image-1-53e6d7c31abf.webp)

[OpenID Connect](https://openid.net/specs/openid-connect-core-1_0.html) is "a simple identity layer on top of the OAuth 2.0 protocol." The tool sends your browser to the provider, gets back a one-time code, and trades it for an ID token: a signed statement of who signed in.

In practice you register an application with the provider, give it the tool's callback URL, and paste the client ID, client secret and issuer URL into the tool. The tool finds the rest in a [discovery document](https://openid.net/specs/openid-connect-discovery-1_0.html) at `/.well-known/openid-configuration`.

[Google](https://developers.google.com/identity/openid-connect/openid-connect), [Microsoft Entra ID](https://learn.microsoft.com/en-us/entra/identity-platform/v2-protocols-oidc), [Okta](https://developer.okta.com/docs/concepts/oauth-openid/) and [Auth0](https://auth0.com/docs/authenticate/protocols/openid-connect-protocol) all support it. GitHub goes through an [OAuth app](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps) instead.

Once the token is verified, the tool finds or creates the account and gives it a role in an organisation.

## Who gets a login and who gets an API key?

| | SSO login | API key | No keys set |
| --- | --- | --- | --- |
| Who it is for | A person | An agent or pipeline | A laptop |
| How it is issued | OpenID Connect sign-in at your identity provider | Created in the project | Nothing issued |
| What limits it | Role: viewer, member, admin, owner | The scope on the key | Nothing |
| What revokes it | Removal in your identity provider | Deleting the key | Setting a key |

A key pasted into a script stays after the person who pasted it leaves, so give each agent and pipeline its own key with one scope. [mcpd has six](https://mcpd.sh/docs/security): ingest, read, write, execute, worker and admin. An agent that reads traces through [`mcpd mcp`](https://mcpd.sh/docs/integrating) uses a read key.

A pipeline needs no identity work to start. Give it an ingest key and point its exporter at mcpd ([OpenTelemetry guide](https://mcpd.sh/docs/opentelemetry)):

```shell
export OTEL_EXPORTER_OTLP_ENDPOINT=https://api.mcpd.sh
export OTEL_EXPORTER_OTLP_PROTOCOL=http/json
```

## What does SCIM add?

A contractor finishes on Friday, and your identity provider disables their account the same day. With SSO alone, the trace store never hears about it. They can't sign in again, but their account, their role and any open session can outlive the contract.

With SCIM, the identity provider tells the tool. [RFC 7644](https://www.rfc-editor.org/rfc/rfc7644) describes it as "an HTTP-based protocol that makes managing identities in multi-domain scenarios easier to support via a standardized service", and [RFC 7643](https://www.rfc-editor.org/rfc/rfc7643) defines the user and group records. The provider creates a user when someone is assigned to the app, updates them when a name or group changes, and sets `active` to false when they leave.

You notice a missed creation at once, because the new hire can't open a run and files a ticket. A missed deactivation raises no error until an auditor asks who could still read a customer's prompt.

In [mcpd](https://mcpd.sh/docs/accounts), a SCIM deactivation ends the membership, the person's keys on the organisation's projects and their sessions. Groups can map to roles.

## How do you answer "who saw what"?

1. Decide what is stored. Redact sensitive fields [before the write](https://mcpd.sh/docs/privacy) (drop, mask, partial or keyed hash), so no role can expose what was never written. The [GenAI span conventions](https://opentelemetry.io/docs/specs/semconv/gen-ai/gen-ai-spans/) mark `gen_ai.input.messages` and `gen_ai.output.messages` as "Opt-In". Those are the attributes your roles end up protecting.
2. Set retention to the shortest window that covers your debugging.
3. Give each person the lowest role that fits their job. Anyone who can search can read.
4. Read the audit log. mcpd's records which key opened a stored payload, every deletion, and each change to members, roles and keys. Changes carry the acting person's email. To see a person on reads made with a key, have your ingress pass their identity, as the [security docs](https://mcpd.sh/docs/security) describe.

## Which tier has it?

As of December 2026:

| Tool | SSO | SCIM and audit log |
| --- | --- | --- |
| Langfuse Cloud | Pro ($199) plus the $300 Teams add-on | Enterprise ($2,499) |
| mcpd hosted | Scale ($399) | Scale ($399) |
| mcpd self-hosted | Included, free | Included, free |

LangSmith and Helicone sell single sign-on on their Enterprise plans.

mcpd is one binary under Apache-2.0. On your own cluster, start it with `--accounts` and you get organisations, OIDC, SCIM, quotas and the audit log, with no licence key. Traces stay in your SQLite file, Postgres or ClickHouse. The hosted version runs the same code, with single sign-on, SCIM and the audit log from the Scale plan up.

[LangWatch](https://langwatch.ai/blog/top-10-llm-observability-tools-complete-guide-for-2026) describes its product as running "self-hosted or hybrid". For it and Arize Phoenix, read the vendor's own docs.

## What should you ask a vendor?

1. Which login protocol does it support, and does that match your identity provider?
2. Is deprovisioning automatic, through SCIM?
3. How many roles are there, and what can each one read? With a single "user" role, every account can open every prompt.
4. Do API keys have scopes? A pipeline that runs on a person's credentials breaks the day they leave.
5. Does the audit log show who opened which run? Ask to see an entry.
6. Is redaction applied before storage, and is retention set in days?
7. Where do traces live, and can you move them? An mcpd daemon can [forward them as OTLP](https://mcpd.sh/docs/forwarding).
8. Which tier holds each feature?

## Frequently asked questions

### Do I need SSO for LLM observability?

Once more than a handful of people can open traces, yes. A shared API key can't tell you which person used it. Working alone, you can start without it.

### Does SSO replace API keys?

No. People sign in with SSO, and agents and pipelines use [API keys](https://mcpd.sh/docs/security) with one scope each.

### Does mcpd charge for SSO?

Not when you self-host: [accounts, OIDC SSO, SCIM](https://mcpd.sh/docs/accounts), quotas and the audit log are settings on the free Apache-2.0 binary. On the hosted version, SSO, SCIM and the audit log start with the Scale plan, at $399 a month.

### Can I use GitHub as the identity provider?

Yes, through an OAuth app. Google, Microsoft Entra ID, Okta and Auth0 connect as OpenID Connect providers.

### What does SCIM add on top of SSO?

Your identity provider creates and deactivates accounts in the tool, so a leaver loses access without anyone editing the trace store.

## Where to start

Get a trace in with the [quickstart](https://mcpd.sh/docs/quickstart) before you touch identity settings. When more people need to read traces, list them, give each a role, and register an OIDC application. Turn on SCIM next, then check that the audit log can answer "who opened this run?".

## Sources

[Accounts · mcpd](https://mcpd.sh/docs/accounts) · [Security · mcpd](https://mcpd.sh/docs/security) · [RFC 7644: System for Cross-domain Identity Management…](https://www.rfc-editor.org/rfc/rfc7644) · [RFC 7643: System for Cross-domain Identity Management: Core…](https://www.rfc-editor.org/rfc/rfc7643) · [Privacy · mcpd](https://mcpd.sh/docs/privacy) · [OpenID Connect Core 1.0](https://openid.net/specs/openid-connect-core-1_0.html) · [OpenID Connect Discovery 1.0](https://openid.net/specs/openid-connect-discovery-1_0.html) · [OpenID Connect | Google Identity](https://developers.google.com/identity/openid-connect/openid-connect).
