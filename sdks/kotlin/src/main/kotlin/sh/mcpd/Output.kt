package sh.mcpd

import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeoutOrNull
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonPrimitive
import kotlin.time.Duration
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.seconds

/** How long the first item of a batch waits for others. */
private val GATHER = 100.milliseconds

/** How long a batch that could not be sent waits. */
private val AGAIN = 1.seconds

/** How long the end of a step waits for the last of it to be sent. */
private val FLUSH = 5.seconds

/** The most items one call takes. */
private const val BATCH = 500

/** The most items kept while the daemon cannot be reached. */
private const val HELD = 10_000

/** Text is joined to the text before it up to this many characters. */
private const val JOINED = 8_192

/** How long one read of a run's output waits for more. */
private val POLL = 20.seconds

/** How many reads in a row may fail before a watch gives up. */
private const val RECONNECTS = 5

/**
 * Sends what a body says while it runs, beside the body. What was pushed goes to
 * the daemon in order, a batch at a time, and what cannot be sent is tried again
 * until the step ends. The body never hears about any of it: this is for whoever
 * is watching, and the step's output is what the run goes on with.
 */
internal class OutputSender(private val scope: CoroutineScope, private val send: suspend (AppendDeltas) -> DeltaAck) {
    private val lock = Any()
    private var held = mutableListOf<JsonElement>()

    /** Whether text may join the newest item. Not once it was sent: the daemon may have it. */
    private var open = false
    private var index = 0L
    private var stopped = false
    private var job: Job? = null
    private val pushed = Channel<Unit>(Channel.CONFLATED)
    private val finishing = CompletableDeferred<Unit>()

    fun push(item: JsonElement) {
        synchronized(lock) {
            if (finishing.isCompleted) return
            val last = held.lastOrNull().takeIf { open }
            if (item.isText() && last.isText() && last!!.text().length + item.text().length <= JOINED) {
                held[held.size - 1] = JsonPrimitive(last.text() + item.text())
            } else if (held.size < HELD) {
                held.add(item)
                open = true
            }
            if (job == null) job = scope.launch { run() }
        }
        pushed.trySend(Unit)
    }

    /** Send what is left, once, and take nothing more. */
    suspend fun finish() {
        val sending = synchronized(lock) {
            finishing.complete(Unit)
            job
        }
        pushed.trySend(Unit)
        withTimeoutOrNull(FLUSH) { sending?.join() }
        stop()
    }

    /** Take nothing more and send nothing more. */
    fun stop() {
        synchronized(lock) {
            stopped = true
            held = mutableListOf()
        }
        finishing.complete(Unit)
        pushed.trySend(Unit)
    }

    private suspend fun run() {
        var pause = GATHER
        while (true) {
            if (synchronized(lock) { held.isEmpty() } && !finishing.isCompleted) pushed.receive()
            val last = withTimeoutOrNull(pause) { finishing.await() } != null
            pause = if (drain()) GATHER else AGAIN
            if (last) return
        }
    }

    /** Send what is held. False when some of it has to be tried again. */
    private suspend fun drain(): Boolean {
        while (true) {
            val batch = synchronized(lock) {
                if (stopped || held.isEmpty()) return true
                held.take(BATCH).also { held = held.drop(it.size).toMutableList() }
            }
            try {
                val ack = send(AppendDeltas(index = index, items = batch))
                index += batch.size
                if (ack.full) stop()
            } catch (e: CancellationException) {
                throw e
            } catch (e: McpdException) {
                if (e.mayPass()) {
                    synchronized(lock) {
                        if (!stopped) held = (batch + held).toMutableList()
                        open = false
                    }
                    return false
                }
                // An answer that will not change: the lease is lost, or this
                // daemon does not take the call.
                stop()
            }
        }
    }
}

/** Whether asking again may be answered differently. */
private fun McpdException.mayPass(): Boolean = when (this) {
    is StepConflictException -> false
    else -> status == null || status == 429 || status in 502..504
}

private fun JsonElement?.isText() = this is JsonPrimitive && this !is JsonNull && isString
private fun JsonElement.text() = (this as JsonPrimitive).content

/** Send some of what a body says while it runs. A worker does this for [StepContext.emit]. */
suspend fun Mcpd.appendDeltas(leaseId: String, deltas: AppendDeltas): DeltaAck =
    transport.postJson("/v1/api/steps/$leaseId/deltas", emptyList(), json.encodeToString(AppendDeltas.serializer(), deltas), DeltaAck.serializer())

/**
 * What the bodies of a run have said while they run, after the delta numbered
 * [after], of one [step] or of all. [wait] is how long the daemon may wait for
 * output when there is none. What was said is kept for one hour.
 */
suspend fun Mcpd.runDeltas(
    runId: String,
    after: Long = 0,
    step: String? = null,
    limit: Int? = null,
    wait: Duration = Duration.ZERO,
): RunDeltaPage = transport.getJson(
    "/v1/api/runs/$runId/deltas",
    listOf(
        "after" to after.toString(), "step" to step, "limit" to limit?.toString(),
        "wait_ms" to wait.inWholeMilliseconds.toString(),
    ),
    RunDeltaPage.serializer(),
    wait = wait,
)

/**
 * Hand what the bodies of a run say to [block] as they say it, after the delta
 * numbered [after], until the run ends. A connection that is lost is made again
 * and goes on where it was. Reads that keep failing end it with the last
 * exception, and passing the `n` of the last delta goes on from there.
 */
suspend fun Mcpd.watchOutput(runId: String, after: Long = 0, block: suspend (StepDelta) -> Unit) {
    var last = after
    var failed = 0
    while (true) {
        val page = try {
            runDeltas(runId, last, wait = POLL)
        } catch (e: McpdException) {
            if (!e.mayPass() || ++failed > RECONNECTS) throw e
            delay(AGAIN)
            continue
        }
        failed = 0
        last = page.next
        page.deltas.forEach { block(it) }
        if (page.ended) return
    }
}
