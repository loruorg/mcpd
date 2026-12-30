/**
 * What the site answers to a reader that is not a browser, and what a wrong
 * address answers to everyone.
 *
 * A client that asks for text/markdown gets the page's Markdown copy, which
 * `scripts/markdown.mjs` makes in the build. A wrong address that names one
 * page is sent to it. Any other gets the closest pages: in the 404 page, or as
 * Markdown for a client that does not ask for HTML, as curl and most agents do.
 */
import { copyPath, pageOf } from './paths.ts'
import { REDIRECTS } from './redirects.ts'

export interface Assets {
  fetch(request: Request): Promise<Response>
}

/** One page of a pages.json. */
export interface Page {
  route: string
  title: string
  description: string
}

const MOST = 10
/** Where 404.html leaves room for the list. */
const SLOT = '<div id="closest"></div>'
const LANGUAGES = new Set(['en', 'fr', 'es', 'zh', 'ja', 'ko', 'it', 'tr', 'pt'])
/** Words that most addresses have, so they say nothing about the page. */
const COMMON = new Set(['docs', 'doc', 'blog', 'guides', 'guide', 'mcpd', 'page', 'index', 'md', 'html', 'a', 'an', 'the', 'and', 'or', 'of', 'in', 'is', 'to', 'for', 'with', 'how', 'what', 'your'])

const words = (text: string): string[] => [
  ...new Set(text.toLowerCase().split(/[^\p{L}\p{N}]+/u).filter((w) => w && !COMMON.has(w))),
]
const accepts = (request: Request, type: string): boolean => (request.headers.get('accept') ?? '').includes(type)

/** The answer for this reader. `response` is the answer of the static files. */
export async function forReader(request: Request, response: Response, assets: Assets): Promise<Response> {
  const url = new URL(request.url)
  if (/^\/(?:v1|mcp)(?:\/|$)/.test(url.pathname)) return wrongHost(url)
  if (request.method !== 'GET' && request.method !== 'HEAD') return response
  // The asset layer moves `/page.html` and `/page/` with a 307. The short
  // address is the page's own for good, so say so.
  if (response.status === 307) return new Response(null, { status: 308, headers: response.headers })
  if (response.status === 404) return missing(request, response, url, assets)
  if (response.status !== 200) return response
  if (url.pathname.endsWith('.md')) {
    return withHeaders(response, { ...MARKDOWN, link: canonical(url, await pageWith(url, assets)) })
  }
  if (!(response.headers.get('content-type') ?? '').startsWith('text/html')) return response
  if (accepts(request, 'text/markdown')) {
    const copy = await assets.fetch(new Request(new URL(copyPath(url.pathname), url), { method: request.method }))
    if (copy.ok) return withHeaders(copy, { ...MARKDOWN, link: canonical(url, url.pathname), vary: 'Accept' })
  }
  return withHeaders(response, { vary: 'Accept' })
}

const exists = async (route: string, url: URL, assets: Assets): Promise<boolean> =>
  (await assets.fetch(new Request(new URL(route, url), { method: 'HEAD' }))).ok

/** The asset layer names no charset for Markdown, and a browser then guesses one. */
const MARKDOWN = { 'content-type': 'text/markdown; charset=utf-8' }

/** The page that has what a copy says. A long page has a copy for each section, below its address. */
async function pageWith(url: URL, assets: Assets): Promise<string> {
  let route = pageOf(url.pathname)
  while (route.lastIndexOf('/') > 0 && !(await exists(route, url, assets))) route = route.slice(0, route.lastIndexOf('/'))
  return route
}

/** The API and the MCP server have a host of their own. */
function wrongHost(url: URL): Response {
  const message = `the API is at https://api.mcpd.sh, or at the address of your own daemon: send this request to https://api.mcpd.sh${url.pathname}. Guide: ${url.origin}/docs/agents.md`
  return Response.json({ error: 'not_found', message }, { status: 404, headers: { 'cache-control': 'no-store' } })
}

const canonical = (url: URL, route: string): string => `<${url.origin}${route}>; rel="canonical"`

function withHeaders(response: Response, add: Record<string, string>): Response {
  const headers = new Headers(response.headers)
  for (const [name, value] of Object.entries(add)) headers.set(name, value)
  return new Response(response.body, { status: response.status, headers })
}

const moved = (location: string): Response =>
  // For a day only: a page can come to this address later. The text is for a
  // client that does not follow a redirect, as curl does by default.
  new Response(`This page is at ${location.startsWith('/') ? 'https://mcpd.sh' : ''}${location}\n`, {
    status: 301,
    headers: { location, 'content-type': 'text/plain; charset=utf-8', 'cache-control': 'public, max-age=86400' },
  })

/** `/fr/docs/x` as `fr` and `/docs/x`. */
function splitLanguage(route: string): [string, string] {
  const first = route.split('/')[1] ?? ''
  return LANGUAGES.has(first) ? [`/${first}`, route.slice(first.length + 1) || '/'] : ['', route]
}

async function missing(request: Request, response: Response, url: URL, assets: Assets): Promise<Response> {
  const markdown = url.pathname.endsWith('.md')
  const route = pageOf(url.pathname).replace(/\.html?$/, '').replace(/(.)\/+$/, '$1').replace(/(.)\/index$/, '$1')
  if (route !== pageOf(url.pathname) && (await exists(route, url, assets))) return moved((markdown ? copyPath(route) : route) + url.search)
  // English has no prefix, and some pages are only in English.
  const [language, plain] = splitLanguage(route)
  if (language && (await exists(plain, url, assets))) return moved((markdown ? copyPath(plain) : plain) + url.search)

  const known = REDIRECTS[plain.toLowerCase()]
  const toKnown = known && moved((markdown && /^\/[^#.]*$/.test(known) && known !== '/app' ? copyPath(known) : known) + url.search)
  // A missing image or script is like no page.
  if (/\.(?!(?:md|html?)$)\w+$/.test(url.pathname)) {
    if (toKnown) return toKnown
    if (accepts(request, 'text/html') || request.method === 'HEAD') return response
    return new Response(`There is no file at ${url.pathname}. Every page is in ${url.origin}/llms.txt\n`, {
      status: 404,
      headers: { 'content-type': 'text/plain; charset=utf-8', 'cache-control': 'no-store' },
    })
  }

  // The address of a section's copy without its ".md": the section on its page.
  if (!markdown && (await exists(copyPath(route), url, assets))) {
    return moved(`${await pageWith(new URL(copyPath(route), url), assets)}${url.search}#${lastPart(route)}`)
  }

  const read = async (prefix: string): Promise<Page[]> => {
    const list = await assets.fetch(new Request(new URL(`${prefix}/pages.json`, url)))
    return list.ok ? ((await list.json()) as Page[]) : []
  }
  // English after the reader's language: the blog and the guides are only there.
  const pages = language && language !== '/en' ? [...(await read(language)), ...(await read(''))] : await read('')

  // A page of the product, then the list, then a post that has these words.
  const post = (p: Page) => /\/blog\//.test(p.route)
  const same = sameWords(route, pages.filter((p) => !post(p)))
  if (!same && toKnown) return toKnown
  const found = same ?? sameWords(route, pages.filter(post))
  if (found) return moved((markdown ? copyPath(found.route) : found.route) + url.search)

  const closest = rank(plain, pages)
  if (markdown || !accepts(request, 'text/html')) {
    const text = [
      '# Page not found',
      `There is no page at ${url.origin}${url.pathname} (status 404).`,
      ...(closest.length
        ? ['The closest pages:', closest.map((p) => `- [${p.title}](${url.origin}${copyPath(p.route)}): ${p.description}`).join('\n')]
        : []),
      `Every page: ${url.origin}/llms.txt. Using mcpd from a coding agent: ${url.origin}/docs/agents.md.`,
    ].join('\n\n')
    return new Response(request.method === 'HEAD' ? null : `${text}\n`, {
      status: 404,
      headers: { 'content-type': 'text/markdown; charset=utf-8', 'cache-control': 'no-store', vary: 'Accept' },
    })
  }
  if (!closest.length || request.method === 'HEAD') return response
  const page = withHeaders(response, { vary: 'Accept' })
  page.headers.delete('content-length')
  page.headers.delete('etag')
  const items = closest.map((p) => `<li><a class="link" href="${escape(p.route)}">${escape(p.title)}</a><p>${escape(p.description)}</p></li>`)
  const list = `<h2>Closest pages</h2><ul>${items.join('')}</ul>`
  return new Response((await response.text()).replace(SLOT, () => list), { status: 404, headers: page.headers })
}

const escape = (text: string): string => text.replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`)
const lastPart = (route: string): string => route.split('/').at(-1) ?? ''

/** The one page whose address ends in the same words, in any order and any folder. */
export function sameWords(route: string, pages: Page[]): Page | null {
  const key = (r: string) => words(lastPart(r)).map((w) => w.replace(/(..)s$/, '$1')).sort().join(' ')
  const asked = key(route)
  const found = asked ? pages.filter((p) => key(p.route) === asked) : []
  // The same page in the reader's language and in English is one page.
  const own = found.filter((p) => splitLanguage(p.route)[0] === splitLanguage(route)[0])
  const fit = own.length ? own : found
  return fit.length === 1 ? (fit[0] ?? null) : null
}

/** 1 for the same word, less for a shared beginning of four letters or more. */
function likeness(asked: string, word: string): number {
  if (asked === word) return 1
  let shared = 0
  while (shared < asked.length && asked[shared] === word[shared]) shared += 1
  return shared >= 4 ? shared / Math.max(asked.length, word.length) : 0
}

/** The pages whose address and title fit best. A word that few pages have counts more. */
export function rank(route: string, pages: Page[]): Page[] {
  const has = pages.map((p) => words(`${p.route} ${p.title}`))
  const asked = words(route).map((word) => {
    const fits = has.map((list) => Math.max(0, ...list.map((w) => likeness(word, w))))
    const many = fits.filter((f) => f > 0).length
    return { fits, weight: many ? Math.log(1 + pages.length / many) : 0 }
  })
  return pages
    .map((page, i) => ({
      page,
      // Of two equal answers, the shorter address says it more exactly.
      score: asked.reduce((sum, { fits, weight }) => sum + weight * (fits[i] ?? 0), 0) - (has[i]?.length ?? 0) / 1000,
    }))
    .filter(({ score }) => score > 0.3)
    .sort((a, b) => b.score - a.score)
    .slice(0, MOST)
    .map(({ page }) => page)
}
