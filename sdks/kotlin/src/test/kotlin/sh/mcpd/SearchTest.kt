package sh.mcpd

import kotlinx.coroutines.runBlocking
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.time.Instant
import sh.mcpd.search.allOf
import sh.mcpd.search.anyOf
import sh.mcpd.search.exists
import sh.mcpd.search.inTrace
import sh.mcpd.search.noneOf
import sh.mcpd.search.someSpan
import sh.mcpd.search.where

/** Combined filters, the thread list and analytics (contract section 5.0). */
class SearchTest {

    private val page = """{"traces":[],"spans":[],"threads":[],"page":{"has_more":false}}"""

    private fun json(text: String) = Json.parseToJsonElement(text)

    private fun against(answer: String, block: suspend (Mcpd, FakeMcpd) -> Unit) = runBlocking {
        FakeMcpd { _, _ -> 200 to answer }.use { server ->
            val mcpd = client(server)
            block(mcpd, server)
            mcpd.shutdown()
        }
    }

    @Test
    fun `each builder is the document the daemon reads`() {
        val a = where("outcome", FilterOp.EQ, "failed")
        val leaf = """{"field":"outcome","op":"eq","value":"failed"}"""
        assertEquals(json(leaf), a)
        assertEquals(
            json("""{"field":"metadata.teamName","op":"in","value":["x"]}"""),
            where("metadata.teamName", FilterOp.IN, listOf("x")),
        )
        assertEquals(
            json("""{"field":"start_time","op":"gte","value":"2026-03-01T00:00:00Z"}"""),
            where("start_time", FilterOp.GTE, Instant.parse("2026-03-01T00:00:00Z")),
        )
        assertEquals(json("""{"field":"resource_id","op":"exists","value":true}"""), exists("resource_id"))
        assertEquals(json("""{"and":[$leaf,$leaf]}"""), allOf(a, a))
        assertEquals(json("""{"or":[$leaf]}"""), anyOf(a))
        assertEquals(json("""{"not":$leaf}"""), noneOf(a))
        assertEquals(json("""{"not":{"or":[$leaf,$leaf]}}"""), noneOf(a, a))
        assertEquals(json("""{"some_span":$leaf}"""), someSpan(a))
        assertEquals(json("""{"in_trace":$leaf}"""), inTrace(a))
    }

    @Test
    fun `a search sends its filter as built and the client project`() = against(page) { mcpd, server ->
        mcpd.queryTraces(TraceSearch(filter = where("metadata.teamName", FilterOp.EQ, "myTeam"), from = "-7d", limit = 5))
        mcpd.querySpans(SpanSearch(project = "other", filter = inTrace(exists("cost"))))
        val (first, second) = server.requests
        assertEquals("/v1/api/traces/query", first.path)
        assertEquals(
            json(
                """{"project":"test","from":"-7d","limit":5,
                    "filter":{"field":"metadata.teamName","op":"eq","value":"myTeam"}}""",
            ),
            json(first.body),
        )
        assertEquals("/v1/api/spans/query", second.path)
        assertEquals(
            json("""{"project":"other","filter":{"in_trace":{"field":"cost","op":"exists","value":true}}}"""),
            json(second.body),
        )
    }

    @Test
    fun `an analytics answer keeps its own keys`() = against(
        """{"from":"2026-03-01T00:00:00Z","to":"2026-03-02T00:00:00Z","truncated":false,"groups":[
            {"group":{"metadata.teamName":"myTeam"},"values":{"p95_duration_ms":12.5},"previous":{"p95_duration_ms":null}}]}""",
    ) { mcpd, server ->
        val answer = mcpd.queryAnalytics(
            AnalyticsQuery(
                source = QuerySource.TRACES,
                measures = listOf(Measure(AggregateFn.P95, field = "duration_ms")),
                groupBy = listOf("metadata.teamName"),
                comparePrevious = true,
            ),
        )
        val sent = server.requests.single()
        assertEquals("/v1/api/analytics/query", sent.path)
        assertEquals(
            json(
                """{"project":"test","source":"traces","group_by":["metadata.teamName"],"compare_previous":true,
                    "measures":[{"agg":"p95","field":"duration_ms"}]}""",
            ),
            json(sent.body),
        )
        val row = answer.groups.single()
        assertEquals<Any?>(JsonObject(mapOf("metadata.teamName" to JsonPrimitive("myTeam"))), row.group)
        assertEquals<Any?>(JsonObject(mapOf("p95_duration_ms" to JsonPrimitive(12.5))), row.values)
        assertEquals<Any?>(JsonObject(mapOf("p95_duration_ms" to JsonNull)), row.previous)
    }

    @Test
    fun `the lists send metadata keys as written`() = against(page) { mcpd, server ->
        mcpd.listTraces(outcome = SpanOutcome.BLOCKED, finishReason = "length", metadata = mapOf("teamName" to "a"))
        mcpd.listSpans(toolVersion = "2.1", mcpServer = "files", minTimeToFirstTokenMs = 500.5)
        mcpd.listThreads(minRuns = 2, sort = "cost", tags = listOf("a", "b"))
        assertEquals(
            listOf(
                "/v1/api/traces?project=test&outcome=blocked&finish_reason=length&metadata.teamName=a",
                "/v1/api/spans?project=test&min_time_to_first_token_ms=500.5&tool_version=2.1&mcp_server=files",
                "/v1/api/threads?project=test&tags=a%2Cb&min_runs=2&sort=cost",
            ),
            server.requests.map { it.path },
        )
    }
}
