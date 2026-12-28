// The canonical run, served in TypeScript. Prints one JSON line at the end.
import { readFileSync } from 'node:fs'
import { Mcpd, RetryableError, Worker, when, workflow } from '../../../../sdks/typescript/dist/esm/index.js'

const canonical = JSON.parse(readFileSync(new URL('./canonical.json', import.meta.url), 'utf8'))
const mcpd = new Mcpd({ endpoint: process.env.MCPD_ENDPOINT!, project: process.env.MCPD_PROJECT!, flushOnExit: false })

const wf = workflow({
  id: canonical.definition_id,
  concurrency: { limit: 50, key: '${input.ticket}' },
  priority: 5,
})
  .step('classify', (_ctx, input: { ticket: string }) => ({
    kind: input.ticket.startsWith('Q') ? 'question' : 'bug',
  }))
  .agent(
    'draft',
    async (ctx, input: { kind: string }) => {
      ctx.setState({ drafted: true })
      await ctx.withSpan('model_call', (span) => {
        span.setModel('claude-sonnet-4', 'anthropic')
        span.setUsage({ inputTokens: 120, outputTokens: 40 })
      }, { kind: 'model_generation' })
      ctx.emit('an answer')
      ctx.emit(` to a ${input.kind}`)
      ctx.emit({ draftedFor: input.kind })
      return `an answer to a ${input.kind}`
    },
    { input: { kind: '${steps.classify.output.kind}' } },
  )
  .waitFor('approval', { event: 'approved', key: '${input.ticket}', timeoutMs: 60_000, acceptParked: true,
    message: 'Send the answer to ${input.ticket}?', payloadSchema: { type: 'object', required: ['by'] } })
  .step(
    'send',
    (ctx, input: { text: string; by: string }) => {
      if (ctx.attempt === 0) throw new RetryableError('relay busy', { retryAfterMs: 100 })
      return { sent: true, by: input.by }
    },
    {
      input: { text: '${steps.draft.output}', by: '${steps.approval.output.by}' },
      effect: 'at_most_once',
      retry: { maxAttempts: 2, backoff: 'fixed', initialMs: 100 },
    },
  )
  .parallel('close', (b) =>
    b
      .subworkflow('archive', { definition: canonical.child_definition_id, input: { text: '${steps.draft.output}' } })
      .waitFor('filed', { event: 'filed', key: '${input.ticket}', timeoutMs: 60_000, when: when('input.file', 'exists') }),
  )
  .step(
    'confirm',
    (ctx, input: { answer: string; sent: boolean; archived: number }) => {
      const answer = ctx.resume ?? ctx.suspend({ message: 'Close Q-41?', timeoutMs: 60_000, keep: { archived: input.archived },
        event: canonical.confirm.name, key: canonical.event.key })
      ctx.endRun()
      return { answer: input.answer, sent: input.sent, by: (answer.payload as { by: string }).by }
    },
    { input: { answer: '${steps.draft.output}', sent: '${steps.send.output.sent}', archived: '${steps.close.archive.output}' } },
  )
  .step('never', () => 'the run ended before this')
  .output({ answer: '${steps.draft.output}', sent: '${steps.send.output.sent}', by: '${steps.send.output.by}' })

const child = workflow({ id: canonical.child_definition_id })
  .step('count', (_ctx, input: { text: string }) => input.text.length)
  .output('${steps.count.output}')

const worker = new Worker(mcpd, { workerId: 'probe-typescript', waitMs: 1_000, onError: (m, e) => { throw new Error(`${m}: ${String(e)}`) } }).register(child, wf)
await worker.registerDefinitions()

const run = await mcpd.runs.start({
  definitionId: canonical.definition_id,
  input: canonical.input,
  correlation: { sessionId: canonical.correlation.session_id, userId: canonical.correlation.user_id },
})
const first = await mcpd.events.publish({ event: canonical.event.name, key: canonical.event.key, payload: canonical.event.payload, eventId: canonical.event.event_id })
const second = await mcpd.events.publish({ event: canonical.event.name, key: canonical.event.key, payload: canonical.event.payload, eventId: canonical.event.event_id })
await mcpd.events.publish({ event: canonical.confirm.name, key: canonical.event.key, payload: canonical.confirm.payload, eventId: canonical.confirm.event_id })

let detail = await mcpd.runs.get(run.runId)
for (let i = 0; i < 60 && detail.run.status === 'running'; i++) {
  await worker.claim(4)
  await worker.drain()
  detail = await mcpd.runs.get(run.runId)
  if (detail.run.status === 'running') await new Promise((r) => setTimeout(r, 100))
}
const said: unknown[] = []
for await (const delta of mcpd.runs.watchOutput(run.runId)) said.push(...delta.items)
await mcpd.shutdown()
console.log(JSON.stringify({ run_id: run.runId, trace_id: run.traceId, status: detail.run.status, publish: [first.outcome, second.outcome], said }))
