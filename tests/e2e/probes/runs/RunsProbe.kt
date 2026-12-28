// The canonical run, served in Kotlin. Prints one JSON line at the end.
import sh.mcpd.Correlation
import sh.mcpd.Effect
import sh.mcpd.Backoff
import sh.mcpd.Mcpd
import sh.mcpd.McpdConfig
import sh.mcpd.RetryPolicy
import sh.mcpd.RetryableException
import sh.mcpd.RunStatus
import sh.mcpd.SpanKind
import sh.mcpd.StepOptions
import sh.mcpd.Suspension
import sh.mcpd.exists
import sh.mcpd.Worker
import sh.mcpd.Concurrency
import sh.mcpd.Workflow
import sh.mcpd.getRun
import sh.mcpd.publishEvent
import sh.mcpd.startRun
import sh.mcpd.watchOutput
import kotlinx.coroutines.delay
import kotlinx.coroutines.runBlocking
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import java.io.File
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.seconds

fun main() = runBlocking {
    val canonical = Json.parseToJsonElement(File("tests/e2e/probes/runs/canonical.json").readText()).jsonObject
    val definitionId = canonical["definition_id"]!!.jsonPrimitive.content
    val mcpd = Mcpd(McpdConfig(endpoint = System.getenv("MCPD_ENDPOINT"), project = System.getenv("MCPD_PROJECT")))

    val childId = canonical["child_definition_id"]!!.jsonPrimitive.content
    val confirm = canonical["confirm"]!!.jsonObject
    val eventKey = canonical["event"]!!.jsonObject["key"]!!.jsonPrimitive.content
    val child = Workflow(childId)
        .step("count") { ctx -> ctx.input<JsonObject>()["text"]!!.jsonPrimitive.content.length }
        .output("\${steps.count.output}")

    val wf = Workflow(definitionId, concurrency = Concurrency(50, "\${input.ticket}"), priority = 5)
        .step("classify") { ctx ->
            val ticket = ctx.input<JsonObject>()["ticket"]!!.jsonPrimitive.content
            mapOf("kind" to if (ticket.startsWith("Q")) "question" else "bug")
        }
        .agent("draft", StepOptions(input = mapOf("kind" to "\${steps.classify.output.kind}"))) { ctx ->
            val kind = ctx.input<JsonObject>()["kind"]!!.jsonPrimitive.content
            ctx.setState(mapOf("drafted" to true))
            ctx.span("model_call", SpanKind.MODEL_GENERATION) { span ->
                span.setModel("claude-sonnet-4", "anthropic")
                span.setUsage(inputTokens = 120, outputTokens = 40)
            }
            ctx.emit("an answer")
            ctx.emit(" to a $kind")
            ctx.emit(mapOf("draftedFor" to kind))
            "an answer to a $kind"
        }
        .waitFor("approval", "approved", "\${input.ticket}", 60.seconds, StepOptions(acceptParked = true,
            message = "Send the answer to \${input.ticket}?", payloadSchema = mapOf("type" to "object", "required" to listOf("by"))))
        .step(
            "send",
            StepOptions(
                input = mapOf("text" to "\${steps.draft.output}", "by" to "\${steps.approval.output.by}"),
                effect = Effect.AT_MOST_ONCE,
                retry = RetryPolicy(maxAttempts = 2, backoff = Backoff.FIXED, initial = 100.milliseconds),
            ),
        ) { ctx ->
            if (ctx.attempt == 0) throw RetryableException("relay busy", retryAfter = 100.milliseconds)
            mapOf("sent" to true, "by" to ctx.input<JsonObject>()["by"]!!.jsonPrimitive.content)
        }
        .parallel("close") {
            subworkflow("archive", childId, StepOptions(input = mapOf("text" to "\${steps.draft.output}")))
            waitFor("filed", "filed", "\${input.ticket}", 60.seconds, StepOptions(guard = exists("input.file")))
        }
        .step(
            "confirm",
            StepOptions(input = mapOf("answer" to "\${steps.draft.output}", "sent" to "\${steps.send.output.sent}", "archived" to "\${steps.close.archive.output}")),
        ) { ctx ->
            val input = ctx.input<JsonObject>()
            val answer = ctx.resume ?: ctx.suspendStep(
                Suspension(60.seconds, message = "Close Q-41?", keep = mapOf("archived" to input["archived"]), event = confirm["name"]!!.jsonPrimitive.content, key = eventKey),
            )
            ctx.endRun()
            mapOf("answer" to input["answer"], "sent" to input["sent"], "by" to answer.payload!!.jsonObject["by"])
        }
        .step("never") { "the run ended before this" }
        .output(mapOf("answer" to "\${steps.draft.output}", "sent" to "\${steps.send.output.sent}", "by" to "\${steps.send.output.by}"))

    val worker = Worker(mcpd, workerId = "probe-kotlin", wait = 1.seconds, onError = { m, e -> throw IllegalStateException("$m: $e") }).register(child, wf)
    worker.registerDefinitions()

    val correlation = canonical["correlation"]!!.jsonObject
    val run = mcpd.startRun(
        definitionId,
        input = canonical["input"],
        correlation = Correlation(project = "", sessionId = correlation["session_id"]!!.jsonPrimitive.content, userId = correlation["user_id"]!!.jsonPrimitive.content),
    )
    val event = canonical["event"]!!.jsonObject
    val first = mcpd.publishEvent(event["name"]!!.jsonPrimitive.content, event["key"]!!.jsonPrimitive.content, payload = event["payload"], eventId = event["event_id"]!!.jsonPrimitive.content)
    val second = mcpd.publishEvent(event["name"]!!.jsonPrimitive.content, event["key"]!!.jsonPrimitive.content, payload = event["payload"], eventId = event["event_id"]!!.jsonPrimitive.content)
    mcpd.publishEvent(confirm["name"]!!.jsonPrimitive.content, eventKey, payload = confirm["payload"], eventId = confirm["event_id"]!!.jsonPrimitive.content)

    var detail = mcpd.getRun(run.runId)
    repeat(60) {
        if (detail.run.status != RunStatus.RUNNING) return@repeat
        worker.claim(4)
        worker.drain()
        detail = mcpd.getRun(run.runId)
        if (detail.run.status == RunStatus.RUNNING) delay(100)
    }
    val said = mutableListOf<JsonElement>()
    mcpd.watchOutput(run.runId) { delta -> said += delta.items }
    mcpd.shutdown()
    println("""{"run_id":"${run.runId}","trace_id":"${run.traceId}","status":"${detail.run.status.wire}","publish":["${first.outcome.wire}","${second.outcome.wire}"],"said":${JsonArray(said)}}""")
}
