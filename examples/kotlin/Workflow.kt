// A durable workflow in Kotlin: the graph goes to the daemon as a definition,
// the step bodies stay in this process for a Worker to serve.
//
// The regions are read into the documentation at build time.
// #region setup
import sh.mcpd.Backoff
import sh.mcpd.Effect
import sh.mcpd.Mcpd
import sh.mcpd.McpdConfig
import sh.mcpd.RetryPolicy
import sh.mcpd.RetryableException
import sh.mcpd.ScheduleTiming
import sh.mcpd.SpanKind
import sh.mcpd.StepOptions
import sh.mcpd.Suspension
import sh.mcpd.Worker
import sh.mcpd.Workflow
import sh.mcpd.getRun
import sh.mcpd.predicate
import sh.mcpd.publishEvent
import sh.mcpd.putSchedule
import sh.mcpd.startRun
import sh.mcpd.watchOutput
import sh.mcpd.watchRun
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.double
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlin.time.Duration.Companion.days
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.seconds
// #endregion setup

fun deliver(text: String, idempotencyKey: String): Boolean =
    text.isNotEmpty() && idempotencyKey.isNotEmpty()

fun write(topic: String): List<String> = listOf("A note ", "about ", topic)

fun main() = runBlocking {
    val mcpd = Mcpd(McpdConfig(project = "support"))

    // #region workflow
    val support = Workflow("support_ticket")
        .step("classify") { ctx ->
            val ticket = ctx.input<JsonObject>()["ticket"]!!.jsonPrimitive.content
            mapOf("kind" to if (ticket.startsWith("Q")) "question" else "bug")
        }
        .agent("draft", StepOptions(input = mapOf("kind" to "\${steps.classify.output.kind}"))) {
            ctx ->
            // Your own model call, recorded under this step in the run's trace.
            // Its usage is summed into the step, so the daemon prices the run.
            ctx.span("model_call", SpanKind.MODEL_GENERATION) { span ->
                span.setModel("claude-sonnet-4", "anthropic")
                span.setUsage(inputTokens = 812, outputTokens = 37)
            }
            "an answer to a " + ctx.input<JsonObject>()["kind"]!!.jsonPrimitive.content
        }
        .waitFor(
            "approval", "approved", "\${input.ticket}", 7.days,
            StepOptions(guard = predicate("steps.classify.output.kind", "eq", "bug")),
        )
        .step(
            "send",
            StepOptions(
                input = mapOf("text" to "\${steps.draft.output}"),
                effect = Effect.AT_MOST_ONCE,
                retry = RetryPolicy(
                    maxAttempts = 3, backoff = Backoff.EXPONENTIAL, initial = 500.milliseconds,
                ),
            ),
        ) { ctx ->
            val text = ctx.input<JsonObject>()["text"]!!.jsonPrimitive.content
            if (!deliver(text, ctx.idempotencyKey)) {
                throw RetryableException("mail relay busy", retryAfter = 2.seconds)
            }
            mapOf("sent" to true)
        }
        .output(mapOf("sent" to "\${steps.send.output.sent}"))
    // #endregion workflow

    // #region suspend
    // A body that finds out only while it runs that a person has to decide. The
    // answer runs it again from the first line, so it reads the answer first.
    val approval = mapOf(
        "type" to "object",
        "properties" to mapOf("approved" to mapOf("type" to "boolean")),
        "required" to listOf("approved"),
    )
    val refunds = Workflow("refund")
        .step("refund") { ctx ->
            val input = ctx.input<JsonObject>()
            val amount = input["amount"]!!.jsonPrimitive.double
            if (amount <= 100) return@step mapOf("refunded" to true)
            val answer = ctx.resume ?: ctx.suspendStep(
                Suspension(
                    1.days,
                    message = "Refund $amount for ${input["order"]}?",
                    payloadSchema = approval,
                ),
            )
            val approved = answer.payload!!.jsonObject["approved"]!!.jsonPrimitive.boolean
            if (!approved) ctx.endRun() // the run ends here, succeeded, with this output
            mapOf("refunded" to approved)
        }
    // #endregion suspend

    // #region emit
    // Each piece of the answer goes to whoever is watching, as the model writes it.
    val notes = Workflow("note")
        .step("write") { ctx ->
            val text = StringBuilder()
            for (piece in write(ctx.input<JsonObject>()["topic"]!!.jsonPrimitive.content)) {
                ctx.emit(piece)
                text.append(piece)
            }
            mapOf("text" to text.toString())
        }
    // #endregion emit

    // #region worker
    // Serve step bodies for as long as this process lives: register, long-poll
    // for leases, heartbeat while a body runs, answer every 409 by its reason.
    val worker = Worker(mcpd, concurrency = 8).register(support, refunds, notes)
    // The definitions first, so a run that starts right away finds its workflow.
    worker.registerDefinitions()
    launch { worker.serve() }
    // #endregion worker

    // #region run
    // Start a run from anywhere that holds an execute key, answer the wait from
    // a webhook, then follow the journal to the end and read the run.
    val run = mcpd.startRun("support_ticket", input = mapOf("ticket" to "Q-42"))

    // A repeat of this event id is a duplicate, not a second event.
    mcpd.publishEvent("approved", "Q-42", payload = mapOf("by" to "ops"), eventId = "hook-1")

    mcpd.watchRun(run.runId) { event -> println("${event.seq} ${event.kind}") }
    val detail = mcpd.getRun(run.runId)
    println("${detail.run.status} ${detail.run.output}")
    // #endregion run

    // #region output
    // Print what the bodies of a run say, as they say it, until the run ends.
    val note = mcpd.startRun("note", input = mapOf("topic" to "refunds"))
    mcpd.watchOutput(note.runId) { delta ->
        delta.items.forEach { print(it.jsonPrimitive.content) }
    }
    // #endregion output

    // #region schedule
    // Start a run every weekday at nine in Rome. Storing it again replaces it,
    // so this belongs in the same place as your deploy.
    val daily = mcpd.putSchedule(
        "daily_check",
        "support_ticket",
        ScheduleTiming.Cron("0 9 * * mon-fri", "Europe/Rome"),
        input = mapOf("ticket" to "Q: what is still open at \${fire_time}?"),
    )
    println("next: ${daily.nextFireAt}")
    // #endregion schedule

    worker.stop()
    mcpd.shutdown()
}
