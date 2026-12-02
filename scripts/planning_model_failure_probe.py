"""Probe receipt-backed local planning failure recovery with two local models.

The first candidate is served by a temporary loopback backend that returns one
HTTP failure after readiness. The existing host policy must count that received
failure and select the second installed local GGUF candidate on the next owner
turn. The fallback call is real local inference; no cloud path, tool execution,
task approval or completion claim is involved.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import shutil
import socket
import subprocess
import tempfile
import textwrap
import time
import urllib.error
import urllib.request
import uuid
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_FAULTY_MODEL = "models/qwen3-1.7b-instruct/Qwen3-1.7B-Q8_0.gguf"
DEFAULT_FALLBACK_MODEL = (
    "models/qwen2.5-0.5b-instruct/qwen2.5-0.5b-instruct-q4_k_m.gguf"
)


def digest(path: Path) -> str:
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def free_port() -> int:
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        return listener.getsockname()[1]


def model_definition(path: str, name: str) -> dict[str, Any]:
    return {
        "provider": "local",
        "model": name,
        "path": path,
        "context_tokens": 8192,
        "local_final_tokens": 512,
    }


def wrapper_source(real_server: str, faulty_basename: str) -> str:
    # The wrapper delegates --help and every non-faulty model to the installed
    # llama-server. Only the first candidate uses the deterministic failure
    # endpoint, so the fallback remains a real local model call.
    return textwrap.dedent(
        f"""
        #!/usr/bin/env python3
        import http.server
        import json
        import os
        import sys

        REAL_SERVER = {real_server!r}
        FAULTY_BASENAME = {faulty_basename!r}
        arguments = sys.argv[1:]
        if '--help' in arguments:
            os.execv(REAL_SERVER, [REAL_SERVER, *arguments])
        model = arguments[arguments.index('--model') + 1]
        port = int(arguments[arguments.index('--port') + 1])
        context = int(arguments[arguments.index('--ctx-size') + 1])
        if os.path.basename(model) != FAULTY_BASENAME:
            os.execv(REAL_SERVER, [REAL_SERVER, *arguments])

        class Handler(http.server.BaseHTTPRequestHandler):
            def log_message(self, *_args):
                return

            def reply(self, status, value):
                body = json.dumps(value).encode()
                self.send_response(status)
                self.send_header('Content-Type', 'application/json')
                self.send_header('Content-Length', str(len(body)))
                self.end_headers()
                self.wfile.write(body)

            def do_GET(self):
                if self.path == '/health':
                    self.reply(200, {{'status': 'ok'}})
                elif self.path == '/props':
                    self.reply(200, {{'total_slots': 1, 'default_generation_settings': {{'n_ctx': context}}}})
                else:
                    self.reply(404, {{'error': 'not found'}})

            def do_POST(self):
                length = int(self.headers.get('Content-Length', '0'))
                self.rfile.read(length)
                if self.path == '/apply-template':
                    self.reply(200, {{'prompt': 'local failure probe'}})
                elif self.path == '/tokenize':
                    self.reply(200, {{'tokens': [1]}})
                else:
                    # The host records status, backend pid and port, while the
                    # private backend body is intentionally never retained.
                    self.reply(503, {{'error': 'injected local backend failure'}})

        http.server.ThreadingHTTPServer(('127.0.0.1', port), Handler).serve_forever()
        """
    ).lstrip()


def request(
    origin: str, path: str, body: dict[str, Any] | None = None
) -> dict[str, Any]:
    encoded = None if body is None else json.dumps(body).encode()
    req = urllib.request.Request(
        origin + path,
        data=encoded,
        headers={"Content-Type": "application/json"},
    )
    with urllib.request.urlopen(req, timeout=600) as response:
        return json.load(response)


def sanitized_attempt(result: dict[str, Any]) -> dict[str, Any]:
    selection = result.get("planning_model_selection")
    failure = result.get("inference_failure") or {}
    receipt = failure.get("receipt") or {}
    local = result.get("local_execution") or {}
    usage = result.get("usage") or {}
    return {
        "status": result.get("status"),
        "revision": result.get("revision"),
        "candidate_id": selection.get("candidate_id")
        if isinstance(selection, dict)
        else None,
        "candidate_index": selection.get("candidate_index")
        if isinstance(selection, dict)
        else None,
        "structural_failures": selection.get("structural_failures")
        if isinstance(selection, dict)
        else None,
        "failure_code": failure.get("code"),
        "failure_stage": receipt.get("stage"),
        "http_status": receipt.get("http_status"),
        "backend_pid_observed": receipt.get("backend_pid", local.get("backend_pid")),
        "backend_port_observed": receipt.get("port", local.get("port")),
        "inference_dispatched": failure.get("inference_dispatched"),
        "input_tokens": usage.get("input"),
        "output_tokens": usage.get("output"),
        "provider_cost_usd": usage.get("cost_usd", 0),
    }


def run(args: argparse.Namespace) -> dict[str, Any]:
    harness = ROOT / "target/debug/gents-harness"
    bridge = ROOT / "target/debug/gents-sqlite-bridge"
    real_server = shutil.which("llama-server")
    if not harness.is_file() or not bridge.is_file():
        raise RuntimeError("build the current workspace before running this probe")
    if real_server is None:
        raise RuntimeError("llama-server is unavailable; no model fallback attempted")
    for relative in (args.faulty_model, args.fallback_model):
        path = ROOT / relative
        if not path.is_file() or path.is_symlink():
            raise RuntimeError(f"installed local model is unavailable: {relative}")

    faulty_path = ROOT / args.faulty_model
    fallback_path = ROOT / args.fallback_model
    faulty = model_definition(
        args.faulty_model, "injected local backend failure candidate"
    )
    fallback = model_definition(
        args.fallback_model, "installed local fallback candidate"
    )
    base = json.loads((ROOT / "config/company.local.json").read_text())
    base["planning_model_policy"] = {
        "failures_before_next": 1,
        "candidates": [
            {
                "id": "faulty_primary",
                "model": faulty,
                "sha256": digest(faulty_path),
                "minimum_memory_mib": 512,
            },
            {
                "id": "local_fallback",
                "model": fallback,
                "sha256": digest(fallback_path),
                "minimum_memory_mib": 512,
            },
        ],
    }
    base["max_run_seconds"] = 600
    base["max_tokens"] = 512

    probe = str(uuid.uuid4())
    company = "model-failure-" + probe.replace("-", "")[:20]
    report_dir = ROOT / "data/model-failure-probes" / probe
    report_dir.mkdir(parents=True, mode=0o700)
    http_port, model_port = free_port(), free_port()
    while model_port == http_port:
        model_port = free_port()
    with tempfile.TemporaryDirectory(prefix="gents-model-failure-") as temporary:
        temporary_root = Path(temporary)
        wrapper = temporary_root / "llama-server-wrapper.py"
        wrapper.write_text(wrapper_source(real_server, faulty_path.name))
        wrapper.chmod(0o700)
        config = temporary_root / "config.json"
        config.write_text(json.dumps(base, indent=2) + "\n")
        origin = f"http://127.0.0.1:{http_port}"
        environment = {
            key: value
            for key, value in os.environ.items()
            if key in {"PATH", "HOME", "USER", "TMPDIR", "LANG", "SHELL"}
        }
        environment.update(
            AUTH_MODE="local",
            BIND=f"127.0.0.1:{http_port}",
            CONFIG=str(config),
            RUN_STORE=str(temporary_root / "runs.sqlite3"),
            LOCAL_MODEL_PORT=str(model_port),
            LLAMA_SERVER=str(wrapper),
            GENTS_SQLITE_BRIDGE=str(bridge),
            GENTS_LOCAL_ONLY="1",
            GENTS_DISABLE_SCHEDULER="1",
            GENTS_OFFICE_ACTIVITY="0",
            HF_HUB_OFFLINE="1",
            HF_HUB_DISABLE_TELEMETRY="1",
            TRANSFORMERS_OFFLINE="1",
        )
        log_path = report_dir / "harness.log"
        with log_path.open("wb") as log:
            child = subprocess.Popen(
                [str(harness)],
                cwd=ROOT,
                env=environment,
                stdout=log,
                stderr=subprocess.STDOUT,
            )
            try:
                deadline = time.monotonic() + 30
                while True:
                    try:
                        request(origin, "/api/config")
                        break
                    except OSError:
                        if child.poll() is not None or time.monotonic() > deadline:
                            raise RuntimeError("isolated harness failed to start")
                        time.sleep(0.1)
                route = f"/api/companies/{company}"
                request(
                    origin,
                    route,
                    {"op": "register", "name": "Local failure recovery probe"},
                )
                planning = str(uuid.uuid4())
                planning_route = f"{route}/planning/{planning}"
                first = request(
                    origin,
                    planning_route,
                    {
                        "message": "Create a concise ready plan for a synthetic note: the rehearsal is Tuesday. Use one local writer and no tools.",
                        "expected_revision": 0,
                        "planning_mode": "reasoning",
                    },
                )
                first_summary = sanitized_attempt(first)
                if first_summary["failure_code"] != "local_inference_failed":
                    raise AssertionError(
                        f"first call did not produce a local failure: {first_summary}"
                    )
                if not (
                    first_summary["backend_pid_observed"]
                    and first_summary["backend_port_observed"] == model_port
                ):
                    raise AssertionError(
                        f"failure receipt lacks backend identity: {first_summary}"
                    )
                second = request(
                    origin,
                    planning_route,
                    {
                        "message": "Retry the same synthetic plan using the next eligible local strategy; preserve the original objective.",
                        "expected_revision": first["revision"],
                        "planning_mode": "reasoning",
                    },
                )
                second_summary = sanitized_attempt(second)
                if second_summary["candidate_id"] != "local_fallback":
                    raise AssertionError(
                        f"receipt-backed failure did not advance the owner policy: {second_summary}"
                    )
                report = {
                    "schema_version": 1,
                    "status": "PASS",
                    "probe": probe,
                    "company": company,
                    "planning_id": planning,
                    "policy": {
                        "failures_before_next": 1,
                        "candidate_ids": ["faulty_primary", "local_fallback"],
                        "faulty_weight_sha256": digest(faulty_path),
                        "fallback_weight_sha256": digest(fallback_path),
                    },
                    "attempts": [first_summary, second_summary],
                    "actual_local_fallback_call": second_summary["candidate_id"]
                    == "local_fallback",
                    "provider_cost_usd": 0,
                    "task_executed": False,
                    "task_accepted": False,
                    "scope": "One injected loopback backend failure with a native receipt followed by one installed local fallback attempt. This proves bounded policy selection and receipt custody, not model competence, worker completion or general Scenario E qualification.",
                }
                (report_dir / "report.json").write_text(
                    json.dumps(report, indent=2) + "\n"
                )
                return report
            finally:
                child.terminate()
                try:
                    child.wait(timeout=30)
                except subprocess.TimeoutExpired:
                    child.kill()
                    child.wait(timeout=10)


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--faulty-model", default=DEFAULT_FAULTY_MODEL)
    parser.add_argument("--fallback-model", default=DEFAULT_FALLBACK_MODEL)
    args = parser.parse_args()
    report = run(args)
    print(json.dumps(report, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
