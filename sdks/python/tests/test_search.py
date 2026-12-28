"""The combined searches, the thread list and the analytics query (contract 5.0)."""

import datetime
import json
import unittest
import urllib.parse

from mcpd import records
from mcpd.search import all_of, any_of, exists, in_trace, none_of, some_span, where
from mcpd.transport import encode, encode_params

from tests.test_client import FakeTransport, client


class Recording(FakeTransport):
    """Keeps every read as it would go on the wire, and answers with `answer`."""

    def __init__(self, answer=None):
        super().__init__()
        self.answer = answer or {"page": {"has_more": False}}
        self.sent = []

    def get(self, path, params=None):
        self.sent.append((path, dict(urllib.parse.parse_qsl(encode_params(params or {})))))
        return self.answer

    def post(self, path, value, hold=0.0):
        self.sent.append((path, json.loads(json.dumps(encode(value)))))
        return self.answer


class FilterTest(unittest.TestCase):
    def test_each_builder_is_the_document_the_daemon_reads(self):
        a = where("outcome", records.FilterOp.EQ, "failed")
        self.assertEqual(a, {"field": "outcome", "op": "eq", "value": "failed"})
        self.assertEqual(where("metadata.teamName", "in", ["x"])["op"], "in")
        self.assertEqual(exists("resource_id"), {"field": "resource_id", "op": "exists", "value": True})
        self.assertEqual(all_of(a, a), {"and": [a, a]})
        self.assertEqual(any_of(a), {"or": [a]})
        self.assertEqual(none_of(a), {"not": a})
        self.assertEqual(none_of(a, a), {"not": {"or": [a, a]}})
        self.assertEqual(some_span(a), {"some_span": a})
        self.assertEqual(in_trace(a), {"in_trace": a})

    def test_a_misspelt_operator_is_refused_before_the_request(self):
        with self.assertRaises(ValueError):
            where("name", "like", "x")


class SearchTest(unittest.TestCase):
    def test_a_search_sends_its_filter_as_built_and_the_client_project(self):
        t = Recording()
        c = client(transport=t)
        at = datetime.datetime(2026, 3, 1, tzinfo=datetime.timezone.utc)
        f = all_of(where("metadata.teamName", "eq", "myTeam"), where("start_time", "gte", at))
        c.query_traces(f, from_="-7d", sort="cost", limit=5)
        c.query_spans(in_trace(f), project="other")
        path, body = t.sent[0]
        self.assertEqual(path, "/v1/api/traces/query")
        moment = body["filter"]["and"][1].pop("value")
        self.assertTrue(moment.startswith("2026-03-01T00:00:00"), moment)
        self.assertEqual(body, {"project": "tests", "from": "-7d", "sort": "cost", "limit": 5, "filter": {
            "and": [{"field": "metadata.teamName", "op": "eq", "value": "myTeam"},
                    {"field": "start_time", "op": "gte"}]}})
        path, body = t.sent[1]
        self.assertEqual((path, body["project"]), ("/v1/api/spans/query", "other"))
        c.shutdown()

    def test_an_analytics_answer_keeps_its_own_keys(self):
        group = {"metadata.teamName": "myTeam"}
        t = Recording({"from": "2026-03-01T00:00:00Z", "to": "2026-03-02T00:00:00Z", "truncated": False,
                       "bucket_seconds": 3600, "groups": [
                           {"group": group, "values": {"p95_duration_ms": 12.5}, "previous": {"p95_duration_ms": None}}]})
        c = client(transport=t)
        r = c.query_analytics("traces", [records.Measure(agg="p95", field="duration_ms", filter=exists("cost"))],
                              group_by=["metadata.teamName"], bucket="1h", compare_previous=True)
        self.assertEqual(t.sent[0], ("/v1/api/analytics/query", {
            "project": "tests", "source": "traces", "group_by": ["metadata.teamName"], "bucket": "1h",
            "compare_previous": True,
            "measures": [{"agg": "p95", "field": "duration_ms", "filter": exists("cost")}]}))
        self.assertEqual(r.groups[0].group, group)
        self.assertEqual(r.groups[0].values, {"p95_duration_ms": 12.5})
        self.assertEqual(r.groups[0].previous, {"p95_duration_ms": None})
        with self.assertRaises(ValueError):
            c.query_analytics("runs", [])
        self.assertIs(records.QuerySource("spans"), records.QuerySource.SPANS)
        c.shutdown()

    def test_the_lists_send_metadata_keys_as_written(self):
        t = Recording()
        c = client(transport=t)
        c.list_traces(metadata={"teamName": "a", "seats": 3}, outcome="blocked", finish_reason="length")
        c.list_spans(tool_version="2.1", mcp_server="files", min_time_to_first_token_ms=500, metadata={"vip": True})
        c.list_threads(min_runs=2, sort="cost", user_id="ann", tags=["a", "b"])
        self.assertEqual(t.sent, [
            ("/v1/api/traces", {"project": "tests", "metadata.teamName": "a", "metadata.seats": "3",
                                "outcome": "blocked", "finish_reason": "length"}),
            ("/v1/api/spans", {"project": "tests", "tool_version": "2.1", "mcp_server": "files",
                               "min_time_to_first_token_ms": "500", "metadata.vip": "true"}),
            ("/v1/api/threads", {"project": "tests", "min_runs": "2", "sort": "cost", "user_id": "ann",
                                 "tags": "a,b"}),
        ])
        c.shutdown()


if __name__ == "__main__":
    unittest.main()
