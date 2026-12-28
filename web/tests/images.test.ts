/** Which images in a payload are drawn, and from where. */
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { imagesOf } from '../src/lib/images.ts'

const BYTES = 'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJ'
const INLINE = { kind: 'inline', src: `data:image/png;base64,${BYTES}` }

test('the shapes providers write are all found', () => {
  for (const part of [
    { type: 'image_url', image_url: { url: INLINE.src } },
    { type: 'input_image', image_url: INLINE.src },
    { type: 'image', source: { type: 'base64', media_type: 'image/png', data: BYTES } },
    { type: 'image', image: BYTES, mediaType: 'image/png' },
    { inlineData: { mimeType: 'image/png', data: BYTES } },
    INLINE.src,
  ]) {
    assert.deepEqual(imagesOf({ messages: [{ role: 'user', content: [{ type: 'text', text: 'see' }, part] }] }), [INLINE])
  }
})

test('an address is named, so it can wait to be asked for', () => {
  assert.deepEqual(imagesOf({ type: 'image_url', image_url: { url: 'https://example.com/a.png' } }), [
    { kind: 'remote', src: 'https://example.com/a.png', host: 'example.com' },
  ])
})

test('nothing else becomes the source of an image', () => {
  for (const url of [
    'javascript:alert(1)',
    'http://example.com/a.png',
    'file:///etc/passwd',
    'blob:https://example.com/1',
    'data:text/html;base64,PHNjcmlwdD4=',
    'data:image/svg+xml;base64,PHN2Zz4=',
    'data:image/png;base64,"><script>',
  ]) {
    assert.deepEqual(imagesOf({ type: 'image_url', image_url: { url } }), [], url)
  }
  assert.deepEqual(imagesOf('https://example.com/a.png'), [], 'a plain link is text')
})

test('one image is drawn once, and a payload cannot ask for hundreds', () => {
  assert.equal(imagesOf([INLINE.src, INLINE.src]).length, 1)
  const many = Array.from({ length: 300 }, (_, i) => `https://example.com/${i}`)
  assert.equal(imagesOf(many.map((url) => ({ type: 'image_url', image_url: { url } }))).length, 24)
})
