package mcpd

import (
	"bytes"
	"context"
	"encoding/json"
	"fmt"
	"net/url"
	"reflect"
	"slices"
	"strings"
)

// ToolMockedAttribute is the span attribute a tool call answered from a case's
// tool mocks carries.
const ToolMockedAttribute = "mcpd.tool_mocked"

// Case is the dataset case an experiment's target is answering.
type Case struct {
	// Item is the case, as the daemon stores it.
	Item DatasetItem
	// Turn is which turn is being answered, from 1, for a case with turns. It
	// is 0 for a case with one input.
	Turn int
	// ThreadID is the thread every turn of the case runs on. It is empty for a
	// case with one input.
	ThreadID string
}

type caseKey struct{}

// CurrentCase returns the dataset case the target that received ctx is
// answering, and whether there is one.
func CurrentCase(ctx context.Context) (Case, bool) {
	if ctx == nil {
		return Case{}, false
	}
	current, ok := ctx.Value(caseKey{}).(Case)
	return current, ok
}

// UndeclaredToolError is what CallTool returns for a tool the case declares no
// mock for.
type UndeclaredToolError struct {
	// Tool is the tool that was called.
	Tool string
	// ItemID is the case that does not declare it.
	ItemID string
	// Declared is every tool the case has a mock for.
	Declared []string
}

func (e *UndeclaredToolError) Error() string {
	listed := ""
	if len(e.Declared) > 0 {
		listed = ". It declares: " + strings.Join(e.Declared, ", ")
	}
	return fmt.Sprintf("mcpd: case %s has no mock for this call to the tool %q, and a case with tool_mocks runs no real tool%s. Add a mock for it, or remove tool_mocks from the case",
		e.ItemID, e.Tool, listed)
}

// mockFor finds the mock that answers a call: one with exactly these arguments
// before one that takes any.
func mockFor(item DatasetItem, tool string, input json.RawMessage) (*ToolMock, error) {
	var general *ToolMock
	var declared []string
	for i := range item.ToolMocks {
		mock := &item.ToolMocks[i]
		if !slices.Contains(declared, mock.Tool) {
			declared = append(declared, mock.Tool)
		}
		if mock.Tool != tool {
			continue
		}
		if absent(mock.Input) {
			if general == nil {
				general = mock
			}
		} else if sameJSON(mock.Input, input) {
			return mock, nil
		}
	}
	if general == nil {
		return nil, &UndeclaredToolError{Tool: tool, ItemID: item.ItemID, Declared: declared}
	}
	return general, nil
}

func absent(raw json.RawMessage) bool {
	raw = bytes.TrimSpace(raw)
	return len(raw) == 0 || bytes.Equal(raw, []byte("null"))
}

// sameJSON is whether two documents hold the same value, whatever order their
// keys are in.
func sameJSON(a, b json.RawMessage) bool {
	decode := func(raw json.RawMessage) (any, error) {
		var v any
		d := json.NewDecoder(bytes.NewReader(raw))
		// Numbers are kept as written, so two large ids do not become equal by
		// losing the digits a float cannot hold.
		d.UseNumber()
		err := d.Decode(&v)
		return v, err
	}
	x, errX := decode(a)
	y, errY := decode(b)
	return errX == nil && errY == nil && reflect.DeepEqual(x, y)
}

// CallTool calls a tool inside a tool_call span that records its input and
// output.
//
// In an experiment, a case with tool mocks answers from them, and a tool it
// does not declare returns an *UndeclaredToolError without calling fn. Anywhere
// else fn is called with the input. A mock's output is decoded into O.
func CallTool[I, O any](ctx context.Context, c *Client, name string, input I, fn func(ctx context.Context, input I) (O, error)) (O, error) {
	var zero O
	ctx, span := c.Start(ctx, name, WithSpanKind(SpanKindToolCall), WithInput(input))
	defer span.End()
	output, err := answerTool(ctx, span, name, input, fn)
	if err != nil {
		span.RecordError(err)
		return zero, err
	}
	span.SetOutput(output)
	return output, nil
}

func answerTool[I, O any](ctx context.Context, span *ActiveSpan, name string, input I, fn func(ctx context.Context, input I) (O, error)) (O, error) {
	var output O
	current, ok := CurrentCase(ctx)
	if !ok || current.Item.ToolMocks == nil {
		return fn(ctx, input)
	}
	raw, err := json.Marshal(input)
	if err != nil {
		return output, fmt.Errorf("mcpd: the input of the tool %q could not be encoded as JSON: %w", name, err)
	}
	mock, err := mockFor(current.Item, name, raw)
	if err != nil {
		return output, err
	}
	span.SetAttributes(map[string]any{ToolMockedAttribute: true})
	if mock.Error != nil {
		return output, fmt.Errorf("%s", *mock.Error)
	}
	if !absent(mock.Output) {
		if err := json.Unmarshal(mock.Output, &output); err != nil {
			return output, fmt.Errorf("mcpd: the mock of the tool %q does not decode into %T: %w", name, output, err)
		}
	}
	return output, nil
}

// PassMarkOption adds one thing an experiment has to reach.
type PassMarkOption func(*PassMarks)

// NewPassMarks builds what an experiment has to reach, for ExperimentPassMarks
// and AssertPassed.
func NewPassMarks(opts ...PassMarkOption) PassMarks {
	marks := PassMarks{Gates: []string{}, Thresholds: []ScoreThreshold{}}
	for _, opt := range opts {
		if opt != nil {
			opt(&marks)
		}
	}
	return marks
}

// Gate names scorers whose every score must be perfect.
func Gate(scorers ...string) PassMarkOption {
	return func(m *PassMarks) { m.Gates = append(m.Gates, scorers...) }
}

// MinScore is the lowest mean a scorer may have.
func MinScore(scorer string, limit float64) PassMarkOption {
	return func(m *PassMarks) { threshold(m, scorer).Min = &limit }
}

// MaxScore is the highest mean a scorer may have.
func MaxScore(scorer string, limit float64) PassMarkOption {
	return func(m *PassMarks) { threshold(m, scorer).Max = &limit }
}

func threshold(m *PassMarks, scorer string) *ScoreThreshold {
	for i := range m.Thresholds {
		if m.Thresholds[i].ScorerID == scorer {
			return &m.Thresholds[i]
		}
	}
	m.Thresholds = append(m.Thresholds, ScoreThreshold{ScorerID: scorer})
	return &m.Thresholds[len(m.Thresholds)-1]
}

// DecideVerdict holds an experiment's scores to pass marks and stores the
// verdict. With nil marks, the ones stored on the experiment are used.
func (c *Client) DecideVerdict(ctx context.Context, experimentID string, marks *PassMarks) (*ExperimentVerdict, error) {
	if experimentID == "" {
		return nil, fmt.Errorf("mcpd: DecideVerdict needs an experiment id")
	}
	body := ExperimentVerdictRequest{}
	if marks != nil {
		// The daemon refuses null where it expects a list.
		sent := PassMarks{
			Gates:      append([]string{}, marks.Gates...),
			Thresholds: append([]ScoreThreshold{}, marks.Thresholds...),
		}
		body.PassMarks = &sent
	}
	out := &ExperimentVerdict{}
	path := "/v1/api/experiments/" + url.PathEscape(experimentID) + "/verdict"
	if err := c.postJSON(ctx, path, c.projectValues(""), body, out); err != nil {
		return nil, err
	}
	return out, nil
}

// TestingT is the part of *testing.T that AssertPassed uses.
type TestingT interface {
	Helper()
	Errorf(format string, args ...any)
}

// AssertPassed is DecideVerdict for a test. It reports whether the experiment
// passes, and when it does not, fails t with each mark that does not hold.
func (c *Client) AssertPassed(ctx context.Context, t TestingT, experimentID string, marks *PassMarks) bool {
	t.Helper()
	verdict, err := c.DecideVerdict(ctx, experimentID, marks)
	if err != nil {
		t.Errorf("the verdict of experiment %s could not be decided: %v", experimentID, err)
		return false
	}
	if verdict.Status == VerdictStatusPassed {
		return true
	}
	lines := []string{fmt.Sprintf("experiment %s does not pass:", experimentID)}
	for _, mark := range verdict.Marks {
		if !mark.Passed {
			lines = append(lines, fmt.Sprintf("  %s (%s): %s", mark.ScorerID, mark.Kind, mark.Reason))
		}
	}
	if len(lines) == 1 {
		lines = []string{fmt.Sprintf("experiment %s has no pass marks, so nothing says it is good enough; give AssertPassed some, or create the experiment with ExperimentPassMarks", experimentID)}
	}
	t.Errorf("%s", strings.Join(lines, "\n"))
	return false
}
