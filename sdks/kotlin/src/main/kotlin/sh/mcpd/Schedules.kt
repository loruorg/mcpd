package sh.mcpd

import kotlin.time.Instant

/*
 * Schedules: runs the daemon starts by itself, on a cron expression or once.
 *
 * [putSchedule] stores a schedule whole, so a deploy can send the same one
 * every time. The daemon works out the fire times and claims each fire in the
 * transaction that starts its run.
 */

/** When a schedule fires. */
sealed interface ScheduleTiming {
    /**
     * On a cron expression: five fields, such as `30 2 * * mon-fri`, or `@daily`
     * and the like, read in [timezone], an IANA name.
     */
    data class Cron(val expression: String, val timezone: String = "UTC") : ScheduleTiming

    /** Once, at an instant. */
    data class Once(val at: Instant) : ScheduleTiming
}

private fun path(id: String, call: String = "") =
    "/v1/api/schedules/" + java.net.URLEncoder.encode(id, Charsets.UTF_8).replace("+", "%20") + call

/**
 * Create a schedule, or replace it. One that is paused stays paused.
 *
 * [input] is a template that can read `${fire_time}` and `${schedule_id}`.
 * [overlap] is what a fire does while a run is still running (default `skip`),
 * and [missed] what the fires that passed while no daemon ran come to (default
 * `run_once`). Without [version] each fire runs the highest stored one. [onEnd]
 * names the saved destination to tell when a run it started ends.
 */
suspend fun Mcpd.putSchedule(
    id: String,
    definition: String,
    timing: ScheduleTiming,
    input: Any? = null,
    version: Int? = null,
    correlation: Correlation? = null,
    endAt: Instant? = null,
    overlap: ScheduleOverlap? = null,
    missed: ScheduleMissed? = null,
    project: String = config.project,
    onEnd: OnEnd? = null,
): Schedule {
    val cron = timing as? ScheduleTiming.Cron
    val doc = ScheduleDocument(
        definitionId = definition,
        version = version,
        input = input?.let { toJsonElement(it) },
        correlation = correlation?.let { if (it.project.isEmpty()) it.copy(project = project) else it },
        cron = cron?.expression,
        timezone = cron?.timezone,
        runAt = (timing as? ScheduleTiming.Once)?.at,
        endAt = endAt,
        overlap = overlap,
        missed = missed,
        onEnd = onEnd,
    )
    return transport.putJson(
        path(id), listOf("project" to project),
        json.encodeToString(ScheduleDocument.serializer(), doc), Schedule.serializer(),
    )
}

/** One schedule, with its next five fire times and the last thing it did. */
suspend fun Mcpd.getSchedule(id: String, project: String = config.project): Schedule =
    transport.getJson(path(id), listOf("project" to project), Schedule.serializer())

/** The project's schedules, by id. */
suspend fun Mcpd.listSchedules(
    definitionId: String? = null,
    limit: Int? = null,
    cursor: String? = null,
    project: String = config.project,
): ScheduleListResponse = transport.getJson(
    "/v1/api/schedules",
    listOf("project" to project, "definition_id" to definitionId, "limit" to limit?.toString(), "cursor" to cursor),
    ScheduleListResponse.serializer(),
)

/** Delete a schedule and its history. The runs it started stay. */
suspend fun Mcpd.deleteSchedule(id: String, project: String = config.project) {
    transport.deleteJson(path(id), listOf("project" to project), DeleteResult.serializer())
}

/** Stop a schedule's fires until it is resumed. */
suspend fun Mcpd.pauseSchedule(id: String, project: String = config.project): Schedule =
    transport.postJson(path(id, "/pause"), listOf("project" to project), "{}", Schedule.serializer())

/**
 * Start a schedule's fires again, from the first after now. What passed while
 * it was paused is not made up.
 */
suspend fun Mcpd.resumeSchedule(id: String, project: String = config.project): Schedule =
    transport.postJson(path(id, "/resume"), listOf("project" to project), "{}", Schedule.serializer())

/** Start one run now, whatever `overlap` says. The next fire does not move. */
suspend fun Mcpd.runSchedule(id: String, idempotencyKey: String? = null, project: String = config.project): Run =
    transport.postJson(
        path(id, "/run"), listOf("project" to project),
        json.encodeToString(RunScheduleRequest.serializer(), RunScheduleRequest(idempotencyKey)), Run.serializer(),
    )

/** A schedule's history, newest first: every fire that started, was skipped, was missed or failed. */
suspend fun Mcpd.listScheduleFires(
    id: String,
    limit: Int? = null,
    cursor: String? = null,
    project: String = config.project,
): ScheduleFireListResponse = transport.getJson(
    path(id, "/fires"),
    listOf("project" to project, "limit" to limit?.toString(), "cursor" to cursor),
    ScheduleFireListResponse.serializer(),
)
