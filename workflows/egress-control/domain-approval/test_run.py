import io
import json
import unittest
from contextlib import redirect_stdout
from unittest.mock import patch
from urllib.error import HTTPError
from uuid import UUID

from gnxbox import GnxboxError

from run import main


class WorkflowTests(unittest.TestCase):
    def setUp(self):
        self.name = "approval-0123456789abcde"
        self.session_path = f"/sessions/{self.name}"
        self.calls = []
        self.stdout = io.StringIO()
        for context in (
            patch("sys.argv", ["run.py", "--allow-host", "APPROVED.test.", "--allow-host", "second.test"]),
            patch.dict("os.environ", {"GNXBOX_API_TOKEN": "test", "GNXBOX_URL": "http://gnxbox.test"}),
            patch("run.uuid.uuid4", return_value=UUID("01234567-89ab-cdef-0123-456789abcdef")),
            redirect_stdout(self.stdout),
        ):
            context.__enter__()
            self.addCleanup(context.__exit__, None, None, None)

    def respond(self, *responses):
        replies = iter(responses)

        def urlopen(request, *, timeout):
            path = request.selector
            self.calls.append((request.method, path, json.loads(request.data) if request.data else None))
            response = next(replies)
            if isinstance(response, str):
                body = io.BytesIO(json.dumps({"error": response}).encode())
                raise HTTPError(request.full_url, 400, response, None, body)
            return io.BytesIO(json.dumps(response).encode())

        return patch("gnxbox.client.urllib.request.urlopen", side_effect=urlopen)

    def test_decisions_and_visible_resolution_failure(self):
        path = self.session_path
        pending = [
            {"id": "a", "host": "approved.test", "port": 8443},
            {"id": "b", "host": "approved.test.other.test", "port": 443},
            {"id": "c", "host": "second.test", "port": 443},
        ]
        with self.respond({}, {}, {"pending": pending}, {}, {}, "request already resolved", {}):
            with self.assertRaisesRegex(GnxboxError, r"POST .*/requests/c -> HTTP 400: request already resolved"):
                main()
        self.assertEqual(self.calls, [
            ("POST", "/sessions", {
                "name": self.name, "start_url": "about:blank", "auto_start": False,
                "ask_mode": True, "allowlist": "\n",
            }),
            ("POST", f"{path}/start", None),
            ("GET", f"{path}/requests", None),
            ("POST", f"{path}/requests/a", {"action": "allow_once"}),
            ("POST", f"{path}/requests/b", {"action": "deny"}),
            ("POST", f"{path}/requests/c", {"action": "allow_once"}),
            ("POST", f"{path}/stop", None),
        ])
        self.assertIn("a approved.test: allow_once", self.stdout.getvalue())
        self.assertNotIn("c second.test: allow_once", self.stdout.getvalue())

    def test_creation_conflict_does_not_touch_existing_session(self):
        with self.respond("session already exists"):
            with self.assertRaisesRegex(GnxboxError, "session already exists"):
                main()
        self.assertEqual([(method, path) for method, path, _ in self.calls], [("POST", "/sessions")])
