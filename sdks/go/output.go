package mcpd

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"net/url"
	"strconv"
	"sync"
	"time"
)

const (
	// outputGather is how long the first item of a batch waits for others.
	outputGather = 100 * time.Millisecond
	// outputAgain is how long a batch that could not be sent waits.
	outputAgain = time.Second
	// outputFlush is how long the end of a step waits for the last of it to be sent.
	outputFlush = 5 * time.Second
	// outputBatch is the most items one call takes.
	outputBatch = 500
	// outputHeld is the most items kept while the daemon cannot be reached.
	outputHeld = 10_000
	// outputJoined is how long text may get by joining it to the text before it.
	outputJoined = 8_192
	// outputPoll is how long one read of a run's output waits for more.
	outputPoll = 20 * time.Second
	// outputReconnects is how many reads in a row may fail before WatchOutput gives up.
	outputReconnects = 5
)

// outputSender sends what a body says while it runs, beside the body. What was
// pushed goes to the daemon in order, a batch at a time, and what cannot be
// sent is tried again until the step ends. The body never hears about any of
// it: this is for whoever is watching, and the step's output is what the run
// goes on with.
type outputSender struct {
	send func(AppendDeltas) (*DeltaAck, error)

	mu   sync.Mutex
	held []json.RawMessage
	// text is the newest item when it is text that more may join. It is empty
	// once that item was sent: the daemon may have it.
	text    string
	index   uint64
	closed  bool
	stopped bool
	started bool

	pushed    chan struct{}
	finishing chan struct{}
	done      chan struct{}
	once      sync.Once
}

func newOutputSender(send func(AppendDeltas) (*DeltaAck, error)) *outputSender {
	return &outputSender{
		send: send, pushed: make(chan struct{}, 1), finishing: make(chan struct{}), done: make(chan struct{}),
	}
}

func (s *outputSender) push(item any) error {
	// As it is now: the body may change what it handed over.
	raw, err := json.Marshal(item)
	if err != nil {
		return fmt.Errorf("mcpd: output could not be encoded: %w", err)
	}
	s.mu.Lock()
	defer s.mu.Unlock()
	if s.closed {
		return nil
	}
	text, _ := item.(string)
	switch n := len(s.held); {
	case text != "" && s.text != "" && len(s.text)+len(text) <= outputJoined:
		joined, err := json.Marshal(s.text + text)
		if err != nil {
			return fmt.Errorf("mcpd: output could not be encoded: %w", err)
		}
		s.text += text
		s.held[n-1] = joined
	case n < outputHeld:
		s.held, s.text = append(s.held, raw), text
	}
	if !s.started {
		s.started = true
		go s.run()
	}
	s.signal()
	return nil
}

func (s *outputSender) signal() {
	select {
	case s.pushed <- struct{}{}:
	default:
	}
}

// finish sends what is left, once, and takes nothing more.
func (s *outputSender) finish() {
	s.mu.Lock()
	s.closed = true
	started := s.started
	s.mu.Unlock()
	s.once.Do(func() { close(s.finishing) })
	if started {
		select {
		case <-s.done:
		case <-time.After(outputFlush):
		}
	}
	s.stop()
}

// stop takes nothing more and sends nothing more.
func (s *outputSender) stop() {
	s.once.Do(func() { close(s.finishing) })
	s.mu.Lock()
	defer s.mu.Unlock()
	s.closed, s.stopped, s.held, s.text = true, true, nil, ""
}

func (s *outputSender) run() {
	defer close(s.done)
	for {
		select {
		case <-s.pushed:
		case <-s.finishing:
			s.drain()
			return
		}
		wait := outputGather
		for {
			select {
			case <-time.After(wait):
			case <-s.finishing:
				s.drain()
				return
			}
			if s.drain() {
				break
			}
			wait = outputAgain
		}
	}
}

// drain sends what is held. It is false when some of it has to be tried again.
func (s *outputSender) drain() bool {
	for {
		s.mu.Lock()
		if s.stopped || len(s.held) == 0 {
			s.mu.Unlock()
			return true
		}
		n := min(len(s.held), outputBatch)
		batch, index := append([]json.RawMessage(nil), s.held[:n]...), s.index
		s.held = s.held[n:]
		if len(s.held) == 0 {
			s.text = ""
		}
		s.mu.Unlock()

		ack, err := s.send(AppendDeltas{Index: index, Items: batch})
		switch {
		// Full, or an answer that will not change: the lease is lost, or this
		// daemon does not take the call.
		case err == nil && ack.Full, err != nil && isRefusal(err):
			s.stop()
			return true
		case err != nil:
			s.mu.Lock()
			if !s.stopped {
				s.held, s.text = append(batch, s.held...), ""
			}
			s.mu.Unlock()
			return false
		}
		s.mu.Lock()
		s.index += uint64(n)
		s.mu.Unlock()
	}
}

// Emit says something while the body runs, to whoever is watching the run: a
// string is text joined to the text before it, and anything else is sent as
// JSON. It returns at once, with an error only when item cannot be written as
// JSON. What the run goes on with is what the body returns.
func (s *StepContext) Emit(item any) error { return s.output.push(item) }

// isRefusal is whether the daemon answered with something that asking again
// will not change.
func isRefusal(err error) bool {
	var api *APIError
	return errors.As(err, &api) && !isRetryable(api.Status)
}

// AppendDeltas sends some of what a body says while it runs. A worker does this
// for StepContext.Emit.
func (c *Client) AppendDeltas(ctx context.Context, leaseID string, deltas AppendDeltas) (*DeltaAck, error) {
	out := &DeltaAck{}
	if err := c.postJSON(ctx, "/v1/api/steps/"+url.PathEscape(leaseID)+"/deltas", nil, deltas, out); err != nil {
		return nil, typedConflict(err)
	}
	return out, nil
}

// DeltaQuery is what RunDeltas takes.
type DeltaQuery struct {
	// After is the number of the last delta that was read. Zero starts at the oldest that is kept.
	After uint64
	// Step keeps the output of one step, by its step key.
	Step  string
	Limit int
	// Wait is how long the daemon may wait for output when there is none.
	Wait time.Duration
}

// RunDeltas reads what the bodies of a run have said while they run. What was
// said is kept for one hour.
func (c *Client) RunDeltas(ctx context.Context, runID string, query DeltaQuery) (*RunDeltaPage, error) {
	values := url.Values{}
	values.Set("after", strconv.FormatUint(query.After, 10))
	setString(values, "step", query.Step)
	setInt(values, "limit", query.Limit)
	setInt(values, "wait_ms", int(ms(query.Wait)))
	out := &RunDeltaPage{}
	if err := c.getJSONHeld(ctx, "/v1/api/runs/"+url.PathEscape(runID)+"/deltas", values, out, query.Wait); err != nil {
		return nil, err
	}
	return out, nil
}

// WatchOutput hands what the bodies of a run say to fn as they say it, after
// the delta numbered after, until the run ends, ctx is done, or fn returns an
// error. A connection that is lost is made again and goes on where it was.
// Reads that keep failing end it with the last error, and passing the N of the
// last delta goes on from there.
func (c *Client) WatchOutput(ctx context.Context, runID string, after uint64, fn func(StepDelta) error) error {
	if ctx == nil {
		ctx = context.Background()
	}
	failed := 0
	for {
		page, err := c.RunDeltas(ctx, runID, DeltaQuery{After: after, Wait: outputPoll})
		if err != nil {
			if failed++; isRefusal(err) || failed > outputReconnects || ctx.Err() != nil {
				return err
			}
			select {
			case <-ctx.Done():
				return ctx.Err()
			case <-time.After(outputAgain):
			}
			continue
		}
		failed, after = 0, page.Next
		for _, delta := range page.Deltas {
			if err := fn(delta); err != nil {
				return err
			}
		}
		if page.Ended {
			return nil
		}
	}
}
