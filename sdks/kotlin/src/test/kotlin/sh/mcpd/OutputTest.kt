package sh.mcpd

import kotlinx.coroutines.delay
import kotlinx.coroutines.runBlocking
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonPrimitive
import kotlin.test.Test
import kotlin.test.assertContains
import kotlin.test.assertEquals
import kotlin.time.Duration
import kotlin.time.Duration.Companion.hours
import kotlin.time.Duration.Companion.milliseconds

/** Live output: what a body says while it runs, and reading it back (contract section 7.2). */
class OutputTest {
    private val lease = """{"lease_id": "lease-1", "run_id": "run-1", "project": "test", "definition_id": "support",
        "definition_version": 1, "step_key": "draft", "kind": "task", "attempt": 0, "effect": "at_least_once",
        "expires_at": "2026-09-01T10:00:00Z", "idempotency_key": "run-1:draft:0", "input": {}, "prior": {}, "correlation": {"project": "test"},
        "trace_id": "a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1", "span_id": "b2b2b2b2b2b2b2b2", "parent_span_id": "c3c3c3c3c3c3c3c3"}"""

    /** Serve one step that says [items], [pause] apart, with the deltas answered from [answers]. */
    private fun serve(items: List<Any?>, pause: Duration, vararg answers: Pair<Int, String>, check: (List<Received>, List<String>) -> Unit) = runBlocking {
        val replies = answers.toMutableList()
        FakeMcpd { received, _ ->
            when {
                received.path.endsWith("/claim") -> 200 to """{"leases": [$lease]}"""
                received.path.endsWith("/started") -> 200 to """{"expires_at": "2026-09-01T10:00:30Z", "reclaimed": false}"""
                received.path.endsWith("/deltas") -> if (replies.size > 1) replies.removeAt(0) else replies[0]
                else -> 200 to """{"run_status": "running", "next": "claim"}"""
            }
        }.use { server ->
            val mcpd = Mcpd(McpdConfig(endpoint = server.endpoint, project = "test", flushInterval = 1.hours))
            val errors = mutableListOf<String>()
            val worker = Worker(mcpd, workerId = "w-1", wait = Duration.ZERO, onError = { m, _ -> errors.add(m) })
            worker.register(
                Workflow("support").step("draft") { ctx ->
                    for (item in items) {
                        ctx.emit(item)
                        delay(pause)
                    }
                    "done"
                },
            )
            worker.claim(1)
            worker.drain()
            mcpd.shutdown()
            check(server.requests.toList(), errors)
        }
    }

    private fun sent(requests: List<Received>) =
        requests.filter { it.path.endsWith("/deltas") }.map { Json.parseToJsonElement(it.body).toString() }

    @Test
    fun `what a body said is sent in order and joined before the step ends`() =
        serve(listOf("Hel", "lo", mapOf("user_name" to "ada")), Duration.ZERO, 200 to """{"next": 2, "full": false}""") { requests, _ ->
            assertEquals(listOf("claim", "started", "deltas", "complete"), requests.map { it.path.substringAfterLast('/') })
            assertEquals(listOf("""{"index":0,"items":["Hello",{"user_name":"ada"}]}"""), sent(requests))
        }

    @Test
    fun `a delta that did not arrive is sent again and nothing is joined to it`() =
        serve(listOf("a", "b"), 400.milliseconds, 503 to "{}", 200 to """{"next": 2, "full": false}""") { requests, errors ->
            assertEquals(listOf("""{"index":0,"items":["a"]}""", """{"index":0,"items":["a","b"]}"""), sent(requests))
            assertEquals(emptyList(), errors)
        }

    @Test
    fun `a refused delta does not fail the step`() =
        serve(listOf("a"), Duration.ZERO, 404 to """{"error": "not_found", "message": "no"}""") { requests, errors ->
            assertEquals("complete", requests.last().path.substringAfterLast('/'))
            assertEquals(emptyList(), errors)
        }

    @Test
    fun `watchOutput goes on from the last delta until the run ends`() = runBlocking {
        fun page(n: Int, item: String, ended: Boolean) = 200 to
            """{"deltas": [{"n": $n, "step_key": "draft", "attempt": 0, "index": ${n - 1}, "items": ["$item"], "at": "2026-09-01T10:00:00Z"}], "next": $n, "ended": $ended}"""
        val pages = mutableListOf(page(1, "Hel", false), page(2, "lo", true))
        FakeMcpd { _, _ -> pages.removeAt(0) }.use { server ->
            val mcpd = Mcpd(McpdConfig(endpoint = server.endpoint, project = "test", flushInterval = 1.hours))
            var said = ""
            mcpd.watchOutput("run-1") { delta -> delta.items.forEach { said += it.jsonPrimitive.content } }
            assertEquals("Hello", said)
            assertContains(server.requests[1].path, "after=1")
            assertContains(server.requests[1].path, "wait_ms=20000")
            mcpd.shutdown()
        }
    }
}
