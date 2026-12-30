#!/usr/bin/env node
/**
 * Tells the IndexNow search engines (Bing and others) which pages of mcpd.sh a
 * deploy added or changed.
 *
 *   node tools/indexnow.mjs BEFORE.xml AFTER.xml
 *
 * The two files are the sitemap before and after the deploy. The key is public:
 * it is the name and the content of a file in web/public.
 */
import fs from 'node:fs'

const KEY = 'cf84ab2d03b9407ca9d7331b6b2c3169'
const [before, after] = process.argv.slice(2).map((f) => {
  const xml = fs.existsSync(f) ? fs.readFileSync(f, 'utf8') : ''
  return new Map(
    [...xml.matchAll(/<url>(.*?)<\/url>/gs)].map(([, u]) => [
      u.match(/<loc>(.*?)<\/loc>/)[1],
      u.match(/<lastmod>(.*?)<\/lastmod>/)?.[1],
    ]),
  )
})
if (!before.size) {
  console.log('no sitemap from before the deploy, so nothing to compare')
  process.exit(0)
}
// The writer of the blog posts sends those itself.
const ours = [...after].filter(([url]) => !new URL(url).pathname.startsWith('/blog/'))
const urls = ours.filter(([url, day]) => !before.has(url) || (day && before.get(url) !== day)).map(([url]) => url)
if (!urls.length) {
  console.log('no page changed')
  process.exit(0)
}
const res = await fetch('https://api.indexnow.org/indexnow', {
  method: 'POST',
  headers: { 'content-type': 'application/json; charset=utf-8' },
  body: JSON.stringify({ host: 'mcpd.sh', key: KEY, keyLocation: `https://mcpd.sh/${KEY}.txt`, urlList: urls }),
})
console.log(`${urls.length} pages sent: ${res.status}`)
for (const u of urls.slice(0, 50)) console.log(`  ${u}`)
