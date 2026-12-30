/**
 * /llms.txt: what mcpd is, for a model that reads one file about it.
 *
 * Built from the same sources as the pages, so a new document or price is in
 * it with the next deploy. Every link goes to a page's Markdown copy. The long
 * lists (articles, guides, comparisons) stay on the copies of their index
 * pages, so this file is short enough to read in one piece.
 */
import type { APIRoute } from 'astro'
import { copyPath } from '../../worker/paths'
import { absolute } from '@/lib/blog'
import { ALTERNATIVE_PAGES } from '@/lib/alternatives'
import { RIVALS } from '@/lib/compare'
import { DOCS } from '@/lib/docs'
import { KEY_FACTS } from '@/lib/facts'
import { integrationGroups, integrationPath } from '@/lib/integrations'
import { dollars, EVENT_RULE, number, PLANS } from '@/lib/plans'
import { LANGUAGES, SITE } from '@/lib/site'
import { USE_CASES, useCasePath } from '@/lib/use-cases'

const link = (title: string, path: string, text: string) => `- [${title}](${absolute(copyPath(path))}): ${text}`

export const GET: APIRoute = () => {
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
    `> ${KEY_FACTS[0]![1]} For teams that ship agents and need to see why a run went wrong, what it cost and whether a new version is better.`,
    '',
    ...KEY_FACTS.slice(1).map(([label, text]) => `- ${label}: ${text}`),
    `- SDKs: ${sdks.join(', ')}. Each records traces and serves workflow steps from your own process.`,
    `- API: https://api.mcpd.sh, or port ${SITE.port} of your own daemon. The MCP server is at /mcp on the same address.`,
    `- Made by Internet Technology Services LLC. Source, ${SITE.licence}: ${SITE.repo}. Contact: hi@mcpd.sh.`,
    '',
    'Every page has a Markdown copy at its address plus ".md". A request with "Accept: text/markdown" gets it too.',
    '',
    '## Start here',
    '',
    link('mcpd for coding agents', '/docs/agents', 'install, connect and check mcpd from a shell, with no question to answer.'),
    link('Quickstart', '/docs/quickstart', 'a daemon running and a first trace.'),
    link('Pricing', '/pricing', 'the plans, what counts as an event, and worked examples.'),
    link('HTTP API', '/docs/reference/api', 'every endpoint, one copy for each group.'),
    link('Data model', '/docs/reference/data-model', 'every field of every signal.'),
    `- [OpenAPI](${SITE.repo.replace('github.com', 'raw.githubusercontent.com')}/main/spec/openapi.json): the same API as one JSON document.`,
    '',
    '## Hosted plans',
    '',
    ...plans,
    '',
    EVENT_RULE,
    ...DOCS.filter((s) => s.legend !== 'Reference').flatMap((s) => [
      '',
      `## ${s.legend}`,
      '',
      ...s.entries.filter((e) => e.href !== '/docs/quickstart' && e.href !== '/docs/agents').map((e) => link(e.title, e.href, e.blurb)),
    ]),
    ...integrationGroups().flatMap((g) => ['', `## Integrations: ${g.label.toLowerCase()}`, '', ...g.entries.map((i) => link(i.name, integrationPath(i.slug), i.blurb))]),
    '',
    '## Use cases',
    '',
    ...USE_CASES.map((u) => link(u.name, useCasePath(u.slug), u.description)),
    '',
    '## More',
    '',
    ...ALTERNATIVE_PAGES.map((a) => link(`${RIVALS.find((r) => r.slug === a.slug)!.name} alternatives`, `/alternatives/${a.slug}`, 'which tool fits which need, and when to stay.')),
    link('Model prices', '/llm-pricing', 'the price of each model that mcpd prices a call with.'),
    link('Templates', '/templates', 'files to copy: a judge prompt, a dataset, a CI workflow, alert rules, a Collector config and a Compose file.'),
    link('Tools', '/tools', 'an LLM cost calculator and a checker for OpenTelemetry spans.'),
    link('Glossary', '/glossary', 'the words of agent observability, each in a few sentences.'),
    link('Comparisons', '/compare', 'mcpd beside other tools, with prices, limits and when the other one fits better.'),
    link('Blog', '/blog', 'articles about tracing, evaluating and running agents.'),
    link('About', '/about', 'who makes mcpd.'),
    link('Terms of service', '/terms', 'the agreement for the hosted service.'),
    link('Privacy policy', '/privacy', 'what the hosted service stores, why and for how long.'),
    '',
  ].join('\n')
  return new Response(body, { headers: { 'Content-Type': 'text/plain; charset=utf-8' } })
}
