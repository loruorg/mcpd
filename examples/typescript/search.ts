/**
 * Finding runs and counting them in TypeScript: one filter over runs and their
 * steps, then the same filter under an aggregate.
 *
 * The regions are read into the documentation at build time.
 */
import { allOf, Mcpd, noneOf, someSpan, where } from 'mcpd-sdk'

const mcpd = new Mcpd({ project: 'support' })

// #region filter
// Runs of paying customers that did not succeed, and called the refund tool.
const wanted = allOf(
  where('metadata.tier', 'in', ['gold', 'platinum']),
  noneOf(where('outcome', 'eq', 'succeeded')),
  someSpan(where('entity_name', 'eq', 'refund_order')),
)

const found = await mcpd.queryTraces({ filter: wanted, from: '-7d', sort: 'cost', limit: 20 })
for (const run of found.traces) {
  console.log(run.traceId, run.name, run.outcome)
}
// #endregion filter

// #region analytics
// The same runs per release: how many, and how slow, beside the week before.
const answer = await mcpd.queryAnalytics({
  source: 'traces',
  filter: wanted,
  from: '-7d',
  measures: [{ agg: 'count' }, { agg: 'p95', field: 'duration_ms', label: 'p95' }],
  groupBy: ['release'],
  comparePrevious: true,
})

for (const { group, values, previous } of answer.groups) {
  console.log(group, values, previous)
}
// #endregion analytics

await mcpd.shutdown()
