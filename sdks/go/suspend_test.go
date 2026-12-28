package mcpd

import (
	"context"
	"encoding/json"
	"errors"
	"net/http"
	"testing"
	"time"
)

// serveOne serves one lease with body and answers what was posted to complete it.
func serveOne(t *testing.T, lease map[string]any, body StepHandler) (*harness, map[string]any, []string) {
	t.Helper()
	var ends []string
	h := newHarness(t, map[string][]reply{
		"/claim":    {{http.StatusOK, map[string]any{"leases": []any{wireLease(lease)}}}},
		"/started":  {{http.StatusOK, map[string]any{"expires_at": "2026-09-01T10:00:30Z", "reclaimed": false}}},
		"/complete": {{http.StatusOK, map[string]any{"run_status": "running", "next": "idle"}}},
	}, WorkerOnStepEnd(func(_ *StepContext, outcome StepOutcome) { ends = append(ends, outcome.Status) }))
	h.worker.Register(NewWorkflow("support").Step("classify", body))
	h.claim(t, 1)
	h.worker.Drain()
	last := h.daemon.call(h.daemon.count() - 1)
	if last.path != "/v1/api/steps/lease-1/complete" {
		t.Fatalf("last call: %s", last.path)
	}
	return h, last.body, ends
}

func TestABodySuspendsWithWhatItAsksKeepsAndCollected(t *testing.T) {
	h, posted, ends := serveOne(t, nil, func(_ context.Context, step *StepContext) (any, error) {
		step.SetState(map[string]any{"asked": true})
		err := step.Suspend(Suspension{
			Message: "Pay 9?", Timeout: time.Minute, PayloadSchema: map[string]any{"type": "object"},
			Keep: map[string]any{"q": 1}, Event: "paid", Key: "o1", IgnoreParked: true, OnTimeout: WaitTimeoutContinue,
		})
		return nil, errors.Join(errors.New("wrapped"), err)
	})
	equalJSON(t, posted, map[string]any{
		"output": map[string]any{"q": 1}, "state": map[string]any{"asked": true},
		"wait": map[string]any{
			"message": "Pay 9?", "timeout_ms": 60_000, "payload_schema": map[string]any{"type": "object"},
			"event": "paid", "key": "o1", "accept_parked": false, "on_timeout": "continue",
		},
	})
	if len(ends) != 1 || ends[0] != StepOutcomeSuspended {
		t.Fatalf("outcomes: %v", ends)
	}
	if errs := h.reported(); len(errs) != 0 {
		t.Fatalf("reported: %v", errs)
	}
}

func TestABodyGoesOnWithTheAnswerAndEndsTheRun(t *testing.T) {
	resume := map[string]any{"payload": map[string]any{"by": "ann"}, "event_id": "e1", "timed_out": false, "output": 7}
	_, posted, _ := serveOne(t, map[string]any{"attempt": 1, "resume": resume}, func(_ context.Context, step *StepContext) (any, error) {
		step.EndRun()
		return []any{step.Resume().Payload, step.Resume().Output, step.Resume().TimedOut}, nil
	})
	equalJSON(t, posted, map[string]any{"output": []any{map[string]any{"by": "ann"}, 7, false}, "end_run": true})
}

func TestChildRunsAndWaitsAreBranchesAndBodies(t *testing.T) {
	doc, err := NewWorkflow("w").
		Parallel("all", func(b *Branch) {
			b.Subworkflow("legal", "review", Input("${input}")).WaitFor("sign", "signed", "k", 5*time.Millisecond)
		}).
		ForEach("each", "input.items", 9, func(b *Branch) { b.Subworkflow("one", "item") }).
		Document()
	if err != nil {
		t.Fatal(err)
	}
	var body any
	if err := json.Unmarshal(doc.Body, &body); err != nil {
		t.Fatal(err)
	}
	equalJSON(t, body, map[string]any{"steps": []any{
		map[string]any{"kind": "parallel", "id": "all", "branches": []any{
			map[string]any{"kind": "subworkflow", "id": "legal", "definition": "review", "input": "${input}"},
			map[string]any{"kind": "wait_event", "id": "sign", "event": "signed", "key": "k", "timeout_ms": 5},
		}},
		map[string]any{"kind": "foreach", "id": "each", "over": "input.items", "max_items": 9,
			"body": map[string]any{"kind": "subworkflow", "id": "one", "definition": "item"}},
	}})
	if _, err := NewWorkflow("w").Parallel("p", func(b *Branch) { b.Subworkflow("Bad", "x") }).Document(); err == nil {
		t.Fatal("an id the daemon would refuse was kept")
	}
}
