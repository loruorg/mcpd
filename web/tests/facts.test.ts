/** The README carries the key facts of src/lib/facts.ts, word for word. */
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { KEY_FACTS } from '../src/lib/facts.ts'

const flat = (s: string) => s.replace(/\s+/g, ' ')

for (const file of ['README.md', 'crates/mcpd/src/instructions.md']) {
  test(`${file} has the key facts`, () => {
    const text = flat(readFileSync(new URL(`../../${file}`, import.meta.url), 'utf8'))
    for (const [label, fact] of KEY_FACTS) {
      const line = `- ${label}: ${fact}`
      assert.ok(text.includes(flat(line)), `${file} must have this line, from web/src/lib/facts.ts:\n${line}`)
    }
  })
}
