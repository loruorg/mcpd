/** What the Worker of mcpd.sh answers to agents, and to a wrong address. */
import assert from 'node:assert/strict'
import { afterEach, mock, test } from 'node:test'
import worker from '../worker/index.ts'
import { type Page, rank } from '../worker/readers.ts'
import { REDIRECTS } from '../worker/redirects.ts'

const PAGES: Page[] = [
  { route: '/', title: 'mcpd', description: 'Home.' },
  { route: '/pricing', title: 'Pricing', description: 'The plans.' },
  { route: '/docs', title: 'Overview', description: 'What it does.' },
  { route: '/docs/quickstart', title: 'Quickstart', description: 'Start.' },
  { route: '/docs/sdks/python', title: 'Python', description: 'Sync & async.' },
  { route: '/blog/mcpd-github', title: 'mcpd on GitHub', description: 'A post.' },
  { route: '/docs/reference/api', title: 'HTTP API', description: 'Every endpoint.' },
  { route: '/blog/langfuse-self-hosted-vs-cloud', title: 'Langfuse self-hosted vs cloud', description: 'A post.' },
  { route: '/blog/langfuse-tracing-costs', title: 'What Langfuse tracing costs', description: 'A post.' },
]
const FRENCH: Page[] = [{ route: '/fr/docs/quickstart', title: 'Démarrage rapide', description: 'Démarrer.' }]
const html = (body: string) => () => new Response(body, { headers: { 'content-type': 'text/html' } })
const copy = (body: string) => () => new Response(body, { headers: { 'content-type': 'text/markdown; charset=utf-8' } })
const FILES: Record<string, () => Response> = {
  '/pages.json': () => Response.json(PAGES),
  '/fr/pages.json': () => Response.json(FRENCH),
  '/': html('<h1>mcpd</h1>'),
  '/index.md': copy('# mcpd'),
  '/pricing': html('<h1>Pricing</h1>'),
  '/pricing.md': copy('# Pricing'),
  '/docs': html('<h1>Overview</h1>'),
  '/docs.md': copy('# Overview'),
  '/docs/reference/api': html('<h1>HTTP API</h1>'),
  '/docs/reference/api/traces.md': copy('# HTTP API: Traces'),
  '/pricing/': () => new Response(null, { status: 307, headers: { location: '/pricing' } }),
}
const ASSETS = {
  fetch: async (request: Request) =>
    FILES[new URL(request.url).pathname]?.() ??
    new Response('<main><div id="closest"></div></main>', { status: 404, headers: { 'content-type': 'text/html' } }),
}

const BROWSER = 'text/html,application/xhtml+xml,*/*;q=0.8'
/** One request, and what went to Micaforge for it. */
async function read(path: string, { accept = '*/*', agent = 'test', method = 'GET', key = '' } = {}) {
  const sent: { site_id: number; agent_events: Record<string, unknown>[] }[] = []
  mock.method(globalThis, 'fetch', async (_: unknown, init?: RequestInit) => {
    const body = init?.body
    sent.push(JSON.parse(typeof body === 'string' ? body : new TextDecoder().decode(body as Uint8Array)))
    return new Response(null, { status: 202 })
  })
  const work: Promise<unknown>[] = []
  const response = await worker.fetch(
    new Request(`https://mcpd.sh${path}`, { method, headers: { accept, 'user-agent': agent } }),
    { ASSETS, MICAFORGE_INGEST_KEY: key },
    { waitUntil: (p) => work.push(p) },
  )
  await Promise.all(work)
  return { response, sent, text: response.body ? await response.text() : '' }
}

afterEach(() => mock.restoreAll())

test('a browser gets the page and an agent that asks for Markdown gets the copy', async () => {
  assert.equal((await read('/pricing', { accept: BROWSER })).text, '<h1>Pricing</h1>')
  const { response, text } = await read('/pricing', { accept: 'text/markdown, text/html;q=0.9' })
  assert.equal(text, '# Pricing')
  assert.equal(response.headers.get('vary'), 'Accept')
  assert.equal(response.headers.get('link'), '<https://mcpd.sh/pricing>; rel="canonical"')
  assert.equal((await read('/', { accept: 'text/markdown' })).text, '# mcpd')
})

test('a copy names its page, and a section of a long page names that page', async () => {
  const link = async (path: string) => (await read(path)).response.headers.get('link')
  assert.equal(await link('/index.md'), '<https://mcpd.sh/>; rel="canonical"')
  assert.equal(await link('/pricing.md'), '<https://mcpd.sh/pricing>; rel="canonical"')
  assert.equal(await link('/docs/reference/api/traces.md'), '<https://mcpd.sh/docs/reference/api>; rel="canonical"')
  const { response } = await read('/docs/reference/api/traces', { accept: BROWSER })
  assert.equal(response.headers.get('location'), '/docs/reference/api#traces')
})

test('a wrong address lists the closest pages', async () => {
  const { response, text } = await read('/docs/langfuse-hosting')
  assert.equal(response.status, 404)
  assert.match(text, /^# Page not found/)
  assert.match(text, /- \[Langfuse self-hosted vs cloud\]\(https:\/\/mcpd\.sh\/blog\/langfuse-self-hosted-vs-cloud\.md\): A post\./)
  assert.match(text, /llms\.txt/)
  const page = await read('/docs/langfuse-hosting', { accept: BROWSER })
  assert.equal(page.response.status, 404)
  assert.match(page.text, /<a class="link" href="\/blog\/langfuse-self-hosted-vs-cloud">/)
})

test('an address that means one page is sent to it', async () => {
  const to = async (path: string) => {
    const { response } = await read(path)
    return [response.status, response.headers.get('location')]
  }
  assert.deepEqual(await to('/docs/getting-started?ref=x'), [301, '/docs/quickstart?ref=x'])
  assert.deepEqual(await to('/docs/getting-started.md'), [301, '/docs/quickstart.md'])
  assert.deepEqual(await to('/python'), [301, '/docs/sdks/python'])
  assert.deepEqual(await to('/docs/pricing.md'), [301, '/pricing.md'])
  assert.deepEqual(await to('/fr/quickstart'), [301, '/fr/docs/quickstart'])
  assert.deepEqual(await to('/pricing/'), [308, '/pricing'])
  assert.deepEqual(await to('/it/pricing?ref=x'), [301, '/pricing?ref=x'])
  assert.deepEqual(await to('/en/pricing.md'), [301, '/pricing.md'])
  assert.deepEqual(await to('/en'), [301, '/'])
  assert.deepEqual(await to('/sitemap.xml'), [301, '/sitemap-index.xml'])
  assert.deepEqual(await to('/docs/sdk/pythons'), [301, '/docs/sdks/python'])
  assert.deepEqual(await to('/github'), [301, 'https://github.com/loruorg/mcpd'])
  assert.deepEqual(await to('/docs/openapi.json'), [301, '/openapi.json'])
  assert.deepEqual(await to('/docs/index.md'), [301, '/docs.md'])
  assert.equal((await read('/docs/getting-started')).text, 'This page is at https://mcpd.sh/docs/quickstart\n')
})

test('no redirect points at another redirect', () => {
  for (const [from, to] of Object.entries(REDIRECTS)) assert.ok(!(to in REDIRECTS), `${from} goes to ${to}, which moves again`)
})

test('an API request on this host is told where the API is', async () => {
  for (const [path, method] of [['/v1/api/traces', 'GET'], ['/mcp', 'POST']] as const) {
    const { response, text } = await read(path, { method })
    assert.equal(response.status, 404)
    assert.match(JSON.parse(text).message, new RegExp(`https://api\\.mcpd\\.sh${path}`))
  }
})

test('a missing file is a plain 404, and an address like no page has no list', async () => {
  assert.match((await read('/logo.png', { accept: BROWSER })).text, /id="closest"/)
  const { response, text } = await read('/.well-known/mcp.json')
  assert.equal(response.status, 404)
  assert.match(text, /^There is no file at \/\.well-known\/mcp\.json\./)
  assert.deepEqual(rank('/wp-login', PAGES), [])
})

test('the read of an agent is counted without its query, and a person is not', async () => {
  const { sent } = await read('/pricing?email=a@b.c', { agent: 'GPTBot/1.2', key: 'k' })
  assert.equal(sent.length, 1)
  assert.equal(sent[0]!.site_id, 59)
  assert.equal(sent[0]!.agent_events[0]!.pathname, '/pricing')
  assert.ok(!JSON.stringify(sent).includes('a@b.c'))
  assert.equal((await read('/pricing', { agent: 'Mozilla/5.0 Safari/605', key: 'k' })).sent.length, 0)
  assert.equal((await read('/pricing', { agent: 'GPTBot/1.2' })).sent.length, 0)
})
