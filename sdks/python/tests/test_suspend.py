"""A body that asks to wait, one that ends the run, and nested child runs (contract section 7.3)."""

import unittest

from mcpd import workflow
from tests.test_worker import ACKED, STARTED, Harness, claimed, wire_lease


def serve(body, **more):
    """Serve one lease with `body`: the harness, and what was posted to complete it."""
    ends = []
    h = Harness([claimed(wire_lease(step_key="pay", definition_id="pay", **more)), STARTED, ACKED],
                on_step_end=lambda ctx, outcome: ends.append(outcome.status))
    wf = workflow("pay")
    wf.step("pay", body)
    h.worker.register(wf)
    h.worker.claim(1)
    h.worker.drain()
    return h, h.body(2), ends


class SuspendTest(unittest.TestCase):
    def test_a_body_suspends_with_what_it_asks_keeps_and_collected(self):
        def body(ctx, input, prior):
            ctx.set_state(asked=True)
            try:
                ctx.suspend(message="Pay 9?", timeout_ms=60_000, payload_schema={"type": "object"}, keep={"q": 1},
                            event="paid", key="o1", accept_parked=False, on_timeout="continue")
            except Exception:  # noqa: BLE001 - a broad catch in a body lets a suspension pass
                return "swallowed"

        h, posted, ends = serve(body)
        self.assertEqual(posted, {
            "output": {"q": 1}, "state": {"asked": True},
            "wait": {"message": "Pay 9?", "timeout_ms": 60_000, "payload_schema": {"type": "object"},
                     "event": "paid", "key": "o1", "accept_parked": False, "on_timeout": "continue"}})
        self.assertEqual(ends, ["suspended"])
        self.assertEqual(h.worker.stats().completed, 0)
        h.close()

    def test_a_body_goes_on_with_the_answer_and_ends_the_run(self):
        def body(ctx, input, prior):
            ctx.end_run()
            return [ctx.resume.payload, ctx.resume.output, ctx.resume.timed_out]

        h, posted, _ = serve(body, attempt=1, resume={
            "payload": {"by": "ann"}, "event_id": "e1", "timed_out": False, "output": {"q": 1}})
        self.assertEqual(posted, {"output": [{"by": "ann"}, {"q": 1}, False], "end_run": True})
        h.close()

    def test_child_runs_and_waits_are_branches_and_bodies(self):
        wf = workflow("w")
        wf.parallel("all", lambda b: b.subworkflow("legal", definition="review", version=2, input="${input}")
                    .wait_for("sign", event="signed", key="k", timeout_ms=5))
        wf.foreach("each", lambda b: b.subworkflow("one", definition="item"), over="input.items", max_items=9)
        self.assertEqual(wf.document().body["steps"], [
            {"kind": "parallel", "id": "all", "branches": [
                {"kind": "subworkflow", "id": "legal", "definition": "review", "version": 2, "input": "${input}"},
                {"kind": "wait_event", "id": "sign", "event": "signed", "key": "k", "timeout_ms": 5}]},
            {"kind": "foreach", "id": "each", "over": "input.items", "max_items": 9,
             "body": {"kind": "subworkflow", "id": "one", "definition": "item"}}])


if __name__ == "__main__":
    unittest.main()
