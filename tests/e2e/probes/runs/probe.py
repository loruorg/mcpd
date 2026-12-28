"""The canonical run, served in Python. Prints one JSON line at the end."""
import json
import os
import time

from mcpd import Mcpd, StepFailure, Worker, when, workflow

with open(os.path.join(os.path.dirname(__file__), "canonical.json")) as f:
    canonical = json.load(f)

mcpd = Mcpd(endpoint=os.environ["MCPD_ENDPOINT"], project=os.environ["MCPD_PROJECT"])
wf = workflow(canonical["definition_id"], concurrency={"limit": 50, "key": "${input.ticket}"}, priority=5)


@wf.step("classify")
def classify(ctx, input, prior):
    return {"kind": "question" if input["ticket"].startswith("Q") else "bug"}


@wf.agent("draft", input={"kind": "${steps.classify.output.kind}"})
def draft(ctx, input, prior):
    ctx.set_state(drafted=True)
    with ctx.span("model_call", kind="model_generation") as span:
        span.set_model("claude-sonnet-4", "anthropic")
        span.set_usage(input_tokens=120, output_tokens=40)
    ctx.emit("an answer")
    ctx.emit(f" to a {input['kind']}")
    ctx.emit({"draftedFor": input["kind"]})
    return f"an answer to a {input['kind']}"


wf.wait_for("approval", event="approved", key="${input.ticket}", timeout_ms=60_000, accept_parked=True,
            message="Send the answer to ${input.ticket}?", payload_schema={"type": "object", "required": ["by"]})


@wf.step(
    "send",
    input={"text": "${steps.draft.output}", "by": "${steps.approval.output.by}"},
    effect="at_most_once",
    retry={"max_attempts": 2, "backoff": "fixed", "initial_ms": 100},
)
def send(ctx, input, prior):
    if ctx.attempt == 0:
        raise StepFailure("relay busy", class_="retryable", retry_after_ms=100)
    return {"sent": True, "by": input["by"]}


wf.parallel("close", lambda b: b
            .subworkflow("archive", definition=canonical["child_definition_id"], input={"text": "${steps.draft.output}"})
            .wait_for("filed", event="filed", key="${input.ticket}", timeout_ms=60_000, when=when("input.file", "exists")))


@wf.step("confirm", input={"answer": "${steps.draft.output}", "sent": "${steps.send.output.sent}",
                           "archived": "${steps.close.archive.output}"})
def confirm(ctx, input, prior):
    if ctx.resume is None:
        ctx.suspend(message="Close Q-41?", timeout_ms=60_000, keep={"archived": input["archived"]},
                    event=canonical["confirm"]["name"], key=canonical["event"]["key"])
    ctx.end_run()
    return {"answer": input["answer"], "sent": input["sent"], "by": ctx.resume.payload["by"]}


wf.step("never", lambda ctx, input, prior: "the run ended before this")

child = workflow(canonical["child_definition_id"])
child.step("count", lambda ctx, input, prior: len(input["text"]))
child.output("${steps.count.output}")

wf.output({"answer": "${steps.draft.output}", "sent": "${steps.send.output.sent}", "by": "${steps.send.output.by}"})


def loud(message, error):
    raise RuntimeError(f"{message}: {error}")


worker = Worker(mcpd, worker_id="probe-python", wait_ms=1_000, on_error=loud).register(child, wf)
worker.register_definitions()

run = mcpd.runs.start(canonical["definition_id"], input=canonical["input"], correlation=canonical["correlation"])
event = canonical["event"]
first = mcpd.events.publish(event["name"], event["key"], payload=event["payload"], event_id=event["event_id"])
second = mcpd.events.publish(event["name"], event["key"], payload=event["payload"], event_id=event["event_id"])
confirmed = canonical["confirm"]
mcpd.events.publish(confirmed["name"], event["key"], payload=confirmed["payload"], event_id=confirmed["event_id"])

detail = mcpd.runs.get(run.run_id)
for _ in range(60):
    if detail.run.status != "running":
        break
    worker.claim(4)
    worker.drain()
    detail = mcpd.runs.get(run.run_id)
    if detail.run.status == "running":
        time.sleep(0.1)
said = [item for delta in mcpd.runs.watch_output(run.run_id) for item in delta.items]
mcpd.shutdown()
print(json.dumps({"run_id": run.run_id, "trace_id": run.trace_id, "status": str(getattr(detail.run.status, "value", detail.run.status)),
                  "publish": [str(getattr(r.outcome, "value", r.outcome)) for r in (first, second)], "said": said}))
