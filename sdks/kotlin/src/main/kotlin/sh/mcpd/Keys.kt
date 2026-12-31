package sh.mcpd

/** The variable of each scope that can have a key of its own. [KeyScope.INGEST] is the API key's. */
private val scopeVariables = mapOf(
    KeyScope.READ to "MCPD_READ_KEY",
    KeyScope.WRITE to "MCPD_WRITE_KEY",
    KeyScope.EXECUTE to "MCPD_EXECUTE_KEY",
    KeyScope.WORKER to "MCPD_WORKER_KEY",
)

/** Which key a request carries (contract section 2.0.1). */
internal class Keys(private val config: McpdConfig) {
    private val scoped: Map<KeyScope, String> = run {
        // A key given in code beats the environment, but an API key equal to its
        // own variable came from there: `apiKey = System.getenv("MCPD_API_KEY")`
        // must not hide MCPD_READ_KEY, which `mcpd signup` writes beside it.
        val inCode = config.apiKey?.takeIf { it != env("MCPD_API_KEY") }
        scopeVariables.mapNotNull { (scope, variable) ->
            (given(scope) ?: inCode ?: env(variable))?.let { scope to it }
        }.toMap()
    }

    fun forRequest(method: String, path: String): String? = scoped[scopeOf(method, path)] ?: config.apiKey

    private fun given(scope: KeyScope): String? = when (scope) {
        KeyScope.READ -> config.readKey
        KeyScope.WRITE -> config.writeKey
        KeyScope.EXECUTE -> config.executeKey
        KeyScope.WORKER -> config.workerKey
        KeyScope.INGEST, KeyScope.ADMIN -> null
    }
}

/** The scope a request needs, or null for one outside the generated table. */
internal fun scopeOf(method: String, path: String): KeyScope? {
    if (method == "GET") return KeyScope.READ
    val parts = path.split('/')
    return keyRoutes.firstOrNull { route ->
        val template = route.path.split('/')
        route.method == method && template.size == parts.size &&
            template.zip(parts).all { (want, part) -> want.startsWith("{") || want == part }
    }?.scope
}
