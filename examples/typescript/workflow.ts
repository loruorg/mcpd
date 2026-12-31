// A durable workflow in TypeScript: the graph goes to the daemon as a
// definition, the step bodies stay in this process for a Worker to serve.
//
// The regions are read into the documentation at build time.
// #region setup
import { Mcpd, RetryableError, Worker, when, workflow } from 'mcpd-sdk'

// An ES module: a file named .mts, or "type": "module" in package.json.
// Reads MCPD_ENDPOINT. A process that serves steps needs MCPD_WORKER_KEY, and
// one that starts runs needs MCPD_EXECUTE_KEY, or MCPD_API_KEY for both.
const mcpd = new Mcpd({ project: 'support' })
// #endregion setup

async function deliver(text: string, idempotencyKey: string): Promise<boolean> {
  return text.length > 0 && idempotencyKey.length > 0
}

async function* write(topic: string): AsyncGenerator<string> {
  yield* ['A note ', 'about ', topic]
}

// #region workflow
const support = workflow({ id: 'support_ticket' })
  .step('classify', async (ctx, input: { ticket: string }) => ({
    kind: input.ticket.startsWith('Q') ? 'question' : 'bug',
  }))
  .agent(
    'draft',
    async (ctx, input: { kind: string }) => {
      // Your own model call, recorded under this step in the run's trace. Its
      // usage adds up into the step's, which the daemon prices.
      return await ctx.withSpan('model_call', async (span) => {
        span.setModel('claude-sonnet-4', 'anthropic')
        span.setUsage({ inputTokens: 812, outputTokens: 37 })
        return `an answer to a ${input.kind}`
      })
    },
    { input: { kind: '${steps.classify.output.kind}' } },
  )
  .waitFor('approval', {
    event: 'approved',
    key: '${input.ticket}',
    timeoutMs: 7 * 24 * 3_600_000,
    when: when('steps.classify.output.kind', 'eq', 'bug'),
  })
  .step(
    'send',
    async (ctx, input: { text: string }) => {
      if (!(await deliver(input.text, ctx.idempotencyKey))) {
        throw new RetryableError('mail relay busy', { retryAfterMs: 2_000 })
      }
      return { sent: true }
    },
    {
      input: { text: '${steps.draft.output}' },
      effect: 'at_most_once',
      retry: { maxAttempts: 3, backoff: 'exponential', initialMs: 500 },
    },
  )
  .output({ sent: '${steps.send.output.sent}' })
// #endregion workflow

// #region suspend
// A body that finds out only while it runs that a person has to decide. The
// answer runs it again from the first line, so it reads the answer first.
const approval = {
  type: 'object',
  properties: { approved: { type: 'boolean' } },
  required: ['approved'],
}
type Refund = { order: string; amount: number }
const refunds = workflow({ id: 'refund' }).step('refund', async (ctx, input: Refund) => {
  if (input.amount > 100) {
    const answer = ctx.resume ?? ctx.suspend({
      message: `Refund ${input.amount} for ${input.order}?`,
      timeoutMs: 24 * 3_600_000,
      payloadSchema: approval,
    })
    if (!(answer.payload as { approved: boolean }).approved) {
      ctx.endRun() // the run ends here, succeeded, with this output
      return { refunded: false }
    }
  }
  return { refunded: true }
})
// #endregion suspend

// #region emit
// Each piece of the answer goes to whoever is watching, as the model writes it.
const notes = workflow({ id: 'note' }).step('write', async (ctx, input: { topic: string }) => {
  let text = ''
  for await (const piece of write(input.topic)) {
    ctx.emit(piece)
    text += piece
  }
  return { text }
})
// #endregion emit

// #region worker
// Serve step bodies for as long as this process lives. The worker registers
// the definition, long-polls for leases, heartbeats while a body runs, and
// answers every 409 by its reason.
const worker = new Worker(mcpd, { concurrency: 8 }).register(support, refunds, notes)
// The definitions first, so a run that starts right away finds its workflow.
await worker.registerDefinitions()
void worker.serve() // worker.stop() ends it when its steps are done
// #endregion worker

// #region run
// Start a run from anywhere that holds an execute key, answer the wait from a
// webhook, then follow the journal to the end and read the run.
const run = await mcpd.runs.start({
  definitionId: 'support_ticket',
  input: { ticket: 'Q-42' },
})

await mcpd.events.publish({
  event: 'approved',
  key: 'Q-42',
  payload: { by: 'ops' },
  eventId: 'hook-1', // a repeat of this id is a duplicate, not a second event
})

for await (const event of mcpd.runs.watch(run.runId)) {
  console.log(event.seq, event.kind)
}
const detail = await mcpd.runs.get(run.runId)
console.log(detail.run.status, detail.run.output)
// #endregion run

// #region output
// Print what the bodies of a run say, as they say it, until the run ends.
const note = await mcpd.runs.start({ definitionId: 'note', input: { topic: 'refunds' } })
for await (const delta of mcpd.runs.watchOutput(note.runId)) {
  process.stdout.write(delta.items.join(''))
}
// #endregion output

// #region schedule
// Start a run every weekday at nine in Rome. Storing it again replaces it, so
// this belongs in the same place as your deploy.
const daily = await mcpd.schedules.put('daily_check', {
  definitionId: 'support_ticket',
  cron: '0 9 * * mon-fri',
  timezone: 'Europe/Rome',
  input: { ticket: 'Q: what is still open at ${fire_time}?' },
})
console.log('next:', daily.nextFireAt)
// #endregion schedule

await worker.stop()
await mcpd.shutdown()
