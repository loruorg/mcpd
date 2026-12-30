/**
 * The blog's routes, ordering and dates. Read by the index, the post page and
 * the feed, so the three cannot disagree about which posts exist or where they
 * live.
 */
import { getCollection, type CollectionEntry } from 'astro:content'
import { SITE } from '@/lib/site'

export type Post = CollectionEntry<'blog'>

export const BLOG = {
  path: '/blog',
  feed: '/blog/rss.xml',
  title: 'Blog',
  /** The `<title>` of the first index page. */
  head: 'Blog: tracing, testing and running AI agents',
  description: 'Articles on tracing, testing and running AI agents with mcpd.',
} as const

/** Posts on one index page. Past this the index paginates. */
export const PAGE_SIZE = 20

/** Every post, newest first. Posts from the same day fall back to their slug, so a rebuild never reorders them. */
export async function allPosts(): Promise<Post[]> {
  const posts = await getCollection('blog')
  return posts.sort(
    (a, b) => b.data.publishDate.getTime() - a.data.publishDate.getTime() || a.id.localeCompare(b.id),
  )
}

export const postPath = (slug: string) => `${BLOG.path}/${slug}`

/** Page 1 is the index itself; the rest sit under `/blog/page/`, where no post slug can take them. */
export const indexPath = (page: number) => (page <= 1 ? BLOG.path : `${BLOG.path}/page/${page}`)

export const absolute = (pathOrUrl: string) => new URL(pathOrUrl, SITE.url).href

/* Dates are calendar days with no time zone. YAML and `new Date('2026-10-30')`
   both give UTC midnight, so they are read back in UTC, or a reader west of
   Greenwich would see the day before. */
export const isoDay = (d: Date) => d.toISOString().slice(0, 10)
export const longDay = (d: Date) =>
  d.toLocaleDateString('en-GB', { day: 'numeric', month: 'long', year: 'numeric', timeZone: 'UTC' })

/** Minutes to read a Markdown body at 230 words a minute, never less than one. */
export function readingMinutes(markdown: string): number {
  const text = markdown
    .replace(/<[^>]+>/g, ' ')
    .replace(/!\[[^\]]*\]\([^)]*\)/g, ' ')
    .replace(/\[([^\]]*)\]\([^)]*\)/g, '$1')
    .replace(/[#>*_`|~-]+/g, ' ')
  const words = text.split(/\s+/).filter(Boolean).length
  return Math.max(1, Math.round(words / 230))
}

/**
 * Up to `n` other posts, most shared tags first.
 *
 * Chosen for all posts at once: of the posts that share as many tags, the one
 * that the fewest others name comes first. By tags and date alone, the newest
 * posts took every place and the old ones had no link but the index.
 */
export function relatedPosts(post: Post, posts: Post[], n = 3): Post[] {
  // Tags compare as keys, so the fold is locale-invariant.
  const tags = new Map(posts.map((p) => [p.id, new Set(p.data.tags.map((t) => t.toLowerCase()))]))
  const named = new Map(posts.map((p) => [p.id, 0]))
  for (const p of posts) {
    const mine = tags.get(p.id)!
    const picked = posts
      .filter((o) => o.id !== p.id)
      .map((o, i) => ({ o, i, shared: [...tags.get(o.id)!].filter((t) => mine.has(t)).length }))
      .sort((x, y) => y.shared - named.get(y.o.id)! - (x.shared - named.get(x.o.id)!) || x.i - y.i)
      .slice(0, n)
      .map(({ o }) => o)
    if (p.id === post.id) return picked
    for (const o of picked) named.set(o.id, named.get(o.id)! + 1)
  }
  return []
}

/**
 * JSON for a `<script type="application/ld+json">` element. Titles and answers
 * come from a post, and a `</script>` inside one would end the element early.
 */
export const jsonLd = (value: unknown) => JSON.stringify(value).replace(/</g, '\\u003c')
