/**
 * Structured data that more than one page prints.
 *
 * The organisation, the site and the software are one node each, named by
 * `@id`, so every page points at the same three things.
 */
import { LANGUAGES, SITE } from '@/lib/site'

export const ORG_ID = `${SITE.url}/#organization`
export const SITE_ID = `${SITE.url}/#website`
export const SOFTWARE_ID = `${SITE.url}/#software`

/** One step of a breadcrumb trail. `path` starts with a slash, locale prefix included. */
export interface Crumb {
  name: string
  path: string
}

export const absolute = (path: string) => (path === '/' ? SITE.url : new URL(path, SITE.url).href)

/** JSON for a `<script type="application/ld+json">`, with `<` escaped so no title can end the element early. */
export const jsonLd = (value: unknown) => JSON.stringify(value).replace(/</g, '\\u003c')

export const organization = {
  '@type': 'Organization',
  '@id': ORG_ID,
  name: SITE.name,
  legalName: 'Internet Technology Services LLC',
  url: SITE.url,
  logo: { '@type': 'ImageObject', url: `${SITE.url}/og/logo.png`, width: 512, height: 512 },
  description: SITE.description,
  email: 'hi@mcpd.sh',
  sameAs: [
    SITE.repo,
    'https://www.npmjs.com/package/mcpd-sdk',
    'https://pypi.org/project/mcpd-sdk/',
    'https://crates.io/crates/mcpd-sdk',
    'https://hex.pm/packages/mcpd',
  ],
}

export const website = {
  '@type': 'WebSite',
  '@id': SITE_ID,
  name: SITE.name,
  url: SITE.url,
  description: SITE.description,
  publisher: { '@id': ORG_ID },
}

/** Only claims that are true: no rating and no review, because none exists. */
export const software = {
  '@type': 'SoftwareApplication',
  '@id': SOFTWARE_ID,
  name: SITE.name,
  description: SITE.description,
  applicationCategory: 'DeveloperApplication',
  operatingSystem: 'Linux, macOS, Docker, Kubernetes',
  url: SITE.url,
  image: `${SITE.url}/og/default.png`,
  license: `https://spdx.org/licenses/${SITE.licence}.html`,
  publisher: { '@id': ORG_ID },
  featureList: [
    'Traces of every model call, tool call and retrieval, with prompt, answer, tokens and cost',
    'OpenTelemetry over HTTP and gRPC, Zipkin and Jaeger',
    `SDKs for ${LANGUAGES.filter((l) => l.id !== 'curl').map((l) => l.label).join(', ')}`,
    'Scorers, a model as judge, datasets and experiments',
    'Monitors with alerts to Slack, PagerDuty, email or a webhook',
    'Durable workflows with retries, timers, waits and schedules',
  ],
}

/** The software as the home page prints it: free to host yourself. */
export const softwareHome = {
  ...software,
  offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD', url: `${SITE.url}/pricing` },
}

export function breadcrumbs(trail: Crumb[]) {
  return {
    '@type': 'BreadcrumbList',
    itemListElement: [{ name: SITE.name, path: '/' }, ...trail].map((c, i) => ({
      '@type': 'ListItem',
      position: i + 1,
      name: c.name,
      item: absolute(c.path),
    })),
  }
}

export function faqPage(faq: readonly { q: string; a: string }[]) {
  return {
    '@type': 'FAQPage',
    mainEntity: faq.map((f) => ({
      '@type': 'Question',
      name: f.q,
      acceptedAnswer: { '@type': 'Answer', text: f.a },
    })),
  }
}

/** One document from several nodes. */
export const graph = (...nodes: object[]) => jsonLd({ '@context': 'https://schema.org', '@graph': nodes })
