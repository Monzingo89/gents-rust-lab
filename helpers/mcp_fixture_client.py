"""Owned stdio/SSE fixture client; the native server retains all authority checks."""

import json
import os
import selectors
import subprocess
import urllib.parse
import urllib.request
import uuid

from helpers import ROOT


class Mcp:
    def __init__(
        self,
        root,
        run,
        actor="Worker",
        company="one",
        owner="local-developer",
        transport="stdio",
    ):
        self.transport = transport
        self.token = str(uuid.uuid4())
        self.session = ""
        env = dict(os.environ)
        command = [
            str(ROOT / "target/debug/gents-local-mcp"),
            "--root",
            str(root),
            "--company",
            company,
            "--owner",
            owner,
            "--run",
            run,
            "--actor",
            actor,
            "--phase",
            "worker",
        ]
        if transport == "sse":
            command += ["--transport", "sse", "--bind", "127.0.0.1:0"]
            env["GENTS_MCP_TOKEN"] = self.token
        self.child = subprocess.Popen(
            command,
            env=env,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            bufsize=1,
        )
        self.seq = 0
        if (
            self.child.stdin is None
            or self.child.stdout is None
            or self.child.stderr is None
        ):
            raise RuntimeError("Native MCP fixture requires all three owned pipes")
        self.selector = selectors.DefaultSelector()
        self.selector.register(
            self.child.stderr if transport == "sse" else self.child.stdout,
            selectors.EVENT_READ,
        )
        if transport == "sse":
            assert self.selector.select(10), "owned SSE readiness deadline"
            self.endpoint = json.loads(self.child.stderr.readline())["mcp_endpoint"]
            url = urllib.parse.urlparse(self.endpoint)
            assert (
                url.scheme == "http"
                and url.hostname == "127.0.0.1"
                and url.path == "/mcp"
                and url.port
                and not url.username
                and not url.password
                and not url.query
                and not url.fragment
            )
            self.opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))
        self.rpc(
            "initialize",
            {
                "protocolVersion": "2025-11-25",
                "capabilities": {},
                "clientInfo": {"name": "native task fixture", "version": "1"},
            },
        )
        self.send({"jsonrpc": "2.0", "method": "notifications/initialized"})

    def send(self, frame):
        if self.transport == "sse":
            headers = {
                "Content-Type": "application/json",
                "Accept": "application/json, text/event-stream",
                "MCP-Protocol-Version": "2025-11-25",
                "Authorization": "Bearer " + self.token,
            }
            if self.session:
                headers["MCP-Session-Id"] = self.session
            with self.opener.open(
                urllib.request.Request(
                    self.endpoint, data=json.dumps(frame).encode(), headers=headers
                ),
                timeout=15,
            ) as response:
                if "id" not in frame:
                    assert response.status == 202
                    return
                self.session = response.headers["mcp-session-id"]
                assert response.headers["content-type"] == "text/event-stream"
                data = response.read(66001)
                assert len(data) <= 66000
                return json.loads(
                    next(
                        line[6:]
                        for line in data.decode().splitlines()
                        if line.startswith("data: ")
                    )
                )
        if self.child.stdin is None or self.child.stdout is None:
            raise RuntimeError("Native MCP fixture pipes are unavailable")
        self.child.stdin.write(json.dumps(frame) + "\n")
        self.child.stdin.flush()
        if "id" not in frame:
            return
        assert self.selector.select(15), "native protocol response deadline"
        return json.loads(self.child.stdout.readline())

    def rpc(self, method, params):
        self.seq += 1
        value = self.send(
            {"jsonrpc": "2.0", "id": self.seq, "method": method, "params": params}
        )
        assert isinstance(value, dict), "native JSON-RPC reply must be an object"
        assert value["id"] == self.seq, value
        assert "error" not in value, value
        return value["result"]

    def call(self, name, args=None, rejected=False):
        reply = self.rpc(
            "tools/call", {"name": name, "arguments": {} if args is None else args}
        )
        if rejected:
            assert reply["isError"], reply
            return reply
        assert not reply["isError"], reply
        return reply["structuredContent"]["value"]

    def catalog(self):
        tools = []
        params: dict[str, str] = {}
        seen = set()
        while True:
            page = self.rpc("tools/list", params)
            tools.extend(page["tools"])
            cursor = page.get("nextCursor")
            if not cursor:
                return tools
            assert cursor not in seen
            seen.add(cursor)
            params = {"cursor": cursor}

    def close(self):
        self.selector.close()
        self.child.terminate()
        try:
            self.child.wait(timeout=5)
        except subprocess.TimeoutExpired:
            self.child.kill()
            self.child.wait(timeout=5)
