"""One key for each scope (contract section 2.0.1)."""

import json
import unittest
from unittest import mock

from mcpd import Mcpd
from mcpd.keys import scope_of, scoped_keys
from mcpd.transport import Response, Transport

SIGNUP = {
    "MCPD_API_KEY": "ingest",
    "MCPD_READ_KEY": "read",
    "MCPD_WRITE_KEY": "write",
    "MCPD_EXECUTE_KEY": "execute",
    "MCPD_WORKER_KEY": "worker",
}

REQUESTS = [
    ("POST", "/v1/ingest", "ingest"),
    ("GET", "/v1/api/traces?limit=1", "read"),
    ("POST", "/v1/api/spans/query", "read"),
    ("POST", "/v1/api/experiments", "write"),
    ("POST", "/v1/api/experiments/exp-1/score", "write"),
    ("PUT", "/v1/api/prompts/a%2Fb/labels/production", "write"),
    ("POST", "/v1/api/runs/run-1/cancel", "execute"),
    ("DELETE", "/v1/api/schedules/nightly", "execute"),
    ("POST", "/v1/api/steps/lease-1/complete", "worker"),
    ("DELETE", "/v1/api/traces/abc", "ingest"),
]


class KeySender:
    """Records the key of each request and answers with an empty object."""

    def __init__(self):
        self.keys = []

    def send(self, method, url, headers, body, timeout):
        self.keys.append(headers.get("authorization"))
        return Response(200, {}, json.dumps({}).encode())

    def close(self):
        pass


class ScopedKeys(unittest.TestCase):
    def test_each_request_carries_the_key_of_its_scope(self):
        sender = KeySender()
        transport = Transport("http://mcpd.test", "ingest", sender=sender,
                              scoped_keys=scoped_keys("ingest", {}, SIGNUP.get))
        for method, path, _ in REQUESTS:
            transport.request(method, path)
        self.assertEqual(sender.keys, [f"Bearer {key}" for _, _, key in REQUESTS])

    def test_one_key_serves_every_scope_that_has_none(self):
        self.assertEqual(scoped_keys("only", {}, {}.get),
                         dict.fromkeys(("read", "write", "execute", "worker"), "only"))
        self.assertEqual(scoped_keys(None, {}, {}.get), {})

    def test_a_key_in_code_beats_the_environment(self):
        self.assertEqual(scoped_keys("code", {}, SIGNUP.get)["read"], "code")
        mine = scoped_keys("code", {"read": "mine"}, SIGNUP.get)
        self.assertEqual((mine["read"], mine["write"]), ("mine", "code"))
        # The variable's own value, passed by hand, is still the variable's.
        self.assertEqual(scoped_keys("ingest", {}, SIGNUP.get)["read"], "read")

    def test_the_client_takes_them_from_the_environment_and_from_code(self):
        with mock.patch.dict("os.environ", SIGNUP):
            client = Mcpd("http://mcpd.test", worker_key="mine")
        try:
            self.assertEqual(client.scoped_keys,
                             {"read": "read", "write": "write", "execute": "execute", "worker": "mine"})
        finally:
            client.shutdown()

    def test_a_path_outside_the_table_has_no_scope(self):
        self.assertIsNone(scope_of("DELETE", "/v1/api/traces/abc"))


if __name__ == "__main__":
    unittest.main()
