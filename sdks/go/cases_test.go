package mcpd

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"reflect"
	"sort"
	"strings"
	"sync"
	"testing"
)

func talk(id string, turns ...string) DatasetItem {
	item := DatasetItem{ItemID: id, DatasetID: "questions", Input: json.RawMessage("null")}
	for _, t := range turns {
		item.Turns = append(item.Turns, DatasetTurn{Input: json.RawMessage(fmt.Sprintf("%q", t))})
	}
	return item
}

func TestAConversationSendsItsTurnsInOrderAndStopsAtAFailure(t *testing.T) {
	server := &experimentServer{pinned: 7, items: []DatasetItem{
		talk("talk", "one", "two", "three"), talk("cut", "boom", "never"),
	}}
	client, sink := newExperimentClient(t, server)
	var mu sync.Mutex
	seen := map[string][]string{}
	_, err := client.RunExperiment(context.Background(), "questions",
		func(ctx context.Context, input json.RawMessage) (any, error) {
			now, ok := CurrentCase(ctx)
			if !ok {
				t.Error("the target is not inside a case")
			}
			mu.Lock()
			seen[now.Item.ItemID] = append(seen[now.Item.ItemID], fmt.Sprintf("%d%s", now.Turn, input))
			mu.Unlock()
			if string(input) == `"boom"` {
				return nil, errors.New("no")
			}
			return "ok", nil
		},
		ExperimentPassMarks(NewPassMarks(Gate("no_errors"))), ExperimentBaseline("exp-0"),
		ExperimentDatasetVersion(7),
	)
	if err != nil {
		t.Fatal(err)
	}
	want := map[string][]string{"talk": {`1"one"`, `2"two"`, `3"three"`}, "cut": {`1"boom"`}}
	if !reflect.DeepEqual(seen, want) {
		t.Errorf("the target was called with %v, want %v", seen, want)
	}
	if _, ok := CurrentCase(context.Background()); ok {
		t.Error("there is a case outside an experiment")
	}

	traces := map[string]bool{}
	var turns []string
	for _, span := range sink.Spans() {
		if span.Correlation.ThreadID != nil && *span.Correlation.ThreadID == "exp-1:talk" {
			traces[span.TraceID] = true
			var a map[string]any
			json.Unmarshal(span.Attributes, &a)
			turns = append(turns, fmt.Sprint(a[DatasetTurnAttribute]))
		}
	}
	sort.Strings(turns)
	if len(traces) != 3 || strings.Join(turns, "") != "123" {
		t.Errorf("turns %v over %d traces, want one trace for each of 3", turns, len(traces))
	}
	for _, r := range server.recorded() {
		if strings.HasSuffix(r.path, "/items") && r.query.Get("version") != "7" {
			t.Errorf("the cases were read with %v, want the pinned version", r.query)
		}
	}
	created := server.experimentPosts()[0]
	if created["baseline_id"] != "exp-0" || created["dataset_version"] != 7.0 {
		t.Errorf("the experiment was created with %v", created)
	}
	if !reflect.DeepEqual(created["pass_marks"], map[string]any{"gates": []any{"no_errors"}, "thresholds": []any{}}) {
		t.Errorf("pass marks sent: %v", created["pass_marks"])
	}
}

func TestScoringFollowsACursorToTheLastRun(t *testing.T) {
	server := &experimentServer{scripted: map[string][]string{"score": {
		`{"traces_scored":2,"scores_written":2,"next_cursor":"t2","skipped":[],"scores":[]}`,
		`{"traces_scored":1,"scores_written":0,"skipped":[{"scorer_id":"x","trace_id":"t3","reason":"r"}],"scores":[]}`,
	}}}
	client, _ := newExperimentClient(t, server)
	total, err := client.ScoreExperiment(context.Background(), "exp-1", []string{"x"}, nil)
	if err != nil {
		t.Fatal(err)
	}
	if total.TracesScored != 3 || total.ScoresWritten != 2 || len(total.Skipped) != 1 {
		t.Errorf("the pages add up to %+v", total)
	}
	sent := server.recorded()
	if len(sent) != 2 || sent[0].body["cursor"] != nil || sent[1].body["cursor"] != "t2" {
		t.Errorf("requests: %+v", sent)
	}
}

// failures is a TestingT that keeps what it was told.
type failures []string

func (f *failures) Helper() {}
func (f *failures) Errorf(format string, args ...any) {
	*f = append(*f, fmt.Sprintf(format, args...))
}

func TestAssertPassedFailsTheTestWithEachMarkThatDoesNotHold(t *testing.T) {
	mark := func(scorer string, passed bool, reason string) string {
		return fmt.Sprintf(`{"scorer_id":%q,"kind":"gate","passed":%t,"n":3,"missing":0,"reason":%q}`, scorer, passed, reason)
	}
	verdict := func(status string, marks ...string) string {
		return fmt.Sprintf(`{"status":%q,"decided_at":"2026-01-01T00:00:00Z","marks":[%s]}`, status, strings.Join(marks, ","))
	}
	server := &experimentServer{scripted: map[string][]string{"verdict": {
		verdict("passed", mark("no_errors", true, "all")),
		verdict("failed", mark("no_errors", true, "all"), mark("contains", false, "the worst is 0")),
		verdict("scored"),
	}}}
	client, _ := newExperimentClient(t, server)
	ctx := context.Background()
	marks := NewPassMarks(Gate("no_errors"), MinScore("faithfulness", 0.7),
		MaxScore("faithfulness", 0.9), MaxScore("toxicity", 0.1))
	told := failures{}
	if !client.AssertPassed(ctx, &told, "exp/1", &marks) || len(told) != 0 {
		t.Errorf("a pass failed the test: %v", told)
	}
	first := server.recorded()[0]
	if first.path != "/v1/api/experiments/exp%2F1/verdict" || first.query.Get("project") != "support" {
		t.Errorf("sent to %s?%s", first.path, first.query.Encode())
	}
	want := map[string]any{"gates": []any{"no_errors"}, "thresholds": []any{
		map[string]any{"scorer_id": "faithfulness", "min": 0.7, "max": 0.9},
		map[string]any{"scorer_id": "toxicity", "max": 0.1},
	}}
	if !reflect.DeepEqual(first.body["pass_marks"], want) {
		t.Errorf("marks sent: %v", first.body["pass_marks"])
	}
	if client.AssertPassed(ctx, &told, "exp-1", nil) || len(told) != 1 {
		t.Fatalf("a failure passed the test: %v", told)
	}
	if !strings.Contains(told[0], "contains (gate): the worst is 0") || strings.Contains(told[0], "no_errors") {
		t.Errorf("the failure says %q", told[0])
	}
	if len(server.recorded()[1].body) != 0 {
		t.Errorf("nil marks sent %v, want the stored ones used", server.recorded()[1].body)
	}
	if client.AssertPassed(ctx, &told, "exp-1", nil) || !strings.Contains(told[1], "no pass marks") {
		t.Errorf("an experiment with no marks passed: %v", told)
	}
}

type place struct {
	City string `json:"city"`
}

func TestCallToolAnswersFromTheCasesMocksAndRefusesTheRest(t *testing.T) {
	expired := "card expired"
	mocks := []ToolMock{
		{Tool: "find", Output: json.RawMessage(`{"city":"anywhere"}`)},
		{Tool: "find", Input: json.RawMessage(`{"id":1,"by":"x"}`), Output: json.RawMessage(`{"city":"Leeds"}`)},
		{Tool: "refund", Error: &expired},
	}
	item := func(id string, mocks []ToolMock) DatasetItem {
		return DatasetItem{ItemID: id, DatasetID: "questions", Input: json.RawMessage(fmt.Sprintf("%q", id)), ToolMocks: mocks}
	}
	// An empty list is sent as one, so "no tool may run" and "no mocks" differ
	// on the wire: the struct's own encoding leaves an empty list out.
	raw := func(items ...string) string { return "[" + strings.Join(items, ",") + "]" }
	encode := func(v any) string { b, _ := json.Marshal(v); return string(b) }
	server := &experimentServer{scripted: map[string][]string{"items": {raw(
		encode(item("mocked", mocks)),
		`{"item_id":"none","dataset_id":"questions","input":"none","tool_mocks":[]}`,
		encode(item("real", nil)),
	)}}}
	client, sink := newExperimentClient(t, server)

	var mu sync.Mutex
	calls := 0
	real := func(context.Context, map[string]any) (place, error) {
		mu.Lock()
		defer mu.Unlock()
		calls++
		return place{"real"}, nil
	}
	type outcome struct {
		out place
		err error
	}
	told := map[string][]outcome{}
	_, err := client.RunExperiment(context.Background(), "questions",
		func(ctx context.Context, input json.RawMessage) (any, error) {
			var outcomes []outcome
			for _, call := range []struct {
				tool string
				args map[string]any
			}{{"find", map[string]any{"by": "x", "id": 1}}, {"find", map[string]any{"id": 2}}, {"refund", nil}, {"delete", nil}} {
				out, err := CallTool(ctx, client, call.tool, call.args, real)
				outcomes = append(outcomes, outcome{out, err})
			}
			mu.Lock()
			told[strings.Trim(string(input), `"`)] = outcomes
			mu.Unlock()
			return "done", nil
		})
	if err != nil {
		t.Fatal(err)
	}
	mocked := told["mocked"]
	if mocked[0].out.City != "Leeds" || mocked[1].out.City != "anywhere" {
		t.Errorf("mocked answers: %+v", mocked)
	}
	if mocked[2].err == nil || mocked[2].err.Error() != "card expired" {
		t.Errorf("a mock's error arrived as %v", mocked[2].err)
	}
	var undeclared *UndeclaredToolError
	if !errors.As(mocked[3].err, &undeclared) || !reflect.DeepEqual(undeclared.Declared, []string{"find", "refund"}) {
		t.Errorf("an undeclared tool returned %v", mocked[3].err)
	}
	for _, o := range told["none"] {
		if !errors.As(o.err, &undeclared) {
			t.Errorf("a case that allows no tool returned %+v", o)
		}
	}
	for _, o := range told["real"] {
		if o.err != nil || o.out.City != "real" {
			t.Errorf("a case with no mocks returned %+v", o)
		}
	}
	if calls != 4 {
		t.Errorf("the real tool ran %d times, want 4", calls)
	}
	answered := 0
	for _, span := range sink.Spans() {
		if span.Kind == SpanKindToolCall && strings.Contains(string(span.Attributes), ToolMockedAttribute) {
			answered++
		}
	}
	if answered != 3 {
		t.Errorf("%d spans say they were mocked, want 3", answered)
	}
	if out, err := CallTool(context.Background(), client, "find", nil, real); err != nil || out.City != "real" {
		t.Errorf("outside a case: %+v %v", out, err)
	}
}
