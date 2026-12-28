"""Live output: what a body says while it runs, and reading it back (contract section 7.2)."""

import json
import time
import unittest

from mcpd import workflow
from mcpd._generated import DeltaAck
from mcpd.output import OutputSender
from mcpd.transport import Response, TransportError
from tests.test_worker import ACKED, STARTED, Harness, claimed, ok, wire_lease


def draft(ctx, input, prior):
    ctx.emit("Hel")
    ctx.emit("lo")
    ctx.emit({"user_name": "ada"})
    ctx.emit(" again")
    return "Hello again"


def serve(h):
    h.worker.register(workflow("support").step("classify", draft))
    h.worker.claim(1)
    h.worker.drain()


class EmitTest(unittest.TestCase):
    def test_what_the_body_said_is_sent_in_order_and_joined_before_the_step_ends(self):
        h = Harness([claimed(wire_lease()), STARTED, ok({"next": 3, "full": False}), ACKED])
        serve(h)
        self.assertEqual(h.paths(), [
            "POST /v1/api/steps/claim", "POST /v1/api/steps/lease-1/started",
            "POST /v1/api/steps/lease-1/deltas", "POST /v1/api/steps/lease-1/complete"])
        self.assertEqual(h.body(2), {"index": 0, "items": ["Hello", {"user_name": "ada"}, " again"]})
        h.close()

    def test_a_refusal_does_not_fail_the_step(self):
        refusal = Response(404, {}, json.dumps({"error": "not_found", "message": "no"}).encode("utf-8"))
        h = Harness([claimed(wire_lease()), STARTED, refusal, ACKED])
        serve(h)
        self.assertEqual(h.paths()[-1], "POST /v1/api/steps/lease-1/complete")
        self.assertEqual(h.errors, [])
        h.close()

    def test_what_did_not_arrive_is_sent_again_and_nothing_is_joined_to_it(self):
        sent = []

        def send(index, items):
            sent.append((index, list(items)))
            if len(sent) == 1:
                raise TransportError("no answer", retryable=True)
            return DeltaAck(next=index + len(items), full=False)

        sender = OutputSender(send)
        sender.push("a")
        until = time.monotonic() + 5
        while not sent and time.monotonic() < until:
            time.sleep(0.01)
        sender.push("b")
        sender.finish()
        sender.push("too late")
        self.assertEqual(sent, [(0, ["a"]), (0, ["a", "b"])])


class WatchOutputTest(unittest.TestCase):
    def test_it_goes_on_from_the_last_delta_until_the_run_ends(self):
        def delta(n, items):
            return {"n": n, "step_key": "draft", "attempt": 0, "index": n - 1, "items": items,
                    "at": "2026-09-01T10:00:00Z"}

        h = Harness([
            ok({"deltas": [delta(1, ["Hel"])], "next": 1, "ended": False}),
            ok({"deltas": [delta(2, ["lo", {"user_name": "ada"}])], "next": 2, "ended": True}),
        ])
        said = [item for d in h.mcpd.runs.watch_output("run-1") for item in d.items]
        self.assertEqual(said, ["Hel", "lo", {"user_name": "ada"}])
        self.assertEqual(h.paths(), ["GET /v1/api/runs/run-1/deltas?after=0&wait_ms=20000",
                                     "GET /v1/api/runs/run-1/deltas?after=1&wait_ms=20000"])
        h.close()


if __name__ == "__main__":
    unittest.main()
