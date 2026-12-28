/**
 * Which project the interface opens on. Run with `node --test tests/`.
 *
 * Every screen but one used to open on `default` whatever the daemon held and
 * whatever the address said, so each rule here is a case that was wrong.
 */
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { projectInUrl, projectOptions, resolveProject } from '../src/components/app/project.ts'

test('one project under another name is opened, not an empty default', () => {
  assert.equal(resolveProject(null, undefined, ['support']), 'support')
})

test('default is opened where the daemon holds it, wherever it sorts', () => {
  assert.equal(resolveProject(null, undefined, ['billing', 'default', 'support']), 'default')
})

test('a daemon that holds nothing yet opens on default', () => {
  assert.equal(resolveProject(null, undefined, []), 'default')
})

test('the address wins over the account and over what the daemon holds', () => {
  assert.equal(resolveProject(projectInUrl('?screen=spend&project=support'), 'mine', ['billing']), 'support')
})

test('an account opens on its own project when the address names none', () => {
  assert.equal(resolveProject(projectInUrl('?screen=spend&project='), 'mine', ['billing', 'mine']), 'mine')
})

test('the picker offers a named project the daemon does not hold', () => {
  assert.deepEqual(projectOptions(['billing'], 'support'), ['support', 'billing'])
  assert.deepEqual(projectOptions(['billing', 'support'], 'support'), ['billing', 'support'])
})
