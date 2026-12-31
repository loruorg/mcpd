package mcpd

import (
	"context"
	"net/http"
	"net/http/httptest"
	"testing"
)

func setSignupKeys(t *testing.T) {
	t.Helper()
	for name, key := range map[string]string{
		"MCPD_API_KEY":     "ingest",
		"MCPD_READ_KEY":    "read",
		"MCPD_WRITE_KEY":   "write",
		"MCPD_EXECUTE_KEY": "execute",
		"MCPD_WORKER_KEY":  "worker",
	} {
		t.Setenv(name, key)
	}
}

func configWith(opts ...Option) config {
	cfg := configFromEnv()
	for _, opt := range opts {
		opt(&cfg)
	}
	cfg.resolveKeys()
	return cfg
}

func TestEachRequestCarriesTheKeyOfItsScope(t *testing.T) {
	setSignupKeys(t)
	cfg := configWith()
	for _, tc := range []struct{ method, path, want string }{
		{"POST", "/v1/ingest", "ingest"},
		{"GET", "/v1/api/traces", "read"},
		{"POST", "/v1/api/spans/query", "read"},
		{"POST", "/v1/api/experiments", "write"},
		{"POST", "/v1/api/experiments/exp-1/score", "write"},
		{"PUT", "/v1/api/prompts/a%2Fb/labels/production", "write"},
		{"POST", "/v1/api/runs/run-1/cancel", "execute"},
		{"DELETE", "/v1/api/schedules/nightly", "execute"},
		{"POST", "/v1/api/steps/lease-1/complete", "worker"},
		{"DELETE", "/v1/api/traces/abc", "ingest"},
	} {
		if got := cfg.keyFor(tc.method, tc.path); got != tc.want {
			t.Errorf("%s %s carries %q, want %q", tc.method, tc.path, got, tc.want)
		}
	}
}

func TestAKeyInCodeBeatsTheEnvironment(t *testing.T) {
	setSignupKeys(t)
	read, write := "/v1/api/traces", "/v1/api/experiments"

	cfg := configWith(WithReadKey("mine"), WithAPIKey("code"))
	if got := cfg.keyFor("GET", read); got != "mine" {
		t.Errorf("a read carries %q, want the read key given in code", got)
	}
	if got := cfg.keyFor("POST", write); got != "code" {
		t.Errorf("a write carries %q, want the API key given in code", got)
	}
	// The variable's own value, passed by hand, is still the variable's.
	cfg = configWith(WithAPIKey("ingest"))
	if got := cfg.keyFor("GET", read); got != "read" {
		t.Errorf("a read carries %q, want MCPD_READ_KEY", got)
	}
}

func TestOneKeyServesEveryScopeThatHasNone(t *testing.T) {
	for _, name := range scopeVariables {
		t.Setenv(name, "")
	}
	cfg := configWith(WithAPIKey("only"))
	if got := cfg.keyFor("GET", "/v1/api/traces"); got != "only" {
		t.Errorf("a read carries %q, want the API key", got)
	}
}

func TestAReadIsSentWithTheReadKey(t *testing.T) {
	setSignupKeys(t)
	got := make(chan string, 1)
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		got <- r.Header.Get("Authorization")
		w.Write([]byte("{}"))
	}))
	defer server.Close()
	client := New(WithEndpoint(server.URL), WithLogger(nil))
	defer client.Shutdown(context.Background())

	if _, err := client.doRequest(context.Background(), "GET", "/v1/api/traces", nil, nil, "", 0); err != nil {
		t.Fatal(err)
	}
	if key := <-got; key != "Bearer read" {
		t.Errorf("the read carried %q", key)
	}
}
