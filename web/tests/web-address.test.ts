/** Where the interface lets a daemon send the browser. */
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { webAddress } from '../src/lib/web-address.ts'

test('a web page is an address to go to', () => {
  for (const url of ['https://idp.example.com/authorize?client_id=a&state=b', 'http://localhost:8080/login']) {
    assert.equal(webAddress(url), url)
  }
})

test('nothing else is', () => {
  for (const url of ['javascript:0', ' JavaScript:0', 'java\nscript:0', 'data:text/html,a', 'blob:https://a.b/c', 'mailto:a@b.c', '/login', '']) {
    assert.throws(() => webAddress(url), /not a web page/, url)
  }
})
