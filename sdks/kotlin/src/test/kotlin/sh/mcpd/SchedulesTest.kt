package sh.mcpd

import kotlinx.coroutines.runBlocking
import kotlinx.serialization.json.Json
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.time.Duration.Companion.hours
import kotlin.time.Instant

/** Schedules against a scripted daemon (contract section 7.6). */
class SchedulesTest {
    private val stored = """{
        "project": "test", "schedule_id": "nightly", "definition_id": "report", "cron": "30 2 * * *",
        "timezone": "Europe/Rome", "overlap": "allow", "missed": "skip", "state": "active",
        "next_fire_at": "2027-01-01T01:30:00Z", "upcoming": ["2027-01-01T01:30:00Z", "2027-01-02T01:30:00Z"],
        "created_at": "2026-12-31T00:00:00Z", "updated_at": "2026-12-31T00:00:00Z"}"""

    private fun against(answer: String, block: suspend (FakeMcpd, Mcpd) -> Unit) = runBlocking {
        FakeMcpd { _, _ -> 200 to answer }.use { server ->
            val mcpd = Mcpd(McpdConfig(endpoint = server.endpoint, project = "test", flushInterval = 1.hours))
            try {
                block(server, mcpd)
            } finally {
                mcpd.shutdown()
            }
        }
    }

    @Test
    fun `a schedule is stored whole and read back`() = against(stored) { server, mcpd ->
        val schedule = mcpd.putSchedule(
            "nightly", "report", ScheduleTiming.Cron("30 2 * * *", "Europe/Rome"),
            input = mapOf("day_of" to "\${fire_time}"),
            correlation = Correlation(project = "", userId = "u-1"),
            endAt = Instant.parse("2028-01-01T00:00:00Z"),
            overlap = ScheduleOverlap.ALLOW, missed = ScheduleMissed.SKIP,
        )
        mcpd.putSchedule("once", "report", ScheduleTiming.Once(Instant.parse("2027-01-01T00:00:00Z")))
        assertEquals("PUT /v1/api/schedules/nightly?project=test", server.requests[0].let { "${it.method} ${it.path}" })
        assertEquals(
            Json.parseToJsonElement(
                """{"definition_id": "report", "cron": "30 2 * * *", "timezone": "Europe/Rome",
                    "input": {"day_of": "${'$'}{fire_time}"}, "correlation": {"project": "test", "user_id": "u-1"},
                    "end_at": "2028-01-01T00:00:00Z", "overlap": "allow", "missed": "skip"}""",
            ),
            Json.parseToJsonElement(server.requests[0].body),
        )
        assertEquals(
            Json.parseToJsonElement("""{"definition_id": "report", "run_at": "2027-01-01T00:00:00Z"}"""),
            Json.parseToJsonElement(server.requests[1].body),
        )
        assertEquals(Instant.parse("2027-01-01T01:30:00Z"), schedule.nextFireAt)
        assertEquals(2, schedule.upcoming.size)
    }

    @Test
    fun `each call is named by its path`() {
        against(stored) { server, mcpd ->
            mcpd.getSchedule("nightly")
            mcpd.pauseSchedule("nightly")
            mcpd.resumeSchedule("nightly")
            // The scripted answer is not a run, and the call is what is tested.
            runCatching { mcpd.runSchedule("nightly", idempotencyKey = "click-1") }
            assertEquals(
                listOf(
                    "GET /v1/api/schedules/nightly?project=test",
                    "POST /v1/api/schedules/nightly/pause?project=test",
                    "POST /v1/api/schedules/nightly/resume?project=test",
                    "POST /v1/api/schedules/nightly/run?project=test",
                ),
                server.requests.map { "${it.method} ${it.path}" },
            )
            assertEquals("""{"idempotency_key":"click-1"}""", server.requests[3].body)
        }
        against("""{"schedules": [], "fires": [], "page": {"has_more": false}, "deleted": 1}""") { server, mcpd ->
            mcpd.listSchedules(definitionId = "report", limit = 5)
            mcpd.listScheduleFires("nightly", limit = 2)
            mcpd.deleteSchedule("nightly")
            assertEquals(
                listOf(
                    "GET /v1/api/schedules?project=test&definition_id=report&limit=5",
                    "GET /v1/api/schedules/nightly/fires?project=test&limit=2",
                    "DELETE /v1/api/schedules/nightly?project=test",
                ),
                server.requests.map { "${it.method} ${it.path}" },
            )
        }
    }
}
