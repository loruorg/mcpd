"""Running a run again and finding one, against a scripted sender (contract section 7.4)."""

import json
import unittest
from datetime import datetime, timezone
from urllib.parse import parse_qsl, urlsplit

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

    def test_a_start_and_a_schedule_say_whom_to_tell(self):
        h = Harness([ok({"run_id": "run-1"}), ok({})])
        target = {"url": "https://x.test/h", "secret": "sixteen characters", "statuses": ["failed"]}
        with self.assertRaises(McpdError):
            h.mcpd.runs.start("order", priority=3, on_end=target)
        with self.assertRaises(McpdError):
            h.mcpd.schedules.put("nightly", "order", cron="@daily", on_end={"destination_id": "dst_1"})
        self.assertEqual((h.body(0)["priority"], h.body(0)["on_end"]), (3, target))
        self.assertEqual(h.body(1)["on_end"], {"destination_id": "dst_1"})
        h.close()

    def test_the_run_list_takes_every_filter(self):
        h = Harness([ok({"runs": [], "page": {"has_more": False}})])
        h.mcpd.runs.list(status="failed", definition_id="order", user_id="u 1", session_id="s-1",
                         resource_id="acme", from_=datetime(2027, 1, 1, tzinfo=timezone.utc),
                         parent_run_id="run-0", schedule_id="nightly", rerun_of="run-1", limit=5)
        query = dict(parse_qsl(urlsplit(h.sender.calls[0]["url"]).query))
        self.assertTrue(query.pop("from").startswith("2027-01-01T00:00:00"))
        self.assertEqual(query, {
            "project": "test", "status": "failed", "definition_id": "order", "user_id": "u 1", "session_id": "s-1",
            "resource_id": "acme", "parent_run_id": "run-0", "schedule_id": "nightly", "rerun_of": "run-1",
            "limit": "5"})
        h.close()


if __name__ == "__main__":
    unittest.main()
