package mcpd

import (
	"context"
	"encoding/json"
	"fmt"
	"net/url"
	"time"
)

// Filter is a filter as the daemon reads it, for [Client.QueryTraces],
// [Client.QuerySpans] and [Client.QueryAnalytics] (SDK contract 5.0). Build one
// with Where, Exists, AllOf, AnyOf, NoneOf, SomeSpan and InTrace:
//
//	mcpd.AllOf(
//		mcpd.Where("outcome", mcpd.FilterOpEq, "failed"),
//		mcpd.Where("metadata.tier", mcpd.FilterOpIn, []string{"gold", "platinum"}),
//		mcpd.SomeSpan(mcpd.Where("duration_ms", mcpd.FilterOpGt, 5000)),
//	)
//
// Field names are the daemon's. A name it does not have is refused by the
// daemon, with the names it does have.
type Filter = json.RawMessage

// Ptr returns a pointer to v, for the optional fields of a request:
// TraceSearch{From: mcpd.Ptr("-7d")}.
func Ptr[T any](v T) *T { return &v }

// Where is one condition: Where("duration_ms", FilterOpGt, 1500).
//
// A condition on a field with no value is false, so FilterOpNe and
// FilterOpNotIn match a row that has none. A time is a time.Time, an RFC 3339
// string, or a string relative to now such as "-24h".
func Where(field string, op FilterOp, value any) Filter {
	if at, ok := value.(time.Time); ok {
		value = at.UTC().Format(time.RFC3339Nano)
	}
	encoded, err := json.Marshal(value)
	if err != nil {
		// JSON cannot carry a channel, a function or NaN. Its text goes out
		// instead, and the daemon says what it could not compare.
		encoded, _ = json.Marshal(fmt.Sprint(value))
	}
	return filterObject(struct {
		Field string          `json:"field"`
		Op    FilterOp        `json:"op"`
		Value json.RawMessage `json:"value"`
	}{field, op, encoded})
}

// Exists holds when the field has a value. NoneOf(Exists(field)) is the opposite.
func Exists(field string) Filter { return Where(field, FilterOpExists, true) }

// AllOf holds when every one of these matches.
func AllOf(filters ...Filter) Filter { return filterObject(map[string]any{"and": listed(filters)}) }

// AnyOf holds when at least one of these matches.
func AnyOf(filters ...Filter) Filter { return filterObject(map[string]any{"or": listed(filters)}) }

// NoneOf holds when none of these matches.
func NoneOf(filters ...Filter) Filter {
	if len(filters) == 1 {
		return filterObject(map[string]any{"not": filters[0]})
	}
	return filterObject(map[string]any{"not": AnyOf(filters...)})
}

// SomeSpan is a condition on runs: one step of the run matches. The fields
// inside are a step's.
func SomeSpan(filter Filter) Filter { return filterObject(map[string]any{"some_span": filter}) }

// InTrace is a condition on steps: the run the step belongs to matches. The
// fields inside are a run's.
func InTrace(filter Filter) Filter { return filterObject(map[string]any{"in_trace": filter}) }

// listed keeps an empty list a list, where a nil slice would encode as null.
func listed(filters []Filter) []Filter {
	if filters == nil {
		return []Filter{}
	}
	return filters
}

func filterObject(document any) Filter {
	encoded, err := json.Marshal(document)
	if err != nil {
		// Only a Filter written by hand as broken JSON gets here. Passed on as
		// text, it is refused by the daemon rather than read as no filter.
		encoded, _ = json.Marshal(fmt.Sprint(document))
	}
	return encoded
}

// QueryTraces returns the runs that match a filter which combines conditions
// freely. Project defaults to the client's.
func (c *Client) QueryTraces(ctx context.Context, search TraceSearch) (*TraceListResponse, error) {
	search.Project = c.bodyProject(search.Project)
	out := &TraceListResponse{}
	if err := c.postJSON(ctx, "/v1/api/traces/query", nil, search, out); err != nil {
		return nil, err
	}
	return out, nil
}

// QuerySpans returns the steps, across every run, that match a filter which
// combines conditions freely. Project defaults to the client's.
func (c *Client) QuerySpans(ctx context.Context, search SpanSearch) (*SpanListResponse, error) {
	search.Project = c.bodyProject(search.Project)
	out := &SpanListResponse{}
	if err := c.postJSON(ctx, "/v1/api/spans/query", nil, search, out); err != nil {
		return nil, err
	}
	return out, nil
}

// QueryAnalytics counts, sums and averages one signal over a window, in groups
// and over time when asked. The Group, Values and Previous of a row are JSON
// objects whose keys are the fields and labels of the query.
func (c *Client) QueryAnalytics(ctx context.Context, query AnalyticsQuery) (*AnalyticsResult, error) {
	query.Project = c.bodyProject(query.Project)
	out := &AnalyticsResult{}
	if err := c.postJSON(ctx, "/v1/api/analytics/query", nil, query, out); err != nil {
		return nil, err
	}
	return out, nil
}

// bodyProject is projectValues for a request that names its project in the body.
func (c *Client) bodyProject(project *string) *string {
	if (project == nil || *project == "") && c != nil && c.cfg.project != "" {
		return &c.cfg.project
	}
	return project
}

// ThreadQuery filters the thread list. The filters choose which runs count, and
// a thread is listed when it has at least one.
type ThreadQuery struct {
	// Project defaults to the client's project.
	Project string
	// Q is a full-text search across the runs.
	Q string
	// ThreadID, ResourceID, UserID and SessionID filter by correlation.
	ThreadID string
	// ResourceID keeps the threads about one resource.
	ResourceID string
	// UserID keeps one end user's runs.
	UserID string
	// SessionID keeps the runs of one session.
	SessionID string
	// Name is an exact root span name.
	Name string
	// Outcome keeps only runs that ended this way.
	Outcome SpanOutcome
	// Tags keeps runs carrying all of these tags.
	Tags []string
	// Environment restricts to one environment.
	Environment string
	// ServiceName keeps the runs of one service.
	ServiceName string
	// Release keeps the runs of one release.
	Release string
	// Metadata keeps runs whose root step has these top-level metadata values.
	Metadata map[string]string
	// From bounds the window.
	From time.Time
	// To bounds the window, exclusive.
	To time.Time
	// MinRuns keeps only threads with at least this many runs.
	MinRuns uint64
	// Preview, when set to true, fills LastInputPreview. Nil sends nothing.
	Preview *bool
	// Sort is last_active, started, runs, errors, cost or tokens.
	Sort string
	// Order is asc or desc.
	Order string
	// Limit is the page size.
	Limit int
	// Cursor continues a previous page.
	Cursor string
}

// ListThreads returns conversation threads, each with the totals of its runs.
func (c *Client) ListThreads(ctx context.Context, query ThreadQuery) (*ThreadListResponse, error) {
	values := c.projectValues(query.Project)
	setString(values, "q", query.Q)
	setString(values, "thread_id", query.ThreadID)
	setString(values, "resource_id", query.ResourceID)
	setString(values, "user_id", query.UserID)
	setString(values, "session_id", query.SessionID)
	setString(values, "name", query.Name)
	setString(values, "outcome", string(query.Outcome))
	setList(values, "tags", query.Tags)
	setString(values, "environment", query.Environment)
	setString(values, "service_name", query.ServiceName)
	setString(values, "release", query.Release)
	setMetadata(values, query.Metadata)
	setTime(values, "from", query.From)
	setTime(values, "to", query.To)
	setUint(values, "min_runs", query.MinRuns)
	setBool(values, "preview", query.Preview)
	setString(values, "sort", query.Sort)
	setString(values, "order", query.Order)
	setInt(values, "limit", query.Limit)
	setString(values, "cursor", query.Cursor)

	out := &ThreadListResponse{}
	if err := c.getJSON(ctx, "/v1/api/threads", values, out); err != nil {
		return nil, err
	}
	return out, nil
}

// setMetadata writes each entry as the parameter the daemon reads it from, the
// key as the caller wrote it.
func setMetadata(values url.Values, metadata map[string]string) {
	for key, value := range metadata {
		values.Set("metadata."+key, value)
	}
}
