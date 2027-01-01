/** The Markdown copy of a page: `scripts/markdown.mjs`. */
import assert from 'node:assert/strict'
import { test } from 'node:test'
import rehypeParse from 'rehype-parse'
import { unified } from 'unified'
import { contentOf, copiesOf, MAX_BYTES, relink } from '../scripts/markdown.mjs'

const parse = (main) => unified().use(rehypeParse).parse(`<body><nav>Menu</nav><main>${main}</main></body>`)
const copy = (main) => contentOf(parse(main)).trim()

test('a copy has the content and no control, navigation or figure', () => {
  assert.equal(
    copy(`<h1> Title </h1><nav>x</nav><aside>x</aside><button>x</button>
      <figure class="fig"><p>drawn</p></figure><figure class="fig"><p>drawn</p><figcaption>What it shows.</figcaption></figure><div data-md="skip">x</div>
      <p>
        See <a href="/docs"> the docs <span aria-hidden="true">→</span></a>
        now.
      </p>`),
    '# Title\n\nFigure: What it shows.\n\nSee [the docs](/docs) now.',
  )
})

test('a sample has every language, and a command each of its forms', () => {
  assert.equal(
    copy(`<div data-code-switcher><div role="tablist"><button role="tab" data-lang="a">A</button><button role="tab" data-lang="b">B</button></div>
      <div data-panel="a"><pre data-language="js"><code>x  = 1
</code></pre></div><div data-panel="b" hidden><pre data-language="py"><code>y</code></pre></div></div>`),
    'A:\n\n```js\nx  = 1\n```\n\nB:\n\n```py\ny\n```',
  )
  assert.equal(
    copy(`<div><p class="legend">Run</p><div data-command><span aria-hidden="true">$</span><code data-command-text>one</code></div>
      <div><button data-command-alt="one"><span>First</span><code>one</code></button><button data-command-alt="two"><span>Second</span></button></div></div>`),
    'Run:\n\nFirst:\n\n```sh\none\n```\n\nSecond:\n\n```sh\ntwo\n```',
  )
})

test('a command keeps its line breaks, and a sample the names of its tabs', () => {
  assert.equal(copy(`<div><div data-command><code data-command-text>curl \\
  -d x</code></div></div>`), '```sh\ncurl \\\n  -d x\n```')
  assert.equal(
    copy(`<div data-code-switcher><button role="tab" data-lang="c">Ask</button><button role="tab" data-lang="c">501</button>
      <div data-panel="c"><pre data-language="sh"><code>a</code></pre></div><div data-panel="c"><pre data-language="json"><code>b</code></pre></div></div>`),
    'Ask:\n\n```sh\na\n```\n\n501:\n\n```json\nb\n```',
  )
})

test('a terminal session keeps its lines', () => {
  assert.equal(copy('<div class="fig"><pre><code><span class="mcpd-line">$ a</span><span class="mcpd-line">b</span></code></pre></div>'), '```console\n$ a\nb\n```')
})

test('a drawn run becomes a tree of its steps', () => {
  assert.equal(
    copy(`<figure class="fig"><ol><li class="wf-row"><span style="padding-left:0rem"><span class="data">agent</span><span class="data">error</span></span><span class="data">8.42s</span></li>
      <li class="wf-row"><span style="padding-left:0.85rem"><span class="data">chat</span></span><span class="data">2.40s</span></li></ol><figcaption>A run.</figcaption></figure>`),
    '```text\nagent  error  8.42s\n  chat  2.40s\n```',
  )
})

test('questions become headings and facts become a list', () => {
  assert.equal(copy('<dl><div><dt>Why?</dt><dd>So.</dd></div></dl>'), '### Why?\n\nSo.')
  assert.equal(copy('<dl><div><dt>Price</dt><dd>Free, with <code>x</code>.</dd></div></dl>'), '- Price: Free, with `x`.')
})

test('links are absolute and stay in the copies, and code is not touched', () => {
  const copies = new Set(['/', '/docs'])
  assert.equal(
    relink('[a](/docs#x) [b](/app) [c](https://x.y/z) [d](mailto:a@b.c) `[e](/docs)`\n```\n[f](/docs)\n```', '/pricing', copies),
    '[a](https://mcpd.sh/docs.md) [b](https://mcpd.sh/app) [c](https://x.y/z) [d](mailto:a@b.c) `[e](/docs)`\n```\n[f](/docs)\n```',
  )
})

test('only the links of this site are changed', () => {
  const copies = new Set(['/', '/docs'])
  const others = '[a](https://mcpd.sh.example.com/docs) [b](https://mcpd.sh:8080/docs) [c](//example.com/docs) [d](http://HOST:PORT/docs)'
  assert.equal(relink(others, '/pricing', copies), others)
  assert.equal(relink('[a](https://mcpd.sh/docs/)', '/pricing', copies), '[a](https://mcpd.sh/docs.md)')
})

test('a link to a part of a long page goes to the copy of that part', () => {
  const copies = new Set(['/api', '/api/runs'])
  assert.equal(relink('[a](/api#runs) [b](/app#x)', '/pricing', copies), '[a](https://mcpd.sh/api/runs.md) [b](https://mcpd.sh/app#x)')
  assert.equal(relink('[a](/app?x=1\\&y=2)', '/pricing', copies), '[a](https://mcpd.sh/app?x=1&y=2)')
})

test('a page over the limit becomes an index and a copy of each section', () => {
  const long = `<p>${'word '.repeat(MAX_BYTES / 8)}</p>`
  const tree = parse(`<h1>API</h1><p>All.</p><h2>Runs</h2>${long}
    <section class="reference--api"><h2>List runs</h2><div class="endpoint"><span>GET</span><code>/v1/runs</code></div></section>
    <h2>Keys</h2>${long}<p><a href="/api/runs">runs</a></p>`)
  const made = copiesOf([{ route: '/api', tree }])
  assert.deepEqual(made.map((c) => c.route), ['/api', '/api/runs', '/api/keys'])
  assert.match(made[0].markdown, /- \[Runs\]\(https:\/\/mcpd\.sh\/api\/runs\.md\)\n {2}- `GET \/v1\/runs`: List runs\n/)
  assert.match(made[1].markdown, /^# API: Runs\n[\s\S]*\n## List runs\n/)
  assert.match(made[2].markdown, /\[runs\]\(https:\/\/mcpd\.sh\/api\/runs\.md\)/)
})

test('a section that cannot be split and is too long stops the build', () => {
  const tree = parse(`<h1>Long</h1><p>${'word '.repeat(MAX_BYTES / 4)}</p>`)
  assert.throws(() => copiesOf([{ route: '/long', tree }]), /over 51200 bytes[\s\S]*\/long/)
})
