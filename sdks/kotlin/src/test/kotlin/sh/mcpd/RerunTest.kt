package sh.mcpd

import kotlinx.coroutines.runBlocking
import kotlinx.serialization.json.Json
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.time.Duration.Companion.hours
import kotlin.time.Instant

/** Running a run again, against a scripted daemon (contract section 7.4). */
class RerunTest {
    private fun against(status: Int, answer: String, block: suspend (FakeMcpd, Mcpd) -> Unit) = runBlocking {
        FakeMcpd { _, _ -> status to answer }.use { server ->
            val mcpd = Mcpd(McpdConfig(endpoint = server.endpoint, project = "test", flushInterval = 1.hours))
            try {
                block(server, mcpd)
            } finally {
                mcpd.shutdown()
            }
        }
    }

    @Test
    fun `a rerun sends what it was given and nothing else`() {
        against(200, "{}") { server, mcpd ->
            // The scripted answer is not a run, and the call is what is tested.
            runCatching {
                mcpd.rerunRun("run-1", "draft", mapOf("n" to 2), 3, repeatAtMostOnce = true, idempotencyKey = "click-1")
            }
            runCatching { mcpd.rerunRun("run-1") }
            runCatching { mcpd.listRuns(userId = "u-1", from = Instant.parse("2027-01-01T00:00:00Z"), rerunOf = "run-1") }
            assertEquals("POST /v1/api/runs/run-1/rerun", server.requests[0].let { "${it.method} ${it.path}" })
            assertEquals(
                Json.parseToJsonElement(
                    """{"from_step": "draft", "input": {"n": 2}, "version": 3,
                        "repeat_at_most_once": true, "idempotency_key": "click-1"}""",
                ),
                Json.parseToJsonElement(server.requests[0].body),
            )
            assertEquals("{}", server.requests[1].body)
            assertEquals("/v1/api/runs?project=test&user_id=u-1&from=2027-01-01T00%3A00%3A00Z&rerun_of=run-1", server.requests[2].path)
        }
    }

    @Test
    fun `a rerun names the steps that would run twice`() {
        val refusal = """{"error": "would_repeat", "message": "would repeat charge", "steps": ["charge"]}"""
        against(409, refusal) { _, mcpd ->
            val error = assertFailsWith<WouldRepeatException> { mcpd.rerunRun("run-1") }
            assertEquals(listOf("charge"), error.steps)
            assertEquals("would repeat charge", error.message)
        }
    }

    @Test
    fun `a start and a schedule say whom to tell`() {
        against(200, "{}") { server, mcpd ->
            val target = OnEnd(url = "https://x.test/h", secret = "sixteen characters", statuses = listOf(RunStatus.FAILED))
            runCatching { mcpd.startRun("order", priority = 3, onEnd = target) }
            runCatching {
                mcpd.putSchedule("nightly", "order", ScheduleTiming.Cron("@daily"), onEnd = OnEnd(destinationId = "dst_1"))
            }
            assertEquals(
                Json.parseToJsonElement(
                    """{"project": "test", "definition_id": "order", "priority": 3, "on_end":
                        {"url": "https://x.test/h", "secret": "sixteen characters", "statuses": ["failed"]}}""",
                ),
                Json.parseToJsonElement(server.requests[0].body),
            )
            assertEquals(
                Json.parseToJsonElement(
                    """{"definition_id": "order", "cron": "@daily", "timezone": "UTC", "on_end": {"destination_id": "dst_1"}}""",
                ),
                Json.parseToJsonElement(server.requests[1].body),
            )
        }
    }
}
