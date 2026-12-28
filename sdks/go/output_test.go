package mcpd

import (
	"context"
	"encoding/json"
	"errors"
	"net/http"
	"slices"
	"testing"
	"time"
)

func serveDraft(t *testing.T, deltas reply) *harness {
	t.Helper()
	h := newHarness(t, map[string][]reply{"/steps/claim": {claimed(wireLease(nil))}, "/started": {started},
		"/deltas": {deltas}, "/complete": {acked}})
	h.worker.Register(NewWorkflow("support").Step("classify", func(_ context.Context, step *StepContext) (any, error) {
		for _, item := range []any{"Hel", "lo", map[string]any{"user_name": "ada"}, " again"} {
			if err := step.Emit(item); err != nil {
				return nil, err
			}
		}
		return "Hello again", nil
	}))
	h.claim(t, 1)
	return h
}

func TestWhatABodySaidIsSentInOrderAndJoinedBeforeTheStepEnds(t *testing.T) {
	h := serveDraft(t, reply{http.StatusOK, map[string]any{"next": 3, "full": false}})
	expectPaths(t, h.daemon.paths(), "POST /v1/api/steps/claim", "POST /v1/api/steps/lease-1/started",
		"POST /v1/api/steps/lease-1/deltas", "POST /v1/api/steps/lease-1/complete")
	equalJSON(t, h.daemon.call(2).body, map[string]any{"index": 0,
		"items": []any{"Hello", map[string]any{"user_name": "ada"}, " again"}})
}

func TestARefusedDeltaDoesNotFailTheStep(t *testing.T) {
	h := serveDraft(t, reply{http.StatusNotFound, map[string]any{"error": "not_found", "message": "no"}})
	paths := h.daemon.paths()
	if last := paths[len(paths)-1]; last != "POST /v1/api/steps/lease-1/complete" {
		t.Fatalf("paths: %v", paths)
	}
	if errs := h.reported(); len(errs) != 0 {
		t.Fatalf("reported: %v", errs)
	}
}

func TestADeltaThatDidNotArriveIsSentAgainAndNothingIsJoinedToIt(t *testing.T) {
	first := make(chan struct{})
	var sent []string
	sender := newOutputSender(func(deltas AppendDeltas) (*DeltaAck, error) {
		raw, _ := json.Marshal(deltas)
		sent = append(sent, string(raw))
		if len(sent) == 1 {
			close(first)
			return nil, errors.New("no answer")
		}
		return &DeltaAck{Next: deltas.Index + uint64(len(deltas.Items))}, nil
	})
	push := func(item string) {
		if err := sender.push(item); err != nil {
			t.Fatal(err)
		}
	}
	push("a")
	select {
	case <-first:
	case <-time.After(5 * time.Second):
		t.Fatal("nothing was sent")
	}
	// The failed batch goes back under the lock after send returns.
	time.Sleep(50 * time.Millisecond)
	push("b")
	sender.finish()
	push("too late")
	if want := []string{`{"index":0,"items":["a"]}`, `{"index":0,"items":["a","b"]}`}; !slices.Equal(sent, want) {
		t.Fatalf("sent %v, want %v", sent, want)
	}
}

func TestAnItemThatIsNotJSONIsAnError(t *testing.T) {
	sender := newOutputSender(nil)
	if err := sender.push(make(chan int)); err == nil {
		t.Fatal("a channel was taken")
	}
}

func TestWatchOutputGoesOnFromTheLastDeltaUntilTheRunEnds(t *testing.T) {
	delta := func(n int, items ...any) map[string]any {
		return map[string]any{"n": n, "step_key": "draft", "attempt": 0, "index": n - 1, "items": items,
			"at": "2026-09-01T10:00:00Z"}
	}
	h := newHarness(t, map[string][]reply{"/deltas": {
		{http.StatusOK, map[string]any{"deltas": []any{delta(1, "Hel")}, "next": 1, "ended": false}},
		{http.StatusOK, map[string]any{"deltas": []any{delta(2, "lo")}, "next": 2, "ended": true}},
	}})
	said := ""
	err := h.client.WatchOutput(context.Background(), "run-1", 0, func(d StepDelta) error {
		for _, item := range d.Items {
			var text string
			if err := json.Unmarshal(item, &text); err != nil {
				return err
			}
			said += text
		}
		return nil
	})
	if err != nil || said != "Hello" {
		t.Fatalf("said %q, %v", said, err)
	}
	if got := h.daemon.call(1).query; got != "after=1&wait_ms=20000" {
		t.Fatalf("query: %s", got)
	}
}
