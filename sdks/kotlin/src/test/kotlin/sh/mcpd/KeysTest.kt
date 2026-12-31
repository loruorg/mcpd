package sh.mcpd

import kotlin.test.AfterTest
import kotlin.test.BeforeTest
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull

class KeysTest {
    private val signup = mapOf(
        "MCPD_API_KEY" to "ingest",
        "MCPD_READ_KEY" to "read",
        "MCPD_WRITE_KEY" to "write",
        "MCPD_EXECUTE_KEY" to "execute",
        "MCPD_WORKER_KEY" to "worker",
    )
    private val lookup = Environment.lookup

    @BeforeTest
    fun useSignupKeys() {
        Environment.lookup = signup::get
    }

    @AfterTest
    fun restore() {
        Environment.lookup = lookup
    }

    @Test
    fun `each request carries the key of its scope`() {
        val keys = Keys(McpdConfig())
        for ((method, path, want) in listOf(
            Triple("POST", "/v1/ingest", "ingest"),
            Triple("GET", "/v1/api/traces", "read"),
            Triple("POST", "/v1/api/spans/query", "read"),
            Triple("POST", "/v1/api/experiments", "write"),
            Triple("POST", "/v1/api/experiments/exp-1/score", "write"),
            Triple("PUT", "/v1/api/prompts/a%2Fb/labels/production", "write"),
            Triple("POST", "/v1/api/runs/run-1/cancel", "execute"),
            Triple("DELETE", "/v1/api/schedules/nightly", "execute"),
            Triple("POST", "/v1/api/steps/lease-1/complete", "worker"),
            Triple("DELETE", "/v1/api/traces/abc", "ingest"),
        )) {
            assertEquals(want, keys.forRequest(method, path), "$method $path")
        }
    }

    @Test
    fun `a key in code beats the environment`() {
        val keys = Keys(McpdConfig(apiKey = "code", readKey = "mine"))
        assertEquals("mine", keys.forRequest("GET", "/v1/api/traces"))
        assertEquals("code", keys.forRequest("POST", "/v1/api/experiments"))
        // The variable's own value, passed by hand, is still the variable's.
        assertEquals("read", Keys(McpdConfig(apiKey = "ingest")).forRequest("GET", "/v1/api/traces"))
    }

    @Test
    fun `one key serves every scope that has none`() {
        Environment.lookup = { null }
        assertEquals("only", Keys(McpdConfig(apiKey = "only")).forRequest("GET", "/v1/api/traces"))
        assertNull(Keys(McpdConfig()).forRequest("GET", "/v1/api/traces"))
    }
}
