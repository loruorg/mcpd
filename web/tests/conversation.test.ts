/** What a LangGraph run reads as, whichever form its messages were stored in. */
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { readConversation } from '../src/components/app/conversation.ts'
import type { TraceDetail } from '../src/generated/types.ts'
import { plain } from '../src/lib/chat.ts'

const lc = (cls: string, kwargs: object) => ({
  lc: 1,
  type: 'constructor',
  id: ['langchain', 'schema', 'messages', cls],
  kwargs,
})
const said = (type: string, content: string, more = {}) => ({ type, data: { content, type, name: null, ...more } })
const CALL = { id: 'c1', name: 'search', args: { q: 'duties' }, type: 'tool_call' }
const ASKED = 'Do I pay duties?'
const ANSWER = 'No, the price includes them.'

const span = (n: number, kind: string, name: string, input: unknown, output: unknown) => ({
  trace_id: 't',
  span_id: `s${n}`,
  parent_span_id: n ? 's0' : undefined,
  is_root: n === 0,
  is_event: false,
  name,
  kind,
  status: 'ok',
  start_time: `2026-01-01T00:00:0${n}Z`,
  end_time: '2026-01-01T00:00:09Z',
  input,
  output,
})
const detail = (spans: unknown[]) => ({ spans }) as unknown as TraceDetail

const OUTPUT = {
  messages: [
    said('human', ASKED),
    said('ai', '', { tool_calls: [CALL] }),
    said('tool', 'Duties are included.', { name: 'search', tool_call_id: 'c1' }),
    said('ai', ANSWER),
  ],
}

test('a LangGraph run reads as a conversation, with each message once', () => {
  const model = (n: number, messages: object[], message: object) =>
    span(n, 'model_generation', 'ChatOpenAI', { messages: [messages] }, { generations: [[{ text: '', message }]] })
  const opening = [lc('SystemMessage', { content: 'Be brief.' }), lc('HumanMessage', { content: ASKED })]
  const asks = lc('AIMessage', { content: '', tool_calls: [CALL] })
  const found = said('tool', 'Duties are included.', { name: 'search', tool_call_id: 'c1' })
  const read = readConversation(
    detail([
      span(0, 'agent_run', 'returns_agent', { messages: [['user', ASKED]] }, OUTPUT),
      model(1, opening, asks),
      span(2, 'tool_call', 'search', 'duties', found),
      model(3, [...opening, asks, found], lc('AIMessage', { content: ANSWER })),
    ]),
  )
  assert.deepEqual(
    read.turns.map((t) => [t.voice, t.text ?? t.data, t.result]),
    [
      ['user', ASKED, undefined],
      ['system', 'Be brief.', undefined],
      ['assistant', 'Asks for search', undefined],
      ['tool', 'duties', 'Duties are included.'],
      ['assistant', ANSWER, undefined],
    ],
  )
})

test('a run that recorded only its root shows what it gave back', () => {
  const only = readConversation(detail([span(0, 'agent_run', 'agent', { messages: [['user', ASKED]] }, OUTPUT)]))
  assert.deepEqual(
    only.turns.map((t) => [t.voice, t.text]),
    [
      ['user', ASKED],
      ['tool', 'Duties are included.'],
      ['assistant', ANSWER],
    ],
  )
})

test('every form of a message becomes one, and nothing else does', () => {
  const hi = { messages: [{ role: 'user', content: 'hi' }] }
  for (const messages of [
    [['user', 'hi']],
    ['human', 'hi'],
    [said('human', 'hi')].map(({ type, data }) => ({ type, data: { content: data.content } })),
    [{ type: 'human', content: 'hi' }],
    [[lc('HumanMessage', { content: 'hi' })]],
    [lc('HumanMessageChunk', { content: 'hi' })],
  ]) {
    assert.deepEqual(plain({ messages }), hi)
  }
  for (const v of [
    'text',
    null,
    { messages: ['a memory', 'another', 'a third'] },
    { type: 'tool', content: 'a record of some other kind' },
    [['user', 'alice'], ['system', 'root']],
    [{ type: 'text', text: 'a block' }],
    { generations: [] },
  ]) {
    assert.deepEqual(plain(v), v)
  }
})
