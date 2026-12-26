"""Real HTTP/durable recovery, simulated QA rejection; not model competence."""

import json
import os
import tempfile
import uuid
from pathlib import Path

from _bootstrap import ROOT as REPO

from helpers.fixture_harness import (
    stage_company_broker,
    start_harness,
    stop_harness,
    wait_for,
)
from helpers.fixture_http import free_port, json_client

with tempfile.TemporaryDirectory(prefix="gents-qa-recovery-") as temporary:
    root = Path(temporary)
    (root / "scripts").mkdir()
    (root / "config").mkdir()
    stage_company_broker(REPO, root)
    model = {"provider": "mock", "model": "mock-qa-revise"}
    config = {
        "company_mode": True,
        "company_tools": True,
        "admin_judge": model,
        "agents": [
            {
                "id": "Engineer Gent",
                "assignment": "fixture",
                "planner": model,
                "worker": model,
            }
        ],
        "max_steps": 1,
        "max_tokens": 512,
        "max_run_seconds": 120,
    }
    (root / "config.json").write_text(json.dumps(config))
    port = free_port()
    base = f"http://127.0.0.1:{port}"
    env = dict(
        os.environ,
        AUTH_MODE="local",
        BIND=f"127.0.0.1:{port}",
        CONFIG=str(root / "config.json"),
        RUN_STORE=str(root / "runs.sqlite3"),
        GENTS_DISABLE_SCHEDULER="1",
        GENTS_LOCAL_ONLY="1",
    )
    env.pop("RUST_OPENAI_API_KEY", None)
    process = None

    request = json_client(base, timeout=5)

    def start():
        return start_harness(REPO, root, env, request, wait_for)

    run = str(uuid.uuid4())
    path = f"/api/runs/{run}"
    try:
        process = start()
        request("/api/companies/one", {"op": "register", "name": "QA recovery fixture"})
        intake = {
            "idea": "qa-recovery-private-fixture",
            "acceptance": "Independently review the synthetic text",
            "exclusions": "paid services",
            "timeline": "fixture",
            "company_signer": "Fixture",
            "provider_signer": "Fixture",
            "budget_usd": 0,
            "deliverable_type": "agent",
        }
        state = request(
            "/api/companies/one", {"op": "intake", "run_id": run, "intake": intake}
        )
        digest = next(j["digest"] for j in state["jobs"] if j["run_id"] == run)
        request(
            "/api/companies/one", {"op": "approve", "run_id": run, "digest": digest}
        )
        request(
            "/api/runs",
            {
                "company_id": "one",
                "run_id": run,
                "task": intake["idea"],
                "definition_of_done": [intake["acceptance"]],
                "consent": False,
            },
        )
        wait_for(lambda: request(path + "/attention"), lambda x: x.get("attention"))
        request(path + "/cancel", {})
        wait_for(lambda: request(path), lambda x: x["status"] == "cancelled")
        stop_harness(process)
        work = root / f"data/companies/one/runs/{run}"
        checkpoint = work / "autonomy.json"
        state = json.loads(checkpoint.read_text())
        assert state["admitted"] and state["pending"] is None
        # Accelerate ONLY this disposable fixture to the existing budget edge.
        state.update(
            attention=None,
            review_intent=None,
            recovery_attempts=0,
            repairs_since_progress=11,
            plan_queue=[
                {
                    "action": "finish",
                    "arguments": {
                        "deliverable": "SIMULATED fixture text",
                        "evidence": "No external execution claimed",
                    },
                }
            ],
        )
        checkpoint.write_text(json.dumps(state))
        process = start()
        request(path + "/resume", {})
        attention = wait_for(
            lambda: request(path + "/attention"), lambda x: x.get("attention")
        )["attention"]
        assert "12 recovery attempts" in attention["question"]
        saved = request(path)
        assert saved["status"] != "completed"
        assert any(
            e["kind"] == "completion_review"
            and json.loads(e["message"])["verdict"] == "revise"
            for e in saved["events"]
        )
        assert any(
            e["kind"] == "loop_recovery" and json.loads(e["message"])["attempt"] == 1
            for e in saved["events"]
        )
        assert not list(work.glob("tool-*.json")), (
            "review rejection must not execute a tool"
        )
        state = json.loads(checkpoint.read_text())
        assert state["repairs_since_progress"] == 12
        assert any("qa_revision_required" in item for item in state["history"])
        stop_harness(process)
        process = start()
        restored = request(path + "/attention")["attention"]
        assert restored["id"] == attention["id"]
        assert not list(work.glob("tool-*.json"))
        assert request(path)["events"][: len(saved["events"])] == saved["events"]
        print(
            "PASS: final QA rejection consumes bounded recovery, never accepts or executes a tool, and retains its question/history across restart; simulated model verdicts"
        )
    finally:
        if process is not None and process.poll() is None:
            process.terminate()
            process.wait(timeout=15)
