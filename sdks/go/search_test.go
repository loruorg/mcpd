package mcpd

import (
	"context"
	"encoding/json"
	"io"
	"math"
	"net/http"
	"net/http/httptest"
	"net/url"
	"reflect"
	"sync"
	"testing"
	"time"
)

func TestEachBuilderIsTheDocumentTheDaemonReads(t *testing.T) {
	a := Where("outcome", FilterOpEq, "failed")
	const leaf = `{"field":"outcome","op":"eq","value":"failed"}`
	for _, c := range []struct {
		name string
		got  Filter
		want string
	}{
		{"where", a, leaf},
		{"a list", Where("metadata.teamName", FilterOpIn, []string{"x"}), `{"field":"metadata.teamName","op":"in","value":["x"]}`},
		{"a time", Where("start_time", FilterOpGte, time.Date(2026, 3, 1, 1, 0, 0, 0, time.FixedZone("", 3600))),
			`{"field":"start_time","op":"gte","value":"2026-03-01T00:00:00Z"}`},
		{"a value JSON cannot carry", Where("cost", FilterOpGt, math.NaN()), `{"field":"cost","op":"gt","value":"NaN"}`},
		{"exists", Exists("resource_id"), `{"field":"resource_id","op":"exists","value":true}`},
		{"all", AllOf(a, a), `{"and":[` + leaf + `,` + leaf + `]}`},
		{"any", AnyOf(a), `{"or":[` + leaf + `]}`},
		{"any of nothing", AnyOf(), `{"or":[]}`},
		{"none of one", NoneOf(a), `{"not":` + leaf + `}`},
		{"none of two", NoneOf(a, a), `{"not":{"or":[` + leaf + `,` + leaf + `]}}`},
		{"some span", SomeSpan(a), `{"some_span":` + leaf + `}`},
		{"in trace", InTrace(a), `{"in_trace":` + leaf + `}`},
	} {
		if string(c.got) != c.want {
			t.Errorf("%s: %s, want %s", c.name, c.got, c.want)
		}
	}
}

// sentRequest is one request as the daemon would see it.
type sentRequest struct {
	path  string
	query url.Values
	body  map[string]any
}

// recordingDaemon answers every request with reply and keeps what it was sent.
func recordingDaemon(t *testing.T, reply string) (*Client, func() []sentRequest) {
	t.Helper()
	var mu sync.Mutex
	var seen []sentRequest
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		raw, _ := io.ReadAll(r.Body)
		one := sentRequest{path: r.URL.Path, query: r.URL.Query()}
		if len(raw) > 0 {
			if err := json.Unmarshal(raw, &one.body); err != nil {
				t.Errorf("the body is not JSON: %s", raw)
			}
		}
		mu.Lock()
		seen = append(seen, one)
		mu.Unlock()
		w.Header().Set("Content-Type", "application/json")
		io.WriteString(w, reply)
	}))
	client := New(WithEndpoint(server.URL), WithProject("support"), WithLogger(nil))
	t.Cleanup(func() {
		client.Shutdown(context.Background())
		server.Close()
	})
	return client, func() []sentRequest {
		mu.Lock()
		defer mu.Unlock()
		return append([]sentRequest(nil), seen...)
	}
}

func TestASearchSendsItsFilterAsBuiltAndTheClientProject(t *testing.T) {
	client, seen := recordingDaemon(t, `{"traces":[],"spans":[],"page":{"has_more":false}}`)
	ctx := context.Background()
	if _, err := client.QueryTraces(ctx, TraceSearch{
		Filter: Where("metadata.teamName", FilterOpEq, "myTeam"), From: Ptr("-7d"), Limit: Ptr(uint32(5)),
	}); err != nil {
		t.Fatal(err)
	}
	if _, err := client.QuerySpans(ctx, SpanSearch{
		Project: Ptr("other"), Filter: InTrace(Exists("cost")),
	}); err != nil {
		t.Fatal(err)
	}
	got := seen()
	want := []sentRequest{
		{"/v1/api/traces/query", url.Values{}, map[string]any{
			"project": "support", "from": "-7d", "limit": 5.0,
			"filter": map[string]any{"field": "metadata.teamName", "op": "eq", "value": "myTeam"},
		}},
		{"/v1/api/spans/query", url.Values{}, map[string]any{
			"project": "other",
			"filter":  map[string]any{"in_trace": map[string]any{"field": "cost", "op": "exists", "value": true}},
		}},
	}
	if !reflect.DeepEqual(got, want) {
		t.Errorf("sent %v\nwant %v", got, want)
	}
}

func TestAnAnalyticsAnswerKeepsItsOwnKeys(t *testing.T) {
	client, seen := recordingDaemon(t, `{"from":"2026-03-01T00:00:00Z","to":"2026-03-02T00:00:00Z","truncated":false,
		"groups":[{"group":{"metadata.teamName":"myTeam"},"values":{"p95_duration_ms":12.5},"previous":{"p95_duration_ms":null}}]}`)
	out, err := client.QueryAnalytics(context.Background(), AnalyticsQuery{
		Source:   QuerySourceTraces,
		Measures: []Measure{{Agg: AggregateFnP95, Field: Ptr("duration_ms")}},
		GroupBy:  []string{"metadata.teamName"}, ComparePrevious: Ptr(true),
	})
	if err != nil {
		t.Fatal(err)
	}
	want := map[string]any{
		"project": "support", "source": "traces", "group_by": []any{"metadata.teamName"}, "compare_previous": true,
		"measures": []any{map[string]any{"agg": "p95", "field": "duration_ms"}},
	}
	if got := seen()[0]; got.path != "/v1/api/analytics/query" || !reflect.DeepEqual(got.body, want) {
		t.Errorf("sent %v to %s", got.body, got.path)
	}
	var group map[string]string
	var before map[string]*float64
	if err := json.Unmarshal(out.Groups[0].Group, &group); err != nil || group["metadata.teamName"] != "myTeam" {
		t.Errorf("group %v, %v", group, err)
	}
	if err := json.Unmarshal(out.Groups[0].Previous, &before); err != nil || before["p95_duration_ms"] != nil {
		t.Errorf("previous %v, %v", before, err)
	}
}

func TestTheListsSendMetadataKeysAsWritten(t *testing.T) {
	client, seen := recordingDaemon(t, `{"traces":[],"spans":[],"threads":[],"page":{"has_more":false}}`)
	ctx := context.Background()
	if _, err := client.ListTraces(ctx, TraceQuery{
		Outcome: SpanOutcomeBlocked, FinishReason: "length", Metadata: map[string]string{"teamName": "a"},
	}); err != nil {
		t.Fatal(err)
	}
	if _, err := client.ListSpans(ctx, SpanQuery{ToolVersion: "2.1", MCPServer: "files", MinTimeToFirstTokenMs: 500}); err != nil {
		t.Fatal(err)
	}
	if _, err := client.ListThreads(ctx, ThreadQuery{MinRuns: 2, Sort: "cost", Tags: []string{"a", "b"}}); err != nil {
		t.Fatal(err)
	}
	want := []sentRequest{
		{"/v1/api/traces", url.Values{"project": {"support"}, "outcome": {"blocked"}, "finish_reason": {"length"}, "metadata.teamName": {"a"}}, nil},
		{"/v1/api/spans", url.Values{"project": {"support"}, "tool_version": {"2.1"}, "mcp_server": {"files"}, "min_time_to_first_token_ms": {"500"}}, nil},
		{"/v1/api/threads", url.Values{"project": {"support"}, "min_runs": {"2"}, "sort": {"cost"}, "tags": {"a,b"}}, nil},
	}
	if got := seen(); !reflect.DeepEqual(got, want) {
		t.Errorf("sent %v\nwant %v", got, want)
	}
}
