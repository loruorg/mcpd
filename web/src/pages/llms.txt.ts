/**
 * /llms.txt: what mcpd is, for a model that reads one file about it.
 *
 * Built from the same sources as the pages, so a new document, post or price
 * is in it with the next deploy.
 */
import type { APIRoute } from 'astro'
import { allPosts, absolute, postPath } from '@/lib/blog'
import { CHECKED, OURS, RIVALS } from '@/lib/compare'
import { DOCS } from '@/lib/docs'
import { dollars, EVENT_RULE, number, PLANS } from '@/lib/plans'
import { LANGUAGES, SITE } from '@/lib/site'

const link = (title: string, path: string, text: string) => `- [${title}](${absolute(path)}): ${text}`

export const GET: APIRoute = async () => {
  const sdks = LANGUAGES.filter((l) => l.id !== 'curl').map((l) => l.label)
  const plans = PLANS.map((p) => {
    if (p.monthly_cents === null || p.events_included === null) return `- ${p.name}: price and limits by contract.`
    const more = p.overage_cents_per_million === null
      ? 'storing stops at the limit'
      : `${dollars(p.overage_cents_per_million)} for each million more`
    return `- ${p.name}: ${dollars(p.monthly_cents)} a month, ${number(p.events_included)} events, ${more}, data kept ${p.retention_days} days${p.sso ? ', single sign-on, SCIM and audit log' : ''}.`
  })
  const body = [
    `# ${SITE.name}`,
    '',
    `> ${SITE.name} is an open-source daemon for AI agents that records what they do (traces, logs, metrics, cost), evaluates it, and runs durable workflows. It is one static Rust binary under ${SITE.licence}, self-hosted or hosted at ${SITE.url}.`,
    '',
    '## Facts',
    '',
    '- Receives OpenTelemetry (OTLP over HTTP and gRPC), Zipkin and Jaeger, so an agent in any framework or language is recorded without a rewrite.',
    `- SDKs: ${sdks.join(', ')}. Each records traces and serves workflow steps from your own process.`,
    '- Is not a gateway or a proxy: model calls never pass through it.',
    '- Stores in SQLite, Postgres or ClickHouse.',
    '- Self-hosting has every feature, single sign-on, SCIM and the audit log included, with no licence key and no telemetry.',
    `- Made by Internet Technology Services LLC. Source: ${SITE.repo}. Contact: hi@mcpd.sh.`,
    '',
    '## Hosted plans',
    '',
    ...plans,
    '',
    EVENT_RULE,
    '',
    '## Main pages',
    '',
    link('Hosted', '/app', 'sign up and get a project key.'),
    link('Quickstart', '/docs/quickstart', 'a daemon running and a trace on screen in five minutes.'),
    link('Pricing', '/pricing', 'the plans, what counts as an event, and worked examples.'),
    link('About', '/about', 'who makes mcpd, and its key facts.'),
    link('API reference', '/docs/reference/api', 'every HTTP endpoint.'),
    link('Data model', '/docs/reference/data-model', 'every field of every signal.'),
    ...DOCS.flatMap((s) => ['', `## ${s.legend}`, '', ...s.entries.map((e) => link(e.title, e.href, e.blurb))]),
    '',
    `## Compared with other tools, checked ${CHECKED}`,
    '',
    `- mcpd: ${OURS.paid}. A million spans in a month cost ${OURS.million}. Licence: ${OURS.licence}.`,
    ...RIVALS.map((r) => link(`mcpd vs ${r.name}`, `/compare/${r.slug}`, r.answer)),
    '',
    '## Articles',
    '',
    ...(await allPosts()).map((p) => link(p.data.title, postPath(p.id), p.data.description)),
    '',
    '## Policies',
    '',
    link('Terms of service', '/terms', 'the agreement for the hosted service.'),
    link('Privacy policy', '/privacy', 'what the hosted service stores, why and for how long.'),
    '',
  ].join('\n')
  return new Response(body, { headers: { 'Content-Type': 'text/plain; charset=utf-8' } })
}
