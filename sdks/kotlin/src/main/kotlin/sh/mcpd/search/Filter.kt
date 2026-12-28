/**
 * Filters for [sh.mcpd.Mcpd.queryTraces], [sh.mcpd.Mcpd.querySpans] and
 * [sh.mcpd.Mcpd.queryAnalytics] (SDK contract 5.0).
 *
 * ```kotlin
 * import sh.mcpd.search.*
 *
 * val slowAndFailed = allOf(
 *     where("outcome", FilterOp.EQ, "failed"),
 *     where("metadata.tier", FilterOp.IN, listOf("gold", "platinum")),
 *     someSpan(where("duration_ms", FilterOp.GT, 5000)),
 * )
 * ```
 *
 * Field names are the daemon's, in snake case. A name it does not have is
 * refused by the daemon, with the names it does have.
 *
 * The package is its own because the workflow guards in `sh.mcpd` use some of
 * these names for conditions on a run's state.
 */
package sh.mcpd.search

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import sh.mcpd.FilterOp
import sh.mcpd.toJsonElement

/** A filter as the daemon reads it. Build one with the functions of this package. */
typealias Filter = JsonObject

/**
 * One condition: `where("duration_ms", FilterOp.GT, 1500)`.
 *
 * A condition on a field with no value is false, so `NE` and `NOT_IN` match a
 * row that has none. A time is an `Instant`, an RFC 3339 string, or a string
 * relative to now such as `-24h`.
 */
fun where(field: String, op: FilterOp, value: Any): Filter =
    JsonObject(mapOf("field" to JsonPrimitive(field), "op" to JsonPrimitive(op.wire), "value" to toJsonElement(value)))

/** The field has a value. For the opposite, `noneOf(exists(field))`. */
fun exists(field: String): Filter = where(field, FilterOp.EXISTS, true)

/** Every one of these matches. */
fun allOf(vararg filters: Filter): Filter = JsonObject(mapOf("and" to JsonArray(filters.toList())))

/** At least one of these matches. */
fun anyOf(vararg filters: Filter): Filter = JsonObject(mapOf("or" to JsonArray(filters.toList())))

/** None of these matches. */
fun noneOf(vararg filters: Filter): Filter =
    JsonObject(mapOf("not" to (filters.singleOrNull() ?: anyOf(*filters))))

/** On runs: one step of the run matches. The fields inside are a step's. */
fun someSpan(filter: Filter): Filter = JsonObject(mapOf("some_span" to filter))

/** On steps: the run the step belongs to matches. The fields inside are a run's. */
fun inTrace(filter: Filter): Filter = JsonObject(mapOf("in_trace" to filter))
