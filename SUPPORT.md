# Support

This page covers a daemon that you run yourself. The
[paid plans](https://mcpd.sh/pricing) of the hosted version come with answers by
email, sent from the address on your account to hi@mcpd.sh.

## Start here

| You want | Go to |
| --- | --- |
| To get mcpd running | [The quickstart](https://mcpd.sh/docs/quickstart) |
| What a field means | [The data model reference](https://mcpd.sh/docs/reference/data-model) |
| A flag, a key, or a storage backend | [Configuration](https://mcpd.sh/docs/configuration) |
| To run it for other people | [Deploy](https://mcpd.sh/deploy) |
| To change the code | [`CONTRIBUTING.md`](CONTRIBUTING.md) and [`AGENTS.md`](AGENTS.md) |

## Where to ask

Open an issue at <https://github.com/loruorg/mcpd/issues> for a bug, a feature
request or a question about using mcpd. Search the closed ones first, and say in
the title when it is a question. There is no separate forum.

Never report a security issue in public. Follow [`SECURITY.md`](SECURITY.md) and
email hi@mcpd.sh.

Email hi@mcpd.sh for anything else: conduct (see
[`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md)), licensing or the contributor
agreement.

## What to put in a bug report

The daemon prints the configuration an invocation resolved to:

```shell
mcpd config
```

Paste that, with any secret removed, along with:

- the version, from `mcpd --version`, or the image tag,
- the storage backend: the embedded file, Postgres, or ClickHouse,
- the SDK and language version, if a signal arrived wrong or not at all,
- what you expected, and what happened instead,
- the smallest way to reproduce it.

Two checks narrow a report down fast:

1. Does it reproduce with demo data? `mcpd demo --data /tmp/mcpd-bug.db`
   starts a daemon with a sample run in it.
2. Does it reproduce on the embedded store? If yes, the storage backend is not
   the cause.

If mcpd rejected something you sent, include the request and the exact error
text.

## Deprecation, and the support window

The support window is the latest release. Fixes, including security fixes, land
on `main` and ship in the next release. There are no maintained older branches
and no long-term-support line; the remediation for any advisory is to upgrade.

A breaking change to the wire contract is announced before it lands. The wire
contract is `spec/mcpd.spec.json`: the HTTP API and every generated SDK type, in
six languages. Removing or renaming an endpoint or a field, or changing what an
existing value means, is a breaking change. Adding a field, an endpoint or an
enum value is not, and carries no notice.

Before 1.0 the minimum notice is one minor release and 30 days, whichever is
longer. The release that announces the change keeps the old behaviour working and
marks it as deprecated in `CHANGELOG.md`, in the reference documentation and,
where the SDKs can, in a deprecation warning. A later release removes it. The
daemon's flags follow the same rule: an old flag keeps working for the notice
period and says what replaced it.

After 1.0, a breaking wire-contract change is a major version, and the notice
becomes one minor release and 90 days.

## What is not supported

- Older releases.
- Private debugging of a deployment you run yourself. Ask in an issue. We cannot
  read your logs for you.

## Response times

These are aims, not commitments. There is no rota.

| Kind | Aim |
| --- | --- |
| Security report | Acknowledged within 3 working days |
| Issue | Triaged within 10 working days |
| Pull request | A first response within 5 working days |

If a thread has gone quiet past that, post a reminder on it.

## Escalation

Email the maintainers at **hi@mcpd.sh**, with "escalation" and the issue number
in the subject so it is not read as a duplicate. There is no phone number and
nobody on call, and the aims above are the response times that mailbox works to.

If your organisation needs more than an aim, write to the same address. The
alternatives are a second organisation with commit rights or an escrow
arrangement.
