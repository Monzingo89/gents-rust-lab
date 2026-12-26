"""Shared owner-side harness transport. It grants no task or tool authority."""

import json
import urllib.parse
import urllib.request
from typing import Any, Protocol


class RequestPort(Protocol):
    def __call__(
        self, path: str, body: dict[str, Any] | None = None
    ) -> dict[str, Any]: ...


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


class CompanyClient:
    def __init__(
        self,
        server,
        *,
        opener=None,
        allowed_hosts=("127.0.0.1", "localhost", "::1"),
        plain_origin=False,
        response_limit=None,
        serialize=json.dumps,
    ):
        parsed = urllib.parse.urlsplit(server)
        if (
            parsed.scheme != "http"
            or parsed.hostname not in ("127.0.0.1", "localhost", "::1")
            or parsed.hostname not in allowed_hosts
            or parsed.username
            or parsed.password
            or parsed.query
            or parsed.fragment
            or (plain_origin and parsed.path)
        ):
            raise ValueError("A plain loopback HTTP harness URL is required")
        self.server = server.rstrip("/")
        self.opener = (
            opener
            if opener is not None
            else urllib.request.build_opener(
                urllib.request.ProxyHandler({}), NoRedirect()
            )
        )
        self.response_limit = response_limit
        self.serialize = serialize

    def __call__(self, path, body=None, *, timeout: float = 30) -> dict[str, Any]:
        if not path.startswith("/"):
            raise ValueError("Harness request path must be relative to its origin")
        request = urllib.request.Request(
            self.server + path,
            data=None if body is None else self.serialize(body).encode(),
            headers={"Content-Type": "application/json"},
        )
        try:
            with self.opener.open(request, timeout=timeout) as response:
                if self.response_limit is None:
                    value = json.load(response)
                else:
                    data = response.read(self.response_limit + 1)
                    if len(data) > self.response_limit:
                        raise ValueError("API response too large")
                    value = json.loads(data)
            if not isinstance(value, dict):
                raise TypeError("Harness API response must be a JSON object")
            return value
        except (OSError, ValueError, TypeError) as error:
            # Retain HTTP status, response stream and original cause for callers.
            # Never attach a task, response body, URL credentials or provider data.
            error.add_note("Local harness request failed; no request was retried")
            raise

    def company(self, company, op, **data):
        if not company or any(
            c not in "abcdefghijklmnopqrstuvwxyz0123456789-" for c in company
        ):
            raise ValueError("invalid company ID")
        return self(f"/api/companies/{company}", {"op": op, **data})


def api(args, path, body=None, *, client=None):
    if client is None:
        client = CompanyClient(args.server)
    return client(path, body)


def company(args, op, *, client=None, **data):
    if client is None:
        client = CompanyClient(args.server)
    return client.company(args.company, op, **data)
