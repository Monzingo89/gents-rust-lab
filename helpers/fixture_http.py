"""Legacy fixture JSON transport; no retries or altered HTTP error handling."""

import json
import socket
import urllib.request


def json_client(base, *, timeout=5):
    def request(path, body=None, headers=None):
        req = urllib.request.Request(
            base + path,
            data=None if body is None else json.dumps(body).encode(),
            headers={"Content-Type": "application/json", **(headers or {})},
        )
        with urllib.request.urlopen(req, timeout=timeout) as response:
            return json.load(response)

    return request


def free_port():
    """Select, then release one loopback port; callers still verify readiness."""
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        return listener.getsockname()[1]
