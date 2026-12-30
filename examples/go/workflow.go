// A durable workflow in Go: the graph goes to the daemon as a definition, the
// step bodies stay in this process for a Worker to serve.
//
// The regions are read into the documentation at build time.
package main

// #region setup
import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"strings"
	"time"

	mcpd "github.com/loruorg/mcpd/sdks/go"
)

// #endregion setup

func deliver(text, idempotencyKey string) error {
	if text == "" || idempotencyKey == "" {
		return errors.New("nothing to send")
	}
	return nil
}

func write(topic string) []string { return []string{"A note ", "about ", topic} }

func workflowExample() {
	ctx := context.Background()
	m := mcpd.New(mcpd.WithProject("support"))

	// #region workflow
	support := mcpd.NewWorkflow("support_ticket").
		Step("classify", func(ctx context.Context, step *mcpd.StepContext) (any, error) {
			var in struct {
				Ticket string `json:"ticket"`
			}
			if err := step.Input(&in); err != nil {
				return nil, err
			}
			kind := "bug"
			if strings.HasPrefix(in.Ticket, "Q") {
				kind = "question"
			}
			return map[string]any{"kind": kind}, nil
		}).
		Agent("draft", func(ctx context.Context, step *mcpd.StepContext) (any, error) {
			// Your own model call. A span started from ctx lands under this step,
			// and what it spent is the step's usage: the daemon prices the sum.
			_, span := m.Start(ctx, "model_call", mcpd.WithModel("claude-sonnet-4", "anthropic"))
			defer span.End()
			span.SetTokens(812, 37)
			return "an answer", nil
		}, mcpd.Input(map[string]any{"kind": "${steps.classify.output.kind}"})).
		WaitFor("approval", "approved", "${input.ticket}", 7*24*time.Hour,
			mcpd.Guard(mcpd.When("steps.classify.output.kind", "eq", "bug"))).
		Step("send", func(ctx context.Context, step *mcpd.StepContext) (any, error) {
			if err := deliver("the draft", step.IdempotencyKey); err != nil {
				return nil, mcpd.Retryable(err, 2*time.Second)
			}
			return map[string]any{"sent": true}, nil
		}, mcpd.Input(map[string]any{"text": "${steps.draft.output}"}), mcpd.AtMostOnce(),
			mcpd.Retry(mcpd.RetryPolicy{
				MaxAttempts: 3, Backoff: mcpd.BackoffExponential, Initial: 500 * time.Millisecond,
			})).
		Output(map[string]any{"sent": "${steps.send.output.sent}"})
	// #endregion workflow

	// #region suspend
	// A body that finds out only while it runs that a person has to decide. The
	// answer runs it again from the first line, so it reads the answer first.
	refunds := mcpd.NewWorkflow("refund").
		Step("refund", func(ctx context.Context, step *mcpd.StepContext) (any, error) {
			var input struct {
				Order  string
				Amount float64
			}
			if err := step.Input(&input); err != nil {
				return nil, err
			}
			if input.Amount <= 100 {
				return map[string]any{"refunded": true}, nil
			}
			if step.Resume() == nil {
				return nil, step.Suspend(mcpd.Suspension{
					Message: fmt.Sprintf("Refund %.2f for %s?", input.Amount, input.Order),
					Timeout: 24 * time.Hour,
					PayloadSchema: map[string]any{"type": "object", "required": []string{"approved"},
						"properties": map[string]any{"approved": map[string]any{"type": "boolean"}}},
				})
			}
			var answer struct{ Approved bool }
			if err := json.Unmarshal(step.Resume().Payload, &answer); err != nil {
				return nil, err
			}
			if !answer.Approved {
				step.EndRun() // the run ends here, succeeded, with this output
			}
			return map[string]any{"refunded": answer.Approved}, nil
		})
	// #endregion suspend

	// #region emit
	// Each piece of the answer goes to whoever is watching, as the model writes it.
	notes := mcpd.NewWorkflow("note").
		Step("write", func(ctx context.Context, step *mcpd.StepContext) (any, error) {
			var input struct{ Topic string }
			if err := step.Input(&input); err != nil {
				return nil, err
			}
			var text strings.Builder
			for _, piece := range write(input.Topic) {
				if err := step.Emit(piece); err != nil {
					return nil, err
				}
				text.WriteString(piece)
			}
			return map[string]any{"text": text.String()}, nil
		})
	// #endregion emit

	// #region worker
	// Serve step bodies for as long as this process lives: register, long-poll
	// for leases, heartbeat while a body runs, answer every 409 by its reason.
	worker := mcpd.NewWorker(m, mcpd.WorkerConcurrency(8)).Register(support, refunds, notes)
	// The definitions first, so a run that starts right away finds its workflow.
	if err := worker.RegisterDefinitions(ctx); err != nil {
		panic(err)
	}
	go func() { _ = worker.Serve(ctx) }()
	// #endregion worker

	// #region run
	// Start a run from anywhere that holds an execute key, answer the wait from
	// a webhook, then follow the journal to the end and read the run.
	run, err := m.StartRun(ctx, mcpd.StartRun{
		Definition: "support_ticket",
		Input:      map[string]any{"ticket": "Q-42"},
	})
	if err != nil {
		panic(err)
	}
	// A repeat of this event id is a duplicate, not a second event.
	_, err = m.PublishEvent(ctx, mcpd.PublishEvent{
		Event:   "approved",
		Key:     "Q-42",
		Payload: map[string]any{"by": "ops"},
		EventID: "hook-1",
	})
	if err != nil {
		panic(err)
	}
	_ = m.WatchRun(ctx, run.RunID, -1, func(e mcpd.RunEvent) error {
		fmt.Println(e.Seq, e.Kind)
		return nil
	})
	detail, _ := m.GetRun(ctx, run.RunID)
	fmt.Println(detail.Run.Status, string(detail.Run.Output))
	// #endregion run

	// #region output
	// Print what the bodies of a run say, as they say it, until the run ends.
	note, err := m.StartRun(ctx, mcpd.StartRun{
		Definition: "note",
		Input:      map[string]any{"topic": "refunds"},
	})
	if err != nil {
		panic(err)
	}
	err = m.WatchOutput(ctx, note.RunID, 0, func(delta mcpd.StepDelta) error {
		for _, item := range delta.Items {
			var text string
			if err := json.Unmarshal(item, &text); err != nil {
				return err
			}
			fmt.Print(text)
		}
		return nil
	})
	if err != nil {
		panic(err)
	}
	// #endregion output

	// #region schedule
	// Start a run every weekday at nine in Rome. Storing it again replaces it,
	// so this belongs in the same place as your deploy.
	daily, err := m.PutSchedule(ctx, "daily_check", mcpd.ScheduleSpec{
		Definition: "support_ticket",
		Cron:       "0 9 * * mon-fri",
		Timezone:   "Europe/Rome",
		Input:      map[string]any{"ticket": "Q: what is still open at ${fire_time}?"},
	})
	if err != nil {
		panic(err)
	}
	fmt.Println("next:", daily.NextFireAt)
	// #endregion schedule

	worker.Stop()
	_ = m.Shutdown(ctx)
}
