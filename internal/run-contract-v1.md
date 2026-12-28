# The run contract, version 1

Status: binding for durable runs, for the code, the spec and the six SDKs. Where
this file and `spec/mcpd.spec.json` differ, the spec wins, because the spec is
generated into every language.

What is out of version 1, with the reason, is in section 10. A doc page that
describes a mechanism from that section as present is a defect.

## 1. The idea

The daemon owns the run between steps: the versioned definition, the journal of
step attempts, every deadline, every wait, the cancel, and the trace. The user's
own process owns everything inside a step: the model call, the prompt, the tool
body, the provider key, the framework, the language. The seam is six HTTP
calls a worker makes (section 7), and a step body is any code in any of the six SDK
languages, or anything with an HTTP client.

The daemon never executes user code and never holds a provider key.

## 2. Enums

Wire spelling is exact. Every value matches `^[a-z][a-z0-9_]*$` so the
generators can turn it into an identifier in six languages.

| Enum | Values | Notes |
| --- | --- | --- |
| `RunStatus` | `running`, `succeeded`, `failed`, `timed_out`, `cancelled` | Only `running` can move. The other four are terminal and hold no deadline, no wait and no live attempt. |
| `AttemptStatus` | `pending`, `leased`, `started`, `orphaned`, `succeeded`, `failed`, `timed_out`, `skipped`, `suspended` | `skipped` is written by a false `when` guard. `suspended` is an attempt whose body asked to wait; section 7.9. |
| `StepKind` | `task`, `agent`, `wait`, `subworkflow` | `task` and `agent` are claimable. A `wait` row is written by the event that resumes it or the deadline that ends it. A `subworkflow` row stands for a child run. |
| `ConstructKind` | `task`, `agent`, `sleep`, `sleep_until`, `wait_event`, `parallel`, `foreach`, `loop`, `subworkflow`, `end` | What a cursor names. |
| `Effect` | `at_least_once`, `at_most_once` | Default `at_least_once`. |
| `TimerKind` | `sleep`, `lease_expiry`, `reclaim`, `run_timeout`, `step_timeout`, `wait_timeout`, `retry` | `retry` is new in v1: the backoff before a requeued attempt becomes claimable. |
| `RunEventKind` | `run_started`, `run_cursor`, `step_leased`, `step_started`, `step_finished`, `step_failed`, `step_skipped`, `run_waiting`, `run_resumed`, `run_ended` | Section 8. |
| `DefinitionKind` | `workflow` | `agent` definitions arrive with the in-process agent loop, which is not v1. |
| `EventOutcome` | `delivered`, `parked`, `duplicate` | What `POST /v1/api/events` did. |
| `ConflictReason` | `fenced`, `already_applied`, `not_started`, `run_terminal` | Section 7.4. |
| `StepErrorClass` | `retryable`, `fatal`, `invalid_input`, `unservable`, `cancelled` | Section 7.6. |
| `OnError` | `fail_run`, `continue` | Default `fail_run`. `compensate` is not v1. |
| `Backoff` | `fixed`, `exponential` | Retry spacing. |
| `ScheduleOverlap` | `skip`, `cancel_previous`, `allow` | Default `skip`. Section 5.2. |
| `ScheduleMissed` | `run_once`, `skip` | Default `run_once`. |
| `FireTrigger` | `schedule`, `manual` | What asked for a fire. |
| `FireOutcome` | `started`, `skipped`, `missed`, `failed` | What became of it. |
| `WaitTimeout` | `fail`, `continue` | What a `wait_event` does when its deadline passes. Default `fail`. |

Scopes gain two values: `execute` (start, cancel, signal, publish an event) and
`worker` (register, claim, started, heartbeat, complete, fail). Both are closed
by default: a scope with no key configured refuses every call, unlike the four
existing scopes. Flags: `--execute-key`, `--worker-key`, and the
matching per-project entries. `admin` implies every scope.

## 3. The definition document

Posted as `body` (type `json`) on `DefinitionDocument`, validated at write
time against `spec/definition.schema.json` and by the Rust validator. A body
the walker cannot run is refused with a 400 naming the field. Unknown fields
are refused, so a guard that is spelled wrong is an error.

```json
{
  "input_schema": { "...": "optional JSON Schema; a run start that fails it is a 400" },
  "limits": { "max_steps": 200, "run_timeout_ms": 900000, "max_cost_usd": 2.5 },
  "concurrency": { "limit": 2, "key": "${input.customer}", "per": "run" },
  "priority": 0,
  "steps": [ "...Node, in order..." ],
  "output": { "text": "${steps.reply.output.text}" }
}
```

`steps` is an ordered sequence walked in array order. `limits` are all
optional. `output` is an optional template rendered when the run reaches the
end of the graph, stored on the run. `concurrency` and `priority` are optional;
section 5.4 says what they do.

### 3.1 Node

Every node has `"id"` (unique within the document, `^[a-z][a-z0-9_]*$`) and
`"kind"`. Every node except `end` (which is never written) accepts:

| Field | Type | Meaning |
| --- | --- | --- |
| `when` | Predicate | Evaluated when the cursor reaches the node. False writes an attempt row with status `skipped` and the cursor moves on. Absent means true. |
| `on_error` | OnError | What happens when the node fails after its retries. Default `fail_run`. |

Claimable nodes (`task`, `agent`) also accept:

| Field | Type | Meaning |
| --- | --- | --- |
| `input` | template JSON | Rendered per attempt and handed to the worker as the lease's `input`. Default: the run's input. |
| `effect` | Effect | Default `at_least_once`. |
| `step_timeout_ms` | integer | Bounds one attempt, heartbeats or not. |
| `retry` | `{ "max_attempts": 3, "backoff": "exponential", "initial_ms": 500, "max_ms": 30000 }` | Default `max_attempts: 1`, meaning no retry. `max_attempts` counts every attempt including the first. `initial_ms` default 1000, `max_ms` default 60000. |

The kinds:

- `task`: claimable. The worker runs whatever code it registered under this id.
- `agent`: claimable, identical on the wire. The kind is recorded so the trace
  and the UI can tell an agent turn from a plain step. The worker resolves the
  body; the daemon does not care.
- `sleep`: `{ "ms": integer }`. No process is alive during it.
- `sleep_until`: `{ "at": template string }` rendering to an RFC 3339 timestamp.
- `wait_event`:
  `{ "event": string, "key": template string, "timeout_ms": integer, "accept_parked": true, "on_timeout": "fail", "message": template string?, "payload_schema": JSON Schema? }`.
  `key` is rendered per run, so `"${input.order_id}"` addresses this run and no
  other. The event payload becomes the step's output. `message` is rendered
  when the run reaches the wait and says, to whoever answers it, what is being
  asked. `payload_schema` is what an answer has to satisfy; section 6 says what
  happens to one that does not.
- `parallel`: `{ "branches": [ Node(task|agent|subworkflow|wait_event)... ] }`.
  Each branch is one step keyed `<id>/<branch id>`, all on disk before any is
  offered. The node is done when every branch has ended. A branch that fails
  follows its own `on_error`; `continue` lets the join finish. A `wait_event`
  branch waits beside the others, and its `on_timeout` decides what its
  deadline does.
- `foreach`: `{ "over": path, "body": Node(task|agent|subworkflow), "concurrency": 8, "max_items": 500 }`.
  `over` must resolve to a JSON array; each element becomes one attempt keyed
  `<id>[<index>]` whose `input` template can read `item` and `index`. An array
  longer than `max_items` fails the run. `concurrency` bounds how many items are
  claimable at once. Over a `subworkflow` body it bounds how many child runs are
  going at once, and the next one starts in the transaction that ends one.
  Afterwards `steps.<id>.outputs` is the array of item outputs in item order.
- `loop`: `{ "body": Node(task|agent|subworkflow), "max_iterations": 8, "until": Predicate }`.
  Iteration `i` is keyed `<id>[<i>]/<body id>`. `until` is evaluated after each
  iteration; absent means run `max_iterations` times. Inside the body, `iter.index`
  is the iteration number and `steps.<body id>` is this iteration's attempt.
  Afterwards `steps.<id>.outputs` is the array of iteration outputs.
- `subworkflow`:
  `{ "definition": string, "version": integer?, "input": template JSON }`. A
  child run. `version` absent pins the highest stored version at the parent's
  start. The child's output becomes `steps.<id>.output`; a child that ends
  `failed`, `timed_out` or `cancelled` fails the parent step, which then follows
  its `on_error`. Cancel walks down. `max_steps` and `max_cost_usd` on the root
  bound the whole tree; a child's own limits also apply to it.

A branch, a foreach body and a loop body are one step each. A multi-step body is
a `subworkflow`, whose child run has the key of its branch, item or iteration as
its `parent_step_key`.

Every duration has an upper bound as well as a lower one: `limits.run_timeout_ms`,
`step_timeout_ms`, `retry.initial_ms`, `retry.max_ms`, a sleep's `ms` and a
wait's `timeout_ms` are each at most 315360000000 (3650 days). A larger value
is a 400 that names the field, the bound and the value. A deadline is stored as
nanoseconds since the Unix epoch in a signed 64-bit integer, which ends in
April 2262. A `sleep_until` is rendered per run and has no bound of its own: an
instant past April 2262 is stored as the latest instant the store holds, which
means it does not come due.

### 3.2 Predicate

```json
{ "path": "steps.order.output.amount_usd", "op": "lte", "value": 100 }
{ "all": [ P, P ] }   { "any": [ P, P ] }   { "not": P }
```

`op` is one of `eq`, `ne`, `lt`, `lte`, `gt`, `gte`, `in` (value is an array),
`exists` (no value), `matches` (value is a regular expression, applied to a
string). Comparison of unlike JSON types is false, never an error. A path that
resolves to nothing is treated as JSON null.

### 3.3 Template and path

A path is dot-separated with `[n]` for arrays: `input.order.lines[0].sku`.
The roots available at each position:

| Root | Holds |
| --- | --- |
| `input` | The run's input. |
| `steps.<id>` | `{ "status": AttemptStatus, "output": json?, "error": { "class", "message" }? }` of the latest attempt of that step, or `{ "status": "skipped" }`. For `parallel`, `steps.<id>.<branch>` works too. For `foreach` and `loop`, `steps.<id>.outputs` is the array. |
| `item`, `index` | Inside a `foreach` body only. |
| `iter.index` | Inside a `loop` body only. |
| `run` | `{ "run_id", "project", "definition_id", "definition_version" }`. |

A template is any JSON value. In a string, `${path}` is replaced by the value
rendered as text (a string verbatim, a number or bool as JSON, an object or
array as compact JSON, null as an empty string). A string that is exactly one
`${path}` and nothing else yields the JSON value itself, so
`"amount": "${steps.order.output.amount_usd}"` is a number. Objects and arrays
are rendered recursively. There is no escape sequence in v1; a literal `${` is
not expressible.

## 4. Definition versioning

`POST /v1/api/definitions` and each document in `POST /v1/api/workers/register`
follow one rule. The canonical body is the document serialised with sorted keys
and no insignificant whitespace, minus `version`.

| The document's `version` | An existing version holds the same canonical body | Result |
| --- | --- | --- |
| absent | yes | that version, `assigned: false` |
| absent | no | `max(existing) + 1`, `assigned: true` |
| named and free | any | stored at that number, `assigned: false` |
| named, taken by an identical body | | that version, `assigned: false` |
| named, taken by a different body | | 409. A stored version never changes. |

A run started without a version pins the highest stored version at that
moment and records it. A subworkflow without a version is resolved the same way
at the parent's start and recorded in the parent run's `bindings`.

## 5. Runs

`POST /v1/api/runs` with
`{ project?, definition_id, version?, input?, correlation?, idempotency_key? }`.

- `project` is a selector: the daemon hands it to `authorize_project`, answers
  403 on a mismatch, fills it in for a single-project grant, and answers 400
  when a multi-project grant names none. The same rule applies to every request
  body in this contract that carries `project`.
- `input` is validated against `input_schema` when the definition has one.
- `correlation` is the existing `Correlation` type minus `project` and `run_id`;
  it is stored on the run and copied onto every span the daemon writes for it,
  with `run_id` set to the run id.
- `idempotency_key` is unique per `(project, idempotency_key)` and written in
  the transaction that creates the run. A repost returns the same run and starts
  nothing, and two simultaneous posts of one key produce one run. The key is
  released after 24 hours by the tick, and the run keeps existing.
- The response is the `Run` as stored. The run row, its `trace_id`, its first
  cursor and everything that cursor requires commit in one transaction.

A run carries `trace_id` (32 hex, minted at start) and `state` (a JSON object
merged shallowly on every `complete` that sends one). Every step attempt
carries `span_id` (16 hex, minted when the attempt row is written).

### 5.1 What the run store keeps, for how long, and who read it

The run store keeps a run's `input`, `output`, `state` and `correlation`, every
attempt's rendered input, output, usage and error, every event payload and every
span payload still waiting in the outbox, exactly as they were sent. None of it
passes through the redactor: these are the workflow's own operational state,
and a later step reads them back, so a redacted value would change what the run
does. `correlation.user_id` is kept unhashed for the same reason. The spans the
drain writes into the trace store do pass through the redactor (section 9), so
the trace store holds the redacted, hashed copy.

- Retention. The daemon's retention pass also runs over the run store, on the
  same per-project window as the trace store. It deletes every run tree whose
  root ended before the cutoff, with every row keyed by those runs: attempts,
  events, deadlines, waits, outbox rows and the parked events they consumed. A
  tree with any run that has not ended is never deleted, however old. A project
  with no retention window is never trimmed. Definitions are not trimmed.
- Erasure. `DELETE /v1/api/subjects/{user_id}` also erases from the run store
  every run tree in the project with a run whose `correlation.user_id` equals
  the identifier as given (the run store holds it unhashed), with every row
  keyed by those runs. A tree with a run that has not ended is left whole and
  counted in `runs_in_flight`; `note` names the root runs to cancel before the
  request is sent again. The run store is erased before the trace store, so a
  span still queued for an erased run cannot land after the erasure. A parked
  event no run has consumed is keyed by its correlation key, not by a person,
  and is not reached; it is deleted when it expires, after 24 hours.
- Audit. `GET /v1/api/runs`, `GET /v1/api/runs/{run_id}`, `GET
  /v1/api/runs/{run_id}/events` (a stream counts once), `GET
  /v1/api/runs/{run_id}/cause`, `POST /v1/api/runs/{run_id}/cancel`, `POST
  /v1/api/runs/{run_id}/signal` and `GET /v1/api/waits` are recorded in the
  audit log as `list_runs`, `get_run`, `list_run_events`, `get_step_cause`,
  `cancel_run`, `signal_run` and `list_waits`, allowed or refused, under the
  project that owns the run. A signal is recorded because it is how an approval
  is given. The worker calls of section 7 are not recorded: they are a
  machine loop that claims many times a minute. `POST /v1/api/runs` is not
  recorded either; a repost of a held `idempotency_key` answers with the run
  that key started, so an execute key can read the runs it starts.

### 5.2 Schedules

A schedule starts runs of one definition at times the daemon works out. It is
named by the caller, unique per project, and stored whole:
`PUT /v1/api/schedules/{schedule_id}` creates it or replaces it, so a deploy
can send the same document every time.

```json
{ "definition_id": "nightly_report", "version": 3, "input": { "...": "..." },
  "correlation": { "user_id": "u_7" },
  "cron": "30 2 * * 1-5", "timezone": "Europe/Rome",
  "end_at": "2027-01-01T00:00:00Z",
  "overlap": "skip", "missed": "run_once" }
```

- Exactly one of `cron` and `run_at` is given. `cron` has five fields (minute,
  hour, day of month, month, day of week) with lists, ranges, steps and the
  names `jan`-`dec` and `sun`-`sat`, or is one of `@hourly`, `@daily`,
  `@weekly`, `@monthly` and `@yearly`. When both day fields are restricted a
  day that matches either one matches. An expression that never matches is
  refused. `run_at` is one instant, and must be in the future when it is new.
- `timezone` is an IANA name, default `UTC`, and applies to `cron` only. The
  timezone database is compiled into the daemon, so the host's own is never
  read.
- A local time that a clock change skips fires at the first instant after the
  gap. A local time that a clock change repeats fires once, the first time,
  unless the hour field is `*`: an hourly schedule follows elapsed time and
  fires in both.
- No fire is later than `end_at`. A schedule with nothing left to fire has no
  `next_fire_at` and stays, with its history, until it is deleted.
- `version` absent resolves the highest stored version at each fire, and a
  fire whose definition is gone, or whose input the version's `input_schema`
  refuses, is recorded as `failed` and does not stop the ones after it. Both
  are also checked when the schedule is stored.

`overlap` decides a fire that comes due while a run of the same schedule is
still running: `skip` (the default) starts nothing and records the fire as
`skipped`, `cancel_previous` cancels those runs and starts, `allow` starts
beside them.

**Fires that pass while no daemon runs.** A fire handled more than 60 seconds
after its time was missed. Under `missed: run_once`, the default, all the fires
missed in one outage are answered by one catch-up run, for the latest of them.
Under `missed: skip` they start nothing. Either way one history row with the
outcome `missed` names the first and the last fire time that started no run of
its own. When the latest due fire is on time it starts as usual and no
catch-up run is added.

**One fire, one run.** A fire is claimed in the transaction that starts its
run: the schedule's `next_fire_at` moves on, the run is written with the
idempotency key `schedule_id:fire_time` (RFC 3339, UTC), and the history row is
written, or none of them is. Two daemons on one store therefore start one run,
and a daemon that stops between two fires loses neither.

`POST .../pause` stops the fires and `POST .../resume` works out the next one
from that moment: times that pass while a schedule is paused are not missed
fires, and a `run_at` that passed while paused is a 400 on resume. A `PUT`
keeps a paused schedule paused. `POST .../run` starts one run at once whatever
`overlap` says, recorded with the trigger `manual`; `next_fire_at` does not
move. `DELETE` removes the schedule and its history and leaves its runs.

`GET .../fires` is the history, newest first, kept for 90 days or for the
project's retention window when that is shorter. A run a schedule started
carries `schedule_id`.

Erasing a person (section 5.1) also deletes the project's schedules whose
`correlation.user_id` is that person, because their input is data about them,
and reports them as `schedules_erased`.

Every schedule call is audited. A change needs the scope `execute`, because a
schedule starts runs, and a read needs `read`.

### 5.3 Running a run again

`POST /v1/api/runs/{run_id}/rerun` with `{ from_step?, input?, version?,
repeat_at_most_once?, idempotency_key? }` starts a new run from one that has
ended. The ended run does not change. The new one is a root with its own trace,
its own ceilings counted from zero, the source's correlation, and `rerun_of`
and `rerun_from` saying where it came from. `input` and `version` default to
the source's. A `version` left out of a subworkflow step is pinned again, as at
any start.

- Without `from_step` nothing is copied: it is the same start again.
- `from_step` is the id of a top-level step the source reached. The journal of
  every top-level step before it is copied, attempts and outputs as they were,
  each marked with `copied_from`, and the walk starts at that step. A
  `subworkflow` step before it is copied as one attempt of kind `subworkflow`
  that holds what the child returned; the child is not run again and stays
  under the source. A branch, an item or an iteration cannot be named: its
  container runs again whole.
- The run's `state` starts as the merge, in the order they landed, of the
  `state` each copied attempt sent. A source from before attempts recorded what
  they sent starts with the state the source ended with.
- **A changed graph is refused.** When `version` names another version, every
  top-level step before `from_step` must be identical in both, and `from_step`
  must sit at the same position. Otherwise the copied outputs would be answers
  to questions the new graph does not ask. The refusal is a 400 naming the
  first step that differs.
- **An `at_most_once` step is not run twice by accident.** When a step the new
  run would reach again is `at_most_once` and its body started in the source,
  or in a child run of the source, the call is a 409 `would_repeat` that lists
  those step keys. `repeat_at_most_once: true` says the caller knows. The
  lease's `idempotency_key` is made from the new run's id, so the third party
  sees a new request.
- A source that is still running is a 400: cancel it first.
- `idempotency_key` works as on a start.

It needs the scope `execute` and is audited as `rerun_run`.

### 5.4 How many at once, and which first

`concurrency` is `{ "limit": integer, "key": template string?, "per": "run" | "step" }`.
Runs of one definition whose `key` renders to the same text share the limit,
whatever version they walk. Each run is held to the limit of its own version.
`key` is rendered once, at the start, and can read `input` and `run`. Without a
`key` every run of the definition shares one limit.

- `per: "run"`, the default: at most `limit` of those runs are under way. A run
  takes a slot when its first step is claimed and gives it back when it ends. It
  keeps the slot through a sleep or a wait.
- `per: "step"`: at most `limit` steps of those runs are held by workers at one
  moment. A run that sleeps or waits holds nothing.

The rule is enforced by the claim, in the transaction that hands out the lease,
so it holds across replicas. A step without room stays `pending` and is offered
when room appears. The run is `running` all the while and its `run_timeout_ms`
counts. A child run is held to its own definition's rule. When an ancestor has
the same definition and key, the child has no rule of its own: it works in its
ancestor's slot, because an ancestor that waits for a child that waits for the
ancestor's slot would never end.

`priority` is an integer from -100 to 100, default 0. A claim offers the steps of
the higher priority first, and within one priority the older run first. The
start request can name another. A child has its parent's priority and a rerun its
source's. It is strict: low priority work waits for as long as higher work keeps
the workers busy.

A claim looks past every step it cannot offer, so a limit that is reached, or a
`foreach` at its `concurrency`, never hides another run's work.

### 5.5 Telling somebody when a run ends

A start request can carry `on_end`:
`{ destination_id?, url?, secret?, statuses? }`, with exactly one of
`destination_id`, a saved destination of the project, and `url`. `statuses`
limits it to runs that end that way. `secret` signs what is posted to `url`. It
is sealed before it is stored, and neither it nor the URL is ever answered: a run
shows `destination_id` or the URL's host, and whether it is signed.

- The transaction that ends the run marks its row as due. A pass on the daemon's
  clock hands each due run to the notification outbox and then clears the mark,
  so a crash between the two repeats the hand-over and not the notification: its
  id is `run:<run_id>`, and the outbox takes an id once per receiver. Delivery,
  retry, the refusal of private addresses and the list of deliveries are the
  outbox's own rules.
- What is sent says which run ended and how: `type` is `run.succeeded`,
  `run.failed`, `run.timed_out` or `run.cancelled`, with `run_id`,
  `definition_id`, `definition_version`, `trace_id`, `idempotency_key`,
  `schedule_id`, `rerun_of`, `error`, `cost_usd`, `started_at` and `ended_at`.
  It carries no input, output or state. The receiver reads those with the run id.
- A child run tells nobody. A rerun keeps its source's `on_end`.
- A schedule can carry `on_end` with a `destination_id`. It cannot carry a `url`,
  because a stored secret nobody can read back is one the next edit loses.
- A destination that was deleted, or a `url` this version cannot read, drops the
  notification with a warning in the log.

A start that carries `on_end` is audited as `start_run`, because it names where
something is sent.

## 6. Events and waits

`POST /v1/api/events` with `{ project?, event, key, payload?, event_id? }`.
The daemon matches `(project, event, key)` against live waits inside their
window, delivers to the one whose wait expires soonest, writes the payload as
that step's output and moves the run in the same transaction. No waiting run
parks the event for 24 hours, and the next run reaching a matching wait with
`accept_parked` consumes it, oldest first.

Deduplication depends on who supplied the id. A supplied `event_id` seen
before answers `duplicate` and writes nothing, whether or not a run is waiting.
A derived id (`sha256(project:event:key:payload)`, used when the caller sends
none) answers `duplicate` only when no run is waiting; when a run is waiting the
event is delivered, because two identical approvals for two runs on one key are
two events and the hash cannot tell them apart. Send your own `event_id` from
any handler that can be retried. The receipt carries the id used.

`POST /v1/api/runs/{run_id}/signal` with `{ event, payload?, event_id? }`
delivers to one run by id: the daemon reads that run's open wait on `event`,
takes its key, and routes as above. 404 when the run holds no such wait.

Parked events past their expiry are deleted by the tick.

`signal` also takes `step_key`, which names one wait when a run holds several
on one event. Without it the wait that expires soonest is taken.

### 6.1 A wait with a `payload_schema`

The daemon checks a payload before it is delivered, so a step after the wait
never reads an answer the definition did not ask for. An absent payload is
checked as JSON null.

- An event or a signal goes to the wait that expires soonest among those whose
  schema accepts it. When runs are waiting on the key and none accepts it, the
  call is a 400 that names the step and the field. Nothing is written: the
  waits stay open and the `event_id` is not spent, so the corrected payload can
  be sent under the same id.
- An event nothing waits for is parked unchecked, because there is no schema to
  check it against yet. A run reaching the wait takes the oldest parked event
  its schema accepts and leaves the others on the shelf.

### 6.2 The open waits of a project

`GET /v1/api/waits?project=&event=&limit=&cursor` (scope `read`) answers every
wait still inside its window on a run that is still running, the one that
expires soonest first, with the rendered `message`, the `payload_schema` and
the definition the run is of. It is the list a person answers from. It is
audited as `list_waits`, because a message is rendered from the run's own data.

## 7. The worker protocol

Every worker call needs a key with the `worker` scope. All durations on the
wire are integer milliseconds; all timestamps RFC 3339 with `Z`.

### 7.1 Register

`POST /v1/api/workers/register` with
`{ project?, worker_id, definitions: [DefinitionDocument...] }`. Stores each
document under section 4, answers
`{ worker_id, registered: [{ id, version, assigned }...], lease_ttl_ms, heartbeat_ms }`.
Nothing about the worker itself is stored. Dispatch reads the runnable set,
never a worker table. `heartbeat_ms` is a third of `lease_ttl_ms`.

### 7.2 Claim

`POST /v1/api/steps/claim` with `{ project?, worker_id, max, wait_ms, run_id? }`.
`max` is 1 to 100; `wait_ms` is 0 to 60000. Long-polls up to `wait_ms` and
answers `200 { "leases": [...] }`, empty when nothing became runnable; the
worker reissues. `run_id` scopes the claim to one run, which is how a script
drives its own run inline.

The daemon holds a claim for at most four fifths of its request timeout
(`--request-timeout-seconds`, so 24000 ms at the default 30 s), whatever
`wait_ms` says, and answers empty when that passes, so a long `wait_ms` is never
cut off with a 503 by the timeout. A claim in flight when the daemon is told to
stop answers empty at once. An empty answer always means reissue.

A step is runnable when it has a `pending` attempt whose retry timer, if any,
has fired, its run is `running`, its root is `running`, no other attempt of the
same step is live or inside its reclaim window, and the run has room under its
`concurrency` rule, and neither the run nor its root has spent `max_steps` or
`max_cost_usd`. A run refused for a spent
ceiling is ended `failed` with an error naming the ceiling.

The lease:

```json
{ "lease_id": "lse_...", "run_id": "run_...", "project": "acme",
  "definition_id": "refund_review", "definition_version": 3,
  "step_key": "large_refund", "kind": "task", "attempt": 1,
  "effect": "at_most_once", "expires_at": "...", "deadline_ms": 60000,
  "idempotency_key": "sha256 of run_id:step_key",
  "input": { "...": "the rendered input template" },
  "prior": { "order": { "status": "succeeded", "output": { "amount_usd": 240 } },
             "small_refund": { "status": "failed", "error": { "class": "retryable", "message": "429" } },
             "approval": { "status": "skipped" } },
  "state": {},
  "correlation": { "project": "acme", "run_id": "run_...", "session_id": "sess_41" },
  "trace_id": "4bf9...", "span_id": "a3ce...", "parent_span_id": "9d10..." }
```

`prior` is keyed by step id, latest attempt per step, in the shape section 3.3
gives; it carries only ended attempts. `deadline_ms` is the step timeout or
absent. `span_id` is the span the daemon has already opened for this attempt;
a worker that records its own spans (a model call, a tool call) sets
`trace_id` to the lease's and `parent_span_id` to the lease's `span_id`, so
they nest under the step in the trace. `parent_span_id` on the lease is the run's
root span.

A worker that receives a lease for a `definition_id@definition_version` it
does not serve, or a `step_key` it does not recognise, fails it with class
`unservable` rather than guessing.

### 7.3 Started

`POST /v1/api/steps/{lease_id}/started`, empty body. Moves the attempt from
`leased` to `started`, extends the lease, closes an open reclaim window.
Answers `{ expires_at, reclaimed }`. Post it, wait for the 200, then run the
body. Required under `at_most_once`: a `complete` or `fail` on a `leased`
`at_most_once` attempt answers 409 `not_started`. Optional under
`at_least_once`; what a worker gives up by skipping it is only that a crash
mid-body is recorded in the journal as a requeue and not in the trace as an
error on that attempt.

### 7.4 Heartbeat, and what a 409 means

`POST /v1/api/steps/{lease_id}/heartbeat`, empty body, every `heartbeat_ms`
while the body runs, whether or not `started` was posted. Answers
`{ expires_at, reclaimed }`. `reclaimed` is true when this call found the
attempt `orphaned` and restored it to the state it came from.

Every 409 on started, heartbeat, complete and fail carries
`{ "error": "conflict", "reason": ConflictReason, "message", "attempt", "attempt_status"?, "run_status" }`:

| `reason` | What is true | What the worker does |
| --- | --- | --- |
| `fenced` | a later attempt exists, or another lease terminated this attempt | abandon the work; post nothing more for this lease |
| `already_applied` | this lease's own earlier `complete` or `fail` landed and its reply was lost | treat the step as done; `attempt_status` says how; post nothing more |
| `not_started` | `complete` or `fail` on a `leased` `at_most_once` attempt | a bug in this worker: post `started` first; log it loudly |
| `run_terminal` | the run has ended | stop, and stop claiming for this run |

`already_applied` is decidable: the attempt row records the lease that ended
it, and an ended attempt whose ending lease is the caller's own is the caller's
own committed work. Any other ended attempt is `fenced`.

### 7.5 Complete

`POST /v1/api/steps/{lease_id}/complete` with
`{ output?, state?, usage?, error_span?, end_run?, wait? }`. `end_run` and `wait`
are sections 7.9 and 7.10, and one call carries at most one of them.
One transaction: the attempt becomes `succeeded` with `output`; `state` is
merged shallowly into the run's state; `usage` (`TokenUsage` plus `model` and
`provider`) is priced by the daemon's price book and charged to the attempt, the
run and the root; the step's deadlines are deleted; the closing step span is
enqueued; once every slot the cursor requires has ended, the cursor advances
and everything the next position requires is written. Answers
`{ run_status, next }` where `next` is `claim` when more work is runnable now
and `idle` otherwise.

### 7.6 Fail

`POST /v1/api/steps/{lease_id}/fail` with
`{ error: { class, message, details?, retry_after_ms? } }`.

| class | daemon behaviour |
| --- | --- |
| `retryable` | if attempts remain, write a `retry` timer at the backoff (honouring `retry_after_ms` when larger) whose firing writes attempt `n+1` as `pending`; else apply `on_error`. |
| `fatal` | no retry; apply `on_error`. |
| `invalid_input` | no retry; apply `on_error`. |
| `unservable` | the attempt returns to `pending` after one lease length, without spending the retry budget; the run's own deadline bounds it. |
| `cancelled` | no retry; apply `on_error`. |

`on_error: fail_run` ends the run `failed` with the message.
`on_error: continue` marks the step `failed` and advances, so a later `when` can
read `steps.<id>.status` and `steps.<id>.error`. Answers
`{ run_status, next, attempts_left }`.

`retry_after_ms` is at most 315360000000, the duration bound of section 3. A
larger value is a 400 naming `error.retry_after_ms`, and nothing is written, so
the worker still holds the lease and can report again.

### 7.7 Reclaim

A lease with no heartbeat past `expires_at` moves to `orphaned` and opens a
reclaim window of one lease length. A heartbeat inside it restores the attempt.
A window that closes with no contact: a never-started attempt is requeued under
either effect; a started `at_least_once` attempt is requeued; a started
`at_most_once` attempt fails the run rather than running twice. A requeue after
a reclaim never spends the retry budget: the worker reported no failure, the
daemon lost contact, and charging a lost lease to a budget whose default is one
attempt would let a daemon deploy end every in-flight run. The step and run
deadlines bound a step that keeps losing its worker.

### 7.8 A cancel

`POST /v1/api/runs/{run_id}/cancel`. The run and every child under it move to
`cancelled`; their deadlines and waits are deleted; every live attempt is
marked `failed` with `run cancelled`; a parent of a cancelled child sees the
child's step fail and follows its `on_error`, unless the parent itself was the
run cancelled. A worker holding a lease learns on its next call: 409
`run_terminal`. Cancelling an ended run changes nothing and answers 200.

Every run that ends by any route fails its live attempts the same way, so the
journal never shows a live attempt on a dead run.

### 7.9 Suspending from a body

A `complete` with `wait` says: this body cannot go on until somebody answers.
`wait` is `{ event?, key?, timeout_ms, message?, payload_schema?, accept_parked?,
on_timeout? }`, the fields of a `wait_event` as values rather than templates.
`event` defaults to `resume` and `key` to `<run_id>:<step_key>`, so an answer
addressed to the run by id needs neither.

- The attempt becomes `suspended` with `output` as what it wants to keep. Its
  `state` and `usage` are taken as on any `complete`. It holds no lease and no
  worker, and it counts against no concurrency rule per step.
- The wait is an open wait like any other, under the step's own key: it is
  listed, answered, checked against its schema and expired in the same way.
- An answer writes attempt `n+1` as `pending`, without spending the retry
  budget. Its lease carries `resume`: `{ payload, event_id, timed_out: false,
  output }`, where `output` is what the suspended attempt kept. The body runs
  again from its first line, reads `resume` and goes on.
- The deadline does what `on_timeout` says. `fail`, the default, turns the
  suspended attempt into `timed_out` and applies the step's `on_error`.
  `continue` resumes the step with `timed_out: true` and no payload.
- A body may suspend again. Each suspension is one attempt and one of
  `max_steps`.
- An `at_most_once` body may suspend. The attempt after it is a new dispatch that
  somebody asked for, and it has the same `idempotency_key`.

### 7.10 Ending the run from a body

A `complete` with `end_run: true` ends the run `succeeded` at once, with the
step's `output` as the run's output; the definition's `output` template is not
rendered. Everything still going is ended as at any other end: other branches,
children, waits. In a child run it ends the child, and the parent goes on. The
cursor's `step_key` at `end` and `ended_by` on `run_ended` name the step.

### 7.11 Live output

`POST /v1/api/steps/{lease_id}/deltas` with `{ index, items }` says what a body has
to say while it runs, such as the tokens of a model call. `items` are JSON values
in order and `index` is the number of the first of them within the attempt, from
zero. Answers `{ next, full }`.

- It decides nothing. The step's `output` on `complete` is what the run goes on
  with. No event row is written, no worker is woken and the lease is not
  extended.
- A call that is sent again keeps nothing twice: items below the attempt's next
  index are left out, and `next` says where it is.
- One attempt keeps at most 4 MiB. Past that the answer is `full: true`, nothing
  more is kept, and the worker stops sending. The body is not told.
- A call holds at most 1000 items. It is fenced like every worker call, with the
  same 409s.
- Output is kept for one hour after it was written, and goes with its run when
  that is deleted. It is stored unredacted, like the rest of the run store.
- Each stored call has a number `n`, from one, increasing over the whole run. It
  is the place a reader reattaches at, and it is never given twice.

`GET /v1/api/runs/{run_id}/deltas?after=<n>&step=<step_key>&wait_ms=<ms>` answers
`{ deltas: [StepDelta...], next, ended }`: what was written after `n`, waiting up to
`wait_ms` for the first of it. `next` is the `after` of the next call and `ended`
says that the run has ended and nothing will follow. `wait_ms` is bounded as on a
claim. The call is a read of payload: it takes the scope `read` and is audited as
`list_run_deltas`.

## 8. The event log

`GET /v1/api/runs/{run_id}/events?after=<seq>&limit=<n>` answers
`{ events: [RunEvent...], has_more }`. With `Accept: text/event-stream` the same
route answers SSE, one frame per row with `id` set to `seq`, and stays open until
the run ends or the client leaves; `after` is the reattach point. With
`deltas_after=<n>` the stream also carries the live output of section 7.11 as
frames named `step_delta`, whose `id` is `<seq>:<n>`; without it no such frame is
sent. A `Last-Event-ID` header in either form is read where the query says
nothing. Every
lifecycle row is written in the transaction that made the change it describes,
with `seq` allocated from the run header, so a reader that has seen `n` has seen
every row below it.

| kind | payload |
| --- | --- |
| `run_started` | `{ definition_id, definition_version, rerun_of?, from_step? }` |
| `run_cursor` | `{ index, construct, step_key? }` |
| `step_leased` | `{ step_key, attempt, worker_id }` |
| `step_started` | `{ step_key, attempt }` |
| `step_finished` | `{ step_key, attempt }` |
| `step_failed` | `{ step_key, attempt, class, message, attempts_left }` |
| `step_skipped` | `{ step_key }` |
| `run_waiting` | `{ step_key, event, key, expires_at, message? }` |
| `run_resumed` | `{ step_key, event_id }` |
| `run_ended` | `{ status, error? }` |

## 9. The trace

The daemon writes spans for every run through the ordinary ingest pipeline
(sampling, redaction, pricing, storage, forwarding), keyed so a retry never
duplicates. Rows are enqueued in the transaction that made the change and
drained by a loop; a crash between the two loses nothing.

| Span | kind | open | closed |
| --- | --- | --- | --- |
| the run | `workflow_run` | at start, `is_root`, name = definition id | at end, status from `RunStatus` |
| a claimable attempt | `workflow_step`; `agent_run` for an `agent` node | at `started`, or at lease when `started` is never posted | at complete, fail, timeout or reclaim close, with `attributes.attempt`, `attributes.step_key`, `attributes.usage`, `attributes.cost_usd` |
| a sleep | `workflow_sleep` | written closed when it fires | |
| a wait | `workflow_wait_event` | at the wait | at resume or timeout, `attributes.event`, `attributes.key` |
| a skipped node | `workflow_conditional_eval` | written closed, `attributes.result: false` | |
| a subworkflow | the child's own `workflow_run`, whose `parent_span_id` is the parent step's span | | |

The attempt's priced usage and cost ride in the step span's attributes, never
in the span's own `usage` and `cost`. A step span is a container: the model
spans a body records under it already carry the tokens they spent, and a
trace total that summed both would count every token twice. The run and the
attempt carry the priced numbers; the trace shows where they were spent.

`ingest_key` is `run:<run_id>:<step_key>:<attempt>:<open|close>` and
`run:<run_id>:root:<open|close>`. Correlation on every span is the run's
correlation with `run_id` set. A closing span carries the identical `trace_id`,
`span_id` and `start_time` as its open row, so it replaces rather than
duplicates on every backend.

## 10. Not in version 1

- `Mcpd-Request-Id` and the `step_requests` table. The 409 `already_applied`
  reason covers the case that matters: a landed `complete` or `fail` whose reply
  was lost. A lost `claim` reply costs one lease length plus one reclaim window
  of delay on up to `max` steps, and nothing else.
- `after` constraints. Order is the array; a guard reads `steps.<id>.status`.
- `compensate` and the compensator role.
- A new attempt on a settled step inside the same run. A finished run is never
  reopened: section 5.3 starts a new one.
- A ClickHouse run store. Every mutating call in this contract is one
  transaction, and ClickHouse has no multi-statement transaction to hold it.
  The run store is an embedded SQLite file, or Postgres
  (`--runs-data postgres://...`), whatever the signal store is. On Postgres
  every transaction is serializable, so several replicas sharing it answer
  every call in this contract as one daemon would.
- Definitions of kind `agent`, the in-process agent loop, tool contracts, model
  routing, memory. An `agent` node in v1 is a claimable step whose body is the
  user's own loop; the trace shows the model calls it records.
- A list of steps as the body of a branch, a foreach item or a loop iteration.
  The body is a subworkflow.
