"""Actual loopback HTTP and injected transport checks; no model calls."""

import argparse
import io
import json
import unittest
import urllib.error
import urllib.request
from contextlib import redirect_stdout
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from threading import Thread
from unittest.mock import patch

import _bootstrap  # noqa: F401 - resolve root packages for direct execution
import gents

from service.company_client import CompanyClient
from service.experiment_loop import LoopbackAPI, canonical


class CompanyClientTests(unittest.TestCase):
    def setUp(self):
        self.requests: list[tuple[str, bytes | None]] = []
        requests = self.requests

        class Handler(BaseHTTPRequestHandler):
            def log_message(self, format, *args):
                pass

            def do_GET(self):
                requests.append((self.path, None))
                if self.path == "/redirect":
                    self.send_response(302)
                    self.send_header("Location", "http://private.invalid/fixture")
                elif self.path == "/error":
                    self.send_response(409)
                else:
                    self.send_response(200)
                self.end_headers()
                self.wfile.write(
                    b"[]"
                    if self.path == "/array"
                    else b'{"jobs":[],"detail":"fixture-private-response"}'
                )

            def do_POST(self):
                body = self.rfile.read(int(self.headers["Content-Length"]))
                requests.append((self.path, body))
                self.send_response(200)
                self.end_headers()
                self.wfile.write(b'{"jobs":[]}')

        self.server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        self.thread = Thread(target=self.server.serve_forever, daemon=True)
        self.thread.start()
        self.url = f"http://127.0.0.1:{self.server.server_port}"
        self.client = CompanyClient(self.url)

    def tearDown(self):
        self.server.shutdown()
        self.server.server_close()
        self.thread.join(timeout=3)

    def test_cli_helpers_reuse_the_injected_client_and_preserve_company_payloads(self):
        args = argparse.Namespace(server=self.url, company="one")
        with patch.object(
            gents,
            "CompanyClient",
            side_effect=AssertionError("unexpected client construction"),
        ):
            self.assertEqual(
                gents.company(args, "status", client=self.client), {"jobs": []}
            )
            self.assertEqual(
                gents.api(
                    args, "/api/runs", {"run_id": "retained-id"}, client=self.client
                ),
                {"jobs": []},
            )
            with (
                patch("sys.argv", ["gents.py", "status"]),
                redirect_stdout(io.StringIO()),
            ):
                gents.main(client=self.client)
        first_body, second_body = self.requests[0][1], self.requests[1][1]
        assert first_body is not None and second_body is not None
        self.assertEqual(json.loads(first_body), {"op": "status"})
        self.assertEqual(json.loads(second_body), {"run_id": "retained-id"})
        self.assertEqual(self.requests[2][0], "/api/companies/we-need-gents-lc")

    def test_http_errors_keep_their_status_and_stream_without_retries_or_private_notes(
        self,
    ):
        with self.assertRaises(urllib.error.HTTPError) as caught:
            self.client("/error")
        error = caught.exception
        self.assertEqual(error.code, 409)
        self.assertIn(b"fixture-private-response", error.read())
        self.assertNotIn("fixture-private-response", " ".join(error.__notes__))
        self.assertEqual(len(self.requests), 1)
        error.close()

    def test_redirects_and_unsafe_origins_are_rejected(self):
        with self.assertRaises(urllib.error.HTTPError) as caught:
            self.client("/redirect")
        caught.exception.close()
        self.assertEqual(len(self.requests), 1)
        for url in [
            "https://example.com",
            "http://user:secret@127.0.0.1",
            self.url + "?secret=fixture",
        ]:
            with self.subTest(url=url), self.assertRaises(ValueError):
                CompanyClient(url)
        with self.assertRaises(ValueError):
            self.client.company("../other", "status")

    def test_experiment_profile_preserves_canonical_bytes_and_response_bound(self):
        client = LoopbackAPI(self.url)
        body = {"z": "尾", "a": 1}
        client("/api/runs", body)
        self.assertEqual(self.requests[-1][1], canonical(body).encode())
        with self.assertRaisesRegex(ValueError, "too large"):
            CompanyClient(self.url, response_limit=8)("/api/config")
        with self.assertRaises(ValueError):
            LoopbackAPI(self.url + "/")

    def test_injected_transport_receives_the_callers_timeout(self):
        opener = urllib.request.build_opener()
        client = CompanyClient(self.url, opener=opener)
        with patch.object(opener, "open", return_value=io.BytesIO(b"{}")) as opened:
            self.assertEqual(client("/api/config", timeout=0.25), {})
        self.assertEqual(opened.call_args.kwargs["timeout"], 0.25)
        self.assertIs(client.opener, opener)

    def test_non_object_api_reply_is_rejected_without_exposing_its_body(self):
        with self.assertRaisesRegex(TypeError, "JSON object"):
            self.client("/array")

    def test_suspend_and_resume_cli_check_company_before_posting_the_run_control(self):
        for command in ("suspend", "resume"):
            with (
                self.subTest(command=command),
                patch(
                    "sys.argv", ["gents.py", "--company", "one", command, "retained-id"]
                ),
                patch.object(gents, "job_for") as checked,
                redirect_stdout(io.StringIO()),
            ):
                gents.main(client=self.client)
                checked.assert_called_once()
                self.assertEqual(checked.call_args.kwargs["client"], self.client)
                self.assertEqual(
                    self.requests[-1], (f"/api/runs/retained-id/{command}", b"{}")
                )
            count = len(self.requests)
            with (
                self.subTest(command=command, company="foreign"),
                patch("sys.argv", ["gents.py", command, "foreign-id"]),
                patch.object(
                    gents, "job_for", side_effect=ValueError("foreign company")
                ),
                self.assertRaisesRegex(ValueError, "foreign company"),
            ):
                gents.main(client=self.client)
            self.assertEqual(len(self.requests), count)
