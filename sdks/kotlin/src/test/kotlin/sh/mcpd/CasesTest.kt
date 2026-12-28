package sh.mcpd

import kotlinx.coroutines.delay
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import sh.mcpd.testing.TestClient
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.ConcurrentLinkedQueue
import java.util.concurrent.atomic.AtomicInteger
import kotlin.test.Test
import kotlin.test.assertContains
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertFalse
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue

/**
 * The rest of experiments (contract section 5.2): conversations, the pinned
 * version, paged scoring, pass marks and tool mocks.
 */
class CasesTest {

    private fun body(request: Received): JsonObject = testJson.parseToJsonElement(request.body).jsonObject

    private fun json(text: String): JsonElement = testJson.parseToJsonElement(text)

    /** Answers the experiment endpoints, and [scripted] answers for a path's last word first. */
    private fun daemon(items: String = "[]", scripted: Map<String, List<String>> = emptyMap()): FakeMcpd {
        val queues = scripted.mapValues { ConcurrentLinkedQueue(it.value) }
        return FakeMcpd { request, _ ->
            val path = request.path.substringBefore('?')
            val next = queues[path.substringAfterLast('/')]?.poll()
            when {
                next != null -> 200 to next
                path == "/v1/api/experiments" ->
                    200 to JsonObject(
                        body(request) + mapOf("experiment_id" to JsonPrimitive("exp1"), "dataset_version" to JsonPrimitive(7)),
                    ).toString()
                path.endsWith("/items") -> 200 to items
                path.endsWith("/score") -> 200 to """{"traces_scored":1,"scores_written":1,"skipped":[],"scores":[]}"""
                path.endsWith("/results") ->
                    200 to """{"experiment_id":"exp1","items":[],"scorers":[],"runs":0,"failed":0}"""
                else -> 404 to """{"error":"no route"}"""
            }
        }
    }

    private fun testClient(server: FakeMcpd): TestClient =
        TestClient(McpdConfig(endpoint = server.endpoint, project = "p"))

    @Test
    fun `a conversation sends its turns in order on one thread and stops at a failure`() = runBlocking {
        fun talk(id: String, vararg turns: String) =
            """{"item_id":"$id","dataset_id":"ds1","input":null,"turns":[${turns.joinToString { """{"input":"$it"}""" }}]}"""
        daemon("[${talk("talk", "one", "two", "three")},${talk("cut", "boom", "never")}]").use { server ->
            val test = testClient(server)
            val mcpd = test.client
            val seen = ConcurrentHashMap<String, List<String>>()
            mcpd.runExperiment(
                "ds1", datasetVersion = 7, passMarks = passMarks(gates = listOf("no_errors")), baselineId = "exp0",
            ) { input ->
                val now = assertNotNull(mcpd.currentCase())
                val text = input.jsonPrimitive.content
                seen.merge(now.item.itemId, listOf("${now.turn}$text")) { a, b -> a + b }
                delay(1)
                if (text == "boom") throw IllegalStateException("no")
                text
            }
            assertEquals(listOf("1one", "2two", "3three"), seen["talk"])
            assertEquals(listOf("1boom"), seen["cut"])
            assertNull(mcpd.currentCase())

            val talk = test.spans(name = "ds1").filter { it.correlation.threadId == "exp1:talk" }
            assertEquals(listOf("1", "2", "3"), talk.map { it.attributes!!.jsonObject["mcpd.dataset_turn"]!!.jsonPrimitive.content })
            assertEquals(3, talk.map { it.traceId }.toSet().size)
            assertContains(server.requests.first { it.path.contains("/items") }.path, "version=7")
            val created = body(server.requests.first())
            assertEquals(json("""{"gates":["no_errors"],"thresholds":[]}"""), created["pass_marks"])
            assertEquals("exp0", created["baseline_id"]?.jsonPrimitive?.contentOrNull)
            test.shutdown()
        }
    }

    @Test
    fun `scoring follows a cursor to the last run`() = runBlocking {
        val pages = listOf(
            """{"traces_scored":2,"scores_written":2,"next_cursor":"t2","skipped":[],"scores":[]}""",
            """{"traces_scored":1,"scores_written":0,"skipped":[{"scorer_id":"x","trace_id":"t3","reason":"r"}],"scores":[]}""",
        )
        daemon(scripted = mapOf("score" to pages)).use { server ->
            val test = testClient(server)
            val total = test.client.scoreExperiment("exp1", listOf("x"))
            assertEquals(listOf(3, 2, 1), listOf(total.tracesScored, total.scoresWritten, total.skipped.size))
            assertEquals(
                listOf("""{"scorers":["x"]}""", """{"scorers":["x"],"cursor":"t2"}"""),
                server.requests.map { it.body },
            )
            test.shutdown()
        }
    }

    @Test
    fun `assertPassed names each mark that does not hold`() = runBlocking {
        fun mark(scorer: String, passed: Boolean, reason: String) =
            """{"scorer_id":"$scorer","kind":"gate","passed":$passed,"n":3,"missing":0,"reason":"$reason"}"""
        fun verdict(status: String, vararg marks: String) =
            """{"status":"$status","decided_at":"2026-01-01T00:00:00Z","marks":[${marks.joinToString()}]}"""
        val verdicts = listOf(
            verdict("passed", mark("no_errors", true, "all")),
            verdict("failed", mark("no_errors", true, "all"), mark("contains", false, "the worst is 0")),
            verdict("scored"),
        )
        daemon(scripted = mapOf("verdict" to verdicts)).use { server ->
            val test = testClient(server)
            val marks = passMarks(
                gates = listOf("no_errors"),
                min = mapOf("faithfulness" to 0.7),
                max = mapOf("faithfulness" to 0.9, "toxicity" to 0.1),
            )
            assertEquals(VerdictStatus.PASSED, test.client.assertPassed("exp/1", marks).status)
            assertEquals("/v1/api/experiments/exp%2F1/verdict?project=p", server.requests[0].path)
            assertEquals(
                json(
                    """{"gates":["no_errors"],"thresholds":[{"scorer_id":"faithfulness","min":0.7,"max":0.9},
                       {"scorer_id":"toxicity","max":0.1}]}""",
                ),
                body(server.requests[0])["pass_marks"],
            )
            val failed = assertFailsWith<AssertionError> { test.client.assertPassed("exp1") }
            assertContains(failed.message!!, "contains (gate): the worst is 0")
            assertFalse(failed.message!!.contains("no_errors"))
            assertEquals("{}", server.requests[1].body, "no marks uses the stored ones")
            val unmarked = assertFailsWith<ExperimentNotPassedError> { test.client.assertPassed("exp1") }
            assertContains(unmarked.message!!, "no pass marks")
            test.shutdown()
        }
    }

    @Test
    fun `a case answers tools from its mocks and refuses the rest`() = runBlocking {
        val mocks = """[{"tool":"find","output":{"city":"anywhere"}},
            {"tool":"find","input":{"id":1,"by":"x"},"output":{"city":"Leeds"}},
            {"tool":"refund","error":"card expired"}]"""
        val items = """[{"item_id":"mocked","dataset_id":"ds1","input":"mocked","tool_mocks":$mocks},
            {"item_id":"none","dataset_id":"ds1","input":"none","tool_mocks":[]},
            {"item_id":"real","dataset_id":"ds1","input":"real"}]"""
        daemon(items).use { server ->
            val test = testClient(server)
            val mcpd = test.client
            val calls = AtomicInteger()
            val told = ConcurrentHashMap<String, List<Result<JsonElement>>>()
            val real: suspend (Any?) -> Any? = { calls.incrementAndGet(); mapOf("city" to "real") }
            mcpd.runExperiment("ds1") { input ->
                told[input.jsonPrimitive.content] = listOf(
                    "find" to mapOf("by" to "x", "id" to 1),
                    "find" to mapOf("id" to 2),
                    "refund" to emptyMap(),
                    "delete" to emptyMap(),
                ).map { (tool, args) ->
                    // Through a span and a dispatcher of the target's own.
                    runCatching {
                        mcpd.span("plan") { withContext(kotlinx.coroutines.Dispatchers.IO) { mcpd.callTool(tool, args, real) } }
                    }
                }
                "done"
            }
            val mocked = told.getValue("mocked")
            assertEquals(json("""{"city":"Leeds"}"""), mocked[0].getOrThrow())
            assertEquals(json("""{"city":"anywhere"}"""), mocked[1].getOrThrow())
            assertEquals("card expired", mocked[2].exceptionOrNull()?.message)
            val refused = mocked[3].exceptionOrNull()
            assertTrue(refused is UndeclaredToolException, "$refused")
            assertContains(refused.message!!, "find, refund")
            assertTrue(told.getValue("none").all { it.exceptionOrNull() is UndeclaredToolException })
            assertTrue(told.getValue("real").all { it.getOrThrow() == json("""{"city":"real"}""") })
            assertEquals(4, calls.get(), "a mocked or refused call reached the real tool")

            val answered = test.spans(name = "find").filter { it.attributes?.jsonObject?.containsKey("mcpd.tool_mocked") == true }
            assertEquals(listOf(SpanKind.TOOL_CALL, SpanKind.TOOL_CALL), answered.map { it.kind })
            assertEquals(json("""{"city":"Leeds"}"""), answered[0].output)
            assertEquals(2, test.spans(name = "delete").count { it.status == SpanStatus.ERROR })
            assertEquals(json("""{"city":"real"}"""), mcpd.callTool("find", 1, real), "outside a case")
            test.shutdown()
        }
    }
}
