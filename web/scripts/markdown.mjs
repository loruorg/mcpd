/**
 * The Markdown copy of every page, at its address plus ".md".
 *
 * Runs on the finished build, so no page is left out and no copy can say
 * something its page does not. The copy is the page's <main> without its
 * navigation, controls and figures. `web/worker/readers.ts` serves the copies,
 * and reads `pages.json`, one list for each language, to answer a wrong address.
 *
 * The two reference pages are longer than an agent reads in one piece. Their
 * copies are an index, and each section has a copy of its own.
 *
 *   node scripts/markdown.mjs [dist]
 */
import fs from 'node:fs'
import path from 'node:path'
import { select, selectAll } from 'hast-util-select'
import rehypeParse from 'rehype-parse'
import rehypeRemark from 'rehype-remark'
import remarkGfm from 'remark-gfm'
import remarkStringify from 'remark-stringify'
import { unified } from 'unified'
import { LOCALE_CODES } from '../src/lib/locales.ts'
import { copyPath } from '../worker/paths.ts'

export const ORIGIN = 'https://mcpd.sh'

/** Many agents cut a page they fetch at about this size. */
export const MAX_BYTES = 50 * 1024

const NOT_CONTENT = '[data-md=skip], [aria-hidden=true], .sr-only, script, style, svg, canvas, form, button, nav, aside, img'

/** Elements that start on a line of their own. A link keeps no space inside either. */
const BLOCK = new Set(['a', 'article', 'blockquote', 'dd', 'details', 'div', 'dl', 'dt', 'figcaption', 'figure', 'footer', 'h1', 'h2', 'h3', 'h4', 'h5', 'h6', 'header', 'hr', 'li', 'main', 'ol', 'p', 'pre', 'section', 'summary', 'table', 'tbody', 'td', 'th', 'thead', 'tr', 'ul'])

const text = (node) => node.value ?? (node.children ?? []).map(text).join('')
const squash = (s) => s.replace(/\s+/g, ' ').trim()
const paragraph = (value) => ({ type: 'paragraph', children: [{ type: 'text', value }] })
const code = (lang, value) => ({ type: 'code', lang, value: value.replace(/\s+$/, '') })

/** A terminal session: one line of the recording is one element. */
const session = (node) => code('console', selectAll('.mcpd-line', node).map(text).join('\n'))

/** A command with its alternatives, which the page swaps into one well. */
function command(node) {
  const label = select('.legend', node)
  const first = select('[data-command-text]', node).properties.dataCommandText
  const options = selectAll('[data-command-alt]', node)
  const blocks = options.length
    ? options.flatMap((o) => [paragraph(`${squash(text(select('span', o)))}:`), code('sh', o.properties.dataCommandAlt)])
    : [code('sh', first)]
  return label ? [paragraph(`${squash(text(label))}:`), ...blocks] : blocks
}

/** A sample in several languages: the page shows one, the copy has them all. */
function samples(node) {
  const names = selectAll('[role=tab]', node).map((t) => squash(text(t)))
  const panels = selectAll('[data-panel]', node)
  return panels.flatMap((p, i) => {
    const pre = select('pre', p)
    const block = code(pre.properties.dataLanguage, text(pre))
    return panels.length > 1 ? [paragraph(`${names[i]}:`), block] : [block]
  })
}

const holds = (node, test) => node.children?.some((c) => c.type === 'element' && test(c)) ?? false
const isFigure = (node) => node.properties?.className?.includes('fig')

/** A drawing says in its caption what it shows, so the sentence before it does not end in nothing. */
function figure(node) {
  if (select('.mcpd-line', node)) return session(node)
  const rows = selectAll('.wf-row', node)
  if (rows.length) {
    // A run as a tree: each step with its place, its outcome and its time.
    const line = (row) => {
      const [name, ...rest] = selectAll('.data', row).map((d) => squash(text(d))).filter(Boolean)
      const depth = Math.round(parseFloat(/padding-left:([\d.]+)rem/.exec(select('span', row)?.properties.style ?? '')?.[1] ?? 0) / 0.85)
      return `${'  '.repeat(depth)}${name}  ${rest.join('  ')}`
    }
    return code('text', rows.map(line).join('\n'))
  }
  const caption = squash(text(select('figcaption', node) ?? {}))
  return caption ? paragraph(`Figure: ${caption}`) : undefined
}

const handlers = {
  span(state, node) {
    return node.properties.className?.includes('data') ? { type: 'inlineCode', value: squash(text(node)) } : state.all(node)
  },
  div(state, node) {
    if (node.properties.className?.includes('endpoint')) {
      return { type: 'paragraph', children: [{ type: 'inlineCode', value: node.children.map(text).join(' ') }] }
    }
    if (isFigure(node)) return figure(node)
    if (node.properties.dataCodeSwitcher !== undefined) return samples(node)
    if (holds(node, (c) => c.properties.dataCommand !== undefined)) return command(node)
    return state.all(node)
  },
  figure(state, node) {
    return isFigure(node) ? figure(node) : state.all(node)
  },
  pre(state, node) {
    return code(node.properties.dataLanguage, text(node))
  },
  /** Questions become headings, so each has an address. Facts become a list. */
  dl(state, node) {
    const values = selectAll('dd', node)
    const terms = selectAll('dt', node).map((dt, i) => [squash(text(dt)), values[i]])
    if (terms.every(([term]) => /[?？]$/.test(term))) {
      return terms.flatMap(([term, value]) => [
        { type: 'heading', depth: 3, children: [{ type: 'text', value: term }] },
        ...state.toFlow(state.all(value)),
      ])
    }
    const children = terms.map(([term, value]) => {
      const [first, ...rest] = state.toFlow(state.all(value))
      const label = { type: 'text', value: `${term}: ` }
      const start = first?.type === 'paragraph' ? [{ ...first, children: [label, ...first.children] }] : [paragraph(`${term}:`), first]
      return { type: 'listItem', spread: false, children: [...start, ...rest].filter(Boolean) }
    })
    return { type: 'list', ordered: false, spread: false, children }
  },
}

const parser = unified().use(rehypeParse)
const writer = unified()
  .use(rehypeRemark, { handlers })
  // Padded columns double the size of the reference tables.
  .use(remarkGfm, { tablePipeAlign: false })
  .use(remarkStringify, { bullet: '-', rule: '-', emphasis: '*' })

const isBlock = (node) => node?.type === 'element' && BLOCK.has(node.tagName) && node.tagName !== 'a'

/** Removes a side's white space, through the inline elements at that side. */
function trimSide(node, side) {
  const at = side === 'start' ? 0 : -1
  for (let last = node.children?.at(at); last; last = node.children.at(at)) {
    if (last.type === 'element') {
      if (last.tagName !== 'pre' && last.tagName !== 'code') trimSide(last, side)
      return
    }
    last.value = side === 'start' ? last.value.trimStart() : last.value.trimEnd()
    if (last.value) return
    node.children.splice(at, 1)
  }
}

/** Drops what is not content, and the white space that only the markup needs. */
function tidy(node, drop) {
  if (node.tagName === 'pre') return
  // A command is no <pre>, because it wraps on the page. The conversion would
  // join its lines, so its text goes along as a property.
  if (node.properties?.dataCommandText !== undefined) {
    node.properties.dataCommandText = text(node)
    return
  }
  const kept = []
  for (const child of node.children ?? []) {
    if (drop.has(child) || (child.type !== 'element' && child.type !== 'text')) continue
    const last = kept.at(-1)
    if (child.type === 'text' && last?.type === 'text') last.value += child.value
    else kept.push(child)
  }
  node.children = kept
  for (const child of kept) {
    if (child.type === 'text') child.value = child.value.replace(/\s+/g, ' ')
    else tidy(child, drop)
  }
  node.children = kept.filter((c, i) => c.type !== 'text' || c.value.trim() || !(isBlock(kept[i - 1]) || isBlock(kept[i + 1])))
  if (BLOCK.has(node.tagName)) {
    trimSide(node, 'start')
    trimSide(node, 'end')
  }
}

/** The groups of the API reference hold headings of their own level. */
function demote(main) {
  for (const group of selectAll('.reference--api', main)) {
    for (const h of selectAll('h2, h3, h4', group)) h.tagName = `h${Number(h.tagName[1]) + 1}`
  }
}

/** The content of a parsed page as Markdown. Links are as the page has them. */
export function contentOf(tree) {
  const main = select('main', tree)
  if (!main) throw new Error('there is no <main> to copy')
  // The well of a command and the tabs of a sample are controls with content.
  // So is the hidden word of a table cell that shows only a mark.
  const kept = new Set(selectAll('[data-command-alt], [role=tab], td .sr-only', main))
  tidy(main, new Set(selectAll(NOT_CONTENT, main).filter((n) => !kept.has(n))))
  demote(main)
  return writer.stringify(writer.runSync({ type: 'root', children: [main] }))
}

/** Links that work from anywhere, and stay in the copies where there is one. */
export function relink(markdown, page, copies) {
  const to = (href) => {
    if (!URL.canParse(href, ORIGIN + page)) return href
    const url = new URL(href, ORIGIN + page)
    if (url.origin !== ORIGIN) return href
    const route = url.pathname.replace(/(.)\/$/, '$1')
    // A copy has no anchors to jump to. A part of a long page has its own copy.
    const part = `${route}/${decodeURIComponent(url.hash.slice(1))}`
    if (url.hash && copies.has(part)) return ORIGIN + copyPath(part)
    if (copies.has(route)) return ORIGIN + copyPath(route) + url.search
    return `${ORIGIN}${url.pathname}${url.search}${url.hash}`
  }
  let fence = ''
  return markdown.split('\n').map((line) => {
    const mark = /^\s*(`{3,})/.exec(line)?.[1]
    if (mark && (!fence || fence === mark)) fence = fence ? '' : mark
    if (mark || fence) return line
    return line.split(/(`+[^`]*`+)/).map((part, i) => (i % 2 ? part : part.replace(/(\]\()([^)\s]+)/g, (_, a, href) => a + to(href.replace(/\\([&_*~])/g, '$1'))))).join('')
  }).join('\n')
}

/** The built pages that a search engine may list, in the order of their address. */
export function builtPages(dist) {
  return fs.readdirSync(dist, { recursive: true })
    .filter((f) => f.endsWith('.html'))
    .sort()
    .map((f) => {
      const tree = parser.parse(fs.readFileSync(path.join(dist, f), 'utf8'))
      const route = `/${f.split(path.sep).join('/').replace(/\.html$/, '')}`
      return {
        route: route === '/index' ? '/' : route,
        title: (text(select('title', tree) ?? {})).replace(/ · mcpd$/, ''),
        description: select('meta[name=description]', tree)?.properties.content ?? '',
        listed: !/noindex/.test(select('meta[name=robots]', tree)?.properties.content ?? ''),
        tree,
      }
    })
    .filter((p) => p.listed)
}

const slug = (heading) => heading.toLowerCase().replace(/[^\p{L}\p{N}]+/gu, '-').replace(/^-|-$/g, '')

/** The text before the first `##`, and each `##` with what follows it. A code block is not cut. */
function sectionsOf(markdown) {
  const parts = [{ heading: '', lines: [] }]
  let fence = ''
  for (const line of markdown.split('\n')) {
    const mark = /^\s*(`{3,})/.exec(line)?.[1]
    if (mark && (!fence || fence === mark)) fence = fence ? '' : mark
    if (!fence && line.startsWith('## ')) parts.push({ heading: line.slice(3), lines: [] })
    // Inside its own copy, a section's headings start at the first level again.
    else parts.at(-1).lines.push(!fence && parts.length > 1 ? line.replace(/^#(##+ )/, '$1') : line)
  }
  return parts.map((p) => ({ heading: p.heading, body: p.lines.join('\n').trim() }))
}

/** One line of an index. A section of endpoints lists each with its method and path. */
function indexLine({ heading, route, body }) {
  const inside = sectionsOf(body).slice(1).map((s) => ({ name: s.heading, call: /^`([A-Z]+ \/\S+)`$/m.exec(s.body.split('\n')[0])?.[1] }))
  const link = `- [${heading}](${route})`
  if (inside.some((s) => s.call)) return [link, ...inside.map((s) => `  - ${s.call ? `\`${s.call}\`: ` : ''}${s.name}`)].join('\n')
  return inside.length ? `${link}: ${inside.map((s) => s.name).join(', ')}` : link
}

/**
 * A page as its copies. One over the limit becomes an index and a copy of each
 * of its sections, and a section over the limit becomes the same.
 */
export function split(route, markdown) {
  if (Buffer.byteLength(markdown) <= MAX_BYTES) return [{ route, markdown }]
  const [head, ...sections] = sectionsOf(markdown)
  if (!sections.length) return [{ route, markdown }]
  const title = /^# (.*)$/m.exec(head.body)?.[1] ?? route
  const parts = sections.filter((s) => s.body).map((s) => ({ ...s, route: `${route}/${slug(s.heading)}` }))
  return [
    { route, markdown: `${head.body}\n\n## Sections\n\n${parts.map(indexLine).join('\n')}\n` },
    ...parts.flatMap((p) => split(p.route, `# ${title}: ${p.heading}\n\n${p.body}`)),
  ]
}

/** Every copy of a build, as its route and its Markdown, links made absolute. */
export function copiesOf(pages) {
  const made = pages.flatMap((page) => {
    let markdown
    try {
      markdown = contentOf(page.tree)
    } catch (e) {
      throw new Error(`${page.route}: ${e.message}`, { cause: e })
    }
    return split(page.route, markdown)
  })
  const routes = new Set(made.map((c) => c.route))
  const copies = made.map((c) => ({ route: c.route, markdown: `${relink(c.markdown, c.route, routes).trim()}\n` }))
  const long = copies.filter((c) => Buffer.byteLength(c.markdown) > MAX_BYTES)
  if (long.length) {
    throw new Error(`these Markdown copies are over ${MAX_BYTES} bytes; split the section or the page:\n${long.map((c) => `  ${c.route}: ${Buffer.byteLength(c.markdown)}`).join('\n')}`)
  }
  return copies
}

function write(dist, at, body) {
  const file = path.join(dist, at)
  fs.mkdirSync(path.dirname(file), { recursive: true })
  fs.writeFileSync(file, body)
}

if (import.meta.main) {
  const dist = path.resolve(process.argv[2] ?? path.join(import.meta.dirname, '../dist'))
  const pages = builtPages(dist)
  const copies = copiesOf(pages)
  for (const c of copies) write(dist, copyPath(c.route), c.markdown)
  fs.copyFileSync(path.join(import.meta.dirname, '../../spec/openapi.json'), path.join(dist, 'openapi.json'))
  const localeOf = (route) => LOCALE_CODES.find((l) => l === route.split('/')[1]) ?? 'en'
  for (const locale of LOCALE_CODES) {
    const list = pages.filter((p) => localeOf(p.route) === locale)
      .map(({ route, title, description }) => ({ route, title, description }))
    write(dist, locale === 'en' ? 'pages.json' : `${locale}/pages.json`, JSON.stringify(list))
  }
  console.log(`markdown: ${copies.length} copies of ${pages.length} pages`)
}
