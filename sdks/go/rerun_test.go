package mcpd

import (
	"context"
	"errors"
	"net/http"
	"slices"
	"testing"
	"time"
)

func TestARerunSendsWhatItWasGivenAndNothingElse(t *testing.T) {
	answer := map[string]any{"run_id": "run-2", "rerun_of": "run-1", "rerun_from": "draft"}
	h := newHarness(t, map[string][]reply{
		"/rerun": {{http.StatusOK, answer}, {http.StatusOK, answer}}, "/runs": {{http.StatusOK, map[string]any{}}},
	})
	ctx := context.Background()
	run, err := h.client.RerunRun(ctx, "run-1", Rerun{
		FromStep: "draft", Input: map[string]any{"n": 2}, Version: 3, RepeatAtMostOnce: true, IdempotencyKey: "click-1",
	})
	if err != nil {
		t.Fatal(err)
	}
	if _, err := h.client.RerunRun(ctx, "run-1", Rerun{}); err != nil {
		t.Fatal(err)
	}
	if call := h.daemon.call(0); call.method != http.MethodPost || call.path != "/v1/api/runs/run-1/rerun" {
		t.Fatalf("call: %s %s", call.method, call.path)
	}
	equalJSON(t, h.daemon.call(0).body, map[string]any{
		"from_step": "draft", "input": map[string]any{"n": 2}, "version": 3,
		"repeat_at_most_once": true, "idempotency_key": "click-1",
	})
	equalJSON(t, h.daemon.call(1).body, map[string]any{})
	if run.RerunOf == nil || *run.RerunOf != "run-1" || run.RerunFrom == nil || *run.RerunFrom != "draft" {
		t.Fatalf("run: %+v", run)
	}
	if _, err := h.client.ListRuns(ctx, RunQuery{
		UserID: "u-1", SessionID: "s-1", ResourceID: "acme", ParentRunID: "run-0", ScheduleID: "nightly",
		From: time.Date(2027, 1, 1, 0, 0, 0, 0, time.UTC), RerunOf: "run-1",
	}); err != nil {
		t.Fatal(err)
	}
	want := "from=2027-01-01T00%3A00%3A00Z&parent_run_id=run-0&project=test&rerun_of=run-1" +
		"&resource_id=acme&schedule_id=nightly&session_id=s-1&user_id=u-1"
	if query := h.daemon.call(2).query; query != want {
		t.Fatalf("query: %s", query)
	}
}

func TestARerunNamesTheStepsThatWouldRunTwice(t *testing.T) {
	h := newHarness(t, map[string][]reply{"/rerun": {{http.StatusConflict, map[string]any{
		"error": "would_repeat", "message": "would repeat charge", "steps": []any{"charge"},
	}}}})
	_, err := h.client.RerunRun(context.Background(), "run-1", Rerun{})
	var repeat *WouldRepeatError
	if !errors.As(err, &repeat) || !slices.Equal(repeat.Steps, []string{"charge"}) {
		t.Fatalf("got %v", err)
	}
	var api *APIError
	if !errors.As(err, &api) || api.Status != http.StatusConflict {
		t.Fatalf("unwraps to %v", api)
	}
}

func TestAStartAndAScheduleSayWhomToTell(t *testing.T) {
	h := newHarness(t, map[string][]reply{
		"/runs": {{http.StatusOK, map[string]any{}}}, "/nightly": {{http.StatusOK, storedSchedule}},
	})
	ctx := context.Background()
	priority := int64(3)
	to := TellURL("https://x.test/h", "sixteen characters", RunStatusFailed)
	if _, err := h.client.StartRun(ctx, StartRun{Definition: "order", Priority: &priority, OnEnd: to}); err != nil {
		t.Fatal(err)
	}
	equalJSON(t, h.daemon.call(0).body, map[string]any{
		"project": "test", "definition_id": "order", "priority": 3,
		"on_end": map[string]any{"url": "https://x.test/h", "secret": "sixteen characters", "statuses": []any{"failed"}},
	})
	spec := ScheduleSpec{Definition: "order", Cron: "@daily", OnEnd: TellDestination("dst_1")}
	if _, err := h.client.PutSchedule(ctx, "nightly", spec); err != nil {
		t.Fatal(err)
	}
	equalJSON(t, h.daemon.call(1).body, map[string]any{
		"definition_id": "order", "cron": "@daily", "on_end": map[string]any{"destination_id": "dst_1"},
	})
}
