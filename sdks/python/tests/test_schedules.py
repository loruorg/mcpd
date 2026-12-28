"""Schedules against a scripted sender (contract section 7.6)."""

import unittest
from datetime import datetime, timezone

from mcpd import McpdError
from tests.test_worker import Harness, ok

STORED = {
    "project": "test", "schedule_id": "nightly", "definition_id": "report", "cron": "30 2 * * *",
    "timezone": "Europe/Rome", "overlap": "allow", "missed": "skip", "state": "active",
    "next_fire_at": "2027-01-01T01:30:00Z", "upcoming": ["2027-01-01T01:30:00Z", "2027-01-02T01:30:00Z"],
    "created_at": "2026-12-31T00:00:00Z", "updated_at": "2026-12-31T00:00:00Z",
}


class SchedulesTest(unittest.TestCase):
    def test_a_schedule_is_stored_whole_and_read_back(self):
        h = Harness([ok(STORED)])
        s = h.mcpd.schedules.put(
            "nightly", "report", cron="30 2 * * *", timezone="Europe/Rome", input={"day_of": "${fire_time}"},
            correlation={"user_id": "u-1"}, end_at=datetime(2028, 1, 1, tzinfo=timezone.utc),
            overlap="allow", missed="skip")
        self.assertEqual(h.paths(), ["PUT /v1/api/schedules/nightly?project=test"])
        body = h.body(0)
        self.assertTrue(body.pop("end_at").startswith("2028-01-01T00:00:00"))
        self.assertEqual(body, {
            "definition_id": "report", "cron": "30 2 * * *", "timezone": "Europe/Rome",
            "input": {"day_of": "${fire_time}"}, "correlation": {"project": "test", "user_id": "u-1"},
            "overlap": "allow", "missed": "skip"})
        self.assertEqual(s.next_fire_at, datetime(2027, 1, 1, 1, 30, tzinfo=timezone.utc))
        self.assertEqual(s.upcoming[1], datetime(2027, 1, 2, 1, 30, tzinfo=timezone.utc))
        h.close()

    def test_a_schedule_takes_one_kind_of_time(self):
        h = Harness([])
        with self.assertRaises(ValueError):
            h.mcpd.schedules.put("nightly", "report")
        with self.assertRaises(ValueError):
            h.mcpd.schedules.put("nightly", "report", cron="@daily", run_at=datetime.now(timezone.utc))
        self.assertEqual(h.paths(), [])
        h.close()

    def test_each_call_is_named_by_its_path(self):
        page = {"page": {"has_more": False}}
        run = {"run_id": "run-1"}
        h = Harness([ok(STORED), ok({"schedules": [STORED], **page}), ok(STORED), ok(STORED), ok(run),
                     ok({"fires": [], **page}), ok({"deleted": 1})])
        s = h.mcpd.schedules
        s.get("nightly")
        self.assertEqual(s.list(definition_id="report", limit=5).schedules[0].schedule_id, "nightly")
        s.pause("nightly")
        s.resume("nightly")
        # The scripted run is not a whole one, and the call is what is tested.
        with self.assertRaises(McpdError):
            s.run("nightly", idempotency_key="click-1")
        s.fires("nightly", limit=2)
        s.delete("nightly")
        self.assertEqual(h.paths(), [
            "GET /v1/api/schedules/nightly?project=test",
            "GET /v1/api/schedules?project=test&definition_id=report&limit=5",
            "POST /v1/api/schedules/nightly/pause?project=test",
            "POST /v1/api/schedules/nightly/resume?project=test",
            "POST /v1/api/schedules/nightly/run?project=test",
            "GET /v1/api/schedules/nightly/fires?project=test&limit=2",
            "DELETE /v1/api/schedules/nightly?project=test",
        ])
        self.assertEqual(h.body(4), {"idempotency_key": "click-1"})
        h.close()


if __name__ == "__main__":
    unittest.main()
