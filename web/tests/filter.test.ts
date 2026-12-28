/**
 * The filter editor's two forms of one filter: the document the daemon reads
 * and the rows a person edits. Run with `node --test web/tests/*.test.*`.
 */
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { describeFilter, newGroup, newRule, parseFilter, toFilter, toGroup } from '../src/lib/filter.ts'
import type { Filter } from '../src/lib/filter.ts'

const failed: Filter = { field: 'outcome', op: 'eq', value: 'failed' }
const slow: Filter = { field: 'duration_ms', op: 'gt', value: 5000 }

test('every shape of filter survives the editor', () => {
  for (const f of [
    failed,
    slow,
    { field: 'metadata.team.name', op: 'in', value: ['a', 'b'] },
    { field: 'user_id', op: 'exists', value: true },
    { and: [failed, slow] },
    { or: [failed, { and: [slow, failed] }] },
    { not: { or: [failed, slow] } },
    { some_span: slow },
    { and: [failed, { some_span: { or: [slow, { field: 'tag', op: 'ne', value: 'x' }] } }] },
    { and: [failed, { some_span: { and: [slow, { in_trace: failed }] } }] },
  ] as Filter[]) {
    assert.deepEqual(toFilter(toGroup(f, 'traces')), f)
  }
})

test('a missing operator is equality, and a false exists is its opposite', () => {
  assert.deepEqual(toFilter(toGroup({ field: 'outcome', value: 'failed' }, 'traces')), failed)
  assert.deepEqual(toFilter(toGroup({ field: 'user_id', op: 'exists', value: false }, 'traces')), {
    not: { field: 'user_id', op: 'exists', value: true },
  })
})

test('a rule that is not finished is left out', () => {
  const rule = (field: string, values: string[], key = '') => ({ ...newRule('traces', field), key, values })
  assert.equal(toFilter(newGroup('traces', [rule('name', [])])), null)
  assert.equal(toFilter(newGroup('traces', [rule('metadata', ['gold'])])), null, 'no key')
  assert.equal(toFilter(newGroup('traces', [rule('duration_ms', ['soon'])])), null, 'not a number')
  assert.deepEqual(toFilter(newGroup('traces', [rule('name', []), rule('metadata', ['gold'], 'tier')])), {
    field: 'metadata.tier',
    op: 'eq',
    value: 'gold',
  })
})

test('a value has the type of its field', () => {
  const of = (field: string, op: string, value: string, key = '') =>
    toFilter(newGroup('traces', [{ ...newRule('traces', field), key, op: op as never, values: [value] }]))
  assert.deepEqual(of('duration_ms', 'lte', ' 12.5 '), { field: 'duration_ms', op: 'lte', value: 12.5 })
  assert.deepEqual(of('is_complete', 'eq', 'false'), { field: 'is_complete', op: 'eq', value: false })
  assert.deepEqual(of('metadata', 'eq', '3', 'seats'), { field: 'metadata.seats', op: 'eq', value: '3' })
  assert.deepEqual(of('metadata', 'gt', '3', 'seats'), { field: 'metadata.seats', op: 'gt', value: 3 })
})

test('a link that holds no filter opens on none', () => {
  for (const text of [null, '', '{', '[]', '{}', '{"and":[]}', '{"and":[1]}', '"x"']) {
    assert.equal(parseFilter(text), null, String(text))
  }
  assert.deepEqual(parseFilter(JSON.stringify(failed)), failed)
})

test('a filter reads as a phrase', () => {
  assert.equal(
    describeFilter({ and: [failed, { some_span: slow }] }, 'traces'),
    'outcome is failed and a step with duration_ms over 5000',
  )
})
