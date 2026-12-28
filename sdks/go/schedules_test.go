package mcpd

import (
	"context"
	"net/http"
	"testing"
	"time"
)

var storedSchedule = map[string]any{
	"project": "test", "schedule_id": "nightly", "definition_id": "report", "cron": "30 2 * * *",
	"timezone": "Europe/Rome", "overlap": "allow", "missed": "skip", "state": "active",
	"next_fire_at": "2027-01-01T01:30:00Z", "upcoming": []any{"2027-01-01T01:30:00Z", "2027-01-02T01:30:00Z"},
	"created_at": "2026-12-31T00:00:00Z", "updated_at": "2026-12-31T00:00:00Z",
}

func TestAScheduleIsStoredWholeAndReadBack(t *testing.T) {
	h := newHarness(t, map[string][]reply{"/nightly": {{http.StatusOK, storedSchedule}}})
	user := "u-1"
	got, err := h.client.PutSchedule(context.Background(), "nightly", ScheduleSpec{
		Definition: "report", Cron: "30 2 * * *", Timezone: "Europe/Rome",
		Input: map[string]any{"day_of": "${fire_time}"}, Correlation: &Correlation{UserID: &user},
		EndAt:   time.Date(2028, 1, 1, 0, 0, 0, 0, time.UTC),
		Overlap: ScheduleOverlapAllow, Missed: ScheduleMissedSkip,
	})
	if err != nil {
		t.Fatal(err)
	}
	call := h.daemon.call(0)
	if call.method != http.MethodPut || call.path != "/v1/api/schedules/nightly" || call.query != "project=test" {
		t.Fatalf("call: %s %s?%s", call.method, call.path, call.query)
	}
	equalJSON(t, call.body, map[string]any{
		"definition_id": "report", "cron": "30 2 * * *", "timezone": "Europe/Rome",
		"input": map[string]any{"day_of": "${fire_time}"}, "correlation": map[string]any{"project": "test", "user_id": "u-1"},
		"end_at": "2028-01-01T00:00:00Z", "overlap": "allow", "missed": "skip",
	})
	if len(got.Upcoming) != 2 || got.NextFireAt == nil || !got.NextFireAt.Equal(got.Upcoming[0]) {
		t.Fatalf("schedule: %+v", got)
	}
}

func TestAScheduleTakesOneKindOfTime(t *testing.T) {
	h := newHarness(t, nil)
	for _, spec := range []ScheduleSpec{
		{Definition: "report"},
		{Definition: "report", Cron: "@daily", RunAt: time.Now()},
	} {
		if _, err := h.client.PutSchedule(context.Background(), "nightly", spec); err == nil {
			t.Fatalf("stored %+v", spec)
		}
	}
}

func TestEachScheduleCallIsNamedByItsPath(t *testing.T) {
	page := map[string]any{"schedules": []any{storedSchedule}, "fires": []any{}, "page": map[string]any{"has_more": false}, "deleted": 1}
	h := newHarness(t, map[string][]reply{
		"/schedules": {{http.StatusOK, page}}, "/fires": {{http.StatusOK, page}}, "/run": {{http.StatusOK, map[string]any{"run_id": "run-1"}}},
		"/pause": {{http.StatusOK, storedSchedule}}, "/resume": {{http.StatusOK, storedSchedule}}, "/nightly": {{http.StatusOK, storedSchedule}},
	})
	ctx := context.Background()
	must := func(err error) {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
	}
	_, err := h.client.GetSchedule(ctx, "nightly", "")
	must(err)
	_, err = h.client.ListSchedules(ctx, ScheduleQuery{DefinitionID: "report", Limit: 5})
	must(err)
	_, err = h.client.PauseSchedule(ctx, "nightly", "")
	must(err)
	_, err = h.client.ResumeSchedule(ctx, "nightly", "")
	must(err)
	_, err = h.client.RunSchedule(ctx, "nightly", "click-1", "")
	must(err)
	_, err = h.client.ListScheduleFires(ctx, "nightly", FireQuery{Limit: 2})
	must(err)
	must(h.client.DeleteSchedule(ctx, "nightly", ""))
	for i, want := range []string{
		"GET /v1/api/schedules/nightly?project=test",
		"GET /v1/api/schedules?definition_id=report&limit=5&project=test",
		"POST /v1/api/schedules/nightly/pause?project=test",
		"POST /v1/api/schedules/nightly/resume?project=test",
		"POST /v1/api/schedules/nightly/run?project=test",
		"GET /v1/api/schedules/nightly/fires?limit=2&project=test",
		"DELETE /v1/api/schedules/nightly?project=test",
	} {
		c := h.daemon.call(i)
		if got := c.method + " " + c.path + "?" + c.query; got != want {
			t.Errorf("call %d: %s, want %s", i, got, want)
		}
	}
	equalJSON(t, h.daemon.call(4).body, map[string]any{"idempotency_key": "click-1"})
}
