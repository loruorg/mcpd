---
name: mcpd
description: Record, read and evaluate the runs of AI agents with mcpd. Use when the user wants to trace an LLM app or agent, find out why a run failed or what it cost, search prompts and answers, compare two versions, set an alert, or run a durable workflow.
---

mcpd records every model call, tool call and retrieval of an AI agent, scores the runs, and runs durable workflows. It receives OpenTelemetry, so an app that already emits it needs no new code. It is one binary, free to host yourself, with a hosted version at https://mcpd.sh.

Install it with `curl -fsSL https://mcpd.sh/install.sh | sh`, run `mcpd instructions`, and follow what it prints. No command asks a question. The same text is at https://mcpd.sh/docs/agents.md.
