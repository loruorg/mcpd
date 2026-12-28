// Finding runs and counting them in Kotlin: one filter over runs and their
// steps, then the same filter under an aggregate.
//
// The regions are read into the documentation at build time.

// Its own package, so its `main` sits beside the quickstart's and the workflow's.
package examples.search

import sh.mcpd.AggregateFn
import sh.mcpd.AnalyticsQuery
import sh.mcpd.FilterOp
import sh.mcpd.Mcpd
import sh.mcpd.McpdConfig
import sh.mcpd.Measure
import sh.mcpd.QuerySource
import sh.mcpd.TraceSearch
import sh.mcpd.search.allOf
import sh.mcpd.search.noneOf
import sh.mcpd.search.someSpan
import sh.mcpd.search.where
import kotlinx.coroutines.runBlocking

fun main() = runBlocking {
    val mcpd = Mcpd(McpdConfig(project = "support"))

    // #region filter
    // Runs of paying customers that did not succeed, and called the refund tool.
    val wanted = allOf(
        where("metadata.tier", FilterOp.IN, listOf("gold", "platinum")),
        noneOf(where("outcome", FilterOp.EQ, "succeeded")),
        someSpan(where("entity_name", FilterOp.EQ, "refund_order")),
    )

    val found = mcpd.queryTraces(
        TraceSearch(filter = wanted, from = "-7d", sort = "cost", limit = 20),
    )
    for (run in found.traces) {
        println("${run.traceId} ${run.name} ${run.outcome}")
    }
    // #endregion filter

    // #region analytics
    // The same runs per release: how many, and how slow, beside the week before.
    val answer = mcpd.queryAnalytics(
        AnalyticsQuery(
            source = QuerySource.TRACES,
            filter = wanted,
            from = "-7d",
            measures = listOf(
                Measure(AggregateFn.COUNT),
                Measure(AggregateFn.P95, field = "duration_ms", label = "p95"),
            ),
            groupBy = listOf("release"),
            comparePrevious = true,
        ),
    )

    for (row in answer.groups) {
        println("${row.group} ${row.values} ${row.previous}")
    }
    // #endregion analytics

    mcpd.shutdown()
}
