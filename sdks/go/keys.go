package mcpd

import "strings"

// scopeVariables names the environment variable of each scope that can have a
// key of its own. KeyScopeIngest is the API key's.
var scopeVariables = map[KeyScope]string{
	KeyScopeRead:    "MCPD_READ_KEY",
	KeyScopeWrite:   "MCPD_WRITE_KEY",
	KeyScopeExecute: "MCPD_EXECUTE_KEY",
	KeyScopeWorker:  "MCPD_WORKER_KEY",
}

// WithReadKey sets the key for queries. MCPD_READ_KEY, else the API key.
//
// A key of a hosted project has one scope, so a program that also reads, writes
// or runs needs one of these beside [WithAPIKey].
func WithReadKey(key string) Option { return withScopedKey(KeyScopeRead, key) }

// WithWriteKey sets the key for experiments, scorers, prompts and definitions.
// MCPD_WRITE_KEY, else the API key.
func WithWriteKey(key string) Option { return withScopedKey(KeyScopeWrite, key) }

// WithExecuteKey sets the key that starts, cancels and signals runs.
// MCPD_EXECUTE_KEY, else the API key.
func WithExecuteKey(key string) Option { return withScopedKey(KeyScopeExecute, key) }

// WithWorkerKey sets the key of a [Worker]. MCPD_WORKER_KEY, else the API key.
func WithWorkerKey(key string) Option { return withScopedKey(KeyScopeWorker, key) }

func withScopedKey(scope KeyScope, key string) Option {
	return func(c *config) {
		if c.scopedKeys == nil {
			c.scopedKeys = map[KeyScope]string{}
		}
		c.scopedKeys[scope] = key
	}
}

// resolveKeys fills in the key of each scope that code gave none.
//
// A key given in code beats the environment, but an API key equal to its own
// variable came from there: WithAPIKey(os.Getenv("MCPD_API_KEY")) must not hide
// MCPD_READ_KEY, which `mcpd signup` writes beside it.
func (c *config) resolveKeys() {
	keys := map[KeyScope]string{}
	for scope, variable := range scopeVariables {
		key := c.scopedKeys[scope]
		if key == "" && c.apiKey != envString("MCPD_API_KEY", "") {
			key = c.apiKey
		}
		if key == "" {
			key = envString(variable, "")
		}
		if key != "" {
			keys[scope] = key
		}
	}
	c.scopedKeys = keys
}

// keyFor is the key a request carries.
func (c *config) keyFor(method, path string) string {
	if key, ok := c.scopedKeys[scopeOf(method, path)]; ok {
		return key
	}
	return c.apiKey
}

// scopeOf is the scope a request needs, or "" for one outside the generated
// table.
func scopeOf(method, path string) KeyScope {
	if method == "GET" {
		return KeyScopeRead
	}
	parts := strings.Split(path, "/")
	for _, route := range keyRoutes {
		if route.method == method && matchesRoute(strings.Split(route.path, "/"), parts) {
			return route.scope
		}
	}
	return ""
}

func matchesRoute(template, parts []string) bool {
	if len(template) != len(parts) {
		return false
	}
	for i, want := range template {
		if !strings.HasPrefix(want, "{") && want != parts[i] {
			return false
		}
	}
	return true
}
