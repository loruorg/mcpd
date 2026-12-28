"""Running a run again, against a scripted sender (contract section 7.4)."""

import json
import unittest

from mcpd import McpdError, WouldRepeatError
from mcpd.transport import Response
from tests.test_worker import Harness, ok


class RerunTest(unittest.TestCase):
    def test_a_rerun_sends_what_it_was_given_and_nothing_else(self):
        h = Harness([ok({"run_id": "run-2"}), ok({"run_id": "run-2"}), ok({"runs": [], "page": {"has_more": False}})])
        # The scripted run is not a whole one, and the call is what is tested.
        with self.assertRaises(McpdError):
            h.mcpd.runs.rerun("run-1", from_step="draft", input={"n": 2}, version=3,
                              repeat_at_most_once=True, idempotency_key="click-1")
        with self.assertRaises(McpdError):
            h.mcpd.runs.rerun("run-1")
        h.mcpd.runs.list(rerun_of="run-1")
        self.assertEqual(h.paths(), [
            "POST /v1/api/runs/run-1/rerun", "POST /v1/api/runs/run-1/rerun",
            "GET /v1/api/runs?project=test&rerun_of=run-1"])
        self.assertEqual(h.body(0), {"from_step": "draft", "input": {"n": 2}, "version": 3,
                                     "repeat_at_most_once": True, "idempotency_key": "click-1"})
        self.assertEqual(h.body(1), {})
        h.close()

    def test_a_rerun_names_the_steps_that_would_run_twice(self):
        refusal = {"error": "would_repeat", "message": "would repeat charge", "steps": ["charge"]}
        h = Harness([Response(409, {}, json.dumps(refusal).encode())])
        with self.assertRaises(WouldRepeatError) as caught:
            h.mcpd.runs.rerun("run-1")
        self.assertEqual(caught.exception.steps, ["charge"])
        h.close()


if __name__ == "__main__":
    unittest.main()
