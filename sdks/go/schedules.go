package mcpd

// Schedules: runs the daemon starts by itself, on a cron expression or once.
//
// PutSchedule stores a schedule whole, so a deploy can send the same one every
// time. The daemon works out the fire times and claims each fire in the
// transaction that starts its run.

import (
	"context"
	"errors"
	"net/http"
	"net/url"
	"time"
)

// ScheduleSpec is what PutSchedule stores. Exactly one of Cron and RunAt is
// given.
type ScheduleSpec struct {
	// Definition is which definition each fire runs.
	Definition string
	// Version pins one; zero runs the highest stored version at each fire.
	Version uint32
	// Input is the input of each run: a template that can read ${fire_time}
	// and ${schedule_id}.
	Input any
	// Correlation carries session, user and the other fields each run records.
	Correlation *Correlation
	// Cron is five fields, such as "30 2 * * mon-fri", or @daily and the like.
	Cron string
	// Timezone is the IANA name Cron is read in. Default UTC.
	Timezone string
	// RunAt fires once, at this instant.
	RunAt time.Time
	// EndAt is the last instant a fire may be at.
	EndAt time.Time
	// Overlap is what a fire does while a run is still running. Default skip.
	Overlap ScheduleOverlap
	// Missed is what the fires that passed while no daemon ran come to.
	// Default run_once.
	Missed ScheduleMissed
	// OnEnd is whom to tell when a run it started ends; see TellDestination.
	OnEnd *OnEnd
	// Project is which project. Needed only when the key reaches several.
	Project string
}

func (c *Client) schedule(ctx context.Context, method, id, call, project string, in, out any) error {
	return c.sendJSON(ctx, method, "/v1/api/schedules/"+url.PathEscape(id)+call, c.projectValues(project), in, out, 0)
}

// PutSchedule creates a schedule or replaces it. One that is paused stays
// paused.
func (c *Client) PutSchedule(ctx context.Context, id string, spec ScheduleSpec) (*Schedule, error) {
	if (spec.Cron == "") == spec.RunAt.IsZero() {
		return nil, errors.New("mcpd: a schedule takes Cron or RunAt, one of the two")
	}
	input, err := rawJSON(spec.Input)
	if err != nil {
		return nil, err
	}
	doc := ScheduleDocument{DefinitionID: spec.Definition, Input: input}
	if spec.Version > 0 {
		doc.Version = &spec.Version
	}
	if spec.Correlation != nil {
		cor := *spec.Correlation
		if project := c.projectOrDefault(spec.Project); cor.Project == "" && project != nil {
			cor.Project = *project
		}
		doc.Correlation = &cor
	}
	if spec.Cron != "" {
		doc.Cron = &spec.Cron
	}
	if spec.Timezone != "" {
		doc.Timezone = &spec.Timezone
	}
	if !spec.RunAt.IsZero() {
		doc.RunAt = &spec.RunAt
	}
	if !spec.EndAt.IsZero() {
		doc.EndAt = &spec.EndAt
	}
	if spec.Overlap != "" {
		doc.Overlap = &spec.Overlap
	}
	if spec.Missed != "" {
		doc.Missed = &spec.Missed
	}
	doc.OnEnd = spec.OnEnd
	out := &Schedule{}
	if err := c.schedule(ctx, http.MethodPut, id, "", spec.Project, doc, out); err != nil {
		return nil, err
	}
	return out, nil
}

// GetSchedule reads one schedule, with its next five fire times and the last
// thing it did. An empty project means the client's own.
func (c *Client) GetSchedule(ctx context.Context, id, project string) (*Schedule, error) {
	out := &Schedule{}
	if err := c.getJSON(ctx, "/v1/api/schedules/"+url.PathEscape(id), c.projectValues(project), out); err != nil {
		return nil, err
	}
	return out, nil
}

// ScheduleQuery is what ListSchedules takes.
type ScheduleQuery struct {
	Project      string
	DefinitionID string
	Limit        int
	Cursor       string
}

// ListSchedules reads the project's schedules, by id.
func (c *Client) ListSchedules(ctx context.Context, query ScheduleQuery) (*ScheduleListResponse, error) {
	values := c.projectValues(query.Project)
	setString(values, "definition_id", query.DefinitionID)
	setInt(values, "limit", query.Limit)
	setString(values, "cursor", query.Cursor)
	out := &ScheduleListResponse{}
	if err := c.getJSON(ctx, "/v1/api/schedules", values, out); err != nil {
		return nil, err
	}
	return out, nil
}

// DeleteSchedule deletes a schedule and its history. The runs it started stay.
func (c *Client) DeleteSchedule(ctx context.Context, id, project string) error {
	return c.schedule(ctx, http.MethodDelete, id, "", project, nil, nil)
}

// PauseSchedule stops a schedule's fires until it is resumed.
func (c *Client) PauseSchedule(ctx context.Context, id, project string) (*Schedule, error) {
	out := &Schedule{}
	if err := c.schedule(ctx, http.MethodPost, id, "/pause", project, nil, out); err != nil {
		return nil, err
	}
	return out, nil
}

// ResumeSchedule starts a schedule's fires again, from the first after now.
// What passed while it was paused is not made up.
func (c *Client) ResumeSchedule(ctx context.Context, id, project string) (*Schedule, error) {
	out := &Schedule{}
	if err := c.schedule(ctx, http.MethodPost, id, "/resume", project, nil, out); err != nil {
		return nil, err
	}
	return out, nil
}

// RunSchedule starts one run now, whatever Overlap says. The next fire does
// not move. idempotencyKey may be empty.
func (c *Client) RunSchedule(ctx context.Context, id, idempotencyKey, project string) (*Run, error) {
	body := RunScheduleRequest{}
	if idempotencyKey != "" {
		body.IdempotencyKey = &idempotencyKey
	}
	out := &Run{}
	if err := c.schedule(ctx, http.MethodPost, id, "/run", project, body, out); err != nil {
		return nil, err
	}
	return out, nil
}

// FireQuery is what ListScheduleFires takes.
type FireQuery struct {
	Project string
	Limit   int
	Cursor  string
}

// ListScheduleFires reads a schedule's history, newest first: every fire that
// started, was skipped, was missed or failed.
func (c *Client) ListScheduleFires(ctx context.Context, id string, query FireQuery) (*ScheduleFireListResponse, error) {
	values := c.projectValues(query.Project)
	setInt(values, "limit", query.Limit)
	setString(values, "cursor", query.Cursor)
	out := &ScheduleFireListResponse{}
	if err := c.getJSON(ctx, "/v1/api/schedules/"+url.PathEscape(id)+"/fires", values, out); err != nil {
		return nil, err
	}
	return out, nil
}
