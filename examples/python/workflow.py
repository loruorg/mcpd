"""A durable workflow in Python: the graph goes to the daemon as a definition,
the step bodies stay in this process for a Worker to serve.

The regions are read into the documentation at build time.
"""

# #region setup
import threading

from mcpd import Mcpd, RetryPolicy, StepFailure, Worker, when, workflow

# Reads MCPD_ENDPOINT. A process that serves steps needs MCPD_WORKER_KEY, and
# one that starts runs needs MCPD_EXECUTE_KEY, or MCPD_API_KEY for both.
mcpd = Mcpd(project="support")
# #endregion setup


def deliver(text: str, idempotency_key: str) -> bool:
    return bool(text) and bool(idempotency_key)


def write(topic: str):
    yield from ("A note ", "about ", topic)


# #region workflow
support = workflow("support_ticket")


@support.step("classify")
def classify(ctx, input, prior):
    return {"kind": "question" if input["ticket"].startswith("Q") else "bug"}


@support.agent("draft", input={"kind": "${steps.classify.output.kind}"})
def draft(ctx, input, prior):
    # Your own model call, recorded under this step in the run's trace. What
    # the span spends is the step's usage: the daemon prices it from here.
    with ctx.span("model_call", kind="model_generation") as span:
        span.set_model("claude-sonnet-4", "anthropic")
        span.set_usage(input_tokens=812, output_tokens=37)
        text = f"an answer to a {input['kind']}"
    return text


support.wait_for("approval", event="approved", key="${input.ticket}",
                 timeout_ms=7 * 24 * 3_600_000,
                 when=when("steps.classify.output.kind", "eq", "bug"))


@support.step("send", input={"text": "${steps.draft.output}"}, effect="at_most_once",
              retry=RetryPolicy(max_attempts=3, backoff="exponential", initial_ms=500))
def send(ctx, input, prior):
    if not deliver(input["text"], ctx.idempotency_key):
        raise StepFailure("mail relay busy", class_="retryable", retry_after_ms=2_000)
    return {"sent": True}


support.output({"sent": "${steps.send.output.sent}"})
# #endregion workflow

# #region suspend
# A body that finds out only while it runs that a person has to decide. The
# answer runs it again from the first line, so it reads the answer first.
refunds = workflow("refund")
approval = {
    "type": "object",
    "properties": {"approved": {"type": "boolean"}},
    "required": ["approved"],
}


@refunds.step("refund")
def refund(ctx, input, prior):
    if input["amount"] > 100:
        if ctx.resume is None:
            ctx.suspend(message=f"Refund {input['amount']} for {input['order']}?",
                        timeout_ms=24 * 3_600_000, payload_schema=approval)
        if not ctx.resume.payload["approved"]:
            ctx.end_run()  # the run ends here, succeeded, with this output
            return {"refunded": False}
    return {"refunded": True}
# #endregion suspend

# #region emit
# Each piece of the answer goes to whoever is watching, as the model writes it.
notes = workflow("note")


@notes.step("write")
def write_note(ctx, input, prior):
    text = ""
    for piece in write(input["topic"]):
        ctx.emit(piece)
        text += piece
    return {"text": text}
# #endregion emit

# #region worker
# Serve step bodies for as long as this process lives. serve() blocks, so it
# runs on a thread of its own when the process does other work too.
worker = Worker(mcpd, concurrency=8).register(support, refunds, notes)
# The definitions first, so a run that starts right away finds its workflow.
worker.register_definitions()
threading.Thread(target=worker.serve, daemon=True).start()
# worker.stop() ends it when its steps are done.
# #endregion worker

# #region run
# Start a run from anywhere that holds an execute key, answer the wait from a
# webhook, then follow the journal to the end and read the run.
run = mcpd.runs.start(support, input={"ticket": "Q-42"})

# A repeat of this event id is a duplicate, not a second event.
mcpd.events.publish("approved", "Q-42", payload={"by": "ops"}, event_id="hook-1")

for event in mcpd.runs.watch(run.run_id):
    print(event.seq, event.kind)
detail = mcpd.runs.get(run.run_id)
print(detail.run.status, detail.run.output)
# #endregion run

# #region output
# Print what the bodies of a run say, as they say it, until the run ends.
note = mcpd.runs.start(notes, input={"topic": "refunds"})
for delta in mcpd.runs.watch_output(note.run_id):
    print(*delta.items, sep="", end="", flush=True)
# #endregion output

# #region schedule
# Start a run every weekday at nine in Rome. Storing it again replaces it, so
# this belongs in the same place as your deploy.
daily = mcpd.schedules.put(
    "daily_check",
    support,
    cron="0 9 * * mon-fri",
    timezone="Europe/Rome",
    input={"ticket": "Q: what is still open at ${fire_time}?"},
)
print("next:", daily.next_fire_at)
# #endregion schedule

worker.stop()
mcpd.shutdown()
