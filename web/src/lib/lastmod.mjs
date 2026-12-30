/**
 * When the source of a page last changed, for the sitemap.
 *
 * Read from git once per build. A build with no history (the container image,
 * a shallow clone) gets no dates, because a wrong date teaches a crawler to
 * ignore all of them.
 */
import { execFileSync } from 'node:child_process'

const git = (...args) =>
  execFileSync('git', args, { cwd: new URL('../../', import.meta.url), encoding: 'utf8', maxBuffer: 1 << 26 })

function dates() {
  const seen = new Map()
  try {
    if (git('rev-parse', '--is-shallow-repository').trim() === 'true') return seen
    let day = ''
    for (const line of git('log', '--format=@%cI', '--name-only', '--relative', '--', 'src').split('\n')) {
      if (line.startsWith('@')) day = line.slice(1)
      else if (line && !seen.has(line)) seen.set(line, day)
    }
  } catch {
    return new Map()
  }
  return seen
}

const changed = dates()

/** The ISO date of a page's own source file, or undefined. */
export function lastmod(url) {
  const route = decodeURI(new URL(url).pathname).replace(/^\/|\/$/g, '')
  const files = [`src/pages/${route || 'index'}.astro`, `src/pages/${route}/index.astro`]
  if (route.startsWith('blog/')) files.push(`src/content/${route}.md`)
  if (route.startsWith('compare/')) files.push('src/lib/compare.ts')
  if (route === 'terms' || route === 'privacy') files.unshift(`src/content/legal/${route}.md`)
  return files.map((f) => changed.get(f)).find(Boolean)
}
