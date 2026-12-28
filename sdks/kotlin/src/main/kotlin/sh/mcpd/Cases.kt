package sh.mcpd

import kotlin.coroutines.AbstractCoroutineContextElement
import kotlin.coroutines.CoroutineContext

/** The attribute a tool call answered from a case's `tool_mocks` carries. */
const val TOOL_MOCKED_ATTRIBUTE: String = "mcpd.tool_mocked"

/** The dataset case an experiment's target is answering. See [Mcpd.currentCase]. */
data class CurrentCase(
    /** The case, as the daemon stores it. */
    val item: DatasetItem,
    /** Which turn is being answered, from 1, for a case with `turns`. */
    val turn: Int? = null,
    /** The thread every turn of the case runs on, for a case with `turns`. */
    val threadId: String? = null,
)

/** The case, carried in the coroutine context beside the span that runs it. */
internal class CaseContext(val current: CurrentCase) : AbstractCoroutineContextElement(Key) {
    companion object Key : CoroutineContext.Key<CaseContext>
}

/** Thrown by [Mcpd.callTool] for a tool the case declares no mock for. The real tool was not called. */
class UndeclaredToolException internal constructor(tool: String, item: DatasetItem) : McpdException(
    buildString {
        append("case ${item.itemId} has no mock for this call to the tool \"$tool\", ")
        append("and a case with tool_mocks runs no real tool.")
        val declared = item.toolMocks.orEmpty().map { it.tool }.distinct()
        if (declared.isNotEmpty()) append(" It declares: ${declared.joinToString()}.")
        append(" Add a mock for it, or remove tool_mocks from the case")
    },
)

/** Thrown by [Mcpd.callTool] with the message of a mock's `error`. */
class ToolMockException internal constructor(message: String) : RuntimeException(message)

/**
 * The mock that answers a call: one with exactly these arguments before one
 * that takes any.
 */
internal fun mockFor(item: DatasetItem, tool: String, input: Any?): ToolMock {
    val mocks = item.toolMocks.orEmpty().filter { it.tool == tool }
    val sent = toJsonElement(input)
    return mocks.firstOrNull { it.input.given() && it.input == sent }
        ?: mocks.firstOrNull { !it.input.given() }
        ?: throw UndeclaredToolException(tool, item)
}

private fun kotlinx.serialization.json.JsonElement?.given(): Boolean =
    this != null && this !is kotlinx.serialization.json.JsonNull

/**
 * Build what an experiment has to reach, for [Mcpd.runExperiment] and
 * [Mcpd.assertPassed]. [gates] names scorers whose every score must be
 * perfect. [min] and [max] give the lowest and highest mean per scorer.
 */
fun passMarks(
    gates: List<String> = emptyList(),
    min: Map<String, Double> = emptyMap(),
    max: Map<String, Double> = emptyMap(),
): PassMarks = PassMarks(
    gates = gates,
    thresholds = (min.keys + max.keys).map { ScoreThreshold(scorerId = it, min = min[it], max = max[it]) },
)

/** Thrown by [Mcpd.assertPassed]. Test frameworks report it as a failed test. */
class ExperimentNotPassedError internal constructor(
    experimentId: String,
    /** The verdict, with every mark and its reason. */
    val verdict: ExperimentVerdict,
) : AssertionError(describe(experimentId, verdict)) {
    private companion object {
        fun describe(experimentId: String, verdict: ExperimentVerdict): String {
            val failed = verdict.marks.filterNot { it.passed }
            if (failed.isEmpty()) {
                return "experiment $experimentId has no pass marks, so nothing says it is good enough. " +
                    "Give assertPassed some, or create the experiment with passMarks"
            }
            return failed.joinToString(separator = "\n", prefix = "experiment $experimentId does not pass:\n") {
                "  ${it.scorerId} (${it.kind.wire()}): ${it.reason}"
            }
        }
    }
}

private fun PassMarkKind.wire(): String = name.lowercase()
